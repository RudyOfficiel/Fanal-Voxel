//! Session hôte : orchestration de l'hôte, partagée par le client graphique et le serveur dédié.
//!
//! Extraite de `App` (lot P3). Elle regroupe :
//! - le démarrage de l'hôte réseau et la configuration de la partie (`RoleJeu::Hote`,
//!   PVP, journal des blocs, noms) ;
//! - le traitement des événements réseau (accueil `Bienvenue`, entrées, états locaux,
//!   déconnexions, UPnP) ;
//! - l'avancement d'un tick d'hôte (`update_hote`), l'envoi du journal de blocs, la
//!   signature des néfs et l'instantané toutes les 33 ms ;
//! - la sauvegarde et l'arrêt propre.
//!
//! La simulation reste entièrement dans `Game` / `World` ; ce module n'appelle ni
//! `Renderer`, ni `App`, ni l'audio et ne dépend d'aucun type winit : l'entrée locale
//! est une `EntreeSimulation` neutre (lot P3.1-A), optionnelle pour l'hôte ; le serveur
//! dédié passe toujours `None`. Le monde est fourni par l'appelant (`App::game` côté
//! client, `Serveur::game` côté serveur), donc aucune logique n'est dupliquée entre les deux.
use crate::entree_simulation::EntreeSimulation;
use crate::game::Game;
use crate::nef::NefS;
use crate::reseau::{
    BlocReseau, EntreeJoueur, EvtHote, Hote, MessageHote, MessageInvite, RoleJeu, VERSION_PROTOCOLE,
};
use rustc_hash::FxHashSet;

/// Cadence d'envoi des instantanés de l'hôte, en secondes (identique à l'application).
pub const PERIODE_INSTANTANE: f32 = 0.033;

/// Session de l'hôte : serveur réseau, entrées reçues des invités et état d'envoi.
///
/// `Deref<Target = Hote>` conserve l'accès aux champs publics de l'hôte (`port`,
/// `adresse`, `joueurs`, `evts`, `stats`, `envoyer`…) pour le client et les tests.
pub struct SessionHote {
    pub hote: Hote,
    /// entrées reçues des invités, à transmettre au prochain pas de l'hôte
    entrees: Vec<(usize, EntreeJoueur)>,
    /// signature de la géométrie des néfs déjà envoyée
    nefs_envoyees: Vec<u8>,
    /// temps écoulé depuis le dernier envoi d'un instantané
    net_t: f32,
    /// adresse publique connue après UPnP (affichée par l'application et dans la pause)
    pub adresse_publique: Option<String>,
    /// journal d'événements pour le serveur dédié (connexions, déconnexions, UPnP)
    pub journal: Vec<String>,
    /// colonnes modifiées déjà envoyées à chaque invité (lot F5), par numéro de joueur
    colonnes_synchronisees: Vec<FxHashSet<(i32, i32)>>,
}

impl std::ops::Deref for SessionHote {
    type Target = Hote;
    fn deref(&self) -> &Hote {
        &self.hote
    }
}

impl SessionHote {
    /// Démarre l'hôte sur `port` (0 = port libre), avec l'ouverture UPnP.
    pub fn demarrer(g: &mut Game, port: u16, nom: &str, pvp: bool) -> Result<SessionHote, String> {
        SessionHote::demarrer_avec(g, port, nom, pvp, true)
    }

