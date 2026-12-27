//! Mise à jour automatique du launcher : téléchargement du nouvel exécutable dans
//! `maj/`, contrôle de la taille et du SHA-256, puis remplacement de l'exécutable en
//! cours par un processus aide (`--maj-installer`) qui attend la fin du launcher,
//! copie le nouveau fichier sur l'ancien, relance le launcher et quitte.
use crate::manifeste::{self, PaquetLauncher};
use crate::sha256;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Délai laissé au launcher parent pour se fermer avant que l'aide ne prenne le relais.
const ATTENTE_PARENT_MS: u32 = 30_000;

/// État de la mise à jour du launcher, affiché par l'interface.
#[derive(Clone, Debug, PartialEq)]
pub enum EtatMaj {
    Aucune,
    Telechargement { version: String },
    Prete { version: String, fichier: PathBuf },
    Erreur { version: String, message: String },
}

impl EtatMaj {
    /// Version concernée par l'état courant, s'il y en a une.
    pub fn version(&self) -> Option<&str> {
        match self {
            EtatMaj::Aucune => None,
            EtatMaj::Telechargement { version }
            | EtatMaj::Prete { version, .. }
            | EtatMaj::Erreur { version, .. } => Some(version),
        }
    }
}

/// Dossier des téléchargements de mise à jour : `%LOCALAPPDATA%\FanalLauncher\maj\`.
pub fn dossier_maj() -> PathBuf {
    crate::profils::dossier().join("maj")
}

/// Vérifie qu'un paquet de launcher annoncé dans `versions.json` est sûr à installer.
pub fn valider_paquet(p: &PaquetLauncher) -> Result<(), String> {
    if !manifeste::version_valide(&p.version) {
        return Err("Numéro de version du launcher invalide.".into());
    }
    if p.file.is_empty()
        || p.file.contains('/')
        || p.file.contains('\\')
        || p.file.contains("..")
        || !p.file.ends_with(".exe")
    {
        return Err("Nom de fichier du launcher invalide dans versions.json.".into());
    }
    if p.sha256.len() != 64 || !p.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Empreinte SHA-256 du launcher invalide dans versions.json.".into());
    }
    if p.url.is_empty() {
        return Err("Adresse du launcher vide dans versions.json.".into());
    }
    // seuls les essais locaux échappent à HTTPS ; toute adresse réseau doit être HTTPS
    let local = !p.url.contains("://") || p.url.starts_with("file://");
    if !local && !manifeste::url_https_valide(&p.url) {
        return Err("Adresse du launcher refusée : HTTPS requis.".into());
    }
    if p.size == 0 || p.size > manifeste::MAX_LAUNCHER {
        return Err("Taille du launcher invalide dans versions.json.".into());
    }
    Ok(())
}

/// Vrai si le fichier correspond exactement au paquet annoncé (taille et SHA-256).
pub fn verifier_fichier(chemin: &Path, p: &PaquetLauncher) -> Result<(), String> {
    let taille = std::fs::metadata(chemin)
        .map_err(|e| format!("Fichier de mise à jour illisible : {e}"))?
        .len();
    if taille != p.size {
        return Err(format!(
            "Taille incorrecte pour la mise à jour ({taille} octets au lieu de {}).",
            p.size
        ));
    }
    let hash = sha256::fichier_hex(chemin)?;
    if !hash.eq_ignore_ascii_case(&p.sha256) {
        return Err("SHA-256 incorrect : la mise à jour du launcher est refusée.".into());
    }
    Ok(())
}

/// Télécharge le nouvel exécutable dans `maj/` et vérifie sa taille et son SHA-256.
/// Le fichier final n'apparaît que si tous les contrôles passent.
/// `etape` reçoit un texte court pour l'affichage de la progression.
pub fn preparer(p: &PaquetLauncher, etape: &dyn Fn(&str)) -> Result<PathBuf, String> {
    valider_paquet(p)?;
    let dossier = dossier_maj();
    std::fs::create_dir_all(&dossier)
        .map_err(|e| format!("Dossier de mise à jour impossible : {e}"))?;
    let fin = dossier.join(&p.file);
    let part = dossier.join(format!("{}.part", p.file));
    let _ = std::fs::remove_file(&part);
    etape("Téléchargement de la mise à jour du launcher…");
    if let Err(e) = manifeste::telecharger(&p.url, &part, p.size) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    etape("Vérification SHA-256 de la mise à jour…");
    if let Err(e) = verifier_fichier(&part, p) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    let _ = std::fs::remove_file(&fin);
    if let Err(e) = std::fs::rename(&part, &fin) {
        let _ = std::fs::remove_file(&part);
        return Err(format!("Préparation de la mise à jour impossible : {e}"));
    }
    etape("Mise à jour du launcher prête.");
    Ok(fin)
}

