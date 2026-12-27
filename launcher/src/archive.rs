//! Lecture des paquets ZIP portables (`Fanal-<version>-windows-x64.zip`) sans caisse externe.
//! Seuls les ZIP simples sont lus : méthodes « rangé » (0) et « dégonflé » (8), répertoire
//! central en fin de fichier, pas de ZIP64. CRC-32 et SHA-256 sont vérifiés.
use flate2::read::DeflateDecoder;
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const SIG_LOCAL: u32 = 0x0403_4b50;
const SIG_CENTRAL: u32 = 0x0201_4b50;
const SIG_FIN: u32 = 0x0605_4b50;
const MAX_FICHIERS: usize = 2048;
const MAX_ENTREE: u64 = 256 * 1024 * 1024;
const MAX_TOTAL: u64 = 512 * 1024 * 1024;
/// Texte repère qui ne doit jamais se trouver dans un jeu livré (présent seulement avec `robot`).
const MARQUE_ROBOT: &[u8] = b"aucun objet ni cr";

/// Table CRC-32 (polynôme 0xEDB88320), calculée à la compilation.
const fn table_crc() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
static TABLE_CRC: OnceLock<[u32; 256]> = OnceLock::new();

pub fn crc32(donnees: &[u8]) -> u32 {
    let table = TABLE_CRC.get_or_init(table_crc);
    let mut c = 0xFFFF_FFFFu32;
    for &b in donnees {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn u16_at(d: &[u8], o: usize) -> Result<u16, String> {
    let s = d
        .get(o..o + 2)
        .ok_or_else(|| "Archive ZIP abîmée ou tronquée.".to_string())?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}
fn u32_at(d: &[u8], o: usize) -> Result<u32, String> {
    let s = d
        .get(o..o + 4)
        .ok_or_else(|| "Archive ZIP abîmée ou tronquée.".to_string())?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

struct Entree {
    nom: PathBuf,
    methode: u16,
    crc: u32,
    compresse: u64,
    taille: u64,
    offset: u64,
}

/// Transforme un nom interne de ZIP en chemin relatif sûr (refuse `..`, chemins absolus, lecteurs).
fn chemin_sur(nom: &str) -> Result<Option<PathBuf>, String> {
    if nom.is_empty()
        || nom.starts_with('/')
        || nom.starts_with('\\')
        || nom.contains(':')
        || nom.contains('\0')
        || nom.contains('\\')
    {
        return Err(format!("Nom de fichier interdit dans le paquet : {nom}"));
    }
    let dossier = nom.ends_with('/');
    let mut morceaux: Vec<&str> = nom.split('/').collect();
    if dossier {
        morceaux.pop();
    }
    if morceaux.is_empty() {
        return Ok(None);
    }
    let mut p = PathBuf::new();
    for m in morceaux {
        if m.is_empty() || m == "." || m == ".." {
            return Err(format!("Nom de fichier interdit dans le paquet : {nom}"));
        }
        p.push(m);
    }
    if dossier {
        Ok(None)
    } else {
        Ok(Some(p))
    }
}

fn lire_entrees(data: &[u8]) -> Result<Vec<Entree>, String> {
    if data.len() < 22 {
        return Err("Archive ZIP trop courte.".into());
    }
    // Le répertoire central se trouve juste avant la fin de l'archive (commentaire de 64 Ko max).
    let debut = data.len().saturating_sub(22 + 65_535);
    let mut fin = None;
    for p in (debut..=data.len() - 22).rev() {
        if data[p..p + 4] == SIG_FIN.to_le_bytes() {
            let com = u16_at(data, p + 20)? as usize;
            if p + 22 + com == data.len() {
                fin = Some(p);
                break;
            }
        }
    }
    let fin =
        fin.ok_or_else(|| "Archive ZIP invalide : fin de répertoire introuvable.".to_string())?;
    let disque = u16_at(data, fin + 4)?;
    let disque_cd = u16_at(data, fin + 6)?;
    let n_disque = u16_at(data, fin + 8)?;
    let n_total = u16_at(data, fin + 10)?;
    let taille_cd = u32_at(data, fin + 12)? as usize;
    let offset_cd = u32_at(data, fin + 16)? as usize;
    if disque != 0 || disque_cd != 0 || n_disque != n_total {
        return Err("Archive ZIP multi-disques non prise en charge.".into());
    }
    if n_total == 0xFFFF || taille_cd == 0xFFFF_FFFF || offset_cd == 0xFFFF_FFFF {
        return Err("Archive ZIP64 non prise en charge.".into());
    }
    if n_total as usize > MAX_FICHIERS {
        return Err("Archive ZIP : trop de fichiers.".into());
    }
    let fin_cd = offset_cd
        .checked_add(taille_cd)
        .filter(|&f| f <= data.len())
        .ok_or_else(|| "Archive ZIP abîmée : répertoire central hors limites.".to_string())?;
    let mut pos = offset_cd;
    let mut entrees = Vec::with_capacity(n_total as usize);
    let mut total: u64 = 0;
    let mut vus: HashSet<PathBuf> = HashSet::new();
    for _ in 0..n_total {
        if pos + 46 > fin_cd || u32_at(data, pos)? != SIG_CENTRAL {
            return Err("Archive ZIP abîmée : entrée de répertoire invalide.".into());
        }
        let drapeaux = u16_at(data, pos + 8)?;
        let methode = u16_at(data, pos + 10)?;
        let crc = u32_at(data, pos + 16)?;
        let compresse = u32_at(data, pos + 20)? as u64;
        let taille = u32_at(data, pos + 24)? as u64;
        let n_nom = u16_at(data, pos + 28)? as usize;
        let n_extra = u16_at(data, pos + 30)? as usize;
        let n_com = u16_at(data, pos + 32)? as usize;
        let attrs_ext = u32_at(data, pos + 38)?;
        let offset = u32_at(data, pos + 42)? as usize;
        let debut_nom = pos + 46;
        let octets_nom = data
            .get(debut_nom..debut_nom + n_nom)
            .ok_or_else(|| "Archive ZIP abîmée : nom de fichier tronqué.".to_string())?;
        let nom = if drapeaux & 0x0800 != 0 {
            String::from_utf8_lossy(octets_nom).into_owned()
        } else {
            octets_nom.iter().map(|&b| b as char).collect()
        };
        pos = debut_nom
            .checked_add(n_nom)
            .and_then(|x| x.checked_add(n_extra))
            .and_then(|x| x.checked_add(n_com))
            .filter(|&x| x <= fin_cd)
            .ok_or_else(|| "Archive ZIP abîmée : entrée hors limites.".to_string())?;
        if drapeaux & 1 != 0 {
            return Err("Archive ZIP chiffrée : refusée.".into());
        }
        if methode != 0 && methode != 8 {
            return Err(format!(
                "Méthode de compression ZIP non prise en charge ({methode})."
            ));
        }
        if compresse > MAX_ENTREE || taille > MAX_ENTREE {
            return Err(format!("Fichier trop volumineux dans le paquet : {nom}"));
        }
        total = total
            .checked_add(taille)
            .filter(|&t| t <= MAX_TOTAL)
            .ok_or_else(|| "Paquet trop volumineux une fois décompressé.".to_string())?;
        if (attrs_ext >> 16) & 0xF000 == 0xA000 {
            return Err(format!("Lien symbolique refusé dans le paquet : {nom}"));
        }
        let Some(chemin) = chemin_sur(&nom)? else {
            continue;
        };
        if !vus.insert(chemin.clone()) {
            return Err(format!("Fichier en double dans le paquet : {nom}"));
        }
        entrees.push(Entree {
            nom: chemin,
            methode,
            crc,
            compresse,
            taille,
            offset: offset as u64,
        });
    }
    Ok(entrees)
}

fn extraire_dans(data: &[u8], entrees: &[Entree], dest: &Path) -> Result<(), String> {
    for e in entrees {
        let off = e.offset as usize;
        if u32_at(data, off)? != SIG_LOCAL {
            return Err(format!(
                "Archive ZIP abîmée : en-tête local invalide pour {:?}.",
                e.nom
            ));
        }
        let n_nom = u16_at(data, off + 26)? as usize;
        let n_extra = u16_at(data, off + 28)? as usize;
        let debut = off
            .checked_add(30)
            .and_then(|x| x.checked_add(n_nom))
            .and_then(|x| x.checked_add(n_extra))
            .ok_or_else(|| "Archive ZIP abîmée : décalage invalide.".to_string())?;
        let fin = debut
            .checked_add(e.compresse as usize)
            .filter(|&f| f <= data.len())
            .ok_or_else(|| "Archive ZIP abîmée : données tronquées.".to_string())?;
        let compresse = &data[debut..fin];
        let contenu: Vec<u8> = if e.methode == 0 {
            if e.compresse != e.taille {
                return Err(format!(
                    "Archive ZIP abîmée : taille rangée incohérente pour {:?}.",
                    e.nom
                ));
            }
            compresse.to_vec()
        } else {
            let mut v = Vec::with_capacity(e.taille.min(1 << 20) as usize);
            let mut dec = DeflateDecoder::new(compresse);
            dec.by_ref()
                .take(e.taille + 1)
                .read_to_end(&mut v)
                .map_err(|_| format!("Décompression impossible pour {:?}.", e.nom))?;
            v
        };
        if contenu.len() as u64 != e.taille {
            return Err(format!(
                "Archive ZIP abîmée : taille décompressée incorrecte pour {:?}.",
                e.nom
            ));
        }
        if crc32(&contenu) != e.crc {
            return Err(format!("CRC-32 incorrect pour {:?} : paquet abîmé.", e.nom));
        }
        let un_seul = e.nom.components().count() == 1;
        if un_seul
            && e.nom.to_string_lossy().eq_ignore_ascii_case("Fanal.exe")
            && contenu
                .windows(MARQUE_ROBOT.len())
                .any(|f| f == MARQUE_ROBOT)
        {
            return Err("Le paquet contient le repère de test du robot : refusé.".into());
        }
        let cible = dest.join(&e.nom);
        if let Some(parent) = cible.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Création du dossier impossible : {e}"))?;
        }
        std::fs::write(&cible, &contenu)
            .map_err(|err| format!("Écriture impossible ({:?}) : {err}", e.nom))?;
    }
    Ok(())
}

/// Extrait un paquet ZIP dans un dossier temporaire, vérifie `Fanal.exe`, puis installe le dossier
/// `versions/<version>/`. En cas d'erreur, rien ne reste à moitié installé.
pub fn extraire_zip(data: &[u8], version: &str) -> Result<PathBuf, String> {
    if !crate::manifeste::version_valide(version) {
        return Err("Numéro de version invalide pour l'installation.".into());
    }
    let entrees = lire_entrees(data)?;
    let a_exe = entrees.iter().any(|e| {
        e.nom.components().count() == 1 && e.nom.to_string_lossy().eq_ignore_ascii_case("Fanal.exe")
    });
    if !a_exe {
        return Err("Le paquet ne contient pas Fanal.exe.".into());
    }
    let racine = crate::manifeste::dossier_versions();
    std::fs::create_dir_all(&racine)
        .map_err(|e| format!("Dossier des versions impossible : {e}"))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = racine.join(format!(
        ".installation-{version}-{}-{nanos}",
        std::process::id()
    ));
    if tmp.exists() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    std::fs::create_dir_all(&tmp).map_err(|e| format!("Dossier temporaire impossible : {e}"))?;
    if let Err(e) = extraire_dans(data, &entrees, &tmp) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    let final_dir = crate::manifeste::dossier_version(version);
    if final_dir.exists() {
        if crate::manifeste::version_installee(version) {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(format!("La version {version} est déjà installée."));
        }
        let _ = std::fs::remove_dir_all(&final_dir);
    }
    if let Err(e) = std::fs::rename(&tmp, &final_dir) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("Installation impossible : {e}"));
    }
    Ok(final_dir)
}

