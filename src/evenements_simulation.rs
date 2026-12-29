//! Module de compatibilité (lot P3.1-F1) : les événements neutres vivent dans `fanal-core`.
//!
//! Les anciens chemins `fanal::evenements_simulation::…` restent valables et
//! désignent exactement les types de `fanal_core::evenements_simulation`.
pub use fanal_core::evenements_simulation::{EvenementSimulation, EvenementSon};

#[cfg(test)]
mod tests {
    use super::{EvenementSimulation, EvenementSon};
    use fanal_protocol::Sfx;

    #[test]
    fn evenements_compatibles_avec_fanal_core() {
        let ev: EvenementSimulation =
            fanal_core::evenements_simulation::EvenementSimulation::son(Sfx::Hurt, None, 1.0);
        let _: crate::evenements_simulation::EvenementSimulation = ev;
        let _: fanal_core::evenements_simulation::EvenementSimulation = ev;
        let son: EvenementSon = fanal_core::evenements_simulation::EvenementSon {
            son: Sfx::Hurt,
            position: None,
            volume: 1.0,
        };
        let _: crate::evenements_simulation::EvenementSon = son;
        assert_eq!(ev, EvenementSimulation::Son(son));
        assert_eq!(ev.comme_son().map(|s| s.son), Some(Sfx::Hurt));
    }
}
