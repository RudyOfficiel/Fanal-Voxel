//! Statistiques légères pour le multijoueur et la simulation (lot P2).
//!
//! - `StatsReseau` : compteurs atomiques partagés entre un fil réseau (`serveur`, `client`)
//!   et l'application, sans verrou.
//! - `StatsSim` : durées et relevés de la boucle de simulation, avec un tampon
//!   d'échantillons préalloué (aucune allocation dans les chemins critiques).
//!
//! Aucun de ces compteurs ne change le comportement du jeu ni du protocole.
//! Les tailles et durées réseau sont mesurées avec l'horloge monotone `Instant`.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const ORDRE: Ordering = Ordering::Relaxed;
/// Nombre d'échantillons de durée de tick conservés pour P50, P95 et P99.
const CAP_ECHANTILLONS: usize = 4096;
/// En dessous de ce nombre de mesures, les percentiles ne sont pas calculés.
const MIN_POURCENTILES: usize = 100;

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

/// Compteur de durées en nanosecondes : nombre, total, minimum et maximum.
#[derive(Clone, Debug)]
struct Duree {
    nb: u64,
    total_ns: u64,
    min_ns: u64,
    max_ns: u64,
}

impl Duree {
    fn neuve() -> Duree {
        Duree {
            nb: 0,
            total_ns: 0,
            min_ns: u64::MAX,
            max_ns: 0,
        }
    }
    fn ajouter(&mut self, ns: u64) {
        self.nb += 1;
        self.total_ns += ns;
        self.min_ns = self.min_ns.min(ns);
        self.max_ns = self.max_ns.max(ns);
    }
    fn moyenne_ns(&self) -> f64 {
        if self.nb == 0 {
            0.0
        } else {
            self.total_ns as f64 / self.nb as f64
        }
    }
    fn min_ns(&self) -> u64 {
        if self.nb == 0 {
            0
        } else {
            self.min_ns
        }
    }
}

/// Échantillons de durée (microsecondes) : anneau de taille fixe, préalloué.
struct Echantillons {
    v: Vec<u32>,
    pos: usize,
}

impl Echantillons {
    fn neuve() -> Echantillons {
        Echantillons {
            v: Vec::with_capacity(CAP_ECHANTILLONS),
            pos: 0,
        }
    }
    fn ajouter(&mut self, us: u32) {
        if self.v.len() < CAP_ECHANTILLONS {
            self.v.push(us);
        } else {
            self.v[self.pos] = us;
            self.pos = (self.pos + 1) % CAP_ECHANTILLONS;
        }
    }
    /// Percentile par rang le plus proche (`q` entre 0 et 1), `None` sous 100 mesures.
    fn percentile(&self, q: f64) -> Option<u32> {
        if self.v.len() < MIN_POURCENTILES {
            return None;
        }
        let mut tri = self.v.clone();
        tri.sort_unstable();
        let rang = ((tri.len() as f64 * q).ceil() as usize)
            .saturating_sub(1)
            .min(tri.len() - 1);
        Some(tri[rang])
    }
    fn vider(&mut self) {
        self.v.clear();
        self.pos = 0;
    }
}

fn en_us(ns: u64) -> u32 {
    (ns / 1000).min(u32::MAX as u64) as u32
}

/// Statistiques de la boucle de simulation, portées par `Game`.
pub struct StatsSim {
    tick: Duree,
    tick_ech: Echantillons,
    pas: Duree,
    etat: Duree,
    sauvegarde: Duree,
    premier_tick: Option<Instant>,
    dernier_tick: Option<Instant>,
    entites: u64,
    joueurs: u64,
    chunks: u64,
    blocs_journal: u64,
}

impl Default for StatsSim {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsSim {
    pub fn new() -> StatsSim {
        StatsSim {
            tick: Duree::neuve(),
            tick_ech: Echantillons::neuve(),
            pas: Duree::neuve(),
            etat: Duree::neuve(),
            sauvegarde: Duree::neuve(),
            premier_tick: None,
            dernier_tick: None,
            entites: 0,
            joueurs: 0,
            chunks: 0,
            blocs_journal: 0,
        }
    }

    fn noter_tick(&mut self, ns: u64, fin: Instant) {
        self.tick.ajouter(ns);
        self.tick_ech.ajouter(en_us(ns));
        if self.premier_tick.is_none() {
            self.premier_tick = Some(fin);
        }
        self.dernier_tick = Some(fin);
    }

