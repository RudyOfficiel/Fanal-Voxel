//! Noyau réseau autonome de FANAL (lots P3.1-C1 à P3.1-C3).
//!
//! Cette crate contient les éléments du protocole qui ne dépendent ni de la
//! simulation (`Game`, `World`, `Meta`), ni du client graphique, ni de l'audio,
//! ni des sockets :
//!
//! - [`constantes`] : [`VERSION_PROTOCOLE`], [`PORT_DEFAUT`], [`MAX_JOUEURS`] ;
//! - [`bloc`] : [`BlocReseau`], bloc modifié transmis par le réseau ;
//! - [`objets`] : [`Stack`], [`Furnace`], données sérialisables des objets et fourneaux ;
//! - [`sons`] : [`Snd`], [`Sfx`], identifiants et événements sonores ;
//! - [`entrees`] : [`EntreeJoueur`], [`EntreeUdp`] et les méthodes de fusion/tenue ;
//! - [`panneaux`] : [`PanneauReseau`] ;
//! - [`entites`] : [`NefS`], [`MobReseau`], [`NefReseau`], [`BarqueReseau`],
//!   [`LeviReseau`], [`DardReseau`] ;
//! - [`conteneurs`] : [`ConteneurReseau`] ;
//! - [`etats`] : [`EtatLocalInvite`], [`DropReseau`], [`EtatJoueur`], [`EtatReseau`] ;
//! - [`messages`] : [`MessageInvite`] ;
//! - [`instantanes`] : [`InstantaneIgnore`], [`classer_instantane`],
//!   [`instantane_plus_recent`] ;
//! - [`trames`] : [`trame`], [`extraire_trame`], [`TAILLE_MAX_TRAME`].
//!
//! Les règles métier, les conversions vers les types du jeu (`EntreeSimulation`,
//! `Open`), la validation (`assainir_conteneur`, `assainir_pile`, `assainir_entree`),
//! les messages qui dépendent de `Meta` (`MessageHote`), le transport TCP/UDP, UPnP
//! et les statistiques restent dans `fanal`. Voir `docs/PROTOCOLE-RESEAU.md`.

pub mod bloc;
pub mod constantes;
pub mod conteneurs;
pub mod entites;
pub mod entrees;
pub mod etats;
pub mod instantanes;
pub mod messages;
pub mod objets;
pub mod panneaux;
pub mod sons;
pub mod trames;

pub use bloc::BlocReseau;
pub use constantes::{MAX_JOUEURS, PORT_DEFAUT, VERSION_PROTOCOLE};
pub use conteneurs::ConteneurReseau;
pub use entites::{BarqueReseau, DardReseau, LeviReseau, MobReseau, NefReseau, NefS};
pub use entrees::{EntreeJoueur, EntreeUdp};
pub use etats::{DropReseau, EtatJoueur, EtatLocalInvite, EtatReseau};
pub use instantanes::{classer_instantane, instantane_plus_recent, InstantaneIgnore};
pub use messages::MessageInvite;
pub use objets::{Furnace, Stack};
pub use panneaux::PanneauReseau;
pub use sons::{Sfx, Snd};
pub use trames::{extraire_trame, trame, TAILLE_MAX_TRAME};
