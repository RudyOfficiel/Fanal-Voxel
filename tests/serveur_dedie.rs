//! Test d'intégration du binaire `fanal-server` (lots P3 et P3.1-C3).
//!
//! Vrai processus `fanal-server` lancé sans `DISPLAY` ni `WAYLAND_DISPLAY`, vrai
//! réseau en boucle locale, client `Invite` réel de la couche réseau (sans rendu).
//! Il vérifie : création d'un monde par le serveur, sauvegarde et arrêt propre,
//! modification hors serveur, accueil d'un invité avec les blocs modifiés (registre
//! P2.1), instantané de l'hôte, redémarrage et rechargement des modifications.
//! Limite : ce n'est pas un client graphique ni deux joueurs réels devant un écran.
use fanal::blocks::{ROCHE, TERRE};
use fanal::game::{Game, Meta};
use fanal::items::{self, Stack};
use fanal::reseau::{
    BlocReseau, EntreeJoueur, EtatLocalInvite, EvtInvite, Invite, MessageInvite, PanneauReseau,
};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

/// Dossier temporaire supprimé à la fin du test.
struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fanal-serveur-p3-{}-{}-{nom}",
            std::process::id(),
            n
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Dossier(p)
    }
}
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn pomper(
    mut flux: impl Read + Send + 'static,
    tampon: Arc<Mutex<String>>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf = [0u8; 2048];
        loop {
            match flux.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(mut t) = tampon.lock() {
                        t.push_str(&String::from_utf8_lossy(&buf[..n]));
                    }
                }
            }
        }
    })
}

/// Un processus `fanal-server` en cours, sortie et erreurs collectées en continu.
struct ServeurLance {
    enfant: Child,
    sortie: Arc<Mutex<String>>,
    erreurs: Arc<Mutex<String>>,
    fils: Vec<std::thread::JoinHandle<()>>,
}

