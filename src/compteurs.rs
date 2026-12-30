//! Module de compatibilité (lot P3.1-F5) : les compteurs neutres vivent dans `fanal-core`.
//!
//! Les anciens chemins `fanal::render::{instances_creees, moteurs_crees}`,
//! `fanal::audio::sorties_ouvertes` et `fanal::lancement::fenetres_creees` restent
//! valables et désignent exactement les fonctions de `fanal_core::compteurs`.
pub use fanal_core::compteurs::{
    fenetre_creee, fenetres_creees, instance_creee, instances_creees, moteur_cree, moteurs_crees,
    sortie_ouverte, sorties_ouvertes,
};

#[cfg(test)]
mod tests {
    #[test]
    fn compteurs_compatibles_avec_fanal_core_et_anciens_chemins() {
        assert_eq!(
            crate::compteurs::instances_creees(),
            fanal_core::compteurs::instances_creees()
        );
        assert_eq!(
            crate::render::instances_creees(),
            fanal_core::compteurs::instances_creees()
        );
        assert_eq!(
            crate::render::moteurs_crees(),
            fanal_core::compteurs::moteurs_crees()
        );
        assert_eq!(
            crate::audio::sorties_ouvertes(),
            fanal_core::compteurs::sorties_ouvertes()
        );
        assert_eq!(
            crate::lancement::fenetres_creees(),
            fanal_core::compteurs::fenetres_creees()
        );
    }
}
