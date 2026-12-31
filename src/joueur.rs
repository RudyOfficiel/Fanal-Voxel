//! État d'un joueur : avatar, sac, main, équipement, santé, faim et statuts.
use crate::blocks::State;
use crate::game::{Game, Meta};
use crate::items::Stack;
use crate::player::{Hit, Player};
use crate::reseau::RoleJeu;
use crate::survie::Open;
use glam::{DVec3, IVec3};
use std::ops::{Deref, DerefMut};

/// Tout l'état qui appartient à un joueur, séparé du monde et de la partie.
pub struct Joueur {
    /// avatar : place, regard, physique
    pub pl: Player,
    /// sac de 36 cases
    pub inv: Vec<Stack>,
    /// case tenue en main (0 à 8)
    pub sel: usize,
    /// équipement : manteau, lumière
    pub equipped: [Stack; 2],
    pub hp: f32,
    pub food: f32,
    /// avancement de la faim, de 0 à 1
    pub food_use: f32,
    /// temps écoulé depuis le dernier soin
    pub regen: f32,
    /// souffle restant sous l'eau, en secondes
    pub air: f32,
    /// exposition à l'encre, en secondes
    pub ink_t: f32,
    /// répit après un coup reçu, en secondes
    pub inv_t: f32,
    pub flash: f32,
    pub kick: f32,
    /// fanal porté allumé
    pub lit: bool,
    /// panneau ouvert par ce joueur
    pub open: Option<Open>,
    pub sleeping: Option<f32>,
    pub eating: f32,
    pub death: String,
    pub deaths: u32,
    /// barque occupée
    pub bord: Option<usize>,
    /// barre de nef tenue
    pub helm: Option<usize>,
    /// animation du bras, de l'objet tenu et du champ de vision
    pub swing: f32,
    pub equip: f32,
    pub last_item: u16,
    pub fov_kick: f32,
    /// forme de construction choisie et durée de son annonce
    pub shape: u8,
    pub shape_t: f32,
    /// dernière note de carillon réglée
    pub note: u8,
    /// bloc visé par ce joueur
    pub aim: Option<Hit>,
    /// temps de recharge de l'action, du coup et du minage
    pub cool: f32,
    pub hit_t: f32,
    pub dig_t: f32,
    /// bloc en cours de minage et progression
    pub breaking: Option<(IVec3, f32)>,
    /// tracé de la truelle et pose en cours
    pub truelle: crate::truelle::Truelle,
    /// rayons de lumière calculés pour ce joueur
    pub optique: crate::optique::Optique,
    /// carillons et mélodie de ce joueur
    pub chant: crate::chant::Chant,
    /// chantier du hameau suivi par ce joueur
    pub plan: ([i32; 3], Vec<(IVec3, State, State)>),
    /// gestes annulables de ce joueur (pose, casse, truelle)
    pub gestes: Vec<crate::retour::Geste>,
    /// temps passé sur la roche ardente
    pub burn_t: f32,
    /// éclat de l'écran et marque du réticule
    pub hop: f32,
    pub mark: f32,
}

impl Joueur {
    /// Joueur neuf : sac vide, santé et faim pleines.
    pub fn nouveau(pos: DVec3, creative: bool) -> Joueur {
        let mut pl = Player::new(pos);
        pl.can_fly = creative;
        Joueur {
            pl,
            inv: vec![Stack::default(); 36],
            sel: 0,
            equipped: Default::default(),
            hp: 20.0,
            food: 20.0,
            food_use: 0.0,
            regen: 0.0,
            air: 12.0,
            ink_t: 0.0,
            inv_t: 0.0,
            flash: 0.0,
            kick: 0.0,
            lit: true,
            open: None,
            sleeping: None,
            eating: 0.0,
            death: String::new(),
            deaths: 0,
            bord: None,
            helm: None,
            swing: 0.0,
            equip: 0.0,
            last_item: 0,
            fov_kick: 0.0,
            shape: 0,
            shape_t: 0.0,
            note: 7,
            aim: None,
            cool: 0.0,
            hit_t: 9.0,
            dig_t: 0.0,
            breaking: None,
            truelle: Default::default(),
            optique: Default::default(),
            chant: Default::default(),
            plan: Default::default(),
            gestes: vec![],
            burn_t: 0.0,
            hop: 0.0,
            mark: 0.0,
        }
    }