    /// Démarre l'hôte ; `avec_upnp` faux n'ouvre pas le port sur la box (serveur dédié).
    pub fn demarrer_avec(
        g: &mut Game,
        port: u16,
        nom: &str,
        pvp: bool,
        avec_upnp: bool,
    ) -> Result<SessionHote, String> {
        let h = Hote::demarrer_avec(port, nom, avec_upnp)?;
        let adresse = h.adresse.clone();
        g.role = RoleJeu::Hote;
        // l'option PVP choisie s'applique au monde hébergé
        g.meta.pvp = pvp;
        g.noms.resize(g.joueurs.len().max(1), String::new());
        if g.noms[0].is_empty() {
            g.noms[0] = "Joueur 1".into();
        }
        g.world.journaliser = true;
        g.world.journal.clear();
        g.absents.resize(g.joueurs.len(), false);
        g.entrees_distantes.clear();
        g.entrees_distantes.resize(g.joueurs.len(), None);
        g.identites_joueurs
            .resize(g.joueurs.len().max(1), String::new());
        g.say(format!("Serveur local : {adresse}"));
        Ok(SessionHote {
            hote: h,
            entrees: vec![],
            nefs_envoyees: vec![],
            net_t: 0.0,
            adresse_publique: None,
            journal: vec![],
            colonnes_synchronisees: vec![],
        })
    }

    /// Traite les événements du réseau sans bloquer : accueil des invités (`Bienvenue`
    /// avec `Meta`, blocs modifiés et néfs), entrées, états locaux, déconnexions, UPnP.
    pub fn evenements(&mut self, g: &mut Game) {
        // résultat de l'ouverture automatique du port sur la box
        let recu = self.hote.upnp.as_ref().and_then(|rx| rx.try_recv().ok());
        if recu.is_some() {
            self.hote.upnp = None;
        }
        if let Some(r) = recu {
            let port = self.hote.port;
            if let Some(ip) = &r.ip_publique {
                self.adresse_publique = Some(format!("{ip}:{port}"));
            }
            let msg = match (&r.ip_publique, r.port_ouvert) {
                (Some(ip), true) => format!("Ouvert sur Internet : {ip}:{port} (UPnP)."),
                (Some(ip), false) => format!(
                    "IP publique : {ip}:{port} — ouvrez le port {port} TCP et UDP sur la box (UPnP indisponible)."
                ),
                (None, _) => format!(
                    "Internet : ouvrez le port {port} TCP et UDP sur la box (UPnP indisponible)."
                ),
            };
            g.say_duree(msg.clone(), 12.0);
            self.journal.push(format!("UPnP : {msg}"));
        }
        while let Ok(evt) = self.hote.evts.try_recv() {
            match evt {
                EvtHote::Connexion { id, nom } => {
                    if g.role != RoleJeu::Hote {
                        continue;
                    }
                    // lot F6 : une entrée en attente de l'ancien occupant du même numéro
                    // ne doit jamais s'appliquer au nouveau venu
                    self.entrees.retain(|(j, _)| *j != id as usize);
                    // identité dérivée du nom et profil `joueurs/<uuid>.json` chargé ici
                    g.accueillir_joueur_reseau(id as usize, &nom);
                    let mut meta = g.meta.clone();
                    meta.fresh = false;
                    // lot F5 : blocs modifiés de la zone de l'invité déjà chargée sur
                    // l'hôte ; ceux des colonnes chargées plus tard partent par
                    // `synchroniser_colonnes` (mêmes messages `Bloc`/`Blocs`).
                    let idx = id as usize;
                    let pos = g.joueurs[idx].pl.pos;
                    let rayon = g.world.radius;
                    let colonnes = g.colonnes_modifiees_autour(pos, rayon);
                    if self.colonnes_synchronisees.len() <= idx {
                        self.colonnes_synchronisees
                            .resize_with(idx + 1, FxHashSet::default);
                    }
                    self.colonnes_synchronisees[idx].clear();
                    let mut modifs = vec![];
                    for (k, mut v) in colonnes {
                        self.colonnes_synchronisees[idx].insert(k);
                        modifs.append(&mut v);
                    }
                    let msg = MessageHote::Bienvenue {
                        id,
                        meta: Box::new(meta),
                        modifs,
                        temps: g.time,
                        proto: VERSION_PROTOCOLE,
                    };
                    self.hote.envoyer(Some(id), &msg);
                    let nefs: Vec<NefS> = g.nefs.iter().map(|n| n.store()).collect();
                    self.hote.envoyer(Some(id), &MessageHote::Nefs { nefs });
                    if !self.hote.joueurs.iter().any(|(j, _)| *j == id) {
                        self.hote.joueurs.push((id, nom.clone()));
                    }
                    let ligne = format!("{nom} rejoint la partie.");
                    g.say(ligne.clone());
                    self.journal.push(format!("{ligne} (joueur {id})"));
                }
                EvtHote::Entree { id, entree } => {
                    // lot F6 : une entrée d'un joueur absent ou déconnecté est ignorée
                    if g.role != RoleJeu::Hote || !g.actif(id as usize) {
                        continue;
                    }
                    if let Some((_, last)) =
                        self.entrees.iter_mut().find(|(j, _)| *j == id as usize)
                    {
                        last.fusionner(&entree);
                    } else {
                        self.entrees.push((id as usize, entree));
                    }
                }
                EvtHote::Message { id, msg } => {
                    if g.role == RoleJeu::Hote {
                        match msg {
                            MessageInvite::EtatLocal(etat) => {
                                g.appliquer_etat_local(id as usize, &etat);
                            }
                            // les entrées de repli TCP arrivent déjà par EvtHote::Entree
                            MessageInvite::Entree(_) => {}
                        }
                    }
                }
                EvtHote::Deconnexion { id, nom } => {
                    self.hote.joueurs.retain(|(j, _)| *j != id);
                    // lot F6 : oublie les entrées en attente du joueur déconnecté
                    self.entrees.retain(|(j, _)| *j != id as usize);
                    if let Some(s) = self.colonnes_synchronisees.get_mut(id as usize) {
                        s.clear();
                    }
                    if g.role == RoleJeu::Hote {
                        // le profil est écrit avant de marquer le slot absent
                        g.sauvegarder_profil_joueur(id as usize);
                    }
                    g.retirer_joueur_reseau(id as usize);
                    if g.role == RoleJeu::Hote {
                        let ligne = format!("{nom} a quitté la partie.");
                        g.say(ligne.clone());
                        self.journal.push(format!("{ligne} (joueur {id})"));
                    }
                }
            }
        }
    }

