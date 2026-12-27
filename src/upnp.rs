//! Jeu en ligne : ouverture automatique du port de l'hôte sur la box (UPnP IGD)
//! et recherche de l'adresse IP publique. Aucune dépendance : SSDP en UDP,
//! description et requêtes SOAP en HTTP sur TCP.
//!
//! Tout se fait dans un fil de fond lancé par `Hote` : un routeur sans UPnP ou
//! trop lent ne bloque jamais le jeu, et l'hôte reçoit un message clair.
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

/// Résultat de l'ouverture automatique du port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultatOuvrir {
    /// adresse IP publique de la box, si elle a pu être lue
    pub ip_publique: Option<String>,
    /// vrai si les redirections TCP et UDP sont en place
    pub port_ouvert: bool,
}

struct Controle {
    /// URL complète du service de contrôle (WANIPConnection ou WANPPPConnection)
    url: String,
    service: String,
    /// adresse de cette machine sur le réseau local, vue par la box
    ip_locale: IpAddr,
}

/// Ouvre le port `port` en TCP et en UDP (UPnP) et lit l'IP publique.
pub fn ouvrir(port: u16) -> ResultatOuvrir {
    let mut ip = None;
    let mut ok = false;
    if let Some(c) = decouvrir() {
        let tcp = ajouter(&c, port, "TCP");
        let udp = ajouter(&c, port, "UDP");
        ok = tcp && udp;
        ip = ip_externe(&c);
    }
    if ip.is_none() {
        ip = ip_publique_http();
    }
    ResultatOuvrir {
        ip_publique: ip,
        port_ouvert: ok,
    }
}

/// Retire les redirections ouvertes par `ouvrir` (au mieux).
pub fn fermer(port: u16) {
    let Some(c) = decouvrir() else {
        return;
    };
    for proto in ["TCP", "UDP"] {
        let args = format!(
            "<NewRemoteHost></NewRemoteHost><NewExternalPort>{port}</NewExternalPort><NewProtocol>{proto}</NewProtocol>"
        );
        let _ = soap(&c, "DeletePortMapping", &args);
    }
}

fn ajouter(c: &Controle, port: u16, proto: &str) -> bool {
    let args = |duree: u32| {
        format!(
            "<NewRemoteHost></NewRemoteHost><NewExternalPort>{port}</NewExternalPort><NewProtocol>{proto}</NewProtocol><NewInternalPort>{port}</NewInternalPort><NewInternalClient>{}</NewInternalClient><NewEnabled>1</NewEnabled><NewPortMappingDescription>FANAL</NewPortMappingDescription><NewLeaseDuration>{duree}</NewLeaseDuration>",
            c.ip_locale
        )
    };
    match soap(c, "AddPortMapping", &args(0)) {
        Ok(_) => true,
        // 725 : la box refuse les baux permanents, on demande une semaine
        Err(e) if e.contains("<errorCode>725</errorCode>") => {
            soap(c, "AddPortMapping", &args(604_800)).is_ok()
        }
        Err(_) => false,
    }
}

fn ip_externe(c: &Controle) -> Option<String> {
    let rep = soap(c, "GetExternalIPAddress", "").ok()?;
    let v = balise(&rep, "NewExternalIPAddress")?;
    let ip: IpAddr = v.parse().ok()?;
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

/// Dernier recours pour connaître l'IP publique : deux services en HTTP simple.
fn ip_publique_http() -> Option<String> {
    for url in ["http://api.ipify.org/", "http://ifconfig.me/ip"] {
        let Some(corps) = http_get(url) else {
            continue;
        };
        if let Ok(ip) = corps.trim().parse::<IpAddr>() {
            if !ip.is_unspecified() && !ip.is_loopback() {
                return Some(ip.to_string());
            }
        }
    }
    None
}

/// Cherche la passerelle Internet (IGD) qui répond en SSDP.
fn decouvrir() -> Option<Controle> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.set_read_timeout(Some(Duration::from_millis(250)));
    // plusieurs cibles : les box récentes répondent surtout à IGD:2 ou à la racine
    let cibles = [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
        "upnp:rootdevice",
    ];
    for cible in cibles {
        let msg = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {cible}\r\n\r\n"
        );
        for _ in 0..2 {
            let _ = sock.send_to(msg.as_bytes(), "239.255.255.250:1900");
        }
    }
    let fin = Instant::now() + Duration::from_millis(1200);
    let mut locs: Vec<String> = vec![];
    while Instant::now() < fin {
        let mut buf = [0u8; 2048];
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            let txt = String::from_utf8_lossy(&buf[..n]);
            if let Some(loc) = en_tete(&txt, "location") {
                if !locs.contains(&loc) {
                    locs.push(loc);
                }
            }
        }
    }
    for loc in locs {
        let Some(xml) = http_get(&loc) else {
            continue;
        };
        let Some((hote, port, _)) = parser_url(&loc) else {
            continue;
        };
        let base = balise(&xml, "URLBase").unwrap_or_else(|| format!("http://{hote}:{port}"));
        if let Some(c) = controler_depuis_xml(&xml, &base, ip_vers(&hote, port)) {
            return Some(c);
        }
    }
    None
}

