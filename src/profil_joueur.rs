//! Profils persistants des joueurs réseau (lot F3).
//!
//! Le joueur 0 reste dans `monde.json` (format solo inchangé). Les invités et les
//! joueurs d'un serveur dédié vivent dans `joueurs/<uuid>.json`, à côté du monde.
//! Le protocole V2 ne portant pas de champ d'identité, l'UUID est dérivé de façon
//! déterministe du nom réseau nettoyé : le même nom retrouve le même profil.
//! Les limites de cette clé (deux joueurs homonymes partagent un profil, un
//! changement de nom crée un nouveau profil, pas de jeton de reconnexion) sont
//! documentées dans `docs/JOUEURS-PERSISTANTS-F3.md` ; la reconnexion complète
//! appartient au lot F6.
use crate::items::{self, Stack};
use crate::joueur::Joueur;
use crate::save::ecrire_atomique;
use glam::{DVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Sous-dossier du monde qui contient les profils des joueurs réseau.
pub const DOSSIER_JOUEURS: &str = "joueurs";
/// Version du format `joueurs/<uuid>.json` (les champs futurs seront additifs).
pub const VERSION_PROFIL: u32 = 1;
/// Un profil lisible tient largement dans cette borne (36 piles + métadonnées).
const TAILLE_MAX_PROFIL: u64 = 256 * 1024;

fn fnv1a64(graine: u64, octets: &[u8]) -> u64 {
    let mut h = graine;
    for &b in octets {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn formater_uuid(mut octets: [u8; 16], version: u8) -> String {
    octets[6] = (octets[6] & 0x0f) | ((version & 0x0f) << 4);
    octets[8] = (octets[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        octets[0],
        octets[1],
        octets[2],
        octets[3],
        octets[4],
        octets[5],
        octets[6],
        octets[7],
        octets[8],
        octets[9],
        octets[10],
        octets[11],
        octets[12],
        octets[13],
        octets[14],
        octets[15]
    )
}

/// Normalise un UUID canonique (36 caractères avec tirets, minuscules) ou compact
/// (32 caractères hexadécimaux). Rend `None` pour toute autre valeur : le nom de
/// fichier d'un profil n'est jamais construit depuis une chaîne non validée.
pub fn normaliser_identite(s: &str) -> Option<String> {
    let s = s.trim().to_ascii_lowercase();
    if s.len() == 36 {
        let b = s.as_bytes();
        let tirets_ok = b[8] == b'-' && b[13] == b'-' && b[18] == b'-' && b[23] == b'-';
        let hex_ok = s.chars().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        });
        return (tirets_ok && hex_ok).then_some(s);
    }
    if s.len() == 32 && s.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(format!(
            "{}-{}-{}-{}-{}",
            &s[0..8],
            &s[8..12],
            &s[12..16],
            &s[16..20],
            &s[20..32]
        ));
    }
    None
}

/// Nom affiché nettoyé : caractères de contrôle retirés, 20 caractères au plus.
pub fn nom_propre(nom: &str) -> String {
    let s: String = nom
        .chars()
        .filter(|c| !c.is_control())
        .take(20)
        .collect::<String>()
        .trim()
        .to_string();
    if s.is_empty() {
        "Joueur".into()
    } else {
        s
    }
}

/// Identité stable d'un joueur réseau, dérivée de son nom (UUID v5 simplifié).
/// Le protocole V2 ne transporte que `nom` dans `Bonjour` ; utiliser le nom comme
/// clé ne change ni les trames ni les messages JSON. Insensible à la casse et aux
/// espaces de bord : « Alpha » retrouve le profil de « alpha ».
pub fn identite_depuis_nom(nom: &str) -> String {
    let propre: String = nom
        .chars()
        .filter(|c| !c.is_control())
        .take(20)
        .collect::<String>()
        .trim()
        .to_lowercase();
    let cle = if propre.is_empty() { "joueur" } else { &propre };
    let a = fnv1a64(0xcbf2_9ce4_8422_2325, cle.as_bytes());
    let b = fnv1a64(0x8422_2325_cbf2_9ce4, cle.as_bytes());
    let mut octets = [0u8; 16];
    octets[..8].copy_from_slice(&a.to_be_bytes());
    octets[8..].copy_from_slice(&b.to_be_bytes());
    formater_uuid(octets, 5)
}

/// Profil persistant d'un joueur réseau, écrit dans `joueurs/<uuid>.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfilJoueur {
    /// version du format de ce fichier
    pub version: u32,
    /// identité stable (UUID dérivé du nom réseau en V2)
    pub id: String,
    /// dernier nom affiché
    pub nom: String,
    /// position du corps
    pub pos: [f64; 3],
    /// orientation : cap et site
    pub yaw: f32,
    pub pitch: f32,
    /// sac de 36 cases
    pub inv: Vec<Stack>,
    /// case tenue en main (0 à 8)
    pub sel: usize,
    /// équipement : manteau, lumière
    pub equipped: [Stack; 2],
    pub hp: f32,
    pub food: f32,
    /// souffle restant sous l'eau, en secondes
    pub air: f32,
    pub lit: bool,
    /// compteur de morts (seule statistique de joueur suivie aujourd'hui)
    pub deaths: u32,
}

