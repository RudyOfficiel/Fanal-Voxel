//! Statistiques légères pour le multijoueur et la simulation (lot P2).
//!
//! - `StatsReseau` : compteurs atomiques partagés entre un fil réseau (`serveur`, `client`)
//!   et l'application, sans verrou.
//! - `StatsSim` et `ResumeSim` : définis par `fanal_core::stats_simulation` et
//!   réexportés ici pour conserver les anciens chemins (`crate::stats::StatsSim`).
//!
//! Aucun de ces compteurs ne change le comportement du jeu ni du protocole.
//! Les tailles et durées réseau sont mesurées avec l'horloge monotone `Instant`.
use std::sync::atomic::{AtomicU64, Ordering};

const ORDRE: Ordering = Ordering::Relaxed;
/// Statistiques de simulation (définies par `fanal_core::stats_simulation`).
pub use fanal_core::stats_simulation::{ResumeSim, StatsSim};
/// Pourquoi un instantané reçu n'a pas été appliqué (défini par `fanal-protocol`).
pub use fanal_protocol::InstantaneIgnore;

/// Compteurs réseau d'un poste (hôte ou invité). Tous les champs sont atomiques.
pub struct StatsReseau {
    tcp_envoyes: AtomicU64,
    tcp_recus: AtomicU64,
    udp_envoyes: AtomicU64,
    udp_recus: AtomicU64,
    msg_envoyes: AtomicU64,
    msg_recus: AtomicU64,
    inst_acceptes: AtomicU64,
    inst_obsoletes: AtomicU64,
    inst_doublons: AtomicU64,
    inst_octets: AtomicU64,
    inst_octets_min: AtomicU64,
    inst_octets_max: AtomicU64,
    serie_nb: AtomicU64,
    serie_ns: AtomicU64,
    serie_ns_max: AtomicU64,
    deser_nb: AtomicU64,
    deser_ns: AtomicU64,
    deser_ns_max: AtomicU64,
    replis_tcp: AtomicU64,
    etats_tcp_lourds: AtomicU64,
    joueurs: AtomicU64,
}

impl Default for StatsReseau {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsReseau {
    pub fn new() -> StatsReseau {
        StatsReseau {
            tcp_envoyes: AtomicU64::new(0),
            tcp_recus: AtomicU64::new(0),
            udp_envoyes: AtomicU64::new(0),
            udp_recus: AtomicU64::new(0),
            msg_envoyes: AtomicU64::new(0),
            msg_recus: AtomicU64::new(0),
            inst_acceptes: AtomicU64::new(0),
            inst_obsoletes: AtomicU64::new(0),
            inst_doublons: AtomicU64::new(0),
            inst_octets: AtomicU64::new(0),
            inst_octets_min: AtomicU64::new(u64::MAX),
            inst_octets_max: AtomicU64::new(0),
            serie_nb: AtomicU64::new(0),
            serie_ns: AtomicU64::new(0),
            serie_ns_max: AtomicU64::new(0),
            deser_nb: AtomicU64::new(0),
            deser_ns: AtomicU64::new(0),
            deser_ns_max: AtomicU64::new(0),
            replis_tcp: AtomicU64::new(0),
            etats_tcp_lourds: AtomicU64::new(0),
            joueurs: AtomicU64::new(0),
        }
    }