/// Choisit le service WANIPConnection (ou WANPPPConnection) dans la description XML.
fn controler_depuis_xml(xml: &str, base: &str, locale: IpAddr) -> Option<Controle> {
    for bloc in xml.split("<service>").skip(1) {
        let bloc = bloc.split("</service>").next().unwrap_or(bloc);
        let Some(st) = balise(bloc, "serviceType") else {
            continue;
        };
        if !(st.contains("WANIPConnection") || st.contains("WANPPPConnection")) {
            continue;
        }
        let Some(cu) = balise(bloc, "controlURL") else {
            continue;
        };
        let b = base.trim_end_matches('/');
        let url = if cu.starts_with("http://") {
            cu
        } else if cu.starts_with('/') {
            format!("{b}{cu}")
        } else {
            format!("{b}/{cu}")
        };
        return Some(Controle {
            url,
            service: st,
            ip_locale: locale,
        });
    }
    None
}

/// Adresse locale de l'interface qui parle à la box.
fn ip_vers(hote: &str, port: u16) -> IpAddr {
    let Some(addr) = (hote, port)
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
    else {
        return IpAddr::from([127, 0, 0, 1]);
    };
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else {
        return IpAddr::from([127, 0, 0, 1]);
    };
    if s.connect(addr).is_ok() {
        if let Ok(a) = s.local_addr() {
            if !a.ip().is_loopback() && !a.ip().is_unspecified() {
                return a.ip();
            }
        }
    }
    IpAddr::from([127, 0, 0, 1])
}

fn en_tete(txt: &str, nom: &str) -> Option<String> {
    txt.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim()
            .eq_ignore_ascii_case(nom)
            .then(|| v.trim().to_string())
    })
}

fn balise(xml: &str, nom: &str) -> Option<String> {
    let ouv = format!("<{nom}>");
    let fer = format!("</{nom}>");
    let a = xml.find(&ouv)? + ouv.len();
    let b = xml[a..].find(&fer)? + a;
    Some(xml[a..b].trim().to_string())
}

/// Découpe une URL HTTP simple en (hôte, port, chemin).
fn parser_url(u: &str) -> Option<(String, u16, String)> {
    let r = u.trim().strip_prefix("http://")?;
    let (hote, chemin) = match r.split_once('/') {
        Some((h, c)) => (h, format!("/{c}")),
        None => (r, "/".to_string()),
    };
    let (h, p) = match hote.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().ok()?),
        None => (hote.to_string(), 80),
    };
    (!h.is_empty()).then_some((h, p, chemin))
}