    /// Reconstruit le joueur enregistré dans `Meta` (partie solo).
    pub fn depuis_meta(meta: &Meta) -> Joueur {
        let mut j = Joueur::nouveau(DVec3::from(meta.pos), meta.creative);
        j.pl.yaw = meta.yaw;
        j.pl.pitch = meta.pitch;
        j.inv = meta.inv.clone();
        j.inv.resize(36, Stack::default());
        j.sel = meta.sel.min(8);
        j.equipped = meta.equipped;
        j.hp = if meta.hp <= 0.0 { 20.0 } else { meta.hp };
        j.food = meta.food;
        j.lit = meta.lit;
        j.deaths = meta.deaths;
        j
    }
}

impl Game {
    /// Ajoute un joueur à la partie, à côté du premier, et renvoie son numéro.
    /// Le joueur actif ne change pas : `local` désigne celui que cette machine contrôle.
    pub fn ajouter_joueur(&mut self) -> usize {
        let n = self.joueurs.len();
        let base = self
            .joueurs
            .first()
            .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
        let pos = base + DVec3::new(1.4 * n as f64, 0.0, 0.0);
        self.joueurs.push(Joueur::nouveau(pos, self.meta.creative));
        self.absents.push(false);
        self.entrees_distantes.push(None);
        if self.identites_joueurs.len() <= n {
            self.identites_joueurs.resize(n + 1, String::new());
        }
        n
    }
    /// Garantit qu'un joueur existe pour ce numéro réseau et le marque présent.
    pub fn assurer_joueur(&mut self, id: usize) {
        while self.joueurs.len() <= id {
            let n = self.joueurs.len();
            let base = self
                .joueurs
                .first()
                .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
            let pos = base + DVec3::new(1.4 * n as f64, 0.0, 0.0);
            self.joueurs.push(Joueur::nouveau(pos, self.meta.creative));
            self.absents.push(false);
            self.entrees_distantes.push(None);
            if self.identites_joueurs.len() <= n {
                self.identites_joueurs.resize(n + 1, String::new());
            }
        }
        if self.identites_joueurs.len() <= id {
            self.identites_joueurs.resize(id + 1, String::new());
        }
        if id < self.absents.len() {
            self.absents[id] = false;
        }
    }
    /// Marque un joueur distant comme déconnecté sans décaler les autres numéros.
    pub fn retirer_joueur_reseau(&mut self, id: usize) {
        if id > 0 && id < self.absents.len() {
            self.absents[id] = true;
            if id < self.entrees_distantes.len() {
                self.entrees_distantes[id] = None;
            }
        }
    }
    pub fn actif(&self, id: usize) -> bool {
        id < self.joueurs.len() && !self.absents.get(id).copied().unwrap_or(false)
    }

    /// Accueille un joueur réseau : nom affiché, identité dérivée du nom et profil
    /// éventuel chargé depuis `joueurs/<uuid>.json`. Le slot est réinitialisé pour
    /// ne jamais hériter de l'état d'un ancien occupant. Sans profil, le joueur
    /// commence au point d'apparition habituel (à côté de l'hôte).
    pub fn accueillir_joueur_reseau(&mut self, id: usize, nom: &str) {
        if id == 0 {
            return;
        }
        let nom = crate::profil_joueur::nom_propre(nom);
        self.assurer_joueur(id);
        let n = self.joueurs.len();
        if self.identites_joueurs.len() < n {
            self.identites_joueurs.resize(n, String::new());
        }
        let base = self
            .joueurs
            .first()
            .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
        let pos = base + DVec3::new(1.4 * id as f64, 0.0, 0.0);
        self.joueurs[id] = Joueur::nouveau(pos, self.meta.creative);
        if self.entrees_distantes.len() <= id {
            self.entrees_distantes.resize(id + 1, None);
        }
        self.entrees_distantes[id] = None;
        if self.seqs_invites.len() <= id {
            self.seqs_invites.resize(id + 1, 0);
        }
        self.seqs_invites[id] = 0;
        self.noms.resize(id + 1, String::new());
        self.noms[id] = nom.clone();
        let identite = crate::profil_joueur::identite_depuis_nom(&nom);
        self.identites_joueurs[id] = identite.clone();
        if let Some(dossier) = &self.dir {
            if let Some(profil) = crate::profil_joueur::lire_profil(dossier, &identite) {
                profil.appliquer_a(&mut self.joueurs[id]);
            }
        }
    }