    /// Octets écrits sur une socket TCP (préfixe de longueur compris).
    pub fn tcp_envoye(&self, octets: usize) {
        self.tcp_envoyes.fetch_add(octets as u64, ORDRE);
    }
    /// Octets lus sur une socket TCP.
    pub fn tcp_recu(&self, octets: usize) {
        self.tcp_recus.fetch_add(octets as u64, ORDRE);
    }
    /// Octets envoyés dans un datagramme UDP.
    pub fn udp_envoye(&self, octets: usize) {
        self.udp_envoyes.fetch_add(octets as u64, ORDRE);
    }
    /// Octets reçus dans un datagramme UDP.
    pub fn udp_recu(&self, octets: usize) {
        self.udp_recus.fetch_add(octets as u64, ORDRE);
    }
    /// Message applicatif émis (trame TCP mise en file ou datagramme UDP envoyé).
    pub fn message_envoye(&self) {
        self.msg_envoyes.fetch_add(1, ORDRE);
    }
    /// Message applicatif reçu (trame TCP extraite ou datagramme UDP décodé).
    pub fn message_recu(&self) {
        self.msg_recus.fetch_add(1, ORDRE);
    }
    /// Instantané accepté : octets JSON et durée de désérialisation en nanosecondes.
    pub fn instantane_accepte(&self, octets: usize, deser_ns: u64) {
        let o = octets as u64;
        self.inst_acceptes.fetch_add(1, ORDRE);
        self.inst_octets.fetch_add(o, ORDRE);
        self.inst_octets_min.fetch_min(o, ORDRE);
        self.inst_octets_max.fetch_max(o, ORDRE);
        self.deser_nb.fetch_add(1, ORDRE);
        self.deser_ns.fetch_add(deser_ns, ORDRE);
        self.deser_ns_max.fetch_max(deser_ns, ORDRE);
    }
    /// Instantané ignoré (obsolète ou doublon).
    pub fn instantane_ignore(&self, genre: InstantaneIgnore) {
        match genre {
            InstantaneIgnore::Obsolete => self.inst_obsoletes.fetch_add(1, ORDRE),
            InstantaneIgnore::Doublon => self.inst_doublons.fetch_add(1, ORDRE),
        };
    }
    /// Sérialisation d'un instantané par l'hôte (durée en nanosecondes).
    pub fn serie(&self, ns: u64) {
        self.serie_nb.fetch_add(1, ORDRE);
        self.serie_ns.fetch_add(ns, ORDRE);
        self.serie_ns_max.fetch_max(ns, ORDRE);
    }
    /// Un invité passe du chemin UDP au repli TCP (entrée reçue par TCP).
    pub fn repli_tcp(&self) {
        self.replis_tcp.fetch_add(1, ORDRE);
    }
    /// Instantané envoyé par TCP parce que supérieur à 60 000 octets.
    pub fn etat_tcp_lourd(&self) {
        self.etats_tcp_lourds.fetch_add(1, ORDRE);
    }
    /// Un joueur de plus est connecté à l'hôte.
    pub fn joueur_ajoute(&self) {
        self.joueurs.fetch_add(1, ORDRE);
    }
    /// Un joueur connecté s'est déconnecté.
    pub fn joueur_retire(&self) {
        self.joueurs.fetch_sub(1, ORDRE);
    }
    /// Valeurs cohérentes pour un rapport ou un test.
    pub fn resume(&self) -> ResumeReseau {
        let acceptes = self.inst_acceptes.load(ORDRE);
        let serie_nb = self.serie_nb.load(ORDRE);
        let deser_nb = self.deser_nb.load(ORDRE);
        ResumeReseau {
            tcp_envoyes: self.tcp_envoyes.load(ORDRE),
            tcp_recus: self.tcp_recus.load(ORDRE),
            udp_envoyes: self.udp_envoyes.load(ORDRE),
            udp_recus: self.udp_recus.load(ORDRE),
            msg_envoyes: self.msg_envoyes.load(ORDRE),
            msg_recus: self.msg_recus.load(ORDRE),
            inst_acceptes: acceptes,
            inst_obsoletes: self.inst_obsoletes.load(ORDRE),
            inst_doublons: self.inst_doublons.load(ORDRE),
            inst_octets_min: if acceptes == 0 {
                0
            } else {
                self.inst_octets_min.load(ORDRE)
            },
            inst_octets_max: self.inst_octets_max.load(ORDRE),
            inst_octets_moyen: if acceptes == 0 {
                0.0
            } else {
                self.inst_octets.load(ORDRE) as f64 / acceptes as f64
            },
            serie_nb,
            serie_ns_max: self.serie_ns_max.load(ORDRE),
            serie_ns_moyen: if serie_nb == 0 {
                0.0
            } else {
                self.serie_ns.load(ORDRE) as f64 / serie_nb as f64
            },
            deser_nb,
            deser_ns_max: self.deser_ns_max.load(ORDRE),
            deser_ns_moyen: if deser_nb == 0 {
                0.0
            } else {
                self.deser_ns.load(ORDRE) as f64 / deser_nb as f64
            },
            replis_tcp: self.replis_tcp.load(ORDRE),
            etats_tcp_lourds: self.etats_tcp_lourds.load(ORDRE),
            joueurs_connectes: self.joueurs.load(ORDRE),
        }
    }
}

/// Valeurs figées des compteurs réseau, pour l'affichage et les tests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResumeReseau {
    pub tcp_envoyes: u64,
    pub tcp_recus: u64,
    pub udp_envoyes: u64,
    pub udp_recus: u64,
    pub msg_envoyes: u64,
    pub msg_recus: u64,
    pub inst_acceptes: u64,
    pub inst_obsoletes: u64,
    pub inst_doublons: u64,
    pub inst_octets_min: u64,
    pub inst_octets_max: u64,
    pub inst_octets_moyen: f64,
    pub serie_nb: u64,
    pub serie_ns_moyen: f64,
    pub serie_ns_max: u64,
    pub deser_nb: u64,
    pub deser_ns_moyen: f64,
    pub deser_ns_max: u64,
    pub replis_tcp: u64,
    pub etats_tcp_lourds: u64,
    pub joueurs_connectes: u64,
}