/// Construit une petite archive ZIP pour les essais (entrées rangées ou dégonflées).
#[cfg(test)]
pub fn zip_factice(entrees: &[(&str, &[u8], bool)]) -> Vec<u8> {
    use flate2::write::DeflateEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (nom, donnees, deflate) in entrees {
        let crc = crc32(donnees);
        let (methode, comp): (u16, Vec<u8>) = if *deflate {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(donnees).unwrap();
            (8, enc.finish().unwrap())
        } else {
            (0, donnees.to_vec())
        };
        let offset = out.len() as u32;
        let n = nom.len() as u16;
        out.extend_from_slice(&SIG_LOCAL.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&methode.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(comp.len() as u32).to_le_bytes());
        out.extend_from_slice(&(donnees.len() as u32).to_le_bytes());
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(nom.as_bytes());
        out.extend_from_slice(&comp);
        central.extend_from_slice(&SIG_CENTRAL.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&methode.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(comp.len() as u32).to_le_bytes());
        central.extend_from_slice(&(donnees.len() as u32).to_le_bytes());
        central.extend_from_slice(&n.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(nom.as_bytes());
    }
    let offset_cd = out.len() as u32;
    let taille_cd = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&SIG_FIN.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entrees.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entrees.len() as u16).to_le_bytes());
    out.extend_from_slice(&taille_cd.to_le_bytes());
    out.extend_from_slice(&offset_cd.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verrou_essai::VERROU;

    fn dossier_essai(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "fanal-launcher-zip-{nom}-{}-{}",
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
    fn crc_et_extraction_rangee_et_degonflee() {
        // CRC-32 connu de « 123456789 » = 0xCBF43926
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("ok");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let exe = b"MZ-faux-exe-fanal".repeat(50);
        let ico = b"icone-factice".to_vec();
        let zip = zip_factice(&[("Fanal.exe", &exe, true), ("icone.ico", &ico, false)]);
        let dossier = extraire_zip(&zip, "1.2.3").unwrap();
        assert_eq!(std::fs::read(dossier.join("Fanal.exe")).unwrap(), exe);
        assert_eq!(std::fs::read(dossier.join("icone.ico")).unwrap(), ico);
        assert!(crate::manifeste::version_installee("1.2.3"));
        // une deuxième installation de la même version est refusée
        assert!(extraire_zip(&zip, "1.2.3").is_err());
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }

    #[test]
    fn refuse_zip_slip_crc_et_robot() {
        let _g = VERROU.lock().unwrap();
        let d = dossier_essai("refus");
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let exe = b"MZ-faux";
        // chemin interdit
        let zip = zip_factice(&[("Fanal.exe", exe, false), ("../evade.txt", b"x", false)]);
        let e = extraire_zip(&zip, "1.0.0").unwrap_err();
        assert!(e.contains("interdit"), "{e}");
        assert!(!crate::manifeste::version_installee("1.0.0"));
        // CRC abîmé
        let mut zip = zip_factice(&[("Fanal.exe", exe, false)]);
        let p = zip.windows(7).position(|w| w == b"MZ-faux").unwrap();
        zip[p] ^= 0xFF;
        let e = extraire_zip(&zip, "1.0.1").unwrap_err();
        assert!(e.contains("CRC"), "{e}");
        // repère du robot
        let zip = zip_factice(&[("Fanal.exe", b"MZ aucun objet ni cr dans ce binaire", false)]);
        let e = extraire_zip(&zip, "1.0.2").unwrap_err();
        assert!(e.contains("robot"), "{e}");
        // exécutable manquant
        let zip = zip_factice(&[("icone.ico", b"x", false)]);
        let e = extraire_zip(&zip, "1.0.3").unwrap_err();
        assert!(e.contains("Fanal.exe"), "{e}");
        // aucun dossier temporaire ne traîne
        let restes: Vec<_> = std::fs::read_dir(crate::manifeste::dossier_versions())
            .map(|rd| rd.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();
        assert!(restes.is_empty(), "restes : {restes:?}");
        let _ = std::fs::remove_dir_all(&d);
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
    }
}