impl Default for ProfilJoueur {
    fn default() -> ProfilJoueur {
        ProfilJoueur {
            version: VERSION_PROFIL,
            id: String::new(),
            nom: "Joueur".into(),
            pos: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
            inv: vec![Stack::default(); 36],
            sel: 0,
            equipped: Default::default(),
            hp: 20.0,
            food: 20.0,
            air: 12.0,
            lit: true,
            deaths: 0,
        }
    }
}

impl ProfilJoueur {
    /// Profile d'un joueur vivant ; `repli` sert de position s'il est mort ou si
    /// sa position n'est pas finie (comme `Game::save` pour le joueur 0).
    pub fn depuis_joueur(id: &str, nom: &str, j: &Joueur, repli: DVec3) -> Option<ProfilJoueur> {
        let id = normaliser_identite(id)?;
        let vivant = j.hp.is_finite() && j.hp > 0.0;
        let pos = if vivant && j.pl.pos.is_finite() {
            j.pl.pos
        } else {
            repli
        };
        let mut p = ProfilJoueur {
            version: VERSION_PROFIL,
            id,
            nom: nom_propre(nom),
            pos: [pos.x, pos.y, pos.z],
            yaw: j.pl.yaw,
            pitch: j.pl.pitch,
            inv: j.inv.clone(),
            sel: j.sel,
            equipped: j.equipped,
            hp: if vivant { j.hp } else { 20.0 },
            food: if vivant { j.food } else { 20.0 },
            air: if vivant { j.air } else { 12.0 },
            lit: j.lit,
            deaths: j.deaths,
        };
        if !p.pos.iter().all(|v| v.is_finite()) {
            p.pos = [repli.x, repli.y, repli.z];
        }
        p.assainir();
        Some(p)
    }