    /// Enregistre un tick de haut niveau (`update_hote` chez l'hôte, `update` en solo).
    pub fn enregistrer_tick(
        &mut self,
        debut: Instant,
        entites: usize,
        joueurs: usize,
        chunks: usize,
        blocs_journal: usize,
    ) {
        let fin = Instant::now();
        let ns = fin.duration_since(debut).as_nanos() as u64;
        self.noter_tick(ns, fin);
        self.entites = entites as u64;
        self.joueurs = joueurs as u64;
        self.chunks = chunks as u64;
        self.blocs_journal = blocs_journal as u64;
    }

    /// Enregistre un appel de `Game::update` (pas fixe 1/120 s, ou image en solo).
    pub fn enregistrer_pas(&mut self, debut: Instant) {
        let ns = debut.elapsed().as_nanos() as u64;
        self.pas.ajouter(ns);
    }

    /// Enregistre la construction d'un instantané (`Game::etat_reseau`).
    pub fn enregistrer_etat(&mut self, debut: Instant) {
        self.etat.ajouter(debut.elapsed().as_nanos() as u64);
    }

    /// Enregistre une sauvegarde (`Game::save`).
    pub fn enregistrer_sauvegarde(&mut self, debut: Instant) {
        self.sauvegarde.ajouter(debut.elapsed().as_nanos() as u64);
    }

    /// Remet tous les compteurs à zéro (bancs de mesure).
    pub fn reinitialiser(&mut self) {
        self.tick = Duree::neuve();
        self.tick_ech.vider();
        self.pas = Duree::neuve();
        self.etat = Duree::neuve();
        self.sauvegarde = Duree::neuve();
        self.premier_tick = None;
        self.dernier_tick = None;
        self.entites = 0;
        self.joueurs = 0;
        self.chunks = 0;
        self.blocs_journal = 0;
    }