/// Copie `source` vers `cible` en réessayant : sous Windows, l'ancien exécutable peut
/// rester verrouillé quelques instants après la fermeture du launcher.
fn copier_avec_essais(
    source: &Path,
    cible: &Path,
    essais: u32,
    delai: Duration,
) -> Result<(), std::io::Error> {
    let mut derniere = None;
    for i in 0..essais.max(1) {
        match std::fs::copy(source, cible) {
            Ok(_) => return Ok(()),
            Err(e) => {
                derniere = Some(e);
                if i + 1 < essais {
                    std::thread::sleep(delai);
                }
            }
        }
    }
    Err(derniere.unwrap_or_else(|| std::io::Error::other("copie impossible")))
}

/// Lance le nouvel exécutable en mode aide (`--maj-installer`) : il attend la fin de ce
/// processus, remplace l'ancien exécutable par le nouveau, puis relance le launcher.
pub fn lancer_installation(fichier: &Path) -> Result<(), String> {
    let cible =
        std::env::current_exe().map_err(|e| format!("Chemin du launcher introuvable : {e}"))?;
    if !fichier.is_file() {
        return Err("Le fichier de mise à jour est absent.".into());
    }
    if let (Ok(a), Ok(b)) = (fichier.canonicalize(), cible.canonicalize()) {
        if a == b {
            return Err("Le launcher est déjà lancé depuis le dossier de mise à jour.".into());
        }
    }
    let mut cmd = std::process::Command::new(fichier);
    cmd.arg("--maj-installer")
        .arg(std::process::id().to_string())
        .arg(&cible)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Some(d) = fichier.parent() {
        cmd.current_dir(d);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW : le processus aide reste invisible.
        cmd.creation_flags(0x0800_0000);
    }
    cmd.spawn()
        .map_err(|e| format!("Redémarrage pour la mise à jour impossible : {e}"))?;
    Ok(())
}

/// Analyse les arguments de `--maj-installer` : PID du parent et chemin à remplacer.
pub fn analyser_arguments(args: &[OsString]) -> Result<(u32, PathBuf), String> {
    let pid = args
        .first()
        .and_then(|a| a.to_str())
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or("PID du launcher parent invalide.")?;
    let cible = args
        .get(1)
        .map(PathBuf::from)
        .ok_or("Chemin du launcher à remplacer manquant.")?;
    if cible.as_os_str().is_empty() || cible.file_name().is_none() {
        return Err("Chemin du launcher à remplacer invalide.".into());
    }
    Ok((pid, cible))
}

#[cfg(windows)]
fn attendre_fin_processus(pid: u32) {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(acces: u32, heriter: i32, pid: u32) -> *mut c_void;
        fn WaitForSingleObject(objet: *mut c_void, delai: u32) -> u32;
        fn CloseHandle(objet: *mut c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    // Un handle nul signifie que le processus est déjà terminé (ou inaccessible).
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return;
        }
        WaitForSingleObject(h, ATTENTE_PARENT_MS);
        CloseHandle(h);
    }
}

