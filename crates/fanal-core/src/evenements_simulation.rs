//! Événements neutres émis par la simulation vers le client (lot P3.1-E3).
//!
//! La simulation ne sait pas comment un effet est joué ou affiché : elle produit des
//! événements sans dépendance graphique, audio, interface, fenêtre ou GPU. Le client
//! les consomme dans ses adaptateurs (`App::sounds` pour les sons). Les types réseau
//! (`EtatReseau::sons`) et les sauvegardes ne changent pas : l'adaptateur convertit
//! aux frontières.
use fanal_protocol::Sfx;
use glam::DVec3;

/// Bruitage demandé par la simulation : identifiant neutre, position dans le monde
/// (`None` = au centre de l'écoute) et volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvenementSon {
    pub son: Sfx,
    pub position: Option<DVec3>,
    pub volume: f32,
}

/// Événement neutre de la simulation, consommé par le client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EvenementSimulation {
    Son(EvenementSon),
}

impl EvenementSimulation {
    /// Construit un événement sonore neutre.
    pub fn son(son: Sfx, position: Option<DVec3>, volume: f32) -> Self {
        Self::Son(EvenementSon {
            son,
            position,
            volume,
        })
    }

    /// Vue sur l'événement sonore, ou `None` pour une future variante non sonore.
    pub fn comme_son(&self) -> Option<&EvenementSon> {
        match self {
            Self::Son(e) => Some(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fanal_protocol::Snd;

    #[test]
    fn evenement_son_conserve_identifiant_position_et_volume() {
        let pos = DVec3::new(5.5, 121.5, 6.5);
        let ev = EvenementSimulation::son(Sfx::Place(Snd::Stone), Some(pos), 0.7);
        let Some(son) = ev.comme_son() else {
            panic!("événement sonore attendu");
        };
        assert_eq!(son.son, Sfx::Place(Snd::Stone));
        assert_eq!(son.position, Some(pos));
        assert_eq!(son.volume, 0.7);
        assert_eq!(
            ev,
            EvenementSimulation::Son(EvenementSon {
                son: Sfx::Place(Snd::Stone),
                position: Some(pos),
                volume: 0.7,
            })
        );

        let centre = EvenementSimulation::son(Sfx::Hurt, None, 1.0);
        assert_eq!(centre.comme_son().map(|s| s.son), Some(Sfx::Hurt));
        assert_eq!(centre.comme_son().and_then(|s| s.position), None);
        assert_eq!(centre.comme_son().map(|s| s.volume), Some(1.0));
    }

    #[test]
    fn file_evenements_conserve_ordre_et_se_vide_au_take() {
        let mut file = vec![
            EvenementSimulation::son(Sfx::Step(Snd::Wood), None, 0.4),
            EvenementSimulation::son(Sfx::Break(Snd::Glass), Some(DVec3::new(1.0, 2.0, 3.0)), 0.8),
            EvenementSimulation::son(Sfx::Note(60, 2), None, 0.5),
        ];
        let avant: Vec<(Sfx, Option<DVec3>, f32)> = file
            .iter()
            .filter_map(|e| e.comme_son().map(|s| (s.son, s.position, s.volume)))
            .collect();
        assert_eq!(avant.len(), 3);
        let pris = std::mem::take(&mut file);
        assert!(file.is_empty(), "la file est vidée par le take");
        let apres: Vec<(Sfx, Option<DVec3>, f32)> = pris
            .iter()
            .filter_map(|e| e.comme_son().map(|s| (s.son, s.position, s.volume)))
            .collect();
        assert_eq!(avant, apres, "ordre et paramètres conservés");
        assert_eq!(apres[0].0, Sfx::Step(Snd::Wood));
        assert_eq!(apres[1].0, Sfx::Break(Snd::Glass));
        assert_eq!(apres[2].0, Sfx::Note(60, 2));
    }
}
