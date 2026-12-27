//! Installation des versions (téléchargement, taille, SHA-256, ZIP), sauvegarde des mondes
//! avant un changement de version et lancement du jeu avec le dossier du profil.
use crate::manifeste::{self, Version};
use crate::profils::{self, Profil};
use crate::{archive, sha256};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Résultat d'un lancement réussi.
pub struct Lancement {
    pub exe: PathBuf,
    /// sauvegarde créée avant le changement de version, s'il y en a eu une
    pub sauvegarde: Option<PathBuf>,
}

/// Horodatage UTC lisible : `AAAA-MM-JJ-HHMMSS`.
pub fn horodatage() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let s = secs % 86_400;
    format!(
        "{}-{:02}{:02}{:02}",
        profils::date_du_jour(),
        s / 3600,
        (s % 3600) / 60,
        s % 60
    )
}

/// Télécharge, vérifie la taille et le SHA-256, extrait le ZIP et installe `versions/<version>/`.
/// `etape` reçoit un texte court pour l'affichage de la progression.
pub fn installer(version: &Version, etape: &dyn Fn(&str)) -> Result<PathBuf, String> {
    if !manifeste::version_valide(&version.version) {
        return Err("Numéro de version invalide.".into());
    }
    if let Some(e) = manifeste::exe_version(&version.version) {
        return Ok(e);
    }
    let p = version
        .windows_x64
        .as_ref()
        .ok_or_else(|| format!("Aucun paquet Windows pour la version {}.", version.version))?;
    if p.file.is_empty()
        || p.file.contains('/')
        || p.file.contains('\\')
        || p.file.contains("..")
        || !p.file.ends_with(".zip")
    {
        return Err("Nom de paquet invalide dans versions.json.".into());
    }
    if p.sha256.len() != 64 || !p.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Empreinte SHA-256 invalide dans versions.json.".into());
    }
    if p.url.is_empty() {
        return Err("Adresse de paquet vide dans versions.json.".into());
    }
    // seuls les essais locaux échappent à HTTPS ; toute adresse réseau doit être HTTPS
    let local = !p.url.contains("://") || p.url.starts_with("file://");
    if !local && !manifeste::url_https_valide(&p.url) {
        return Err("Adresse de paquet refusée : HTTPS requis.".into());
    }
    if p.size > manifeste::MAX_PAQUET {
        return Err("Paquet trop volumineux dans versions.json.".into());
    }
    let dossier_tel = manifeste::dossier_cache().join("telechargements");
    std::fs::create_dir_all(&dossier_tel)
        .map_err(|e| format!("Dossier de téléchargement impossible : {e}"))?;
    let zip = dossier_tel.join(&p.file);
    etape("Téléchargement du paquet…");
    if let Err(e) = manifeste::telecharger(&p.url, &zip, p.size) {
        let _ = std::fs::remove_file(&zip);
        return Err(e);
    }
    let taille = match std::fs::metadata(&zip) {
        Ok(m) => m.len(),
        Err(e) => {
            let _ = std::fs::remove_file(&zip);
            return Err(format!("Paquet téléchargé illisible : {e}"));
        }
    };
    if taille != p.size {
        let _ = std::fs::remove_file(&zip);
        return Err(format!(
            "Taille incorrecte pour le paquet ({taille} octets au lieu de {}).",
            p.size
        ));
    }
    etape("Vérification SHA-256…");
    let hash = match sha256::fichier_hex(&zip) {
        Ok(h) => h,
        Err(e) => {
            let _ = std::fs::remove_file(&zip);
            return Err(e);
        }
    };
    if !hash.eq_ignore_ascii_case(&p.sha256) {
        let _ = std::fs::remove_file(&zip);
        return Err("SHA-256 incorrect : le paquet est refusé.".into());
    }
    etape("Extraction du paquet…");
    let data = match std::fs::read(&zip) {
        Ok(d) => d,
        Err(e) => {
            let _ = std::fs::remove_file(&zip);
            return Err(format!("Lecture du paquet impossible : {e}"));
        }
    };
    let res = archive::extraire_zip(&data, &version.version);
    let _ = std::fs::remove_file(&zip);
    res?;
    manifeste::exe_version(&version.version)
        .ok_or_else(|| "Fanal.exe est absent après l'installation.".to_string())
}

/// Si le profil a déjà joué avec une autre version, copie ses mondes dans
/// `sauvegardes/<profil>/<horodatage>-v<ancienne>-vers-v<nouvelle>/`.
pub fn sauvegarder_avant_changement(
    profil: &Profil,
    nouvelle: &str,
) -> Result<Option<PathBuf>, String> {
    let Some(ancienne) = profil.derniere_version.as_deref() else {
        return Ok(None);
    };
    if ancienne == nouvelle {
        return Ok(None);
    }
    let src = profils::dossier_mondes(profil);
    if !src.is_dir() {
        return Ok(None);
    }
    let base = profils::dossier_sauvegardes(profil);
    let t = horodatage();
    let mut dst = base.join(format!("{t}-v{ancienne}-vers-v{nouvelle}"));
    let mut k = 2;
    while dst.exists() {
        dst = base.join(format!("{t}-v{ancienne}-vers-v{nouvelle}-{k}"));
        k += 1;
    }
    profils::copier_dossier(&src, &dst)?;
    Ok(Some(dst))
}

