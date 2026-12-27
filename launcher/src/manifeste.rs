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
}
impl Default for Manifeste {
    fn default() -> Self {
        Manifeste {
            schema: 1,
            updated: String::new(),
            versions: vec![],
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

pub fn trier_versions(m: &mut Manifeste) {
    m.versions.retain(|v| {
        version_valide(&v.version)
            && v.windows_x64.as_ref().is_none_or(|p| {
                p.file.ends_with(".zip")
                    && !p.file.contains('/')
                    && !p.file.contains('\\')
                    && !p.file.contains("..")
                    && (p.url.starts_with("https://") || p.url.starts_with("http://"))
                    && p.sha256.len() == 64
                    && p.sha256.chars().all(|c| c.is_ascii_hexdigit())
                    && p.size > 0
            })
    });
    m.versions
        .sort_by_key(|v| std::cmp::Reverse(cle_version(&v.version)));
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
    if source.starts_with("https://") || source.starts_with("http://") {
        let tmp =
            std::env::temp_dir().join(format!("fanal-launcher-source-{}.tmp", std::process::id()));
        telecharger(source, &tmp)?;
        let txt = std::fs::read_to_string(&tmp).map_err(|e| format!("Lecture impossible : {e}"))?;
        let _ = std::fs::remove_file(&tmp);
        Ok(txt)
    } else {
        let chemin = source.strip_prefix("file://").unwrap_or(source);
        std::fs::read_to_string(chemin).map_err(|e| format!("Lecture impossible : {e}"))
    }
}

/// Télécharge une URL http(s) ou copie un fichier local vers `dest`.
/// Sous Windows, utilise `curl.exe` (présent depuis Windows 10) puis PowerShell en secours.
pub fn telecharger(url: &str, dest: &Path) -> Result<(), String> {
    if let Some(p) = url.strip_prefix("file://") {
        std::fs::copy(p, dest).map_err(|e| format!("Copie impossible : {e}"))?;
        return Ok(());
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        std::fs::copy(url, dest).map_err(|e| format!("Copie impossible : {e}"))?;
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Dossier impossible : {e}"))?;
    }
    let _ = std::fs::remove_file(dest);
    // 1) curl (Windows 10/11 et Linux)
    let curl = std::process::Command::new("curl")
        .args(["-fsSL", "--retry", "2", "--connect-timeout", "15", "-o"])
        .arg(dest)
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if curl.is_ok_and(|s| s.success()) && dest.is_file() {
        return Ok(());
    }
    // 2) PowerShell sous Windows
    #[cfg(windows)]
    {
        let ps = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -Uri $env:FANAL_URL -OutFile $env:FANAL_DEST -UseBasicParsing",
            ])
            .env("FANAL_URL", url)
            .env("FANAL_DEST", dest)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if ps.is_ok_and(|s| s.success()) && dest.is_file() {
            return Ok(());
        }
    }
    // 3) wget sous Linux
    #[cfg(not(windows))]
    {
        let wget = std::process::Command::new("wget")
            .args(["-q", "-O"])
            .arg(dest)
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if wget.is_ok_and(|s| s.success()) && dest.is_file() {
            return Ok(());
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
    // les plus récentes d'abord, puis par identifiant pour un ordre stable
    a.entrees
        .sort_by(|x, y| y.date.cmp(&x.date).then_with(|| x.id.cmp(&y.id)));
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
}
