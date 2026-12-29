//! Sauvegarde : un dossier par monde, colonnes modifiées compressées, état en JSON.
use crate::section::{Sec, Secs, NS, SEC};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Fichiers de région de 16x16 colonnes ; tout est gardé compressé en mémoire puis écrit d'un bloc.
type Region = HashMap<(i32, i32), Vec<u8>>;
pub struct Store {
    dir: Option<PathBuf>,
    regions: Mutex<HashMap<(i32, i32), (Region, bool)>>,
    /// incidents de lecture ou d'écriture, remontés au joueur par Game
    erreurs: Mutex<Vec<String>>,
}
const MAGIC: &[u8; 8] = b"FANALRG1";
/// Nombre d'essais de renommage avant de passer par une copie.
const ESSAIS: usize = 5;

/// Remplace `dst` par `tmp` de façon sûre, y compris sous Windows.
///
/// `std::fs::rename` remplace bien un fichier existant sous Windows (`MoveFileExW` avec
/// `MOVEFILE_REPLACE_EXISTING`), mais il échoue si un autre programme (antivirus, indexeur,
/// sauvegarde) tient `dst` ouvert quelques millisecondes. On réessaie avec une attente
/// croissante, puis on se replie sur une copie qui écrase `dst` sans le supprimer.
pub fn remplacer(tmp: &Path, dst: &Path) -> std::io::Result<()> {
    let mut dernier = None;
    for essai in 0..ESSAIS {
        match std::fs::rename(tmp, dst) {
            Ok(()) => return Ok(()),
            Err(e) => dernier = Some(e),
        }
        if essai + 1 < ESSAIS {
            std::thread::sleep(Duration::from_millis(15 * (essai as u64 + 1)));
        }
    }
    match std::fs::copy(tmp, dst) {
        Ok(_) => {
            let _ = std::fs::remove_file(tmp);
            Ok(())
        }
        Err(e) => Err(std::io::Error::new(
            e.kind(),
            format!(
                "{e} (renommage : {})",
                dernier.map_or_else(|| "?".into(), |d| d.to_string())
            ),
        )),
    }
}

/// Écrit `data` dans `dst` via `<dst>.tmp` puis `remplacer` : jamais de fichier à moitié écrit.
pub fn ecrire_atomique(dst: &Path, data: &[u8]) -> std::io::Result<()> {
    let mut tmp = dst.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    remplacer(&tmp, dst)
}

