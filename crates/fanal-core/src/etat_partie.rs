//! Types neutres d'une partie : options de monde, panneau ouvert, rôle de partie,
//! lanterne céleste et borne de cuisson (cœur neutre, sans sérialisation).
//!
//! `Meta`, `Beast` et `Drop` restent dans `fanal::etat_partie` : ils dépendent de
//! `serde`, de `rustc_hash` et de la version du paquet `fanal`.
use glam::IVec3;

/// Options choisies dans l'écran « Nouveau monde ».
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct OptionsMonde {
    pub paisible: bool,
    pub difficile: bool,
    pub encre: u8,
    pub jour_court: bool,
    pub mort_definitive: bool,
    pub sans_ruines: bool,
}

/// Lanterne céleste en vol : départ, heure du lâcher, hauteur de montée.
/// Alias historique de `celeste::Celeste`, sans logique de rendu.
pub type Celeste = ([f64; 3], f64, f32);

/// Durée de cuisson d'un fourneau, en secondes : borne de `Furnace::cook`,
/// partagée entre les règles de survie et la validation réseau.
pub const COOK: f32 = 6.0;

/// Panneau ou conteneur ouvert par le joueur local.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Open {
    Bag,
    Bench,
    Chest(IVec3),
    Furnace(IVec3),
    Phare(IVec3),
    Book,
    /// hameau, métier
    Troc([i32; 3], u8),
}

/// Rôle de cette machine dans la partie en cours.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RoleJeu {
    #[default]
    Solo,
    Hote,
    Invite,
}