/// Sauvegarde les mondes si la version change, puis lance le jeu avec `FANAL_MONDES`
/// pointant sur le dossier du profil.
pub fn lancer_version(profil: &Profil, version: &str) -> Result<Lancement, String> {
    let exe = manifeste::exe_version(version)
        .ok_or_else(|| format!("La version {version} n'est pas installée."))?;
    let mondes = profils::dossier_mondes(profil);
    std::fs::create_dir_all(&mondes).map_err(|e| format!("Dossier des mondes impossible : {e}"))?;
    let sauvegarde = sauvegarder_avant_changement(profil, version)?;
    let mut cmd = std::process::Command::new(&exe);
    cmd.env("FANAL_MONDES", &mondes)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Some(d) = exe.parent() {
        cmd.current_dir(d);
    }
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW : pas de console si le jeu lancé n'est pas en mode fenêtre.
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.spawn()
        .map_err(|e| format!("Lancement de FANAL impossible : {e}"))?;
    Ok(Lancement { exe, sauvegarde })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifeste::PaquetWindows;
    use crate::verrou_essai::VERROU;

    fn dossier_essai(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "fanal-launcher-install-{nom}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn version_factice(zip: &std::path::Path, version: &str) -> Version {
        let data = std::fs::read(zip).unwrap();
        Version {
            version: version.into(),
            tag: format!("v{version}"),
            date: "2026-12-27".into(),
            title: "Essai".into(),
            channel: "stable".into(),
            notes: String::new(),
            windows_x64: Some(PaquetWindows {
                file: zip.file_name().unwrap().to_string_lossy().into_owned(),
                url: zip.to_string_lossy().into_owned(),
                size: data.len() as u64,
                sha256: sha256::hex(&sha256::somme(&data)),
            }),
        }
    }

    #[test]
    fn installe_verifie_sha_et_sauvegarde_les_mondes() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("complet");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        std::fs::create_dir_all(d.join("telechargements")).unwrap();
        let exe = b"MZ-fanal-de-test".repeat(20);
        let zip_octets =
            archive::zip_factice(&[("Fanal.exe", &exe, true), ("icone.ico", b"ico", false)]);
        let zip = d
            .join("telechargements")
            .join("Fanal-1.2.0-windows-x64.zip");
        std::fs::write(&zip, &zip_octets).unwrap();
        let v = version_factice(&zip, "1.2.0");
        let etapes = std::cell::RefCell::new(Vec::<String>::new());
        let chemin = installer(&v, &|s| etapes.borrow_mut().push(s.to_string())).unwrap();
        assert_eq!(std::fs::read(chemin).unwrap(), exe);
        assert!(manifeste::version_installee("1.2.0"));
        assert!(
            !manifeste::dossier_cache()
                .join("telechargements")
                .join("Fanal-1.2.0-windows-x64.zip")
                .exists(),
            "le ZIP temporaire est retiré après installation"
        );
        assert!(etapes.borrow().iter().any(|s| s.contains("SHA-256")));
        // mauvaise empreinte refusée
        let mut mauvais = v.clone();
        mauvais.version = "1.2.1".into();
        mauvais.windows_x64.as_mut().unwrap().file = "Fanal-1.2.1-windows-x64.zip".into();
        mauvais.windows_x64.as_mut().unwrap().sha256 = "0".repeat(64);
        let e = installer(&mauvais, &|_| {}).unwrap_err();
        assert!(e.contains("SHA-256"), "{e}");
        assert!(!manifeste::version_installee("1.2.1"));
        // adresse HTTP refusée et numéro de version invalide refusé avant tout accès disque
        let mut http = v.clone();
        http.version = "1.2.2".into();
        http.windows_x64.as_mut().unwrap().file = "Fanal-1.2.2-windows-x64.zip".into();
        http.windows_x64.as_mut().unwrap().url = "http://example.org/fanal.zip".into();
        assert!(installer(&http, &|_| {}).unwrap_err().contains("HTTPS"));
        let mut invalide = v.clone();
        invalide.version = "../evade".into();
        assert!(installer(&invalide, &|_| {})
            .unwrap_err()
            .contains("invalide"));
        // sauvegarde avant changement de version
        let mut profil = Profil {
            id: "rudy".into(),
            nom: "Rudy".into(),
            teinte: 0,
            pin_sel: String::new(),
            pin_hash: String::new(),
            cree: "2026-12-27".into(),
            derniere_version: Some("1.1.0".into()),
        };
        let mondes = profils::dossier_mondes(&profil);
        std::fs::create_dir_all(mondes.join("Mon_monde")).unwrap();
        std::fs::write(mondes.join("reglages.json"), "{}").unwrap();
        std::fs::write(mondes.join("Mon_monde/monde.json"), "{}").unwrap();
        let copie = sauvegarder_avant_changement(&profil, "1.2.0")
            .unwrap()
            .expect("une sauvegarde est créée");
        assert!(
            copie.ends_with("v1.1.0-vers-v1.2.0")
                || copie.to_string_lossy().contains("v1.1.0-vers-v1.2.0")
        );
        assert!(copie.join("reglages.json").is_file());
        assert!(copie.join("Mon_monde/monde.json").is_file());
        assert!(sauvegarder_avant_changement(&profil, "1.1.0")
            .unwrap()
            .is_none());
        profil.derniere_version = None;
        assert!(sauvegarder_avant_changement(&profil, "1.2.0")
            .unwrap()
            .is_none());
        assert!(lancer_version(&profil, "9.9.9").is_err());
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }
}