impl ResumeReseau {
    /// Octets TCP et UDP confondus, envoyés et reçus.
    pub fn octets_envoyes(&self) -> u64 {
        self.tcp_envoyes + self.udp_envoyes
    }
    pub fn octets_recus(&self) -> u64 {
        self.tcp_recus + self.udp_recus
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_reseau_cumule_octets_tailles_et_durees() {
        let s = StatsReseau::new();
        let vide = s.resume();
        assert_eq!(vide.inst_octets_min, 0, "aucun instantané : minimum à zéro");
        assert_eq!(vide.inst_octets_moyen, 0.0);
        s.tcp_envoye(100);
        s.tcp_recu(40);
        s.tcp_recu(10);
        s.udp_envoye(200);
        s.udp_recu(300);
        s.message_envoye();
        s.message_envoye();
        s.message_recu();
        s.instantane_accepte(1000, 500);
        s.instantane_accepte(3000, 1500);
        s.instantane_ignore(InstantaneIgnore::Obsolete);
        s.instantane_ignore(InstantaneIgnore::Doublon);
        s.instantane_ignore(InstantaneIgnore::Doublon);
        s.serie(400);
        s.serie(800);
        s.repli_tcp();
        s.etat_tcp_lourd();
        s.joueur_ajoute();
        s.joueur_ajoute();
        s.joueur_retire();
        let r = s.resume();
        assert_eq!((r.tcp_envoyes, r.tcp_recus), (100, 50));
        assert_eq!((r.udp_envoyes, r.udp_recus), (200, 300));
        assert_eq!(r.octets_envoyes(), 300);
        assert_eq!(r.octets_recus(), 350);
        assert_eq!((r.msg_envoyes, r.msg_recus), (2, 1));
        assert_eq!(
            (r.inst_acceptes, r.inst_obsoletes, r.inst_doublons),
            (2, 1, 2)
        );
        assert_eq!(r.inst_octets_min, 1000);
        assert_eq!(r.inst_octets_max, 3000);
        assert_eq!(r.inst_octets_moyen, 2000.0);
        assert_eq!(r.serie_nb, 2);
        assert_eq!(r.serie_ns_moyen, 600.0);
        assert_eq!(r.serie_ns_max, 800);
        assert_eq!(r.deser_nb, 2);
        assert_eq!(r.deser_ns_moyen, 1000.0);
        assert_eq!(r.deser_ns_max, 1500);
        assert_eq!((r.replis_tcp, r.etats_tcp_lourds), (1, 1));
        assert_eq!(r.joueurs_connectes, 1);
    }

    #[test]
    fn stats_sim_compatibles_avec_fanal_core() {
        fn resume_core(
            s: &fanal_core::stats_simulation::StatsSim,
        ) -> fanal_core::stats_simulation::ResumeSim {
            s.resume()
        }
        let mut direct: StatsSim = fanal_core::stats_simulation::StatsSim::new();
        let _: &crate::stats::StatsSim = &direct;
        let _: &fanal_core::stats_simulation::StatsSim = &direct;
        direct.reinitialiser();
        let r: ResumeSim = fanal_core::stats_simulation::ResumeSim::default();
        let _: &crate::stats::ResumeSim = &r;
        let _: &fanal_core::stats_simulation::ResumeSim = &r;
        assert_eq!(resume_core(&direct), r);
        let ancien: crate::stats::StatsSim = crate::stats::StatsSim::default();
        let _: &fanal_core::stats_simulation::StatsSim = &ancien;
        assert_eq!(ancien.resume(), crate::stats::ResumeSim::default());
    }
}
