//! Module de compatibilité (lot P3.1-F1) : les entrées neutres vivent dans `fanal-core`.
//!
//! Les anciens chemins `fanal::entree_simulation::…` restent valables et désignent
//! exactement les types de `fanal_core::entree_simulation`.
pub use fanal_core::entree_simulation::{CommandeJeu, EntreeSimulation, LibellesCommandes};

#[cfg(test)]
mod tests {
    use super::{CommandeJeu, EntreeSimulation, LibellesCommandes};

    #[test]
    fn entrees_et_libelles_compatibles_avec_fanal_core() {
        let e: EntreeSimulation = fanal_core::entree_simulation::EntreeSimulation::default();
        let _: crate::entree_simulation::EntreeSimulation = e;
        let _: fanal_core::entree_simulation::EntreeSimulation = e;
        assert_eq!(e.case_valide(), None);
        assert_eq!(e.tenue().avant, 0);

        let c: CommandeJeu = fanal_core::entree_simulation::CommandeJeu::Allumer;
        let _: crate::entree_simulation::CommandeJeu = c;
        let l: LibellesCommandes = fanal_core::entree_simulation::LibellesCommandes::default();
        let _: crate::entree_simulation::LibellesCommandes = l;
        assert_eq!(l.libelle(c), "L");
        assert!(l.indication(c).contains("L pour le rallumer"));
    }
}