    /// Borne et nettoie les valeurs lues sur le disque avant de les appliquer.
    pub fn assainir(&mut self) {
        if self.version == 0 || self.version > VERSION_PROFIL {
            self.version = VERSION_PROFIL;
        }
        if let Some(id) = normaliser_identite(&self.id) {
            self.id = id;
        } else {
            self.id.clear();
        }
        self.nom = nom_propre(&self.nom);
        self.inv = self
            .inv
            .iter()
            .map(|s| items::assainir_pile(s).unwrap_or_default())
            .take(36)
            .collect();
        self.inv.resize(36, Stack::default());
        for s in &mut self.equipped {
            *s = items::assainir_pile(s).unwrap_or_default();
        }
        if !self.equipped[0].empty()
            && !(items::MANTEAU_F..=items::MANTEAU_R).contains(&self.equipped[0].id)
        {
            self.equipped[0] = Stack::default();
        }
        if !self.equipped[1].empty()
            && !matches!(self.equipped[1].id, items::FANAL | items::GRAND_FANAL)
        {
            self.equipped[1] = Stack::default();
        }
        self.sel = self.sel.min(8);
        self.yaw = if self.yaw.is_finite() {
            self.yaw.rem_euclid(std::f32::consts::TAU)
        } else {
            0.0
        };
        self.pitch = if self.pitch.is_finite() {
            self.pitch.clamp(-1.553, 1.553)
        } else {
            0.0
        };
        self.hp = if self.hp.is_finite() && self.hp > 0.0 {
            self.hp.min(20.0)
        } else {
            20.0
        };
        self.food = if self.food.is_finite() {
            self.food.clamp(0.0, 20.0)
        } else {
            20.0
        };
        self.air = if self.air.is_finite() {
            self.air.clamp(0.0, 12.0)
        } else {
            12.0
        };
    }

    /// Applique le profil à un joueur (position non finie : position actuelle gardée).
    pub fn appliquer_a(&self, j: &mut Joueur) {
        let mut p = self.clone();
        p.assainir();
        if p.pos.iter().all(|v| v.is_finite()) {
            let pos = DVec3::from(p.pos);
            j.pl.pos = pos;
            j.pl.prev = pos;
            j.pl.vel = Vec3::ZERO;
            // téléportation : le sommet de chute repart de la position reprise,
            // sinon la différence avec la position d'accueil provoque une chute
            // imaginaire et des dégâts à la reconnexion (lot F6).
            j.pl.peak = pos.y;
            j.pl.ground = false;
            j.pl.smooth_y = 0.0;
        }
        j.pl.yaw = p.yaw;
        j.pl.pitch = p.pitch;
        j.inv = p.inv;
        j.sel = p.sel;
        j.equipped = p.equipped;
        j.hp = p.hp;
        j.food = p.food;
        j.air = p.air;
        j.lit = p.lit;
        j.deaths = p.deaths;
        // états transitoires non persistés : le joueur revient disponible
        j.death.clear();
        j.open = None;
        j.sleeping = None;
        j.eating = 0.0;
        j.bord = None;
        j.helm = None;
        j.breaking = None;
        j.aim = None;
        j.food_use = 0.0;
        j.regen = 0.0;
        j.inv_t = 0.0;
        j.ink_t = 0.0;
        j.flash = 0.0;
        j.kick = 0.0;
    }
}

/// Chemin validé de `joueurs/<uuid>.json` ; `None` si l'identité est invalide.
pub fn chemin_profil(dossier_monde: &Path, id: &str) -> Option<PathBuf> {
    let id = normaliser_identite(id)?;
    Some(
        dossier_monde
            .join(DOSSIER_JOUEURS)
            .join(format!("{id}.json")),
    )
}

enum RefusLecture {
    Illisible,
    VersionFuture,
}

fn lire_fichier(chemin: &Path, attendu: &str) -> Result<ProfilJoueur, RefusLecture> {
    let meta = std::fs::metadata(chemin).map_err(|_| RefusLecture::Illisible)?;
    if !meta.is_file() || meta.len() > TAILLE_MAX_PROFIL {
        return Err(RefusLecture::Illisible);
    }
    let data = std::fs::read(chemin).map_err(|_| RefusLecture::Illisible)?;
    let mut p: ProfilJoueur = serde_json::from_slice(&data).map_err(|_| RefusLecture::Illisible)?;
    if p.version > VERSION_PROFIL {
        return Err(RefusLecture::VersionFuture);
    }
    if p.id.is_empty() {
        p.id = attendu.to_string();
    } else if normaliser_identite(&p.id).as_deref() != Some(attendu) {
        return Err(RefusLecture::Illisible);
    }
    p.version = VERSION_PROFIL;
    p.assainir();
    Ok(p)
}