    /// Sauvegarde le profil d'un joueur réseau (identité dérivée du nom).
    /// Rend `false` si l'écriture échoue (l'erreur est journalisée et annoncée).
    pub fn sauvegarder_profil_joueur(&mut self, id: usize) -> bool {
        if self.role == RoleJeu::Invite || id == 0 || id >= self.joueurs.len() || self.dir.is_none()
        {
            return true;
        }
        let Some(ident) = self.identites_joueurs.get(id).cloned() else {
            return true;
        };
        if crate::profil_joueur::normaliser_identite(&ident).is_none() {
            return true;
        }
        let nom = self
            .noms
            .get(id)
            .cloned()
            .unwrap_or_else(|| format!("Joueur {}", id + 1));
        let Some(profil) = crate::profil_joueur::ProfilJoueur::depuis_joueur(
            &ident,
            &nom,
            &self.joueurs[id],
            DVec3::from(self.meta.spawn),
        ) else {
            return true;
        };
        let Some(dossier) = self.dir.clone() else {
            return true;
        };
        match crate::profil_joueur::ecrire_profil(&dossier, &profil) {
            Ok(()) => true,
            Err(e) => {
                let msg = format!("écriture du profil de {} impossible : {e}", profil.nom);
                crate::game::journaliser(&format!("sauvegarde impossible : {msg}"));
                self.say(format!("Sauvegarde impossible : {msg}"));
                false
            }
        }
    }

    /// Écrit les profils de tous les joueurs réseau actifs ; rend les erreurs pour
    /// que `Game::save` les intègre à son bilan.
    pub fn sauvegarder_profils_reseau(&mut self) -> Vec<String> {
        if self.role == RoleJeu::Invite || self.dir.is_none() {
            return vec![];
        }
        let mut erreurs = vec![];
        let n = self.joueurs.len();
        if self.identites_joueurs.len() < n {
            self.identites_joueurs.resize(n, String::new());
        }
        for id in 1..n {
            if !self.actif(id) {
                continue;
            }
            if crate::profil_joueur::normaliser_identite(&self.identites_joueurs[id]).is_none() {
                continue;
            }
            let ident = self.identites_joueurs[id].clone();
            let nom = self
                .noms
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("Joueur {}", id + 1));
            let Some(profil) = crate::profil_joueur::ProfilJoueur::depuis_joueur(
                &ident,
                &nom,
                &self.joueurs[id],
                DVec3::from(self.meta.spawn),
            ) else {
                continue;
            };
            let Some(dossier) = self.dir.clone() else {
                break;
            };
            if let Err(e) = crate::profil_joueur::ecrire_profil(&dossier, &profil) {
                erreurs.push(format!(
                    "écriture du profil de {} impossible : {e}",
                    profil.nom
                ));
            }
        }
        erreurs
    }
    /// Centres de chargement des colonnes (lot F4) : le joueur local d'abord (centre
    /// principal, référence de `ready` et de l'écran de chargement), puis chaque autre
    /// joueur actif. Côté invité, seul le joueur local compte : son monde est régénéré
    /// autour de lui. Le nombre de centres est borné par `MAX_JOUEURS` (4) ; `World`
    /// borne aussi en défensif.
    pub fn centres_chargement(&self) -> Vec<(f32, f32)> {
        let mut v: Vec<(f32, f32)> = Vec::with_capacity(self.joueurs.len());
        if let Some(j) = self.joueurs.get(self.local) {
            v.push((j.pl.pos.x as f32, j.pl.pos.z as f32));
        }
        if self.role != RoleJeu::Invite {
            for (i, j) in self.joueurs.iter().enumerate() {
                if i != self.local && self.actif(i) && v.len() < crate::reseau::MAX_JOUEURS {
                    v.push((j.pl.pos.x as f32, j.pl.pos.z as f32));
                }
            }
        }
        v
    }
    pub fn joueur(&self, i: usize) -> &Joueur {
        &self.joueurs[i]
    }
    pub fn joueur_mut(&mut self, i: usize) -> &mut Joueur {
        &mut self.joueurs[i]
    }
}