impl Store {
    pub fn new(dir: Option<PathBuf>) -> Store {
        let s = Store {
            dir,
            regions: Mutex::new(HashMap::new()),
            erreurs: Mutex::new(vec![]),
        };
        if let Some(d) = &s.dir {
            if let Err(e) = std::fs::create_dir_all(d.join("regions")) {
                s.signaler(format!(
                    "dossier de sauvegarde inaccessible ({}) : {e}",
                    d.display()
                ));
            }
        }
        s
    }
    fn signaler(&self, msg: String) {
        eprintln!("sauvegarde : {msg}");
        let mut e = self.erreurs.lock().unwrap();
        if e.len() < 16 {
            e.push(msg);
        }
    }
    /// Incidents en attente : région illisible, écriture impossible…
    pub fn prendre_erreurs(&self) -> Vec<String> {
        std::mem::take(&mut *self.erreurs.lock().unwrap())
    }
    fn path(&self, r: (i32, i32)) -> Option<PathBuf> {
        self.dir
            .as_ref()
            .map(|d| d.join("regions").join(format!("r.{}.{}.fnl", r.0, r.1)))
    }
    /// Relit un fichier de région. Refuse un en-tête inconnu, un fichier tronqué,
    /// une longueur invalide et toute colonne qui n'appartient pas à la région.
    fn read(p: &Path, r: (i32, i32)) -> Result<Region, String> {
        let d = std::fs::read(p).map_err(|e| format!("lecture impossible ({e})"))?;
        if d.get(..8) != Some(MAGIC) {
            return Err("en-tête inconnu".into());
        }
        let i32_at = |o: usize| {
            d.get(o..o + 4)
                .and_then(|s| s.try_into().ok())
                .map(i32::from_le_bytes)
                .ok_or("fichier tronqué")
        };
        let mut m = Region::new();
        let mut o = 8;
        while o < d.len() {
            let (x, z, n) = (i32_at(o)?, i32_at(o + 4)?, i32_at(o + 8)?);
            if n < 0 {
                return Err("longueur invalide".into());
            }
            let debut = o + 12;
            let fin = debut.checked_add(n as usize).ok_or("longueur invalide")?;
            let data = d.get(debut..fin).ok_or("fichier tronqué")?;
            if (x >> 4, z >> 4) != r {
                return Err(format!("colonne ({x}, {z}) hors de la région"));
            }
            m.insert((x, z), data.to_vec());
            o = fin;
        }
        Ok(m)
    }
    /// Charge une région ; un fichier illisible est mis de côté et signalé, jamais écrasé en silence.
    fn charger(&self, r: (i32, i32)) -> Region {
        let Some(p) = self.path(r) else {
            return Region::new();
        };
        if !p.exists() {
            return Region::new();
        }
        match Self::read(&p, r) {
            Ok(m) => m,
            Err(e) => {
                let q = p.with_extension("corrompu");
                let msg = match remplacer(&p, &q) {
                    Ok(()) => format!(
                        "région {} illisible ({e}) : fichier mis de côté dans {}",
                        p.display(),
                        q.display()
                    ),
                    Err(re) => format!(
                        "région {} illisible ({e}) ; mise de côté impossible ({re})",
                        p.display()
                    ),
                };
                self.signaler(msg);
                Region::new()
            }
        }
    }
    /// Décompresse une colonne. Refus strict : étiquettes de section 0 (Uni) ou 1 (Dense)
    /// seulement, taille exactement attendue, aucun octet en trop.
    fn decode(data: &[u8]) -> Option<(Secs, Vec<[u8; 4]>)> {
        // une colonne décompressée ne dépasse jamais NS sections (4 octets, plus SEC valeurs
        // pour une section dense) et 128 teintes : au-delà, on refuse sans tout décompresser
        let limite = NS * (4 + SEC * 2) + 128 * 2;
        let mut raw = Vec::new();
        ZlibDecoder::new(data)
            .take(limite as u64 + 1)
            .read_to_end(&mut raw)
            .ok()?;
        if raw.len() > limite {
            return None;
        }
        let mut o = 0;
        let mut u16s = |n: usize| -> Option<Vec<u16>> {
            let s = raw.get(o..o + n * 2)?;
            o += n * 2;
            Some(
                s.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect(),
            )
        };
        let mut v = vec![];
        for _ in 0..NS {
            let k = u16s(2)?;
            v.push(match k[0] {
                0 => Sec::Uni(k[1]),
                1 if k[1] == 0 => Sec::Dense(Arc::new(u16s(SEC)?)),
                _ => return None,
            });
        }
        let t = u16s(128)?;
        if o != raw.len() {
            return None;
        }
        let tint = t
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| {
                let (a, b) = (c[0].to_le_bytes(), c[1].to_le_bytes());
                [a[0], a[1], b[0], b[1]]
            })
            .collect();
        Some((v.try_into().ok()?, tint))
    }
    pub fn get(&self, x: i32, z: i32) -> Option<(Secs, Vec<[u8; 4]>)> {
        let r = (x >> 4, z >> 4);
        let data = {
            let mut g = self.regions.lock().unwrap();
            let e = g.entry(r).or_insert_with(|| (self.charger(r), false));
            e.0.get(&(x, z))?.clone()
        };
        match Self::decode(&data) {
            Some(res) => Some(res),
            None => {
                self.signaler(format!(
                    "colonne ({x}, {z}) illisible dans la région ({}, {}) : elle est régénérée et retirée du disque",
                    r.0, r.1
                ));
                {
                    let mut g = self.regions.lock().unwrap();
                    if let Some((m, dirty)) = g.get_mut(&r) {
                        m.remove(&(x, z));
                        *dirty = true;
                    }
                }
                // remplacement immédiat sur disque : la prochaine lecture ne verra plus la colonne abîmée
                self.flush();
                None
            }
        }
    }
    pub fn put(&self, x: i32, z: i32, b: &Secs, tint: &[[u8; 4]]) {
        let mut e = ZlibEncoder::new(vec![], Compression::fast());
        for s in b {
            match s {
                Sec::Uni(v) => {
                    let _ = e.write_all(&[0, 0, *v as u8, (*v >> 8) as u8]);
                }
                Sec::Dense(d) => {
                    let _ = e.write_all(&[1, 0, 0, 0]);
                    let _ = e.write_all(bytemuck::cast_slice(d));
                }
            }
        }
        let _ = e.write_all(bytemuck::cast_slice(tint));
        let data = e.finish().unwrap_or_default();
        let r = (x >> 4, z >> 4);
        let mut g = self.regions.lock().unwrap();
        let en = g.entry(r).or_insert_with(|| (self.charger(r), false));
        en.0.insert((x, z), data);
        en.1 = true;
    }
    /// Écrit les régions modifiées, par fichier temporaire puis remplacement sûr.
    pub fn flush(&self) {
        let mut g = self.regions.lock().unwrap();
        for (r, (m, dirty)) in g.iter_mut() {
            if !*dirty {
                continue;
            }
            let Some(p) = self.path(*r) else { continue };
            let mut out = MAGIC.to_vec();
            for ((x, z), d) in m.iter() {
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&z.to_le_bytes());
                out.extend_from_slice(&(d.len() as i32).to_le_bytes());
                out.extend_from_slice(d);
            }
            match ecrire_atomique(&p, &out) {
                Ok(()) => *dirty = false,
                Err(e) => self.signaler(format!(
                    "écriture de la région {} impossible : {e}",
                    p.display()
                )),
            }
        }
    }
}

