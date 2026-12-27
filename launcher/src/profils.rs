//! Profils locaux du launcher : création, code PIN facultatif, dossiers de mondes séparés.
//! Un profil est stocké sur le PC dans `profils.json` ; ce n'est pas un compte en ligne.
use crate::sha256;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Couleurs d'avatar proposées (index dans `TEINTES`).
pub const TEINTES: [([f32; 4], &str); 6] = [
    ([0.878, 0.710, 0.400, 1.0], "Laiton"),
    ([0.388, 0.824, 0.753, 1.0], "Azur"),
    ([0.878, 0.337, 0.310, 1.0], "Garance"),
    ([0.561, 0.769, 0.416, 1.0], "Mousse"),
    ([0.910, 0.604, 0.290, 1.0], "Ambre"),
    ([0.690, 0.541, 0.878, 1.0], "Prune"),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profil {
    pub id: String,
    pub nom: String,
    #[serde(default)]
    pub teinte: u8,
    /// sel hexadécimal du code PIN (vide si aucun code)
    #[serde(default)]
    pub pin_sel: String,
    /// SHA-256 hexadécimal de `sel:code` (vide si aucun code)
    #[serde(default)]
    pub pin_hash: String,
    #[serde(default)]
    pub cree: String,
    /// dernière version du jeu lancée avec ce profil ; un changement déclenche une sauvegarde
    #[serde(default)]
    pub derniere_version: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profils {
    #[serde(default = "schema_un")]
    pub schema: u32,
    #[serde(default)]
    pub actif: Option<String>,
    #[serde(default)]
    pub liste: Vec<Profil>,
}
fn schema_un() -> u32 {
    1
}
impl Default for Profils {
    fn default() -> Self {
        Profils {
            schema: 1,
            actif: None,
            liste: vec![],
        }
    }
}

/// Dossier de données du launcher. `FANAL_LAUNCHER_DOSSIER` le force (essais et captures).
pub fn dossier() -> PathBuf {
    if let Ok(d) = std::env::var("FANAL_LAUNCHER_DOSSIER") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    #[cfg(windows)]
    {
        if let Ok(d) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(d).join("FanalLauncher");
        }
        PathBuf::from("fanal-launcher")
    }
    #[cfg(not(windows))]
    {
        if let Ok(d) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(d).join("fanal-launcher");
        }
        if let Ok(d) = std::env::var("HOME") {
            return PathBuf::from(d).join(".local/share/fanal-launcher");
        }
        PathBuf::from("fanal-launcher")
    }
}

pub fn fichier_profils() -> PathBuf {
    dossier().join("profils.json")
}

pub fn dossier_mondes(profil: &Profil) -> PathBuf {
    dossier().join("profils").join(&profil.id).join("mondes")
}

pub fn dossier_sauvegardes(profil: &Profil) -> PathBuf {
    dossier().join("sauvegardes").join(&profil.id)
}