#[cfg(all(not(windows), target_os = "linux"))]
fn attendre_fin_processus(pid: u32) {
    let chemin = PathBuf::from(format!("/proc/{pid}"));
    let debut = std::time::Instant::now();
    while chemin.exists() && debut.elapsed() < Duration::from_millis(ATTENTE_PARENT_MS as u64) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn attendre_fin_processus(_pid: u32) {
    std::thread::sleep(Duration::from_millis(300));
}

/// Mode caché `--maj-installer <pid> <exe>` : attend la fin du parent, copie le nouvel
/// exécutable sur l'ancien, relance le launcher et quitte. Si la copie échoue, rouvre
/// directement le nouvel exécutable pour ne pas laisser l'utilisateur bloqué.
pub fn executer_installeur(args: &[OsString]) -> i32 {
    let Ok((pid, cible)) = analyser_arguments(args) else {
        return 2;
    };
    attendre_fin_processus(pid);
    let Ok(source) = std::env::current_exe() else {
        return 1;
    };
    let remplace = copier_avec_essais(&source, &cible, 40, Duration::from_millis(250)).is_ok();
    let a_lancer = if remplace { cible } else { source };
    let mut cmd = std::process::Command::new(&a_lancer);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Some(d) = a_lancer.parent() {
        cmd.current_dir(d);
    }
    match cmd.spawn() {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verrou_essai::VERROU;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn dossier_essai(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "fanal-launcher-maj-{nom}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn paquet_factice(source: &Path, version: &str) -> PaquetLauncher {
        let data = std::fs::read(source).unwrap();
        PaquetLauncher {
            version: version.into(),
            file: "Fanal-Launcher-Windows.exe".into(),
            url: format!("file://{}", source.display()),
            size: data.len() as u64,
            sha256: sha256::hex(&sha256::somme(&data)),
        }
    }

    #[test]
    fn prepare_verifie_et_refuse_les_mauvais_paquets() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("preparer");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let source = d.join("source.exe");
        let octets = b"MZ-nouveau-launcher".repeat(40);
        std::fs::write(&source, &octets).unwrap();
        let p = paquet_factice(&source, "0.4.0");
        valider_paquet(&p).unwrap();
        let etapes = std::cell::RefCell::new(Vec::<String>::new());
        let chemin = preparer(&p, &|s| etapes.borrow_mut().push(s.to_string())).unwrap();
        assert_eq!(chemin, dossier_maj().join("Fanal-Launcher-Windows.exe"));
        assert_eq!(std::fs::read(&chemin).unwrap(), octets);
        assert!(
            !dossier_maj()
                .join("Fanal-Launcher-Windows.exe.part")
                .exists(),
            "le fichier temporaire est retiré après contrôle"
        );
        assert!(etapes.borrow().iter().any(|s| s.contains("SHA-256")));
        verifier_fichier(&chemin, &p).unwrap();

        // fichier modifié après téléchargement : refusé
        let mut modifie = octets.clone();
        modifie[0] ^= 0xff;
        std::fs::write(&chemin, &modifie).unwrap();
        assert!(verifier_fichier(&chemin, &p)
            .unwrap_err()
            .contains("SHA-256"));
        std::fs::remove_file(&chemin).unwrap();

        // mauvaise empreinte : refusée, aucun fichier final ni temporaire ne reste
        let mut mauvais = p.clone();
        mauvais.version = "0.4.1".into();
        mauvais.sha256 = "0".repeat(64);
        let e = preparer(&mauvais, &|_| {}).unwrap_err();
        assert!(e.contains("SHA-256"), "{e}");
        assert!(!chemin.exists());
        assert!(!dossier_maj()
            .join("Fanal-Launcher-Windows.exe.part")
            .exists());

        // mauvaise taille annoncée
        let mut taille = p.clone();
        taille.size += 1;
        let e = preparer(&taille, &|_| {}).unwrap_err();
        assert!(e.contains("Taille"), "{e}");
        assert!(!chemin.exists());

        // nom de fichier, version et adresse refusés avant tout téléchargement
        let mut nom = p.clone();
        nom.file = "../evade.exe".into();
        assert!(valider_paquet(&nom).is_err());
        let mut version = p.clone();
        version.version = "../evade".into();
        assert!(valider_paquet(&version).is_err());
        let mut http = p.clone();
        http.url = "http://example.org/Fanal-Launcher-Windows.exe".into();
        assert!(valider_paquet(&http).unwrap_err().contains("HTTPS"));
        let mut enorme = p.clone();
        enorme.size = manifeste::MAX_LAUNCHER + 1;
        assert!(valider_paquet(&enorme).is_err());
        let mut exe = p.clone();
        exe.file = "Fanal-Launcher-Windows.zip".into();
        assert!(valider_paquet(&exe).is_err());
        // fichier absent : échec propre, sans paniquer
        let mut absent = p.clone();
        absent.url = format!("file://{}", d.join("absent.exe").display());
        assert!(preparer(&absent, &|_| {}).is_err());
        // lancement avec un fichier absent : erreur claire
        assert!(lancer_installation(&d.join("absent.exe"))
            .unwrap_err()
            .contains("absent"));
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn remplace_l_exe_avec_essais_et_echoue_proprement() {
        let d = dossier_essai("remplacer");
        let source = d.join("nouveau.exe");
        let cible = d.join("ancien.exe");
        std::fs::write(&source, b"nouvelle version").unwrap();
        std::fs::write(&cible, b"ancienne version").unwrap();
        copier_avec_essais(&source, &cible, 2, Duration::from_millis(1)).unwrap();
        assert_eq!(std::fs::read(&cible).unwrap(), b"nouvelle version");
        // cible impossible (un dossier) : échec après les essais, sans boucle infinie
        let dossier_cible = d.join("dossier");
        std::fs::create_dir_all(&dossier_cible).unwrap();
        assert!(copier_avec_essais(&source, &dossier_cible, 2, Duration::from_millis(1)).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn arguments_de_l_aide_installeur() {
        let ok = analyser_arguments(&[
            OsString::from("4321"),
            OsString::from("/tmp/Mon launcher.exe"),
        ])
        .unwrap();
        assert_eq!(ok, (4321, PathBuf::from("/tmp/Mon launcher.exe")));
        assert!(
            analyser_arguments(&[OsString::from("abc"), OsString::from("/tmp/x.exe")]).is_err()
        );
        assert!(analyser_arguments(&[OsString::from("12")]).is_err());
        assert!(analyser_arguments(&[OsString::from("12"), OsString::from("")]).is_err());
        assert!(analyser_arguments(&[]).is_err());
        assert_eq!(executer_installeur(&[OsString::from("abc")]), 2);
    }
}
