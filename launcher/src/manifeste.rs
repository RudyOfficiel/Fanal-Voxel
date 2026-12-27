//! Manifeste des versions (`versions.json`), actualités (`actualites.json`), cache local
//! et versions déjà installées. Le launcher lit d'abord son cache, puis actualise en ligne.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const URL_MANIFESTE: &str =
    "https://raw.githubusercontent.com/RudyOfficiel/Fanal-Voxel/main/versions.json";
pub const URL_ACTUALITES: &str =
    "https://raw.githubusercontent.com/RudyOfficiel/Fanal-Voxel/main/actualites.json";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PaquetWindows {
    pub file: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Version {
    pub version: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub channel: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub windows_x64: Option<PaquetWindows>,
}
/// Paquet du launcher publié dans la même release que le jeu : permet à un launcher
/// plus ancien de savoir qu'une version plus récente existe.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PaquetLauncher {
    pub version: String,
    #[serde(default)]
    pub file: String,
    pub url: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub sha256: String,
}
fn schema_un() -> u32 {
    1
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifeste {
    #[serde(default = "schema_un")]
    pub schema: u32,
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub versions: Vec<Version>,
    #[serde(default)]
    pub launcher: Option<PaquetLauncher>,
}
impl Default for Manifeste {
    fn default() -> Self {
        Manifeste {
            schema: 1,
            updated: String::new(),
            versions: vec![],
            launcher: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Actualite {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub titre: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub texte: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Actualites {
    #[serde(default = "schema_un")]
    pub schema: u32,
    #[serde(default)]
    pub entrees: Vec<Actualite>,
}
impl Default for Actualites {
    fn default() -> Self {
        Actualites {
            schema: 1,
            entrees: vec![],
        }
    }
}

/// Clé de tri et de comparaison d'une version `x.y.z`.
pub fn cle_version(v: &str) -> (u32, u32, u32) {
    let mut it = v.trim().trim_start_matches('v').split('.');
    let a = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let c = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (a, b, c)
}

pub fn version_valide(v: &str) -> bool {
    let p: Vec<&str> = v.split('.').collect();
    p.len() == 3
        && p.iter()
            .all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()))
}

/// Taille maximale d'un paquet de jeu, du launcher et d'une source JSON téléchargés.
pub const MAX_PAQUET: u64 = 512 * 1024 * 1024;
pub const MAX_LAUNCHER: u64 = 128 * 1024 * 1024;
pub const MAX_SOURCE: u64 = 4 * 1024 * 1024;
/// Adresse de téléchargement sûre : HTTPS, sans espace ni caractère de contrôle.
pub fn url_https_valide(url: &str) -> bool {
    url.len() <= 2048
        && url.starts_with("https://")
        && url.len() > "https://".len()
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

pub fn trier_versions(m: &mut Manifeste) {
    m.versions.retain(|v| {
        version_valide(&v.version)
            && v.windows_x64.as_ref().is_none_or(|p| {
                p.file.ends_with(".zip")
                    && !p.file.contains('/')
                    && !p.file.contains('\\')
                    && !p.file.contains("..")
                    && url_https_valide(&p.url)
                    && p.sha256.len() == 64
                    && p.sha256.chars().all(|c| c.is_ascii_hexdigit())
                    && p.size > 0
                    && p.size <= MAX_PAQUET
            })
    });
    m.versions
        .sort_by_key(|v| std::cmp::Reverse(cle_version(&v.version)));
    if let Some(l) = &m.launcher {
        let ok = version_valide(&l.version)
            && url_https_valide(&l.url)
            && l.file.ends_with(".exe")
            && !l.file.contains('/')
            && !l.file.contains('\\')
            && !l.file.contains("..")
            && l.sha256.len() == 64
            && l.sha256.chars().all(|c| c.is_ascii_hexdigit())
            && l.size > 0
            && l.size <= MAX_LAUNCHER;
        if !ok {
            m.launcher = None;
        }
    }
}

/// Version la plus récente du jeu publiée dans le manifeste.
pub fn derniere_version(m: &Manifeste) -> Option<&Version> {
    m.versions
        .iter()
        .filter(|v| version_valide(&v.version))
        .max_by_key(|v| cle_version(&v.version))
}

/// Vrai si `actuelle` est au moins aussi récente que `publiee`.
pub fn version_a_jour(actuelle: &str, publiee: &str) -> bool {
    version_valide(actuelle)
        && version_valide(publiee)
        && cle_version(actuelle) >= cle_version(publiee)
}

pub fn dossier_cache() -> PathBuf {
    crate::profils::dossier().join("cache")
}
pub fn fichier_cache_manifeste() -> PathBuf {
    dossier_cache().join("versions.json")
}
pub fn fichier_cache_actualites() -> PathBuf {
    dossier_cache().join("actualites.json")
}

fn lire_json<T: for<'de> Deserialize<'de>>(chemin: &PathBuf) -> Option<T> {
    let txt = std::fs::read_to_string(chemin).ok()?;
    serde_json::from_str(&txt).ok()
}

/// Manifeste en cache (lecture hors ligne). Ne fait aucune requête.
pub fn charger_manifeste_cache() -> Option<Manifeste> {
    let mut m: Manifeste = lire_json(&fichier_cache_manifeste())?;
    if m.schema != 1 {
        return None;
    }
    trier_versions(&mut m);
    Some(m)
}

/// Actualités en cache (lecture hors ligne). Ne fait aucune requête.
pub fn charger_actualites_cache() -> Option<Actualites> {
    let a: Actualites = lire_json(&fichier_cache_actualites())?;
    if a.schema != 1 {
        return None;
    }
    Some(a)
}

fn ecrire_cache<T: Serialize>(chemin: &Path, valeur: &T) -> Result<(), String> {
    let texte = serde_json::to_string_pretty(valeur).map_err(|e| e.to_string())?;
    crate::profils::ecrire_atomique(chemin, texte.as_bytes())
}

/// Adresse ou fichier local d'où vient le manifeste (surcharge d'essai : `FANAL_LAUNCHER_MANIFESTE`).
pub fn source_manifeste() -> String {
    std::env::var("FANAL_LAUNCHER_MANIFESTE").unwrap_or_else(|_| URL_MANIFESTE.to_string())
}
pub fn source_actualites() -> String {
    std::env::var("FANAL_LAUNCHER_ACTUALITES").unwrap_or_else(|_| URL_ACTUALITES.to_string())
}

/// Lit un texte local ou le télécharge. `file://` et les chemins locaux sont acceptés pour les essais.
pub fn lire_source(source: &str) -> Result<String, String> {
    if source.starts_with("http://") || source.starts_with("https://") {
        let tmp =
            std::env::temp_dir().join(format!("fanal-launcher-source-{}.tmp", std::process::id()));
        telecharger(source, &tmp, MAX_SOURCE)?;
        let txt = std::fs::read_to_string(&tmp).map_err(|e| format!("Lecture impossible : {e}"))?;
        let _ = std::fs::remove_file(&tmp);
        Ok(txt)
    } else {
        let chemin = source.strip_prefix("file://").unwrap_or(source);
        std::fs::read_to_string(chemin).map_err(|e| format!("Lecture impossible : {e}"))
    }
}

fn copier_local(src: &Path, dest: &Path, taille_max: u64) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Dossier impossible : {e}"))?;
    }
    std::fs::copy(src, dest).map_err(|e| format!("Copie impossible : {e}"))?;
    verifier_taille(dest, taille_max)
}

fn verifier_taille(dest: &Path, taille_max: u64) -> Result<(), String> {
    let n = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(u64::MAX);
    if n > taille_max {
        let _ = std::fs::remove_file(dest);
        Err("Fichier téléchargé trop volumineux.".into())
    } else {
        Ok(())
    }
}

/// Commande externe sans fenêtre de console sous Windows : le launcher tourne en mode
/// fenêtre, donc `curl` ou PowerShell ne doivent pas ouvrir de terminal.
fn commande_cachee(programme: &str) -> std::process::Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut c = std::process::Command::new(programme);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Télécharge une URL HTTPS ou copie un fichier local vers `dest`, sans dépasser `taille_max`.
/// Sous Windows, utilise `curl.exe` (présent depuis Windows 10) puis PowerShell en secours.
pub fn telecharger(url: &str, dest: &Path, taille_max: u64) -> Result<(), String> {
    if let Some(p) = url.strip_prefix("file://") {
        return copier_local(Path::new(p), dest, taille_max);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return copier_local(Path::new(url), dest, taille_max);
    }
    if !url_https_valide(url) {
        return Err("Adresse de téléchargement refusée : HTTPS requis.".into());
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Dossier impossible : {e}"))?;
    }
    let _ = std::fs::remove_file(dest);
    // 1) curl (Windows 10/11 et Linux) : HTTPS seul, taille et durée bornées
    let curl = commande_cachee("curl")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--retry",
            "2",
            "--connect-timeout",
            "15",
            "--max-time",
            "600",
            "--max-redirs",
            "3",
            "--max-filesize",
        ])
        .arg(taille_max.to_string())
        .arg("-o")
        .arg(dest)
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if curl.is_ok_and(|s| s.success()) && dest.is_file() {
        return verifier_taille(dest, taille_max);
    }
    // 2) PowerShell sous Windows
    #[cfg(windows)]
    {
        let ps = commande_cachee("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -Uri $env:FANAL_URL -OutFile $env:FANAL_DEST -UseBasicParsing -TimeoutSec 600",
            ])
            .env("FANAL_URL", url)
            .env("FANAL_DEST", dest)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if ps.is_ok_and(|s| s.success()) && dest.is_file() {
            return verifier_taille(dest, taille_max);
        }
    }
    // 3) wget sous Linux
    #[cfg(not(windows))]
    {
        let wget = commande_cachee("wget")
            .args(["--https-only", "-q", "-T", "30", "-t", "2", "-O"])
            .arg(dest)
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if wget.is_ok_and(|s| s.success()) && dest.is_file() {
            return verifier_taille(dest, taille_max);
        }
    }
    Err("Téléchargement impossible : vérifiez la connexion Internet.".into())
}

