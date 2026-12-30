//! Compteurs de diagnostic neutres (lot P3.1-F5).
//!
//! Ces quatre compteurs servent au bilan du serveur dédié (`fanal-server`) et aux
//! diagnostics du client. Ils ne dépendent d'aucune bibliothèque graphique, audio
//! ou de fenêtre : le serveur les lit à zéro sans importer `render`, `audio` ni
//! `lancement`. Le client incrémente les mêmes compteurs depuis ces modules.
//! Aucun comportement de jeu n'en dépend.

use std::sync::atomic::{AtomicU32, Ordering};

static INSTANCES: AtomicU32 = AtomicU32::new(0);
static MOTEURS: AtomicU32 = AtomicU32::new(0);
static SORTIES: AtomicU32 = AtomicU32::new(0);
static FENETRES: AtomicU32 = AtomicU32::new(0);

/// Nombre d'instances wgpu créées dans ce processus (0 si aucun rendu n'a été initialisé).
pub fn instances_creees() -> u32 {
    INSTANCES.load(Ordering::Relaxed)
}

/// Enregistre la création d'une instance wgpu.
pub fn instance_creee() {
    INSTANCES.fetch_add(1, Ordering::Relaxed);
}

/// Nombre de moteurs de rendu complets (`Renderer::new`) créés dans ce processus.
pub fn moteurs_crees() -> u32 {
    MOTEURS.load(Ordering::Relaxed)
}

/// Enregistre la création réussie d'un moteur de rendu.
pub fn moteur_cree() {
    MOTEURS.fetch_add(1, Ordering::Relaxed);
}

/// Nombre de sorties audio (flux cpal) ouvertes dans ce processus.
pub fn sorties_ouvertes() -> u32 {
    SORTIES.load(Ordering::Relaxed)
}

/// Enregistre l'ouverture d'une sortie audio.
pub fn sortie_ouverte() {
    SORTIES.fetch_add(1, Ordering::Relaxed);
}

/// Nombre de fenêtres (boucles d'événements winit) créées dans ce processus.
pub fn fenetres_creees() -> u32 {
    FENETRES.load(Ordering::Relaxed)
}

/// Enregistre la création d'une boucle d'événements (fenêtre).
pub fn fenetre_creee() {
    FENETRES.fetch_add(1, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_monotones() {
        let i = instances_creees();
        instance_creee();
        assert_eq!(instances_creees(), i + 1);
        let m = moteurs_crees();
        moteur_cree();
        assert_eq!(moteurs_crees(), m + 1);
        let s = sorties_ouvertes();
        sortie_ouverte();
        assert_eq!(sorties_ouvertes(), s + 1);
        let f = fenetres_creees();
        fenetre_creee();
        assert_eq!(fenetres_creees(), f + 1);
    }
}