/// Écrit un fichier de façon atomique (`.tmp` puis renommage, repli par copie sous Windows).
pub fn ecrire_atomique(chemin: &Path, contenu: &[u8]) -> Result<(), String> {
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Dossier impossible : {e}"))?;
    }
    let tmp = chemin.with_extension("json.tmp");
    std::fs::write(&tmp, contenu).map_err(|e| format!("Écriture impossible : {e}"))?;
    if std::fs::rename(&tmp, chemin).is_err() {
        std::fs::copy(&tmp, chemin).map_err(|e| format!("Remplacement impossible : {e}"))?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

/// Identifiant de profil sûr : minuscules, chiffres et tirets, sans chemin ni doublon de tiret.
fn id_valide(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn nom_valide(nom: &str) -> bool {
    let n = nom.chars().count();
    (1..=20).contains(&n) && nom.trim() == nom && !nom.chars().any(|c| c.is_control())
}
fn hex_valide(s: &str, longueurs: std::ops::RangeInclusive<usize>) -> bool {
    longueurs.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn date_valide(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}
fn version_profil_valide(v: &str) -> bool {
    let p: Vec<&str> = v.split('.').collect();
    p.len() == 3
        && p.iter()
            .all(|x| !x.is_empty() && x.len() <= 9 && x.chars().all(|c| c.is_ascii_digit()))
}

/// Contrôle un contenu de `profils.json` : identifiants sûrs et uniques, noms valides,
/// teintes dans la palette, code PIN cohérent, version connue, douze profils au plus.
/// Renvoie les profils retenus, le nombre d'entrées ignorées et si une valeur a été corrigée.
fn assainir(mut p: Profils) -> (Profils, usize, bool) {
    p.schema = 1;
    let mut out: Vec<Profil> = Vec::with_capacity(p.liste.len().min(12));
    let (mut ignores, mut modifie) = (0usize, false);
    for mut pr in p.liste.into_iter() {
        if !id_valide(&pr.id) || !nom_valide(&pr.nom) {
            ignores += 1;
            continue;
        }
        if out
            .iter()
            .any(|x| x.id == pr.id || x.nom.eq_ignore_ascii_case(&pr.nom))
        {
            ignores += 1;
            continue;
        }
        if out.len() >= 12 {
            ignores += 1;
            continue;
        }
        let t = pr.teinte % TEINTES.len() as u8;
        if t != pr.teinte {
            pr.teinte = t;
            modifie = true;
        }
        if pr.pin_hash.is_empty() {
            if !pr.pin_sel.is_empty() {
                pr.pin_sel.clear();
                modifie = true;
            }
        } else if !(hex_valide(&pr.pin_sel, 16..=64) && pin_hash_valide(&pr.pin_hash)) {
            pr.pin_sel.clear();
            pr.pin_hash.clear();
            modifie = true;
        }
        if !pr.cree.is_empty() && !date_valide(&pr.cree) {
            pr.cree.clear();
            modifie = true;
        }
        if pr
            .derniere_version
            .as_deref()
            .is_some_and(|v| !version_profil_valide(v))
        {
            pr.derniere_version = None;
            modifie = true;
        }
        out.push(pr);
    }
    p.liste = out;
    if let Some(id) = &p.actif {
        if !p.liste.iter().any(|x| &x.id == id) {
            p.actif = None;
            modifie = true;
        }
    }
    (p, ignores, modifie)
}

/// Charge `profils.json`. Un fichier absent donne une liste vide ; un fichier abîmé
/// ou un contenu invalide est signalé et les entrées fautives sont écartées.
pub fn charger() -> (Profils, Option<String>) {
    let chemin = fichier_profils();
    let meta = match std::fs::metadata(&chemin) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (Profils::default(), None);
        }
        Err(_) => {
            return (
                Profils::default(),
                Some("profils.json illisible ; un nouveau fichier sera créé.".into()),
            );
        }
    };
    if meta.len() > 1024 * 1024 {
        return (
            Profils::default(),
            Some("profils.json trop volumineux ; un nouveau fichier sera créé.".into()),
        );
    }
    let Ok(txt) = std::fs::read_to_string(&chemin) else {
        return (
            Profils::default(),
            Some("profils.json illisible ; un nouveau fichier sera créé.".into()),
        );
    };
    match serde_json::from_str::<Profils>(&txt) {
        Ok(p) => {
            let (p, ignores, modifie) = assainir(p);
            let message = if ignores > 0 {
                Some(format!(
                    "profils.json : {ignores} profil(s) invalide(s) ignoré(s)."
                ))
            } else if modifie {
                Some("profils.json : valeurs invalides corrigées.".into())
            } else {
                None
            };
            (p, message)
        }
        Err(e) => (
            Profils::default(),
            Some(format!(
                "profils.json illisible ({e}) ; un nouveau fichier sera créé."
            )),
        ),
    }
}

pub fn enregistrer(p: &Profils) -> Result<(), String> {
    let texte = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    ecrire_atomique(&fichier_profils(), texte.as_bytes())
}

fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn date_du_jour() -> String {
    // Date UTC au format AAAA-MM-JJ, sans dépendance de calendrier.
    let secs = maintenant();
    let jours = (secs / 86_400) as i64;
    // algorithme civil depuis 1970-01-01 (Howard Hinnant)
    let z = jours + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn slug(nom: &str) -> String {
    let mut s = String::new();
    for c in nom.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.is_empty() && !s.ends_with('-') {
            s.push('-');
        }
    }
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "profil".into()
    } else {
        s.chars().take(24).collect()
    }
}

fn pin_valide(pin: &str) -> bool {
    (4..=8).contains(&pin.chars().count()) && pin.chars().all(|c| c.is_ascii_digit())
}