fn http_get(url: &str) -> Option<String> {
    let (hote, port, chemin) = parser_url(url)?;
    let addr = (hote.as_str(), port).to_socket_addrs().ok()?.next()?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    write!(
        s,
        "GET {chemin} HTTP/1.1\r\nHost: {hote}:{port}\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    let mut rep = Vec::new();
    let _ = s.read_to_end(&mut rep);
    let rep = String::from_utf8_lossy(&rep).into_owned();
    let (entetes, corps) = rep.split_once("\r\n\r\n")?;
    let morceaux = entetes.lines().any(|l| {
        let Some((k, v)) = l.split_once(':') else {
            return false;
        };
        k.trim().eq_ignore_ascii_case("transfer-encoding")
            && v.to_ascii_lowercase().contains("chunked")
    });
    Some(if morceaux {
        dechunker(corps.as_bytes())
    } else {
        corps.to_string()
    })
}

/// Décode une réponse HTTP `Transfer-Encoding: chunked` (certaines box répondent ainsi).
fn dechunker(data: &[u8]) -> String {
    let mut out = Vec::new();
    let mut s = data;
    while let Some(pos) = s.windows(2).position(|w| w == b"\r\n") {
        let Ok(t) = std::str::from_utf8(&s[..pos]) else {
            break;
        };
        let Ok(n) = usize::from_str_radix(t.split(';').next().unwrap_or("").trim(), 16) else {
            break;
        };
        let reste = &s[pos + 2..];
        if n == 0 || reste.len() < n {
            break;
        }
        out.extend_from_slice(&reste[..n]);
        s = &reste[n..];
        if let Some(r) = s.strip_prefix(b"\r\n") {
            s = r;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn soap(c: &Controle, action: &str, args: &str) -> Result<String, String> {
    let (hote, port, chemin) =
        parser_url(&c.url).ok_or_else(|| "adresse de contrôle invalide".to_string())?;
    let addr: SocketAddr = (hote.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or_else(|| "adresse de contrôle introuvable".to_string())?;
    let body = format!(
        "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{}\">{args}</u:{action}></s:Body></s:Envelope>",
        c.service
    );
    let req = format!(
        "POST {chemin} HTTP/1.1\r\nHost: {hote}:{port}\r\nContent-Type: text/xml; charset=\"utf-8\"\r\nSOAPAction: \"{}#{action}\"\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        c.service,
        body.len()
    );
    let mut s =
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut rep = Vec::new();
    let _ = s.read_to_end(&mut rep);
    let rep = String::from_utf8_lossy(&rep).into_owned();
    let (entetes, corps) = rep
        .split_once("\r\n\r\n")
        .ok_or_else(|| "réponse vide".to_string())?;
    let code = entetes
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .ok_or_else(|| "réponse invalide".to_string())?;
    if code == "200" {
        Ok(corps.to_string())
    } else {
        Err(format!("code {code} : {corps}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_et_balises() {
        assert_eq!(
            parser_url("http://192.168.1.1:5000/upnp/control/WANIPConn1"),
            Some((
                "192.168.1.1".into(),
                5000,
                "/upnp/control/WANIPConn1".into()
            ))
        );
        assert_eq!(
            parser_url("http://box.local/desc.xml"),
            Some(("box.local".into(), 80, "/desc.xml".into()))
        );
        assert!(parser_url("https://x/").is_none());
        let rep = "<NewExternalIPAddress>82.64.1.20</NewExternalIPAddress>";
        assert_eq!(
            balise(rep, "NewExternalIPAddress").as_deref(),
            Some("82.64.1.20")
        );
        assert!(balise(rep, "Absent").is_none());
        let ssdp = "HTTP/1.1 200 OK\r\nLOCATION: http://192.168.1.1:5000/rootDesc.xml\r\n\r\n";
        assert_eq!(
            en_tete(ssdp, "location").as_deref(),
            Some("http://192.168.1.1:5000/rootDesc.xml")
        );
    }

    #[test]
    fn description_igd_et_service_wan() {
        let xml = r#"<?xml version="1.0"?><root><URLBase>http://192.168.1.254:5000/</URLBase><device><serviceList>
            <service><serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType><controlURL>/ctl/L3F</controlURL></service>
            <service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><controlURL>ctl/IPConn</controlURL></service>
            <service><serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType><controlURL>/ctl/PPPConn</controlURL></service>
        </serviceList></device></root>"#;
        let locale = IpAddr::from([192, 168, 1, 20]);
        let c = controler_depuis_xml(xml, "http://192.168.1.254:5000", locale).unwrap();
        assert_eq!(c.service, "urn:schemas-upnp-org:service:WANIPConnection:1");
        assert_eq!(c.url, "http://192.168.1.254:5000/ctl/IPConn");
        assert_eq!(c.ip_locale, locale);
        let sans_base = controler_depuis_xml(xml, "http://192.168.1.254:5000/", locale).unwrap();
        assert_eq!(sans_base.url, "http://192.168.1.254:5000/ctl/IPConn");
        assert!(
            controler_depuis_xml("<root><service></service></root>", "http://x", locale).is_none()
        );
    }

    #[test]
    fn reponse_chunked_decodee() {
        let brut = b"8\r\n<a>1</a>\r\n8\r\n<b>2</b>\r\n0\r\n\r\n";
        assert_eq!(dechunker(brut), "<a>1</a><b>2</b>");
        assert_eq!(dechunker(b"texte simple"), "", "flux non chunked ignoré");
    }
}