    /// Valeurs figées pour un rapport ou un test.
    pub fn resume(&self) -> ResumeSim {
        let (tps_effectif, pas_par_seconde) = match (self.premier_tick, self.dernier_tick) {
            (Some(debut), Some(fin)) if self.tick.nb >= 2 && fin > debut => {
                let s = fin.duration_since(debut).as_secs_f64();
                ((self.tick.nb - 1) as f64 / s, self.pas.nb as f64 / s)
            }
            _ => (0.0, 0.0),
        };
        ResumeSim {
            ticks: self.tick.nb,
            tick_moy_us: self.tick.moyenne_ns() / 1000.0,
            tick_min_us: en_us(self.tick.min_ns()),
            tick_max_us: en_us(self.tick.max_ns),
            tick_p50_us: self.tick_ech.percentile(0.50),
            tick_p95_us: self.tick_ech.percentile(0.95),
            tick_p99_us: self.tick_ech.percentile(0.99),
            tps_effectif,
            pas_par_seconde,
            pas_nb: self.pas.nb,
            pas_moy_us: self.pas.moyenne_ns() / 1000.0,
            pas_min_us: en_us(self.pas.min_ns()),
            pas_max_us: en_us(self.pas.max_ns),
            etat_nb: self.etat.nb,
            etat_moy_us: self.etat.moyenne_ns() / 1000.0,
            etat_max_us: en_us(self.etat.max_ns),
            sauvegarde_nb: self.sauvegarde.nb,
            sauvegarde_moy_us: self.sauvegarde.moyenne_ns() / 1000.0,
            sauvegarde_max_us: en_us(self.sauvegarde.max_ns),
            entites: self.entites,
            joueurs: self.joueurs,
            chunks: self.chunks,
            blocs_journal: self.blocs_journal,
        }
    }
}

/// Valeurs figées des statistiques de simulation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResumeSim {
    /// Appels de boucle enregistrés comme ticks (`update_hote` ou `update` solo).
    pub ticks: u64,
    pub tick_moy_us: f64,
    pub tick_min_us: u32,
    pub tick_max_us: u32,
    pub tick_p50_us: Option<u32>,
    pub tick_p95_us: Option<u32>,
    pub tick_p99_us: Option<u32>,
    /// Ticks de haut niveau par seconde réelle entre le premier et le dernier.
    pub tps_effectif: f64,
    /// Pas `Game::update` exécutés par seconde réelle (pas fixe de 1/120 s).
    pub pas_par_seconde: f64,
    /// Appels de `Game::update` (pas fixes chez l'hôte, images en solo).
    pub pas_nb: u64,
    pub pas_moy_us: f64,
    pub pas_min_us: u32,
    pub pas_max_us: u32,
    /// Construction de `EtatReseau` par `Game::etat_reseau`.
    pub etat_nb: u64,
    pub etat_moy_us: f64,
    pub etat_max_us: u32,
    /// Sauvegardes complètes (`Game::save`).
    pub sauvegarde_nb: u64,
    pub sauvegarde_moy_us: f64,
    pub sauvegarde_max_us: u32,
    /// Dernier relevé : créatures vivantes, joueurs actifs, colonnes chargées,
    /// entrées en attente dans le journal des blocs.
    pub entites: u64,
    pub joueurs: u64,
    pub chunks: u64,
    pub blocs_journal: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn echantillons_percentiles_et_anneau() {
        let mut e = Echantillons::neuve();
        for i in 1..=200u32 {
            e.ajouter(i);
        }
        assert_eq!(e.percentile(0.50), Some(100));
        assert_eq!(e.percentile(0.95), Some(190));
        assert_eq!(e.percentile(0.99), Some(198));
        assert_eq!(CAP_ECHANTILLONS, 4096);
        // moins de 100 mesures : pas de percentile
        let mut court = Echantillons::neuve();
        for i in 0..99u32 {
            court.ajouter(i);
        }
        assert_eq!(court.percentile(0.50), None);
        court.ajouter(99);
        assert_eq!(court.percentile(0.50), Some(49), "100 mesures suffisent");
        // anneau plein : seules les 4096 dernières mesures restent
        e.vider();
        for i in 0..5000u32 {
            e.ajouter(i);
        }
        assert_eq!(e.v.len(), CAP_ECHANTILLONS);
        // les valeurs gardées sont 904..=4999
        assert_eq!(e.percentile(0.50), Some(904 + 2047));
        assert_eq!(e.percentile(0.99), Some(904 + 4055));
    }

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
    fn stats_sim_ticks_percentiles_et_tps() {
        let mut s = StatsSim::new();
        let base = Instant::now();
        // 200 ticks de 1 à 200 µs, espacés de 1 ms (TPS de 1000)
        for i in 1..=200u64 {
            s.noter_tick(i * 1000, base + Duration::from_millis(i));
        }
        s.enregistrer_pas(base);
        let r = s.resume();
        assert_eq!(r.ticks, 200);
        assert_eq!(r.tick_min_us, 1);
        assert_eq!(r.tick_max_us, 200);
        assert!((r.tick_moy_us - 100.5).abs() < 1e-9);
        assert_eq!(r.tick_p50_us, Some(100));
        assert_eq!(r.tick_p95_us, Some(190));
        assert_eq!(r.tick_p99_us, Some(198));
        assert!((r.tps_effectif - 1000.0).abs() < 1e-6, "{}", r.tps_effectif);
        assert_eq!(r.pas_nb, 1);
        assert!(r.pas_par_seconde > 0.0);
        // sous 100 ticks : pas de percentiles, TPS inconnu
        let mut court = StatsSim::new();
        court.noter_tick(1000, base);
        let r = court.resume();
        assert_eq!(r.ticks, 1);
        assert_eq!(r.tick_p50_us, None);
        assert_eq!(r.tps_effectif, 0.0);
    }

    #[test]
    fn stats_sim_releves_et_reinitialisation() {
        let mut s = StatsSim::new();
        let t = Instant::now();
        s.enregistrer_tick(t, 7, 3, 42, 5);
        s.enregistrer_etat(t);
        s.enregistrer_sauvegarde(t);
        let r = s.resume();
        assert_eq!(r.ticks, 1);
        assert_eq!(
            (r.entites, r.joueurs, r.chunks, r.blocs_journal),
            (7, 3, 42, 5)
        );
        assert_eq!((r.etat_nb, r.sauvegarde_nb), (1, 1));
        s.reinitialiser();
        let r = s.resume();
        assert_eq!(r.ticks, 0);
        assert_eq!(r.etat_nb, 0);
        assert_eq!(r.sauvegarde_nb, 0);
        assert_eq!(
            (r.entites, r.joueurs, r.chunks, r.blocs_journal),
            (0, 0, 0, 0)
        );
    }
}