    /// Un tick de l'hôte : pas fixe (`update_hote`), journal des blocs, néfs, puis
    /// instantané toutes les 33 ms.
    ///
    /// `dt_sim` est le temps de simulation transmis à `update_hote` (0 quand le client
    /// est en pause ; `DT` sur le serveur). `dt_reseau` est le temps réel écoulé depuis
    /// l'appel précédent : il cadence les instantanés, même en pause (comme avant P3).
    pub fn tick(
        &mut self,
        g: &mut Game,
        inp: Option<&EntreeSimulation>,
        dt_sim: f32,
        dt_reseau: f32,
        sens: f32,
    ) {
        let entrees = std::mem::take(&mut self.entrees);
        g.update_hote(inp, dt_sim, sens, &entrees);
        let blocs: Vec<BlocReseau> = g
            .world
            .journal
            .drain(..)
            .map(|(x, y, z, s)| BlocReseau { x, y, z, s })
            .collect();
        if !blocs.is_empty() {
            if blocs.len() == 1 {
                self.hote.envoyer(None, &MessageHote::Bloc(blocs[0]));
            } else {
                self.hote.envoyer(None, &MessageHote::Blocs { blocs });
            }
        }
        // géométrie des néfs : renvoyée en TCP seulement quand elle change
        let nefs: Vec<NefS> = g.nefs.iter().map(|n| n.store()).collect();
        let signature = serde_json::to_vec(
            &nefs
                .iter()
                .map(|s| {
                    let mut c = s.clone();
                    c.pos = [0.0; 3];
                    c
                })
                .collect::<Vec<_>>(),
        )
        .unwrap_or_default();
        if signature != self.nefs_envoyees {
            self.nefs_envoyees = signature;
            self.hote.envoyer(None, &MessageHote::Nefs { nefs });
        }
        // lot F5 : colonnes modifiées chargées autour des invités depuis le dernier
        // tick (zones distantes ou déplacement) -> messages fiables `Bloc`/`Blocs`.
        self.synchroniser_colonnes(g);
        self.net_t += dt_reseau;
        if self.net_t >= PERIODE_INSTANTANE {
            self.net_t = 0.0;
            let ids: Vec<usize> = self
                .hote
                .joueurs
                .iter()
                .map(|(id, _)| *id as usize)
                .collect();
            if ids.is_empty() {
                self.hote.envoyer_etat(&g.etat_reseau());
            } else {
                // un instantané filtré par invité, même tick et même format JSON
                self.hote.envoyer_etats_pour(&g.etats_reseau_pour(&ids));
            }
        }
    }

