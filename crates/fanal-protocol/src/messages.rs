//! Messages fiables de l'invité vers l'hôte (TCP).

use crate::entrees::EntreeUdp;
use crate::etats::EtatLocalInvite;
use serde::{Deserialize, Serialize};

/// Messages fiables de l'invité vers l'hôte (TCP).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum MessageInvite {
    EtatLocal(EtatLocalInvite),
    /// entrée de repli quand l'UDP de l'invité ne passe pas (réseau filtré)
    Entree(EntreeUdp),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrees::EntreeJoueur;
    use crate::objets::Stack;
    use crate::panneaux::PanneauReseau;

    #[test]
    fn message_invite_etat_local_json_exact_et_aller_retour() {
        let msg = MessageInvite::EtatLocal(EtatLocalInvite {
            seq: 7,
            inv: vec![Stack::new(5, 3)],
            equipped: [Stack::default(), Stack { id: 7, n: 1, d: 4 }],
            open: PanneauReseau::Coffre([1, 2, 3]),
            conteneur: None,
        });
        let j = serde_json::to_string(&msg).unwrap();
        assert_eq!(
            j,
            r#"{"t":"EtatLocal","seq":7,"inv":[{"id":5,"n":3,"d":0}],"equipped":[{"id":0,"n":0,"d":0},{"id":7,"n":1,"d":4}],"open":{"Coffre":[1,2,3]},"conteneur":null}"#
        );
        let relu: MessageInvite = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);

        // État local minimal : toutes les valeurs par défaut restent valables.
        let minimal = MessageInvite::EtatLocal(serde_json::from_str("{}").unwrap());
        assert_eq!(
            serde_json::to_string(&minimal).unwrap(),
            r#"{"t":"EtatLocal","seq":0,"inv":[],"equipped":[{"id":0,"n":0,"d":0},{"id":0,"n":0,"d":0}],"open":"Aucun","conteneur":null}"#
        );
    }

    #[test]
    fn message_invite_entree_json_exact_et_donnees_udp() {
        let msg = MessageInvite::Entree(EntreeUdp::new(2, 5, EntreeJoueur::default()));
        let j = serde_json::to_string(&msg).unwrap();
        assert_eq!(
            j,
            r#"{"t":"Entree","id":2,"seq":5,"entree":{"avant":0,"cote":0,"saut":false,"saut_presse":false,"accroupi":false,"courir":false,"gauche":false,"droite":false,"gauche_pressee":false,"droite_pressee":false,"milieu_presse":false,"molette":0.0,"regard":[0.0,0.0],"case":0,"lacher":false,"allumer":false,"annuler":false,"forme":false,"vol":false,"renaitre":false}}"#
        );
        let relu: MessageInvite = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);

        // Entrée complète, avec renaître, conservée à l'identique (repli TCP).
        let e = EntreeJoueur {
            avant: 1,
            cote: -1,
            saut: true,
            saut_presse: true,
            accroupi: true,
            courir: true,
            gauche: true,
            droite: false,
            gauche_pressee: true,
            droite_pressee: false,
            milieu_presse: true,
            molette: 1.5,
            regard: [2.5, -3.5],
            case: 4,
            lacher: true,
            allumer: true,
            annuler: true,
            forme: true,
            vol: true,
            renaitre: true,
        };
        let msg = MessageInvite::Entree(EntreeUdp::new(u8::MAX, u32::MAX, e));
        let j = serde_json::to_string(&msg).unwrap();
        let relu: MessageInvite = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);
    }

    #[test]
    fn message_invite_variantes_inconnues_et_champs_obligatoires() {
        assert!(serde_json::from_str::<MessageInvite>(r#"{"t":"Inconnu"}"#).is_err());
        assert!(serde_json::from_str::<MessageInvite>(r#"{"seq":0}"#).is_err());
        assert!(serde_json::from_str::<MessageInvite>(r#"{"t":"Entree","id":1}"#).is_err());
        assert!(serde_json::from_str::<MessageInvite>(
            r#"{"t":"Entree","id":1,"seq":0,"entree":{}}"#
        )
        .is_err());
        assert!(
            serde_json::from_str::<MessageInvite>(r#"{"t":"EtatLocal","open":"Inconnu"}"#).is_err()
        );
        assert_eq!(crate::VERSION_PROTOCOLE, 2);
    }
}