impl ServeurLance {
    fn lancer(exe: &Path, mondes: &Path, args: &[&str]) -> ServeurLance {
        let mut enfant = Command::new(exe)
            .args(args)
            .env("FANAL_MONDES", mondes)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("démarrage de {} : {e}", exe.display()));
        let sortie = Arc::new(Mutex::new(String::new()));
        let erreurs = Arc::new(Mutex::new(String::new()));
        let fils = vec![
            pomper(enfant.stdout.take().unwrap(), sortie.clone()),
            pomper(enfant.stderr.take().unwrap(), erreurs.clone()),
        ];
        ServeurLance {
            enfant,
            sortie,
            erreurs,
            fils,
        }
    }
    fn sortie(&self) -> String {
        self.sortie.lock().unwrap().clone()
    }
    fn texte(&self) -> String {
        format!("{}{}", self.sortie(), self.erreurs.lock().unwrap())
    }
    fn attendre(&self, motif: &str, delai: Duration) -> bool {
        let fin = Instant::now() + delai;
        while Instant::now() < fin {
            if self.texte().contains(motif) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        self.texte().contains(motif)
    }
    fn attendre_fin(mut self, delai: Duration) -> (ExitStatus, String) {
        let fin = Instant::now() + delai;
        let statut = loop {
            match self.enfant.try_wait().expect("état du serveur") {
                Some(s) => break s,
                None if Instant::now() >= fin => {
                    let _ = self.enfant.kill();
                    let _ = self.enfant.wait();
                    std::thread::sleep(Duration::from_millis(50));
                    panic!(
                        "fanal-server ne s'est pas arrêté dans le délai :\n{}",
                        self.texte()
                    );
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        for f in self.fils.drain(..) {
            let _ = f.join();
        }
        let texte = self.texte();
        (statut, texte)
    }
}

fn port_ecoute(texte: &str) -> Option<u16> {
    let l = texte
        .lines()
        .find(|l| l.starts_with("Écoute : TCP + UDP sur le port "))?;
    let reste = l.strip_prefix("Écoute : TCP + UDP sur le port ")?;
    let chiffres: String = reste.chars().take_while(|c| c.is_ascii_digit()).collect();
    chiffres.parse().ok()
}

fn attendre_bienvenue(inv: &Invite, delai: Duration) -> Option<(u8, Vec<BlocReseau>)> {
    let fin = Instant::now() + delai;
    while Instant::now() < fin {
        match inv.evts.recv_timeout(Duration::from_millis(50)) {
            Ok(EvtInvite::Bienvenue { id, modifs, .. }) => return Some((id, modifs)),
            Ok(_) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    None
}

#[test]
fn serveur_dedie_headless_creation_sauvegarde_et_rechargement() {
    let exe = Path::new(env!("CARGO_BIN_EXE_fanal-server"));
    let d = Dossier::neuf("cycle");
    let mondes = &d.0;

    // 1) Première phase : le serveur crée le monde, écoute, sauvegarde et s'arrête.
    let s = ServeurLance::lancer(
        exe,
        mondes,
        &[
            "--monde",
            "Monde P3",
            "--creer",
            "--graine",
            "p3-essai",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "1.2",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    assert!(
        port_ecoute(&s.sortie()).is_some(),
        "port absent du journal :\n{}",
        s.sortie()
    );
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
    assert!(texte.contains("Arrêt : durée demandée atteinte"), "{texte}");
    assert!(texte.contains("Renderer 0 instance(s)"), "{texte}");
    assert!(texte.contains("audio 0 sortie(s)"), "{texte}");
    assert!(texte.contains("fenêtre 0 boucle(s)"), "{texte}");
    assert!(texte.contains("0 colonne(s) maillée(s)"), "{texte}");
    let dossier = std::fs::read_dir(mondes)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("monde.json").is_file())
        .unwrap_or_else(|| panic!("aucun monde créé dans {}", mondes.display()));
    let meta: Meta = serde_json::from_slice(&std::fs::read(dossier.join("monde.json")).unwrap())
        .expect("monde.json lisible");
    assert_eq!(meta.name, "Monde P3");

    // 2) Modification hors serveur par le chemin normal du jeu, puis sauvegarde.
    let mut g = Game::open(Some(dossier.clone()), meta.clone(), 2);
    g.world.desactiver_maillage();
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let (cx, cz) = ((px.floor() as i32) >> 5, (pz.floor() as i32) >> 5);
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin && !g.world.loaded(cx * 32 + 1, cz * 32 + 1) {
        g.world.stream(px, pz);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        g.world.loaded(cx * 32 + 1, cz * 32 + 1),
        "colonne du joueur non chargée"
    );
    let (x, y, z) = (cx * 32 + 4, 100, cz * 32 + 4);
    let avant = g.world.get(x, y, z);
    let nouveau = if avant == ROCHE as u16 {
        TERRE as u16
    } else {
        ROCHE as u16
    };
    assert_ne!(avant, nouveau);
    g.world.set(x, y, z, nouveau);
    assert_eq!(g.world.get(x, y, z), nouveau);
    assert!(
        g.world.diff_entrees() >= 1,
        "le registre P2.1 suit la modification"
    );
    g.save();
    drop(g);
    assert!(dossier.join("regions").exists(), "régions écrites");

    // 3) Le serveur rouvre le monde par son nom ; un client réseau réel se connecte.
    let s = ServeurLance::lancer(
        exe,
        mondes,
        &[
            "--monde",
            "Monde P3",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "3.5",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let port = port_ecoute(&s.sortie()).expect("port d'écoute");
    let mut inv =
        Invite::connecter(&format!("127.0.0.1:{port}"), "Testeur").expect("connexion TCP/UDP");
    let (id, modifs) = attendre_bienvenue(&inv, Duration::from_secs(6)).expect("Bienvenue reçue");
    assert!(id >= 1, "numéro d'invité attribué : {id}");
    assert!(
        modifs
            .iter()
            .any(|b| b.x == x && b.y == y && b.z == z && b.s == nouveau),
        "le bloc modifié doit être envoyé à l'accueil : {modifs:?}"
    );
    // entrées de l'invité et premier instantané (état autoritaire)
    let debut_etat = Instant::now() + Duration::from_secs(6);
    let mut etat_vu = false;
    while Instant::now() < debut_etat && !etat_vu {
        inv.envoyer_entree(
            id,
            &EntreeJoueur {
                avant: 1,
                ..Default::default()
            },
        );
        match inv.evts.recv_timeout(Duration::from_millis(100)) {
            Ok(EvtInvite::Etat(e)) => {
                etat_vu = e.joueurs.iter().any(|j| j.id == id);
            }
            Ok(_) => {}
            Err(_) => {}
        }
    }
    assert!(etat_vu, "instantané de l'hôte reçu avec l'invité {id}");
    assert!(
        s.attendre("Testeur rejoint la partie.", Duration::from_secs(3)),
        "journal de connexion :\n{}",
        s.texte()
    );
    drop(inv);
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
    assert!(texte.contains("Testeur rejoint la partie."), "{texte}");
    assert!(texte.contains("Renderer 0 instance(s)"), "{texte}");

    // 4) Redémarrage en passant le dossier : le bloc modifié est toujours là.
    let dossier_txt = dossier.to_str().unwrap();
    let s = ServeurLance::lancer(
        exe,
        mondes,
        &[
            "--monde",
            dossier_txt,
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "2.5",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    assert!(
        s.sortie()
            .contains(&format!("Monde : « Monde P3 » — {}", dossier.display())),
        "monde rouvert depuis le dossier :\n{}",
        s.sortie()
    );
    let port = port_ecoute(&s.sortie()).expect("port d'écoute");
    let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Relecture")
        .expect("connexion après redémarrage");
    let (_id, modifs) =
        attendre_bienvenue(&inv, Duration::from_secs(6)).expect("Bienvenue après redémarrage");
    assert!(
        modifs
            .iter()
            .any(|b| b.x == x && b.y == y && b.z == z && b.s == nouveau),
        "le bloc modifié doit survivre au redémarrage : {modifs:?}"
    );
    drop(inv);
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
}

/// Deux invités réseau headless distincts (clients `Invite` réels, sans `Renderer` ni
/// fenêtre) : numéros distincts, instantané commun, départ de l'un, l'autre reste servi.
/// Ce n'est pas un remplacement de deux clients graphiques réels.
#[test]
fn serveur_dedie_deux_invites_headless_et_deconnexion() {
    let exe = Path::new(env!("CARGO_BIN_EXE_fanal-server"));
    let d = Dossier::neuf("deux-invites");
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            "Monde Deux",
            "--creer",
            "--graine",
            "p3-deux",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "6.0",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let port = port_ecoute(&s.sortie()).expect("port d'écoute");
    let adresse = format!("127.0.0.1:{port}");
    let mut a = Invite::connecter(&adresse, "Alpha").expect("connexion Alpha");
    let (id_a, _) = attendre_bienvenue(&a, Duration::from_secs(6)).expect("Bienvenue Alpha");
    let mut b = Invite::connecter(&adresse, "Beta").expect("connexion Beta");
    let (id_b, _) = attendre_bienvenue(&b, Duration::from_secs(6)).expect("Bienvenue Beta");
    assert!(
        id_a >= 1 && id_b >= 1 && id_a != id_b,
        "numéros d'invités distincts : {id_a}, {id_b}"
    );
    assert!(
        s.attendre("Alpha rejoint la partie.", Duration::from_secs(3)),
        "journal Alpha :\n{}",
        s.texte()
    );
    assert!(
        s.attendre("Beta rejoint la partie.", Duration::from_secs(3)),
        "journal Beta :\n{}",
        s.texte()
    );
    // les deux invités envoient une entrée et reçoivent un instantané qui contient les deux
    let fin = Instant::now() + Duration::from_secs(5);
    let (mut etat_a, mut etat_b) = (false, false);
    while Instant::now() < fin && !(etat_a && etat_b) {
        a.envoyer_entree(
            id_a,
            &EntreeJoueur {
                avant: 1,
                ..Default::default()
            },
        );
        b.envoyer_entree(
            id_b,
            &EntreeJoueur {
                cote: -1,
                ..Default::default()
            },
        );
        if !etat_a {
            if let Ok(EvtInvite::Etat(e)) = a.evts.recv_timeout(Duration::from_millis(60)) {
                let ids = |id: u8| e.joueurs.iter().any(|j| j.id == id);
                etat_a = ids(id_a) && ids(id_b);
            }
        }
        if !etat_b {
            if let Ok(EvtInvite::Etat(e)) = b.evts.recv_timeout(Duration::from_millis(60)) {
                let ids = |id: u8| e.joueurs.iter().any(|j| j.id == id);
                etat_b = ids(id_a) && ids(id_b);
            }
        }
    }
    assert!(
        etat_a && etat_b,
        "instantané avec les deux invités reçu par chacun (Alpha {etat_a}, Beta {etat_b})"
    );
    // déconnexion d'Alpha : Beta reste connecté et reçoit encore des instantanés sans Alpha
    drop(a);
    assert!(
        s.attendre("Alpha a quitté la partie.", Duration::from_secs(4)),
        "déconnexion d'Alpha :\n{}",
        s.texte()
    );
    let fin = Instant::now() + Duration::from_secs(2);
    let mut encore = false;
    while Instant::now() < fin && !encore {
        b.envoyer_entree(id_b, &EntreeJoueur::default());
        if let Ok(EvtInvite::Etat(e)) = b.evts.recv_timeout(Duration::from_millis(120)) {
            encore =
                e.joueurs.iter().any(|j| j.id == id_b) && !e.joueurs.iter().any(|j| j.id == id_a);
        }
    }
    assert!(encore, "Beta reste connecté après le départ d'Alpha");
    drop(b);
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
    assert!(texte.contains("Alpha rejoint la partie."), "{texte}");
    assert!(texte.contains("Beta rejoint la partie."), "{texte}");
    assert!(texte.contains("Alpha a quitté la partie."), "{texte}");
    assert!(texte.contains("Renderer 0 instance(s)"), "{texte}");
    assert!(texte.contains("audio 0 sortie(s)"), "{texte}");
    assert!(texte.contains("0 colonne(s) maillée(s)"), "{texte}");
}

/// Si la sauvegarde finale échoue (dossier de monde en lecture seule), le serveur le
/// signale et renvoie le code 1 au lieu d'annoncer « Monde sauvegardé ».
#[cfg(unix)]
#[test]
fn serveur_dedie_sauvegarde_en_echec_renvoie_code_1() {
    use std::os::unix::fs::PermissionsExt;
    let exe = Path::new(env!("CARGO_BIN_EXE_fanal-server"));
    let d = Dossier::neuf("save-echec");
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            "Monde Échec",
            "--creer",
            "--graine",
            "p3-echec",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "0.8",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(
        statut.success(),
        "première sauvegarde : {statut:?}\n{texte}"
    );
    let dossier = std::fs::read_dir(&d.0)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("monde.json").is_file())
        .expect("monde créé");
    std::fs::set_permissions(&dossier, std::fs::Permissions::from_mode(0o555)).unwrap();
    let dossier_txt = dossier.to_str().unwrap();
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            dossier_txt,
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "0.8",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    std::fs::set_permissions(&dossier, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        statut.code(),
        Some(1),
        "code attendu 1 pour une sauvegarde en échec : {statut:?}\n{texte}"
    );
    assert!(texte.contains("Sauvegarde en échec"), "{texte}");
    assert!(!texte.contains("Monde sauvegardé :"), "{texte}");
}

fn copier_dossier(source: &Path, cible: &Path) {
    std::fs::create_dir_all(cible).unwrap();
    for e in std::fs::read_dir(source).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        let d = cible.join(e.file_name());
        if p.is_dir() {
            copier_dossier(&p, &d);
        } else {
            std::fs::copy(&p, &d).unwrap();
        }
    }
}

/// Recharge une copie du monde créée avant une modification de l'original, puis
/// échange un inventaire réel entre un invité headless (client `Invite`, TCP) et
/// l'hôte (instantané UDP) : `MessageInvite::EtatLocal` -> `EtatReseau.joueurs[].inv`.
#[test]
fn serveur_dedie_copie_anterieure_et_inventaire_invite() {
    let exe = Path::new(env!("CARGO_BIN_EXE_fanal-server"));
    let d = Dossier::neuf("copie-inventaire");
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            "Monde Copie",
            "--creer",
            "--graine",
            "p31c3-copie",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "0.6",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "création : {statut:?}\n{texte}");
    let source = std::fs::read_dir(&d.0)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("monde.json").is_file())
        .expect("monde créé");

    // Copie intacte prise avant toute modification de l'original.
    let copie = d.0.join("copie-avant-modification");
    copier_dossier(&source, &copie);
    assert_eq!(
        std::fs::read(source.join("monde.json")).unwrap(),
        std::fs::read(copie.join("monde.json")).unwrap(),
        "copie identique à l'original avant modification"
    );

    // Modification de l'original seul, par le chemin normal du jeu.
    let meta: Meta =
        serde_json::from_slice(&std::fs::read(source.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(source.clone()), meta, 2);
    g.world.desactiver_maillage();
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let (cx, cz) = ((px.floor() as i32) >> 5, (pz.floor() as i32) >> 5);
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin && !g.world.loaded(cx * 32 + 1, cz * 32 + 1) {
        g.world.stream(px, pz);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(g.world.loaded(cx * 32 + 1, cz * 32 + 1));
    let (x, y, z) = (cx * 32 + 4, 100, cz * 32 + 4);
    let avant = g.world.get(x, y, z);
    let nouveau = if avant == ROCHE as u16 {
        TERRE as u16
    } else {
        ROCHE as u16
    };
    g.world.set(x, y, z, nouveau);
    g.save();
    drop(g);

    // Le serveur rouvre la copie antérieure : la modification de l'original est absente.
    let copie_txt = copie.to_str().unwrap();
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            copie_txt,
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "4.0",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    assert!(
        s.sortie()
            .contains(&format!("Monde : « Monde Copie » — {}", copie.display())),
        "monde rouvert depuis la copie :\n{}",
        s.sortie()
    );
    let port = port_ecoute(&s.sortie()).expect("port d'écoute");
    let mut inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Inventaire")
        .expect("connexion à la copie");
    let (id, modifs) =
        attendre_bienvenue(&inv, Duration::from_secs(6)).expect("Bienvenue sur la copie");
    assert!(
        !modifs
            .iter()
            .any(|b| b.x == x && b.y == y && b.z == z && b.s == nouveau),
        "la copie antérieure ne contient pas la modification de l'original : {modifs:?}"
    );

    // Inventaire réel de l'invité : message fiable TCP, puis retour dans l'instantané UDP.
    let pile = Stack::new(items::BAIES, 5);
    inv.envoyer_local(&MessageInvite::EtatLocal(EtatLocalInvite {
        seq: 1,
        inv: vec![pile],
        equipped: Default::default(),
        open: PanneauReseau::Aucun,
        conteneur: None,
    }));
    let fin = Instant::now() + Duration::from_secs(5);
    let mut inv_vu = false;
    while Instant::now() < fin && !inv_vu {
        inv.envoyer_entree(id, &EntreeJoueur::default());
        if let Ok(EvtInvite::Etat(e)) = inv.evts.recv_timeout(Duration::from_millis(100)) {
            inv_vu = e
                .joueurs
                .iter()
                .any(|j| j.id == id && j.inv.first() == Some(&pile));
        }
    }
    assert!(
        inv_vu,
        "l'inventaire envoyé par l'invité est accepté par l'hôte et renvoyé dans l'instantané"
    );
    drop(inv);
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
    assert!(texte.contains("Renderer 0 instance(s)"), "{texte}");
    assert!(texte.contains("audio 0 sortie(s)"), "{texte}");
    assert!(texte.contains("0 colonne(s) maillée(s)"), "{texte}");
}

/// Un invité réel d'un serveur dédié laisse son profil dans `joueurs/<uuid>.json` :
/// identité dérivée du nom (protocole V2 inchangé), inventaire reçu par l'hôte puis
/// sauvegardé, `monde.json` toujours à 52 clés.
#[test]
fn serveur_dedie_sauvegarde_le_profil_d_un_invite() {
    let exe = Path::new(env!("CARGO_BIN_EXE_fanal-server"));
    let d = Dossier::neuf("profils");
    let s = ServeurLance::lancer(
        exe,
        &d.0,
        &[
            "--monde",
            "Monde Profils",
            "--creer",
            "--graine",
            "p3-profils",
            "--port",
            "0",
            "--rayon",
            "2",
            "--sans-upnp",
            "--duree",
            "4.5",
        ],
    );
    assert!(
        s.attendre("Écoute : TCP + UDP sur le port ", Duration::from_secs(30)),
        "serveur non prêt :\n{}",
        s.texte()
    );
    let port = port_ecoute(&s.sortie()).expect("port d'écoute");
    let mut inv = Invite::connecter(&format!("127.0.0.1:{port}"), "ProfilDedie")
        .expect("connexion ProfilDedie");
    let (id, _) = attendre_bienvenue(&inv, Duration::from_secs(6)).expect("Bienvenue");
    assert!(id >= 1);
    let pile = Stack::new(items::BAIES, 5);
    inv.envoyer_local(&MessageInvite::EtatLocal(EtatLocalInvite {
        seq: 1,
        inv: vec![pile],
        equipped: Default::default(),
        open: PanneauReseau::Aucun,
        conteneur: None,
    }));
    let fin = Instant::now() + Duration::from_secs(4);
    let mut recu = false;
    while Instant::now() < fin && !recu {
        inv.envoyer_entree(id, &EntreeJoueur::default());
        if let Ok(EvtInvite::Etat(e)) = inv.evts.recv_timeout(Duration::from_millis(100)) {
            recu = e
                .joueurs
                .iter()
                .any(|j| j.id == id && j.inv.first() == Some(&pile));
        }
    }
    assert!(recu, "l'hôte a reçu l'inventaire de l'invité");
    drop(inv);
    let (statut, texte) = s.attendre_fin(Duration::from_secs(20));
    assert!(statut.success(), "code de sortie {statut:?} :\n{texte}");
    assert!(texte.contains("ProfilDedie rejoint la partie."), "{texte}");
    let dossier = std::fs::read_dir(&d.0)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("monde.json").is_file())
        .expect("dossier de monde");
    let ident = fanal::profil_joueur::identite_depuis_nom("ProfilDedie");
    let chemin = fanal::profil_joueur::chemin_profil(&dossier, &ident).expect("chemin profil");
    assert!(chemin.is_file(), "profil écrit dans joueurs/<uuid>.json");
    let profil = fanal::profil_joueur::lire_profil(&dossier, &ident).expect("profil relu");
    assert_eq!(profil.nom, "ProfilDedie");
    assert_eq!(profil.inv[0], pile);
    let meta_json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dossier.join("monde.json")).unwrap()).unwrap();
    assert_eq!(meta_json.as_object().unwrap().len(), 52);
    assert!(meta_json.get("joueurs").is_none());
}