/// Dossier des mondes : à côté de l'exécutable, pour que chaque version reste autonome.
/// Sous macOS, l'intérieur d'une application ne s'écrit pas : Application Support.
pub fn root() -> PathBuf {
    if let Ok(p) = std::env::var("FANAL_MONDES") {
        return p.into();
    }
    if cfg!(target_os = "macos") {
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join("Library/Application Support/FANAL");
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("mondes")))
        .unwrap_or_else(|| "mondes".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COMPTEUR: AtomicU32 = AtomicU32::new(0);
    struct Dossier(PathBuf);
    impl Dossier {
        fn neuf(nom: &str) -> Dossier {
            let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "fanal-essai-{}-{}-{nom}",
                std::process::id(),
                n
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Dossier(p)
        }
    }
    impl std::ops::Drop for Dossier {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn colonne(v: u16) -> Secs {
        std::array::from_fn(|_| Sec::Uni(v))
    }
    fn teintes() -> Vec<[u8; 4]> {
        vec![[0, 0, 0, 255]; 64]
    }
    fn zlib(data: &[u8]) -> Vec<u8> {
        let mut e = ZlibEncoder::new(vec![], Compression::fast());
        e.write_all(data).unwrap();
        e.finish().unwrap()
    }
    /// Contenu décompressé d'une colonne : `NS` sections Uni puis 64 teintes.
    fn brut(v: u16, etiquette: u16) -> Vec<u8> {
        let mut r = vec![];
        for s in 0..NS {
            let t = if s == 0 { etiquette } else { 0 };
            r.extend_from_slice(&t.to_le_bytes());
            r.extend_from_slice(&v.to_le_bytes());
        }
        r.extend_from_slice(&[0u8; 256]);
        r
    }
    fn entree(x: i32, z: i32, data: &[u8]) -> Vec<u8> {
        let mut e = vec![];
        e.extend_from_slice(&x.to_le_bytes());
        e.extend_from_slice(&z.to_le_bytes());
        e.extend_from_slice(&(data.len() as i32).to_le_bytes());
        e.extend_from_slice(data);
        e
    }
    fn fichier_region(entrees: &[Vec<u8>]) -> Vec<u8> {
        let mut f = MAGIC.to_vec();
        for e in entrees {
            f.extend_from_slice(e);
        }
        f
    }

    #[test]
    fn ecriture_atomique_repete() {
        let d = Dossier::neuf("atome");
        let f = d.0.join("monde.json");
        for i in 0..40u32 {
            let contenu = format!(
                "{{\"tour\":{i},\"remplissage\":\"{}\"}}",
                "x".repeat(i as usize * 37)
            );
            ecrire_atomique(&f, contenu.as_bytes()).unwrap();
            assert_eq!(std::fs::read_to_string(&f).unwrap(), contenu);
            assert!(
                !d.0.join("monde.json.tmp").exists(),
                "temporaire laissé après l'essai {i}"
            );
        }
    }

    #[test]
    fn remplacement_repete_d_un_fichier_existant() {
        // Ce que fait chaque sauvegarde sous Windows : remplacer un fichier déjà présent.
        let d = Dossier::neuf("remplace");
        let dst = d.0.join("monde.json");
        let tmp = d.0.join("monde.json.tmp");
        for i in 0..50u32 {
            std::fs::write(&tmp, format!("version {i}")).unwrap();
            remplacer(&tmp, &dst).unwrap();
            assert_eq!(
                std::fs::read_to_string(&dst).unwrap(),
                format!("version {i}")
            );
            assert!(!tmp.exists());
        }
    }

    #[test]
    fn store_va_et_vient_repete() {
        let d = Dossier::neuf("store");
        for tour in 0..10u16 {
            let st = Store::new(Some(d.0.join("monde")));
            if tour == 0 {
                assert!(st.get(3, -5).is_none());
            }
            st.put(3, -5, &colonne(100 + tour), &teintes());
            st.put(-20, 44, &colonne(200 + tour), &teintes());
            st.flush();
            let st2 = Store::new(Some(d.0.join("monde")));
            let (secs, tint) = st2.get(3, -5).unwrap();
            assert!(matches!(secs[0], Sec::Uni(v) if v == 100 + tour));
            assert_eq!(tint.len(), 64);
            let (secs, _) = st2.get(-20, 44).unwrap();
            assert!(matches!(secs[7], Sec::Uni(v) if v == 200 + tour));
            assert!(st2.prendre_erreurs().is_empty());
        }
        let dir = d.0.join("monde/regions");
        assert!(dir.join("r.0.-1.fnl").exists());
        assert!(dir.join("r.-2.2.fnl").exists());
        let st3 = Store::new(Some(d.0.join("monde")));
        assert!(st3.get(3, -5).is_some());
        assert!(st3.get(-20, 44).is_some());
        assert!(st3.prendre_erreurs().is_empty());
    }

    #[test]
    fn region_abimee_mise_de_cote() {
        for (nom, contenu) in [
            ("tronquee", b"FANALRG1\x00\x01".to_vec()),
            ("en_tete", b"XXXXRG1........".to_vec()),
            (
                "hors_region",
                fichier_region(&[entree(1000, 3, &zlib(&brut(7, 0)))]),
            ),
        ] {
            let d = Dossier::neuf(nom);
            let st = Store::new(Some(d.0.join("monde")));
            let dir = d.0.join("monde/regions");
            std::fs::write(dir.join("r.0.0.fnl"), &contenu).unwrap();
            assert!(st.get(0, 0).is_none(), "{nom}");
            let errs = st.prendre_erreurs();
            assert!(
                errs.iter().any(|e| e.contains("mis de côté")),
                "{nom}: {errs:?}"
            );
            assert!(!dir.join("r.0.0.fnl").exists(), "{nom}");
            assert_eq!(
                std::fs::read(dir.join("r.0.0.corrompu")).unwrap(),
                contenu,
                "{nom}"
            );
            // un second fichier abîmé remplace proprement le premier .corrompu
            let autre = b"FANALRG1\xff".to_vec();
            std::fs::write(dir.join("r.0.0.fnl"), &autre).unwrap();
            let st2 = Store::new(Some(d.0.join("monde")));
            assert!(st2.get(0, 0).is_none(), "{nom} (second)");
            assert_eq!(
                std::fs::read(dir.join("r.0.0.corrompu")).unwrap(),
                autre,
                "{nom} (second)"
            );
        }
    }

    #[test]
    fn decode_accepte_unites_et_dense() {
        let mut raw = vec![];
        raw.extend_from_slice(&1u16.to_le_bytes());
        raw.extend_from_slice(&0u16.to_le_bytes());
        for i in 0..SEC {
            raw.extend_from_slice(&((i % 7) as u16).to_le_bytes());
        }
        for _ in 1..NS {
            raw.extend_from_slice(&0u16.to_le_bytes());
            raw.extend_from_slice(&3u16.to_le_bytes());
        }
        raw.extend_from_slice(&[0u8; 256]);
        let data = zlib(&raw);
        let (s, t) = Store::decode(&data).unwrap();
        assert!(matches!(&s[0], Sec::Dense(d) if d.len() == SEC && d[1] == 1));
        assert!(matches!(s[1], Sec::Uni(3)));
        assert_eq!(t.len(), 64);
        assert!(Store::decode(b"pas du zlib").is_none());
    }

    #[test]
    fn colonne_illisible_retiree_et_disque_reecrit() {
        for (nom, donnees) in [
            ("zlib", b"ceci n'est pas du zlib".to_vec()),
            // étiquette de section inconnue (2) : refus strict
            ("etiquette", zlib(&brut(9, 2))),
            // flux trop court pour les 8 sections et les teintes
            ("tronquee", zlib(&brut(9, 0)[..100])),
            // un octet en trop à la fin
            ("en_trop", {
                let mut b = brut(9, 0);
                b.push(0);
                zlib(&b)
            }),
            // données d'une autre colonne que celles annoncées dans l'en-tête
            ("taille", zlib(&brut(9, 0)[..280])),
        ] {
            let d = Dossier::neuf(nom);
            let dir = d.0.join("monde/regions");
            let st = Store::new(Some(d.0.join("monde")));
            let bonne = zlib(&brut(5, 0));
            let fichier = fichier_region(&[entree(0, 0, &donnees), entree(1, 0, &bonne)]);
            std::fs::write(dir.join("r.0.0.fnl"), &fichier).unwrap();
            assert!(st.get(0, 0).is_none(), "{nom}");
            let errs = st.prendre_erreurs();
            assert!(
                errs.iter().any(|e| e.contains("colonne (0, 0) illisible")),
                "{nom}: {errs:?}"
            );
            // la bonne colonne reste lisible
            assert!(
                matches!(st.get(1, 0), Some((s, _)) if matches!(s[0], Sec::Uni(5))),
                "{nom}"
            );
            // le disque a été réécrit tout de suite : la colonne abîmée n'y est plus
            let relu = Store::read(&dir.join("r.0.0.fnl"), (0, 0)).unwrap();
            assert!(
                !relu.contains_key(&(0, 0)),
                "{nom}: colonne abîmée encore sur le disque"
            );
            assert!(relu.contains_key(&(1, 0)), "{nom}: bonne colonne perdue");
            let octets = std::fs::read(dir.join("r.0.0.fnl")).unwrap();
            assert!(octets.len() < fichier.len(), "{nom}");
            assert!(!dir.join("r.0.0.fnl.tmp").exists());
            // une relecture fraîche ne signale plus rien
            let st2 = Store::new(Some(d.0.join("monde")));
            assert!(st2.get(0, 0).is_none(), "{nom}");
            assert!(
                matches!(st2.get(1, 0), Some((s, _)) if matches!(s[0], Sec::Uni(5))),
                "{nom}"
            );
            let errs2 = st2.prendre_erreurs();
            assert!(errs2.is_empty(), "{nom}: {errs2:?}");
        }
    }

    #[test]
    fn bombe_zlib_refusee() {
        // 4 Mio de zéros compressés : minuscule sur le disque, démesuré une fois décompressé
        let bombe = zlib(&vec![0u8; 4 * 1024 * 1024]);
        assert!(bombe.len() < 64 * 1024, "la bombe reste petite");
        assert!(
            Store::decode(&bombe).is_none(),
            "une colonne démesurée est refusée"
        );
        assert!(
            Store::decode(&zlib(&brut(5, 0))).is_some(),
            "une colonne valide passe toujours"
        );
    }
}