    /// Envoie à chaque invité les blocs des colonnes modifiées chargées autour de lui
    /// qui ne lui ont pas encore été envoyées (lot F5). Les blocs déjà connus de
    /// l'hôte à l'accueil sont partis dans `Bienvenue.modifs` ; ce complément couvre
    /// une zone lointaine chargée après l'arrivée ou un déplacement du joueur.
    fn synchroniser_colonnes(&mut self, g: &Game) {
        let ids: Vec<u8> = self.hote.joueurs.iter().map(|(id, _)| *id).collect();
        for id in ids {
            let i = id as usize;
            if i == 0 || !g.actif(i) {
                continue;
            }
            let pos = g.joueurs[i].pl.pos;
            let colonnes = g.colonnes_modifiees_autour(pos, g.world.radius);
            if colonnes.is_empty() {
                continue;
            }
            if self.colonnes_synchronisees.len() <= i {
                self.colonnes_synchronisees
                    .resize_with(i + 1, FxHashSet::default);
            }
            let mut blocs = vec![];
            for (k, mut v) in colonnes {
                if self.colonnes_synchronisees[i].insert(k) {
                    blocs.append(&mut v);
                }
            }
            if blocs.is_empty() {
                continue;
            }
            if blocs.len() == 1 {
                self.hote.envoyer(Some(id), &MessageHote::Bloc(blocs[0]));
            } else {
                self.hote.envoyer(Some(id), &MessageHote::Blocs { blocs });
            }
        }
    }

    /// Sauvegarde le monde de l'hôte (`Game::save`).
    pub fn sauvegarder(&mut self, g: &mut Game) {
        g.save();
    }

    /// Arrêt propre : sauvegarde le monde, arrête l'hôte (les invités reçoivent `Ferme`)
    /// et laisse un court instant au fil réseau pour envoyer ce message.
    pub fn arreter(mut self, g: &mut Game) {
        self.sauvegarder(g);
        drop(self);
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Meta;
    use crate::player::DT;

    #[test]
    fn session_hote_demarre_et_configure_le_monde() {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 2);
        g.world.desactiver_maillage();
        let s = SessionHote::demarrer_avec(&mut g, 0, "Essai P3", true, false).expect("hôte");
        assert!(s.port > 0, "port éphémère attribué");
        assert_eq!(g.role, RoleJeu::Hote);
        assert!(g.meta.pvp, "PVP appliqué au monde hébergé");
        assert!(g.world.journaliser, "journal des blocs actif chez l'hôte");
        assert_eq!(g.noms[0], "Joueur 1");
        assert!(
            g.toast.iter().any(|(t, _)| t.contains("Serveur local")),
            "adresse annoncée : {:?}",
            g.toast
        );
        drop(s); // arrête le fil réseau de l'hôte
    }