/// Lit `joueurs/<uuid>.json` ; si le fichier principal est illisible, se rabat sur
/// `.bak` et le remet en place. Un fichier d'une version future est ignoré sans
/// être écrasé par une ancienne copie.
pub fn lire_profil(dossier_monde: &Path, id: &str) -> Option<ProfilJoueur> {
    let id = normaliser_identite(id)?;
    let dir = dossier_monde.join(DOSSIER_JOUEURS);
    let chemin = dir.join(format!("{id}.json"));
    match lire_fichier(&chemin, &id) {
        Ok(p) => return Some(p),
        Err(RefusLecture::VersionFuture) => return None,
        Err(RefusLecture::Illisible) => {}
    }
    let bak = dir.join(format!("{id}.json.bak"));
    let secours = match lire_fichier(&bak, &id) {
        Ok(p) => p,
        Err(_) => return None,
    };
    if let Ok(j) = serde_json::to_vec_pretty(&secours) {
        let _ = ecrire_atomique(&chemin, &j);
    }
    Some(secours)
}

/// Écrit `joueurs/<uuid>.json` atomiquement et conserve l'ancienne version lisible
/// dans `joueurs/<uuid>.json.bak`. N'écrit rien pour une identité invalide.
pub fn ecrire_profil(dossier_monde: &Path, profil: &ProfilJoueur) -> Result<(), String> {
    let id =
        normaliser_identite(&profil.id).ok_or_else(|| "identité de joueur invalide".to_string())?;
    let mut p = profil.clone();
    p.id = id.clone();
    p.version = VERSION_PROFIL;
    p.assainir();
    let dir = dossier_monde.join(DOSSIER_JOUEURS);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("création de {} impossible : {e}", dir.display()))?;
    let f = dir.join(format!("{id}.json"));
    let bak = dir.join(format!("{id}.json.bak"));
    if let Ok(old) = std::fs::read(&f) {
        if let Ok(mut ancien) = serde_json::from_slice::<ProfilJoueur>(&old) {
            if ancien.version > VERSION_PROFIL {
                return Err(format!(
                    "profil {} de version {} postérieure à {} : fichier conservé",
                    id, ancien.version, VERSION_PROFIL
                ));
            }
            let id_ancien = if ancien.id.is_empty() {
                Some(id.clone())
            } else {
                normaliser_identite(&ancien.id)
            };
            if id_ancien.as_deref() == Some(id.as_str()) {
                ancien.id = id.clone();
                ancien.assainir();
                let octets = serde_json::to_vec_pretty(&ancien)
                    .map_err(|e| format!("sérialisation du profil impossible : {e}"))?;
                ecrire_atomique(&bak, &octets)
                    .map_err(|e| format!("écriture de {} impossible : {e}", bak.display()))?;
            }
        }
    }
    let j = serde_json::to_vec_pretty(&p)
        .map_err(|e| format!("sérialisation du profil impossible : {e}"))?;
    ecrire_atomique(&f, &j).map_err(|e| format!("écriture de {} impossible : {e}", f.display()))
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
                "fanal-profil-f3-{}-{}-{nom}",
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

    #[test]
    fn identite_stable_derivee_du_nom_et_uuid_valide() {
        let a = identite_depuis_nom("Alpha");
        assert_eq!(
            a,
            identite_depuis_nom("  alpha  "),
            "casse et bords ignorés"
        );
        assert_eq!(a, identite_depuis_nom("Alpha"), "stable");
        assert_ne!(a, identite_depuis_nom("Beta"));
        assert_eq!(a.len(), 36);
        assert_eq!(normaliser_identite(&a).as_deref(), Some(a.as_str()));
        assert_eq!(
            normaliser_identite(&a.replace('-', "")).as_deref(),
            Some(a.as_str())
        );
        assert_eq!(
            normaliser_identite(&a.to_uppercase()).as_deref(),
            Some(a.as_str())
        );
        assert_eq!(identite_depuis_nom(""), identite_depuis_nom("   "));
        assert!(normaliser_identite("../evasion").is_none());
        assert!(normaliser_identite("pas-un-uuid").is_none());
        assert!(normaliser_identite("00000000-0000-0000-0000-00000000000g").is_none());
        assert_eq!(nom_propre("  Alpha\u{0007}  "), "Alpha");
        assert_eq!(nom_propre("   "), "Joueur");
        assert_eq!(nom_propre(&"x".repeat(40)).chars().count(), 20);
    }

    #[test]
    fn profil_aller_retour_atomique_et_bak() {
        let d = Dossier::neuf("aller-retour");
        let id = identite_depuis_nom("Alpha");
        let mut p = ProfilJoueur {
            id: id.clone(),
            nom: "Alpha".into(),
            pos: [12.5, 101.0, -3.25],
            yaw: 1.25,
            pitch: -0.5,
            sel: 4,
            hp: 13.0,
            food: 7.5,
            air: 9.0,
            lit: false,
            deaths: 3,
            ..Default::default()
        };
        p.inv[0] = Stack::new(items::BAIES, 12);
        p.inv[35] = Stack::new(items::HOUILLE, 7);
        p.equipped[0] = Stack::new(items::MANTEAU_F, 1);
        p.equipped[1] = Stack::new(items::FANAL, 1);

        ecrire_profil(&d.0, &p).expect("première écriture");
        let f = chemin_profil(&d.0, &id).unwrap();
        assert!(f.is_file(), "joueurs/<uuid>.json créé");
        assert!(f.starts_with(d.0.join(DOSSIER_JOUEURS)));
        assert_eq!(lire_profil(&d.0, &id), Some(p.clone()));
        assert!(!d
            .0
            .join(format!("{DOSSIER_JOUEURS}/{id}.json.bak"))
            .exists());

        let mut p2 = p.clone();
        p2.nom = "Alpha bis".into();
        p2.hp = 18.0;
        p2.pos = [20.0, 102.0, 4.0];
        ecrire_profil(&d.0, &p2).expect("seconde écriture");
        assert_eq!(lire_profil(&d.0, &id), Some(p2));
        let bak = d.0.join(format!("{DOSSIER_JOUEURS}/{id}.json.bak"));
        assert!(bak.is_file(), "ancienne version conservée en .bak");
        let ancien: ProfilJoueur = serde_json::from_slice(&std::fs::read(&bak).unwrap()).unwrap();
        assert_eq!(ancien.nom, "Alpha");
        assert_eq!(ancien.hp, 13.0);
        assert_eq!(ancien.deaths, 3);
        let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(json["id"], id);
        assert_eq!(json["version"], VERSION_PROFIL);
        assert_eq!(json["nom"], "Alpha bis");
        assert_eq!(json["equipped"][1]["id"], items::FANAL);
        assert!(
            !d.0.join(format!("{DOSSIER_JOUEURS}/{id}.json.tmp"))
                .exists(),
            "fichier temporaire retiré après remplacement"
        );
    }

    #[test]
    fn profil_corrompu_reprend_le_bak_et_assainit() {
        let d = Dossier::neuf("reprise");
        let id = identite_depuis_nom("Beta");
        let mut p = ProfilJoueur {
            id: id.clone(),
            nom: "Beta".into(),
            pos: [1.0, 2.0, 3.0],
            ..Default::default()
        };
        ecrire_profil(&d.0, &p).expect("écriture initiale");
        p.nom = "Beta 2".into();
        p.hp = 5.0;
        ecrire_profil(&d.0, &p).expect("écriture suivante");
        let f = chemin_profil(&d.0, &id).unwrap();
        std::fs::write(&f, b"{ abime").unwrap();
        let relu = lire_profil(&d.0, &id).expect("reprise depuis le .bak");
        assert_eq!(relu.nom, "Beta");
        assert_eq!(relu.hp, 20.0);
        let restaure: ProfilJoueur = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(restaure, relu, "fichier principal restauré");

        // valeurs hors bornes et piles invalides : assainies à la lecture
        let brut = serde_json::json!({
            "version": 99,
            "id": id,
            "nom": "Beta\u{0001}",
            "pos": [10.0, 20.0, 30.0],
            "yaw": 1.0e30,
            "pitch": 9.0,
            "inv": [
                {"id": 999, "n": 64, "d": 0},
                {"id": items::BAIES, "n": 9999, "d": 0},
                {"id": items::BAIES, "n": 3, "d": 0}
            ],
            "sel": 99,
            "equipped": [
                {"id": items::BAIES, "n": 1, "d": 0},
                {"id": items::FANAL, "n": 1, "d": 0}
            ],
            "hp": 999.0,
            "food": -3.0,
            "air": 99.0,
            "lit": false,
            "deaths": 7
        });
        std::fs::write(&f, serde_json::to_vec(&brut).unwrap()).unwrap();
        assert!(lire_profil(&d.0, &id).is_none(), "version future refusée");
        let avant = std::fs::read(&f).unwrap();
        assert!(
            ecrire_profil(
                &d.0,
                &ProfilJoueur {
                    id: id.clone(),
                    nom: "Écrasement".into(),
                    ..Default::default()
                }
            )
            .is_err(),
            "écriture refusée sur une version future"
        );
        assert_eq!(std::fs::read(&f).unwrap(), avant, "fichier futur conservé");
        let mut brut2 = brut;
        brut2["version"] = serde_json::json!(VERSION_PROFIL);
        std::fs::write(&f, serde_json::to_vec(&brut2).unwrap()).unwrap();
        let borne = lire_profil(&d.0, &id).expect("profil assaini");
        assert_eq!(borne.nom, "Beta");
        assert_eq!(borne.inv.len(), 36);
        assert!(borne.inv[0].empty(), "objet inconnu vidé");
        assert!(borne.inv[1].empty(), "quantité hors limite vidée");
        assert_eq!(borne.inv[2], Stack::new(items::BAIES, 3));
        assert_eq!(borne.sel, 8);
        assert_eq!(
            borne.equipped[0],
            Stack::default(),
            "manteau invalide retiré"
        );
        assert_eq!(borne.equipped[1], Stack::new(items::FANAL, 1));
        assert_eq!(borne.hp, 20.0);
        assert_eq!(borne.food, 0.0);
        assert_eq!(borne.air, 12.0);
        assert_eq!(borne.deaths, 7);
        assert!(borne.yaw.is_finite() && borne.pitch <= 1.553);
    }

    #[test]
    fn profil_invalide_ou_identite_invalide_refuses() {
        let d = Dossier::neuf("refus");
        let id = identite_depuis_nom("Gamma");
        assert!(lire_profil(&d.0, &id).is_none(), "absent");
        assert!(ecrire_profil(
            &d.0,
            &ProfilJoueur {
                id: "../hors".into(),
                ..Default::default()
            }
        )
        .is_err());
        assert!(chemin_profil(&d.0, "../hors").is_none());
        assert!(lire_profil(&d.0, "../hors").is_none());
        let f = chemin_profil(&d.0, &id).unwrap();
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"pas du json").unwrap();
        assert!(lire_profil(&d.0, &id).is_none());
        let autre = identite_depuis_nom("Delta");
        let p = ProfilJoueur {
            id: autre,
            nom: "Delta".into(),
            ..Default::default()
        };
        std::fs::write(&f, serde_json::to_vec(&p).unwrap()).unwrap();
        assert!(
            lire_profil(&d.0, &id).is_none(),
            "identité du fichier différente"
        );
    }
}