/// Nombre de tours SHA-256 du format courant (`v2$10000$<hex>`).
const PIN_TOURS: u32 = 10_000;
/// Empreinte acceptée : ancien format (64 hexadécimaux) ou format itéré versionné.
fn pin_hash_valide(h: &str) -> bool {
    if hex_valide(h, 64..=64) {
        return true;
    }
    let Some(reste) = h.strip_prefix("v2$") else {
        return false;
    };
    let Some((tours, hash)) = reste.split_once('$') else {
        return false;
    };
    !tours.is_empty()
        && tours.len() <= 7
        && tours.bytes().all(|b| b.is_ascii_digit())
        && hex_valide(hash, 64..=64)
}

fn hacher_pin(sel: &str, pin: &str) -> String {
    let mut h = sha256::somme(format!("{sel}:{pin}").as_bytes());
    let mut bloc = Vec::with_capacity(32 + sel.len());
    for _ in 1..PIN_TOURS {
        bloc.clear();
        bloc.extend_from_slice(&h);
        bloc.extend_from_slice(sel.as_bytes());
        h = sha256::somme(&bloc);
    }
    format!("v2${PIN_TOURS}${}", sha256::hex(&h))
}

impl Profils {
    pub fn actif(&self) -> Option<&Profil> {
        let id = self.actif.as_ref()?;
        self.liste.iter().find(|p| &p.id == id)
    }
    pub fn actif_mut(&mut self) -> Option<&mut Profil> {
        let id = self.actif.clone()?;
        self.liste.iter_mut().find(|p| p.id == id)
    }
    pub fn par_id(&self, id: &str) -> Option<&Profil> {
        self.liste.iter().find(|p| p.id == id)
    }
    /// Crée un profil local. `pin` vide = pas de code ; sinon 4 à 8 chiffres.
    pub fn creer(&mut self, nom: &str, teinte: u8, pin: &str) -> Result<Profil, String> {
        let nom = nom.trim();
        let n = nom.chars().count();
        if n == 0 {
            return Err("Donnez un nom au profil.".into());
        }
        if n > 20 {
            return Err("Le nom dépasse 20 caractères.".into());
        }
        if nom.chars().any(|c| c.is_control()) {
            return Err("Le nom contient un caractère interdit.".into());
        }
        if self.liste.iter().any(|p| p.nom.eq_ignore_ascii_case(nom)) {
            return Err("Ce nom de profil existe déjà.".into());
        }
        if self.liste.len() >= 12 {
            return Err("Douze profils au maximum.".into());
        }
        let pin = pin.trim();
        if !pin.is_empty() && !pin_valide(pin) {
            return Err("Le code PIN doit faire 4 à 8 chiffres.".into());
        }
        let base = slug(nom);
        let mut id = base.clone();
        let mut k = 2;
        while self.liste.iter().any(|p| p.id == id) {
            id = format!("{base}-{k}");
            k += 1;
        }
        let sel = if pin.is_empty() {
            String::new()
        } else {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let graine = format!("{}:{}:{}:{}", nanos, self.liste.len(), nom, id);
            sha256::hex_texte(&graine)[..16].to_string()
        };
        let hash = if pin.is_empty() {
            String::new()
        } else {
            hacher_pin(&sel, pin)
        };
        let profil = Profil {
            id,
            nom: nom.to_string(),
            teinte: teinte % TEINTES.len() as u8,
            pin_sel: sel,
            pin_hash: hash,
            cree: date_du_jour(),
            derniere_version: None,
        };
        self.liste.push(profil.clone());
        self.actif = Some(profil.id.clone());
        Ok(profil)
    }
    pub fn a_un_pin(&self, id: &str) -> bool {
        self.par_id(id).is_some_and(|p| !p.pin_hash.is_empty())
    }
    pub fn verifier_pin(&self, id: &str, pin: &str) -> bool {
        let Some(p) = self.par_id(id) else {
            return false;
        };
        if p.pin_hash.is_empty() {
            return true;
        }
        let pin = pin.trim();
        if !pin_valide(pin) {
            return false;
        }
        if p.pin_hash.starts_with("v2$") {
            return pin_hash_valide(&p.pin_hash) && hacher_pin(&p.pin_sel, pin) == p.pin_hash;
        }
        // anciens profils : SHA-256 simple de `sel:code`
        hex_valide(&p.pin_sel, 16..=64)
            && sha256::hex_texte(&format!("{}:{pin}", p.pin_sel)) == p.pin_hash
    }
    /// Sélectionne un profil ; vide le code si le PIN est correct.
    /// Une ancienne empreinte est réécrite au format itéré dès qu'un code correct est donné.
    pub fn selectionner(&mut self, id: &str, pin: &str) -> Result<(), String> {
        if self.par_id(id).is_none() {
            return Err("Profil introuvable.".into());
        }
        if !self.verifier_pin(id, pin) {
            return Err("Code PIN incorrect.".into());
        }
        let pin = pin.trim();
        if let Some(p) = self.liste.iter_mut().find(|p| p.id == id) {
            if !p.pin_hash.is_empty() && !p.pin_hash.starts_with("v2$") && pin_valide(pin) {
                p.pin_hash = hacher_pin(&p.pin_sel, pin);
            }
        }
        self.actif = Some(id.to_string());
        Ok(())
    }
    pub fn verrouiller(&mut self) {
        self.actif = None;
    }
}