/// Télécharge `versions.json`, le valide, le trie et met le cache à jour.
pub fn rafraichir_manifeste() -> Result<Manifeste, String> {
    let txt = lire_source(&source_manifeste())?;
    let mut m: Manifeste =
        serde_json::from_str(&txt).map_err(|e| format!("versions.json invalide : {e}"))?;
    if m.schema != 1 {
        return Err(format!(
            "versions.json : version de format {} inconnue.",
            m.schema
        ));
    }
    trier_versions(&mut m);
    ecrire_cache(&fichier_cache_manifeste(), &m)?;
    Ok(m)
}

/// Télécharge `actualites.json` et met le cache à jour.
pub fn rafraichir_actualites() -> Result<Actualites, String> {
    let txt = lire_source(&source_actualites())?;
    let mut a: Actualites =
        serde_json::from_str(&txt).map_err(|e| format!("actualites.json invalide : {e}"))?;
    if a.schema != 1 {
        return Err(format!(
            "actualites.json : version de format {} inconnue.",
            a.schema
        ));
    }
    // les plus récentes d'abord ; à date égale, l'ordre du fichier est conservé
    a.entrees.sort_by(|x, y| y.date.cmp(&x.date));
    ecrire_cache(&fichier_cache_actualites(), &a)?;
    Ok(a)
}