    fn monde_pret() -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 1);
        g.world.desactiver_maillage();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !g.world.loaded(8, 8) && std::time::Instant::now() < fin {
            g.world.stream(8.5, 8.5);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(g.world.loaded(8, 8), "colonne du joueur non chargée");
        // test déterministe : ne dépend pas du chargement complet du rayon
        g.ready = true;
        // joueur en vol stationnaire loin du sol : aucun obstacle ne fausse les tests
        g.pl.pos = glam::DVec3::new(8.5, 150.0, 8.5);
        g.pl.prev = g.pl.pos;
        g.pl.vel = glam::Vec3::ZERO;
        g.pl.fly = true;
        g.pl.can_fly = true;
        g
    }

    #[test]
    fn session_hote_tick_sans_entree_locale_et_en_pause() {
        let mut g = monde_pret();
        let mut s = SessionHote::demarrer_avec(&mut g, 0, "Essai P3.1", true, false).expect("hôte");
        g.stats.reinitialiser();
        let p0 = g.pl.pos;
        for _ in 0..4 {
            s.tick(&mut g, None, DT, DT, 1.0);
        }
        let r = g.stats.resume();
        assert_eq!(
            r.etat_nb, 1,
            "un instantané après 4 ticks de 1/120 s (0,033 s)"
        );
        assert_eq!(r.ticks, 4, "ticks d'hôte comptés");
        assert!(
            (g.pl.pos - p0).length() < 1e-9,
            "sans entrée locale, le joueur ne bouge pas"
        );
        // pause : dt_sim nul, dt_reseau continue → aucun pas, mais instantané
        g.stats.reinitialiser();
        for _ in 0..4 {
            s.tick(&mut g, None, 0.0, DT, 1.0);
        }
        let r = g.stats.resume();
        assert_eq!(
            r.etat_nb, 1,
            "les instantanés continuent quand dt_sim vaut 0"
        );
        assert_eq!(r.pas_nb, 0, "aucun pas de simulation en pause");
    }

    #[test]
    fn session_accueille_et_sauvegarde_le_profil_d_un_invite() {
        let dir = std::env::temp_dir().join(format!(
            "fanal-session-f3-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let _ = std::fs::remove_dir_all(&dir);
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
        let mut s = SessionHote::demarrer_avec(&mut g, 0, "Essai F3", false, false).expect("hôte");
        let port = s.hote.port;
        let inv = crate::reseau::Invite::connecter(&format!("127.0.0.1:{port}"), "Alpha")
            .expect("invité");
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < fin
            && (g.joueurs.len() < 2 || g.noms.get(1).map(String::as_str) != Some("Alpha"))
        {
            s.evenements(&mut g);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(g.noms[1], "Alpha");
        let id = crate::profil_joueur::identite_depuis_nom("Alpha");
        assert_eq!(g.identites_joueurs[1], id);
        g.joueurs[1].pl.pos = glam::DVec3::new(14.5, 101.0, 14.5);
        g.joueurs[1].inv[0] = crate::items::Stack::new(crate::items::BAIES, 5);
        g.joueurs[1].hp = 9.0;
        g.joueurs[1].deaths = 2;
        drop(inv);
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < fin && g.absents.get(1).copied() != Some(true) {
            s.evenements(&mut g);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(g.absents[1], "déconnexion traitée");
        let p =
            crate::profil_joueur::lire_profil(&dir, &id).expect("profil écrit à la déconnexion");
        assert_eq!(p.hp, 9.0);
        assert_eq!(p.deaths, 2);
        assert_eq!(p.inv[0], crate::items::Stack::new(crate::items::BAIES, 5));
        assert_eq!(p.pos, [14.5, 101.0, 14.5]);
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_hote_tick_avec_entree_locale_deplace_l_hote() {
        let mut g = monde_pret();
        let mut s = SessionHote::demarrer_avec(&mut g, 0, "Essai P3.1", true, false).expect("hôte");
        let p0 = g.pl.pos;
        let cmd = EntreeSimulation {
            avant: 1,
            ..Default::default()
        };
        for _ in 0..60 {
            s.tick(&mut g, Some(&cmd), DT, DT, 1.0);
        }
        let d = ((g.pl.pos.x - p0.x).powi(2) + (g.pl.pos.z - p0.z).powi(2)).sqrt();
        assert!(
            d > 0.3,
            "l'hôte avance avec son entrée locale : {d:.3} bloc(s)"
        );
    }
}
