//! Statistiques de la boucle de simulation, sans dépendance à `fanal`.
//!
//! `StatsSim` mesure les durées et relevés de la boucle de simulation avec un
//! tampon d'échantillons préalloué (aucune allocation dans les chemins critiques).
//! Aucun de ces compteurs ne change le comportement du jeu ni du protocole.
//! Les tailles et durées sont mesurées avec l'horloge monotone `Instant`.

use std::time::Instant;

/// Nombre d'échantillons de durée de tick conservés pour P50, P95 et P99.
const CAP_ECHANTILLONS: usize = 4096;
/// En dessous de ce nombre de mesures, les percentiles ne sont pas calculés.
const MIN_POURCENTILES: usize = 100;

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

    #[test]
    fn stats_sim_default_et_bornes() {
        let d = StatsSim::default();
        let r = d.resume();
        assert_eq!(r, ResumeSim::default());
        assert_eq!(r.ticks, 0);
        assert_eq!(r.tick_p50_us, None);
        assert_eq!(r.tick_min_us, 0);
        assert_eq!(r.pas_nb, 0);
        assert_eq!(r.tps_effectif, 0.0);
        assert_eq!(r.pas_par_seconde, 0.0);

        let base = Instant::now();
        let mut un = StatsSim::new();
        un.noter_tick(2_500, base);
        let r = un.resume();
        assert_eq!((r.ticks, r.tick_min_us, r.tick_max_us), (1, 2, 2));
        assert_eq!(r.tps_effectif, 0.0, "un seul tick ne donne pas de TPS");
        assert_eq!(r.tick_p50_us, None);

        let mut deux = StatsSim::new();
        deux.noter_tick(1_000, base);
        deux.noter_tick(3_000, base + Duration::from_secs(1));
        let r = deux.resume();
        assert_eq!(r.ticks, 2);
        assert!((r.tps_effectif - 1.0).abs() < 1e-9);
        assert_eq!(r.tick_max_us, 3);

        let t = Instant::now();
        deux.enregistrer_pas(t);
        deux.enregistrer_etat(t);
        deux.enregistrer_sauvegarde(t);
        deux.enregistrer_tick(t, 1, 2, 3, 4);
        let r = deux.resume();
        assert_eq!(r.ticks, 3);
        assert_eq!((r.pas_nb, r.etat_nb, r.sauvegarde_nb), (1, 1, 1));
        assert_eq!(
            (r.entites, r.joueurs, r.chunks, r.blocs_journal),
            (1, 2, 3, 4)
        );
    }
}