/// Accès pratique au joueur actif : tant que le jeu est solo, `g.pl`, `g.inv`, `g.hp`…
/// désignent `joueurs[local]`. Pour un autre joueur, passer par `g.joueurs[i]`.
impl Deref for Game {
    type Target = Joueur;
    fn deref(&self) -> &Joueur {
        &self.joueurs[self.local]
    }
}
impl DerefMut for Game {
    fn deref_mut(&mut self) -> &mut Joueur {
        &mut self.joueurs[self.local]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items;
    use crate::profil_joueur::{chemin_profil, identite_depuis_nom, lire_profil, DOSSIER_JOUEURS};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COMPTEUR: AtomicU32 = AtomicU32::new(0);

    struct DossierF3(PathBuf);
    impl DossierF3 {
        fn neuf(nom: &str) -> DossierF3 {
            let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "fanal-joueur-f3-{}-{}-{nom}",
                std::process::id(),
                n
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            DossierF3(p)
        }
    }
    impl Drop for DossierF3 {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn monde(d: &DossierF3) -> (Game, PathBuf) {
        let dir = d.0.join("monde");
        std::fs::create_dir_all(&dir).unwrap();
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.5, 100.0, 8.5],
            spawn: [8.5, 100.0, 8.5],
            ..Default::default()
        };
        let mut g = Game::open(Some(dir.clone()), meta, 1);
        g.world.desactiver_maillage();
        (g, dir)
    }