/// Copie récursive d'un dossier (sauvegarde des mondes avant un changement de version).
pub fn copier_dossier(src: &Path, dst: &Path) -> Result<usize, String> {
    if !src.is_dir() {
        return Ok(0);
    }
    std::fs::create_dir_all(dst).map_err(|e| format!("Sauvegarde impossible : {e}"))?;
    let mut fichiers = 0;
    let rd = std::fs::read_dir(src).map_err(|e| format!("Lecture impossible : {e}"))?;
    for e in rd {
        let e = e.map_err(|e| format!("Lecture impossible : {e}"))?;
        let p = e.path();
        let nom = e.file_name();
        if p.is_dir() {
            fichiers += copier_dossier(&p, &dst.join(&nom))?;
        } else if p.is_file() {
            std::fs::copy(&p, dst.join(&nom)).map_err(|e| format!("Copie impossible : {e}"))?;
            fichiers += 1;
        }
    }
    Ok(fichiers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verrou_essai::VERROU;

    fn dossier_essai(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "fanal-launcher-essai-{}-{}-{}",
            nom,
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn creation_pin_et_isolation() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("profils");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let mut p = Profils::default();
        let a = p.creer("Rudy", 0, "").unwrap();
        assert_eq!(a.id, "rudy");
        assert!(!p.a_un_pin(&a.id));
        let b = p.creer("Rudy", 1, "").unwrap_err();
        assert!(b.contains("existe"));
        let c = p.creer("Maëlle", 2, "1234").unwrap();
        assert_eq!(c.id, "ma-lle");
        assert!(p.a_un_pin(&c.id));
        assert!(!p.par_id(&c.id).unwrap().pin_hash.contains("1234"));
        assert!(!p.verifier_pin(&c.id, "0000"));
        assert!(p.verifier_pin(&c.id, "1234"));
        assert!(p.creer("Zoé", 0, "12").is_err());
        assert!(p.creer("", 0, "").is_err());
        enregistrer(&p).unwrap();
        let (mut relu, err) = charger();
        assert!(err.is_none());
        assert_eq!(relu, p);
        assert_ne!(dossier_mondes(&a), dossier_mondes(&c));
        assert_eq!(relu.actif.as_deref(), Some(c.id.as_str()));
        assert!(relu.selectionner(&c.id, "0000").is_err());
        assert!(relu.selectionner(&a.id, "").is_ok());
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn profils_json_invalide_est_nettoye() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("validation");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let mut liste = vec![
            serde_json::json!({"id":"bon","nom":"Bon","teinte":5,"pin_sel":"","pin_hash":"","cree":"2026-12-27"}),
            serde_json::json!({"id":"../evade","nom":"Evade","teinte":0}),
            serde_json::json!({"id":"bon","nom":"Doublon"}),
            serde_json::json!({"id":"double-nom","nom":"bon"}),
            serde_json::json!({"id":"mauvais nom","nom":"Mauvais identifiant"}),
            serde_json::json!({"id":"controle","nom":"a\u{0007}b"}),
            serde_json::json!({"id":"teinte","nom":"Teinte","teinte":200,"cree":"pas une date","derniere_version":"../../x"}),
            serde_json::json!({"id":"pin","nom":"Pin","pin_sel":"zz","pin_hash":"1234"}),
            serde_json::json!({"id":"pin-ok","nom":"Pin ok","pin_sel":"0123456789abcdef","pin_hash":"a".repeat(64)}),
        ];
        for i in 0..10 {
            liste
                .push(serde_json::json!({"id": format!("extra-{i}"), "nom": format!("Extra {i}")}));
        }
        let json = serde_json::json!({"schema": 99, "actif": "absent", "liste": liste});
        std::fs::write(d.join("profils.json"), serde_json::to_vec(&json).unwrap()).unwrap();
        let (p, msg) = charger();
        assert!(msg.is_some(), "un avertissement est donné");
        assert_eq!(p.schema, 1);
        assert_eq!(p.liste.len(), 12, "douze profils au plus");
        let ids: Vec<&str> = p.liste.iter().map(|x| x.id.as_str()).collect();
        assert!(ids.contains(&"bon"));
        assert!(ids.contains(&"pin-ok"));
        assert!(!ids.contains(&"../evade"), "chemin refusé");
        assert!(!ids.contains(&"double-nom"), "nom en double refusé");
        assert!(!ids.contains(&"mauvais nom"), "identifiant invalide refusé");
        assert!(
            !ids.contains(&"controle"),
            "nom avec caractère de contrôle refusé"
        );
        assert!(p.actif.is_none(), "profil actif inconnu effacé");
        let teinte = p.par_id("teinte").unwrap();
        assert_eq!(teinte.teinte, 200 % 6);
        assert_eq!(teinte.cree, "");
        assert_eq!(teinte.derniere_version, None);
        let pin = p.par_id("pin").unwrap();
        assert!(pin.pin_hash.is_empty() && pin.pin_sel.is_empty());
        assert!(p.par_id("pin-ok").is_some_and(|x| !x.pin_hash.is_empty()));
        for pr in &p.liste {
            assert!(dossier_mondes(pr).starts_with(d.join("profils")));
        }
        // fichier trop gros : refusé
        std::fs::write(d.join("profils.json"), vec![b' '; 1024 * 1024 + 10]).unwrap();
        let (vide, msg) = charger();
        assert!(vide.liste.is_empty() && msg.is_some());
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn pin_ancien_format_accepte_et_mis_a_niveau() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("pin-legacy");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let sel = "0123456789abcdef";
        let ancien = sha256::hex_texte(&format!("{sel}:1234"));
        let mut p = Profils {
            schema: 1,
            actif: None,
            liste: vec![Profil {
                id: "ancien".into(),
                nom: "Ancien".into(),
                teinte: 0,
                pin_sel: sel.into(),
                pin_hash: ancien.clone(),
                cree: String::new(),
                derniere_version: None,
            }],
        };
        enregistrer(&p).unwrap();
        let (relu, err) = charger();
        assert!(
            err.is_none(),
            "ancienne empreinte toujours acceptée : {err:?}"
        );
        assert!(relu.verifier_pin("ancien", "1234"));
        assert!(!relu.verifier_pin("ancien", "0000"));
        // le nouveau format est versionné et itéré
        let mut neuf = Profils::default();
        let c = neuf.creer("Neuf", 0, "5678").unwrap();
        assert!(c.pin_hash.starts_with("v2$10000$"));
        assert_eq!(c.pin_hash.len(), 3 + 5 + 1 + 64);
        assert!(neuf.verifier_pin(&c.id, "5678"));
        assert!(!neuf.verifier_pin(&c.id, "5679"));
        // sélectionner un ancien profil réécrit son empreinte
        p.selectionner("ancien", "1234").unwrap();
        let h = &p.par_id("ancien").unwrap().pin_hash;
        assert!(h.starts_with("v2$10000$") && h != &ancien);
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn copie_dossier_compte_les_fichiers() {
        let d = dossier_essai("copie");
        let src = d.join("src");
        std::fs::create_dir_all(src.join("sous")).unwrap();
        std::fs::write(src.join("a.txt"), "a").unwrap();
        std::fs::write(src.join("sous/b.txt"), "b").unwrap();
        let n = copier_dossier(&src, &d.join("dst")).unwrap();
        assert_eq!(n, 2);
        assert!(d.join("dst/sous/b.txt").is_file());
        let _ = std::fs::remove_dir_all(&d);
    }
}