pub fn dossier_versions() -> PathBuf {
    crate::profils::dossier().join("versions")
}
pub fn dossier_version(version: &str) -> PathBuf {
    dossier_versions().join(version)
}
/// Chemin de l'exécutable installé pour une version, s'il existe.
pub fn exe_version(version: &str) -> Option<PathBuf> {
    if !version_valide(version) {
        return None;
    }
    let d = dossier_version(version);
    for nom in ["Fanal.exe", "fanal.exe"] {
        let p = d.join(nom);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}
pub fn version_installee(version: &str) -> bool {
    exe_version(version).is_some()
}

/// Versions présentes dans le dossier `versions/`, de la plus récente à la plus ancienne.
pub fn versions_installees() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dossier_versions()) else {
        return vec![];
    };
    let mut v: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| version_valide(n) && version_installee(n))
        .collect();
    v.sort_by_key(|n| std::cmp::Reverse(cle_version(n)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verrou_essai::VERROU;

    fn dossier_essai(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "fanal-launcher-manifeste-{}-{}-{}",
            nom,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn trie_et_filtre_le_manifeste() {
        let mut m = Manifeste {
            schema: 1,
            updated: "2026-12-27".into(),
            versions: vec![
                Version {
                    version: "1.0.8".into(),
                    tag: "v1.0.8".into(),
                    date: "2026-12-26".into(),
                    title: "Ancienne".into(),
                    channel: "stable".into(),
                    notes: "note".into(),
                    windows_x64: Some(PaquetWindows {
                        file: "Fanal-1.0.8-windows-x64.zip".into(),
                        url: "https://example.org/a.zip".into(),
                        size: 10,
                        sha256: "a".repeat(64),
                    }),
                },
                Version {
                    version: "1.2.0".into(),
                    tag: "v1.2.0".into(),
                    date: "2026-12-28".into(),
                    title: "Récente".into(),
                    channel: "stable".into(),
                    notes: "note".into(),
                    windows_x64: Some(PaquetWindows {
                        file: "Fanal-1.2.0-windows-x64.zip".into(),
                        url: "https://example.org/b.zip".into(),
                        size: 10,
                        sha256: "b".repeat(64),
                    }),
                },
                Version {
                    version: "2.0.0".into(),
                    tag: "v2.0.0".into(),
                    date: String::new(),
                    title: "Sans paquet".into(),
                    channel: "stable".into(),
                    notes: String::new(),
                    windows_x64: None,
                },
                Version {
                    version: "pas-une-version".into(),
                    tag: String::new(),
                    date: String::new(),
                    title: String::new(),
                    channel: String::new(),
                    notes: String::new(),
                    windows_x64: None,
                },
            ],
            launcher: None,
        };
        trier_versions(&mut m);
        assert_eq!(
            m.versions
                .iter()
                .map(|v| v.version.as_str())
                .collect::<Vec<_>>(),
            vec!["2.0.0", "1.2.0", "1.0.8"]
        );
        assert_eq!(cle_version("1.10.0"), (1, 10, 0));
        assert!(version_valide("1.1.0"));
        assert!(!version_valide("1.1"));
    }

    #[test]
    fn actualites_et_fichiers_du_depot() {
        let a: Actualites = serde_json::from_str(include_str!("../../actualites.json"))
            .expect("actualites.json valide");
        assert_eq!(a.schema, 1);
        assert!(a.entrees.len() >= 3);
        assert!(a
            .entrees
            .iter()
            .all(|x| !x.date.is_empty() && !x.titre.is_empty() && !x.texte.is_empty()));
        let m: Manifeste = serde_json::from_str(include_str!("../../versions.json"))
            .expect("versions.json valide");
        assert_eq!(m.schema, 1);
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("actus");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let src = d.join("actualites-source.json");
        std::fs::write(&src, include_str!("../../actualites.json")).unwrap();
        std::env::set_var("FANAL_LAUNCHER_ACTUALITES", &src);
        assert!(charger_actualites_cache().is_none());
        let relu = rafraichir_actualites().unwrap();
        assert_eq!(relu.entrees.len(), a.entrees.len());
        // la plus récente d'abord
        assert!(relu.entrees.windows(2).all(|w| w[0].date >= w[1].date));
        assert!(charger_actualites_cache().is_some());
        std::env::remove_var("FANAL_LAUNCHER_ACTUALITES");
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn cache_et_versions_installees() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("cache");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let src = d.join("source-versions.json");
        let m = Manifeste {
            schema: 1,
            updated: "2026-12-27".into(),
            versions: vec![Version {
                version: "1.1.0".into(),
                tag: "v1.1.0".into(),
                date: "2026-12-27".into(),
                title: "Contenu".into(),
                channel: "stable".into(),
                notes: "Notes de test".into(),
                windows_x64: Some(PaquetWindows {
                    file: "Fanal-1.1.0-windows-x64.zip".into(),
                    url: "https://example.org/Fanal-1.1.0-windows-x64.zip".into(),
                    size: 1234,
                    sha256: "c".repeat(64),
                }),
            }],
            launcher: None,
        };
        std::fs::write(&src, serde_json::to_string(&m).unwrap()).unwrap();
        std::env::set_var("FANAL_LAUNCHER_MANIFESTE", &src);
        assert!(charger_manifeste_cache().is_none());
        let relu = rafraichir_manifeste().unwrap();
        assert_eq!(relu.versions.len(), 1);
        assert_eq!(relu.versions[0].version, "1.1.0");
        assert_eq!(
            charger_manifeste_cache().unwrap().versions[0].notes,
            "Notes de test"
        );
        std::env::remove_var("FANAL_LAUNCHER_MANIFESTE");
        // versions installées factices
        for v in ["1.0.8", "1.2.0"] {
            let dir = dossier_version(v);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Fanal.exe"), b"MZ").unwrap();
        }
        std::fs::create_dir_all(dossier_version("1.3.0")).unwrap();
        assert_eq!(versions_installees(), vec!["1.2.0", "1.0.8"]);
        assert!(version_installee("1.2.0"));
        assert!(!version_installee("1.3.0"));
        assert!(exe_version("1.2.0").unwrap().ends_with("1.2.0/Fanal.exe"));
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn telechargements_et_adresses_refuses() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("url");
        assert!(!url_https_valide("http://example.org/fanal.zip"));
        assert!(!url_https_valide("https://example.org/a b.zip"));
        assert!(!url_https_valide("https://"));
        assert!(url_https_valide(
            "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v1.3.0/Fanal-1.3.0-windows-x64.zip"
        ));
        let dest = d.join("sortie.bin");
        assert!(telecharger("http://example.org/fanal.zip", &dest, 1024).is_err());
        assert!(!dest.exists());
        assert!(lire_source("http://example.org/versions.json").is_err());
        // source locale trop grosse : refusée et effacée
        let src = d.join("gros.bin");
        std::fs::write(&src, vec![0u8; 2048]).unwrap();
        assert!(telecharger(src.to_str().unwrap(), &dest, 1024).is_err());
        assert!(!dest.exists());
        // source locale correcte : copiée
        std::fs::write(&src, b"ok").unwrap();
        telecharger(src.to_str().unwrap(), &dest, 1024).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"ok");
        // un numéro de version ne sort pas du dossier prévu
        assert!(exe_version("../evade").is_none());
        // un manifeste avec une adresse HTTP est écarté
        let mut m = Manifeste {
            schema: 1,
            updated: String::new(),
            versions: vec![Version {
                version: "9.9.9".into(),
                tag: String::new(),
                date: String::new(),
                title: String::new(),
                channel: String::new(),
                notes: String::new(),
                windows_x64: Some(PaquetWindows {
                    file: "a.zip".into(),
                    url: "http://example.org/a.zip".into(),
                    size: 1,
                    sha256: "a".repeat(64),
                }),
            }],
            launcher: None,
        };
        trier_versions(&mut m);
        assert!(m.versions.is_empty(), "adresse HTTP refusée");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn version_launcher_et_derniere_version() {
        let mut m = Manifeste {
            schema: 1,
            updated: String::new(),
            versions: vec![Version {
                version: "1.3.0".into(),
                tag: "v1.3.0".into(),
                date: String::new(),
                title: String::new(),
                channel: String::new(),
                notes: String::new(),
                windows_x64: None,
            }],
            launcher: Some(PaquetLauncher {
                version: "0.2.0".into(),
                file: "Fanal-Launcher-Windows.exe".into(),
                url: "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v1.4.0/Fanal-Launcher-Windows.exe".into(),
                size: 100,
                sha256: "c".repeat(64),
            }),
        };
        trier_versions(&mut m);
        assert_eq!(
            m.launcher.as_ref().map(|l| l.version.as_str()),
            Some("0.2.0")
        );
        assert!(version_a_jour("0.2.0", "0.2.0"));
        assert!(version_a_jour("0.10.0", "0.9.0"));
        assert!(!version_a_jour("0.1.0", "0.2.0"));
        assert!(!version_a_jour("pas-une-version", "0.2.0"));
        assert_eq!(
            derniere_version(&m).map(|v| v.version.as_str()),
            Some("1.3.0")
        );
        // un bloc launcher invalide est écarté
        for mauvais in [
            PaquetLauncher {
                version: "../evade".into(),
                file: "Fanal-Launcher-Windows.exe".into(),
                url: "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v1.4.0/Fanal-Launcher-Windows.exe".into(),
                size: 100,
                sha256: "c".repeat(64),
            },
            PaquetLauncher {
                version: "0.2.0".into(),
                file: "Fanal-Launcher-Windows.exe".into(),
                url: "http://example.org/Fanal-Launcher-Windows.exe".into(),
                size: 100,
                sha256: "c".repeat(64),
            },
            PaquetLauncher {
                version: "0.2.0".into(),
                file: "Fanal-Launcher-Windows.exe".into(),
                url: "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v1.4.0/Fanal-Launcher-Windows.exe".into(),
                size: 0,
                sha256: "c".repeat(64),
            },
            PaquetLauncher {
                version: "0.2.0".into(),
                file: "Fanal-Launcher-Windows.exe".into(),
                url: "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v1.4.0/Fanal-Launcher-Windows.exe".into(),
                size: MAX_LAUNCHER + 1,
                sha256: "c".repeat(64),
            },
        ] {
            let mut m = m.clone();
            m.launcher = Some(mauvais);
            trier_versions(&mut m);
            assert!(m.launcher.is_none(), "bloc launcher invalide écarté");
        }
    }
}