    #[test]
    fn sauvegarde_solo_sans_joueurs_garde_52_cles() {
        let d = DossierF3::neuf("solo");
        let (mut g, dir) = monde(&d);
        g.pl.pos = DVec3::new(9.5, 101.0, 9.5);
        g.inv[0] = Stack::new(items::BAIES, 4);
        g.save();
        assert!(g.derniere_sauvegarde_ok, "sauvegarde solo");
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 52, "monde.json inchangé");
        assert!(
            !dir.join(DOSSIER_JOUEURS).exists(),
            "aucun dossier joueurs créé par une partie solo"
        );
    }

    #[test]
    fn invite_sauvegarde_et_recharge_par_identite() {
        let d = DossierF3::neuf("invite");
        let (mut g, dir) = monde(&d);
        g.role = RoleJeu::Hote;
        g.accueillir_joueur_reseau(1, "Alpha");
        let id = identite_depuis_nom("Alpha");
        assert_eq!(g.identites_joueurs[1], id);
        let pos = DVec3::new(31.5, 104.0, -6.25);
        let j = &mut g.joueurs[1];
        j.pl.pos = pos;
        j.pl.prev = pos;
        j.pl.yaw = 2.0;
        j.pl.pitch = -0.75;
        j.inv[2] = Stack::new(items::BAIES, 7);
        j.inv[35] = Stack::new(items::HOUILLE, 3);
        j.sel = 2;
        j.equipped = [Stack::new(items::MANTEAU_F, 1), Stack::new(items::FANAL, 1)];
        j.hp = 11.0;
        j.food = 6.0;
        j.air = 8.0;
        j.lit = false;
        j.deaths = 4;
        g.save();
        assert!(g.derniere_sauvegarde_ok, "sauvegarde avec invité");
        let f = chemin_profil(&dir, &id).unwrap();
        assert!(f.is_file(), "joueurs/<uuid>.json écrit");
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 52);
        assert!(
            v.get("joueurs").is_none(),
            "les invités restent hors de monde.json"
        );
        drop(g);

        let meta: Meta =
            serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
        let mut g2 = Game::open(Some(dir.clone()), meta, 1);
        g2.world.desactiver_maillage();
        g2.role = RoleJeu::Hote;
        g2.accueillir_joueur_reseau(1, "Alpha");
        assert_eq!(g2.noms[1], "Alpha");
        assert_eq!(g2.identites_joueurs[1], id);
        let j = &g2.joueurs[1];
        assert_eq!(j.pl.pos, pos);
        assert_eq!(j.pl.prev, pos);
        assert_eq!(j.pl.yaw, 2.0);
        assert_eq!(j.pl.pitch, -0.75);
        assert_eq!(j.inv[2], Stack::new(items::BAIES, 7));
        assert_eq!(j.inv[35], Stack::new(items::HOUILLE, 3));
        assert_eq!(j.sel, 2);
        assert_eq!(
            j.equipped,
            [Stack::new(items::MANTEAU_F, 1), Stack::new(items::FANAL, 1)]
        );
        assert_eq!(j.hp, 11.0);
        assert_eq!(j.food, 6.0);
        assert_eq!(j.air, 8.0);
        assert!(!j.lit);
        assert_eq!(j.deaths, 4);

        // le même slot réutilisé par un autre nom ne reprend pas le sac d'Alpha
        g2.retirer_joueur_reseau(1);
        g2.accueillir_joueur_reseau(1, "Beta");
        assert_ne!(g2.identites_joueurs[1], id);
        assert!(g2.joueurs[1].inv[2].empty());
        assert_eq!(g2.joueurs[1].deaths, 0);
        // puis Alpha retrouve son profil
        g2.retirer_joueur_reseau(1);
        g2.accueillir_joueur_reseau(1, "Alpha");
        assert_eq!(g2.joueurs[1].inv[2], Stack::new(items::BAIES, 7));
        assert_eq!(g2.joueurs[1].deaths, 4);
    }

    #[test]
    fn profil_sauvegarde_a_la_deconnexion_et_mort_au_spawn() {
        let d = DossierF3::neuf("deconnexion");
        let (mut g, dir) = monde(&d);
        g.role = RoleJeu::Hote;
        g.accueillir_joueur_reseau(2, "Gamma");
        let id = identite_depuis_nom("Gamma");
        let j = &mut g.joueurs[2];
        j.hp = 0.0;
        j.food = 1.0;
        j.air = 2.0;
        j.deaths = 5;
        j.pl.pos = DVec3::new(50.0, 100.0, 50.0);
        j.inv[0] = Stack::new(items::BAIES, 6);
        assert!(g.sauvegarder_profil_joueur(2));
        g.retirer_joueur_reseau(2);
        let p = lire_profil(&dir, &id).expect("profil écrit");
        assert_eq!(p.hp, 20.0, "joueur mort relevé avec sa santé pleine");
        assert_eq!(p.food, 20.0);
        assert_eq!(p.air, 12.0);
        assert_eq!(p.deaths, 5, "compteur de morts conservé");
        assert_eq!(p.pos, [8.5, 100.0, 8.5], "retour au point de spawn");
        assert_eq!(p.inv[0], Stack::new(items::BAIES, 6));
    }

    #[test]
    fn echec_ecriture_profil_marque_sauvegarde_en_echec() {
        let d = DossierF3::neuf("echec");
        let (mut g, dir) = monde(&d);
        g.role = RoleJeu::Hote;
        g.accueillir_joueur_reseau(1, "Echec");
        // un fichier ordinaire à la place du dossier empêche l'écriture du profil
        std::fs::write(dir.join(DOSSIER_JOUEURS), b"obstacle").unwrap();
        g.save();
        assert!(!g.derniere_sauvegarde_ok);
        assert!(dir.join("monde.json").is_file(), "le monde reste écrit");
        assert!(
            g.toast.iter().any(|(t, _)| t.contains("profil")),
            "erreur annoncée : {:?}",
            g.toast
        );
    }
}
