//! Constantes stables du protocole réseau de FANAL.

/// Port TCP et UDP par défaut de l'hôte.
pub const PORT_DEFAUT: u16 = 7777;

/// Nombre maximal de joueurs dans une partie (hôte compris).
pub const MAX_JOUEURS: usize = 4;

/// Version du protocole réseau, annoncée par le client (`Bonjour.proto`) et par
/// l'hôte (`Bienvenue.proto`). Deux versions différentes ne peuvent pas jouer ensemble :
/// à augmenter dès qu'un message change de forme ou de sens.
/// - 1 (implicite, v1.6.0) : pas de champ `proto`.
/// - 2 : version annoncée des deux côtés, instantanés obsolètes ignorés chez l'invité.
pub const VERSION_PROTOCOLE: u16 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constantes_du_protocole_inchangees() {
        assert_eq!(VERSION_PROTOCOLE, 2);
        assert_eq!(PORT_DEFAUT, 7777);
        assert_eq!(MAX_JOUEURS, 4);
    }
}
