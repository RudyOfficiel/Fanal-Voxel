//! Entrées réseau d'un joueur : état envoyé par l'invité et paquet UDP/TCP.

use serde::{Deserialize, Serialize};

/// Entrées d'un joueur, envoyées de l'invité à l'hôte.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EntreeJoueur {
    /// avant (+1) / arrière (−1)
    pub avant: i8,
    /// droite (+1) / gauche (−1)
    pub cote: i8,
    pub saut: bool,
    pub saut_presse: bool,
    pub accroupi: bool,
    pub courir: bool,
    pub gauche: bool,
    pub droite: bool,
    pub gauche_pressee: bool,
    pub droite_pressee: bool,
    pub milieu_presse: bool,
    pub molette: f32,
    /// mouvement brut de la souris
    pub regard: [f32; 2],
    /// case choisie (0 à 8), ou −1
    pub case: i8,
    pub lacher: bool,
    pub allumer: bool,
    pub annuler: bool,
    pub forme: bool,
    pub vol: bool,
    /// le joueur demande à renaître après sa mort
    #[serde(default)]
    pub renaitre: bool,
}

impl EntreeJoueur {
    /// Efface les impulsions (une seule fois par paquet) et garde l'état tenu.
    pub fn effacer_impulsions(&mut self) {
        self.saut_presse = false;
        self.gauche_pressee = false;
        self.droite_pressee = false;
        self.milieu_presse = false;
        self.molette = 0.0;
        self.regard = [0.0, 0.0];
        self.case = -1;
        self.lacher = false;
        self.allumer = false;
        self.annuler = false;
        self.forme = false;
        self.vol = false;
        self.renaitre = false;
    }

    /// Copie de l'entrée avec impulsions, regard, molette, case et actions effacés.
    pub fn tenue(&self) -> EntreeJoueur {
        let mut e = self.clone();
        e.effacer_impulsions();
        e
    }

    /// Fusionne une entrée plus récente reçue avant le même pas de l'hôte : l'état tenu,
    /// les directions et la case viennent de la plus récente ; le regard, la molette et
    /// les impulsions (clics, touches, renaissance) des deux sont conservés.
    pub fn fusionner(&mut self, nouvelle: &EntreeJoueur) {
        let ancienne = std::mem::replace(self, nouvelle.clone());
        self.saut_presse |= ancienne.saut_presse;
        self.gauche_pressee |= ancienne.gauche_pressee;
        self.droite_pressee |= ancienne.droite_pressee;
        self.milieu_presse |= ancienne.milieu_presse;
        self.molette = (self.molette + ancienne.molette).clamp(-10.0, 10.0);
        self.regard = [
            (self.regard[0] + ancienne.regard[0]).clamp(-4000.0, 4000.0),
            (self.regard[1] + ancienne.regard[1]).clamp(-4000.0, 4000.0),
        ];
        if self.case < 0 {
            self.case = ancienne.case;
        }
        self.lacher |= ancienne.lacher;
        self.allumer |= ancienne.allumer;
        self.annuler |= ancienne.annuler;
        self.forme |= ancienne.forme;
        self.vol |= ancienne.vol;
        self.renaitre |= ancienne.renaitre;
    }
}

/// Entrée réseau d'un invité, envoyée en UDP ou en repli TCP (mêmes champs JSON
/// `id`, `seq`, `entree`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntreeUdp {
    id: u8,
    seq: u32,
    entree: EntreeJoueur,
}

impl EntreeUdp {
    /// Construit un paquet d'entrée pour le joueur `id` et le numéro `seq`.
    pub fn new(id: u8, seq: u32, entree: EntreeJoueur) -> EntreeUdp {
        EntreeUdp { id, seq, entree }
    }

    /// Identifiant du joueur attribué par l'hôte.
    pub fn id(&self) -> u8 {
        self.id
    }

    /// Numéro de séquence de l'entrée.
    pub fn seq(&self) -> u32 {
        self.seq
    }

    /// Entrée transportée.
    pub fn entree(&self) -> &EntreeJoueur {
        &self.entree
    }

    /// Consomme le paquet et rend l'entrée transportée.
    pub fn into_entree(self) -> EntreeJoueur {
        self.entree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entree_joueur_json_par_defaut_exact() {
        let j = serde_json::to_string(&EntreeJoueur::default()).unwrap();
        assert_eq!(
            j,
            r#"{"avant":0,"cote":0,"saut":false,"saut_presse":false,"accroupi":false,"courir":false,"gauche":false,"droite":false,"gauche_pressee":false,"droite_pressee":false,"milieu_presse":false,"molette":0.0,"regard":[0.0,0.0],"case":0,"lacher":false,"allumer":false,"annuler":false,"forme":false,"vol":false,"renaitre":false}"#
        );
        let relu: EntreeJoueur = serde_json::from_str(&j).unwrap();
        assert!(!relu.renaitre);
        assert_eq!((relu.avant, relu.cote, relu.case), (0, 0, 0));
    }

    #[test]
    fn entree_joueur_serde_et_renaitre_par_defaut() {
        // Champ `renaitre` absent (client antérieur) : valeur par défaut false.
        let sans = r#"{"avant":1,"cote":-1,"saut":true,"saut_presse":true,"accroupi":true,"courir":true,"gauche":true,"droite":false,"gauche_pressee":true,"droite_pressee":false,"milieu_presse":true,"molette":1.5,"regard":[2.5,-3.5],"case":4,"lacher":true,"allumer":true,"annuler":true,"forme":true,"vol":true}"#;
        let e: EntreeJoueur = serde_json::from_str(sans).unwrap();
        assert!(!e.renaitre, "renaître absent = false");
        assert_eq!(e.avant, 1);
        assert_eq!(e.cote, -1);
        assert!(e.saut && e.saut_presse && e.accroupi && e.courir);
        assert!(e.gauche && !e.droite && e.gauche_pressee && !e.droite_pressee);
        assert!(e.milieu_presse && e.lacher && e.allumer && e.annuler && e.forme && e.vol);
        assert_eq!(e.molette, 1.5);
        assert_eq!(e.regard, [2.5, -3.5]);
        assert_eq!(e.case, 4);
        // Avec `renaitre` : aller-retour exact, champ conservé.
        let mut avec = e.clone();
        avec.renaitre = true;
        let json = serde_json::to_string(&avec).unwrap();
        let relu: EntreeJoueur = serde_json::from_str(&json).unwrap();
        assert!(relu.renaitre);
        assert_eq!(
            serde_json::to_string(&relu).unwrap(),
            json,
            "aller-retour stable"
        );
        // Les autres champs restent obligatoires.
        assert!(serde_json::from_str::<EntreeJoueur>(r#"{"cote":0}"#).is_err());
        // Valeurs entières limites des champs signés.
        let limites = EntreeJoueur {
            avant: i8::MIN,
            cote: i8::MAX,
            case: i8::MIN,
            ..Default::default()
        };
        let relu: EntreeJoueur =
            serde_json::from_str(&serde_json::to_string(&limites).unwrap()).unwrap();
        assert_eq!(
            (relu.avant, relu.cote, relu.case),
            (i8::MIN, i8::MAX, i8::MIN)
        );
    }

    #[test]
    fn effacer_impulsions_et_tenue_conservent_l_etat_tenu() {
        let etat = EntreeJoueur {
            avant: -1,
            cote: 1,
            saut: true,
            saut_presse: true,
            accroupi: true,
            courir: true,
            gauche: true,
            droite: true,
            gauche_pressee: true,
            droite_pressee: true,
            milieu_presse: true,
            molette: 3.0,
            regard: [4.0, -5.0],
            case: 6,
            lacher: true,
            allumer: true,
            annuler: true,
            forme: true,
            vol: true,
            renaitre: true,
        };
        let t = etat.tenue();
        assert_eq!(
            (t.avant, t.cote, t.saut, t.accroupi, t.courir),
            (-1, 1, true, true, true),
            "état tenu conservé"
        );
        assert!(t.gauche && t.droite, "directions gauche/droite tenues");
        assert!(!t.saut_presse && !t.gauche_pressee && !t.droite_pressee && !t.milieu_presse);
        assert_eq!(t.molette, 0.0);
        assert_eq!(t.regard, [0.0, 0.0]);
        assert_eq!(t.case, -1);
        assert!(!t.lacher && !t.allumer && !t.annuler && !t.forme && !t.vol && !t.renaitre);
        let mut m = etat.clone();
        m.effacer_impulsions();
        assert_eq!(
            serde_json::to_string(&m).unwrap(),
            serde_json::to_string(&t).unwrap()
        );
        assert_eq!(
            etat.molette, 3.0,
            "l'original n'est pas modifié par tenue()"
        );
    }

    #[test]
    fn fusion_des_entrees_garde_les_impulsions() {
        let mut a = EntreeJoueur {
            avant: 1,
            saut_presse: true,
            renaitre: true,
            regard: [3.0, -1.0],
            molette: 1.0,
            case: 2,
            ..Default::default()
        };
        let b = EntreeJoueur {
            avant: 0,
            gauche_pressee: true,
            regard: [2.0, 4.0],
            molette: 1.0,
            case: -1,
            ..Default::default()
        };
        a.fusionner(&b);
        assert_eq!(a.avant, 0, "état tenu le plus récent");
        assert!(
            a.saut_presse && a.gauche_pressee && a.renaitre,
            "impulsions conservées"
        );
        assert_eq!(a.regard, [5.0, 3.0], "regard cumulé");
        assert_eq!(a.molette, 2.0);
        assert_eq!(a.case, 2, "case conservée si la nouvelle n'en choisit pas");
    }

    #[test]
    fn fusion_borne_molette_et_regard_et_garde_la_case_choisie() {
        let mut a = EntreeJoueur {
            molette: 8.0,
            regard: [-3900.0, 3900.0],
            case: -1,
            ..Default::default()
        };
        let b = EntreeJoueur {
            molette: 8.0,
            regard: [-500.0, 500.0],
            case: 3,
            ..Default::default()
        };
        a.fusionner(&b);
        assert_eq!(a.molette, 10.0, "molette bornée à 10");
        assert_eq!(a.regard, [-4000.0, 4000.0], "regard borné à ±4000");
        assert_eq!(a.case, 3, "case de la nouvelle si l'ancienne n'en a pas");
    }

    #[test]
    fn entree_udp_json_exact_et_accesseurs() {
        let entree = EntreeJoueur {
            avant: 1,
            ..Default::default()
        };
        let m = EntreeUdp::new(3, 42, entree.clone());
        assert_eq!(m.id(), 3);
        assert_eq!(m.seq(), 42);
        assert_eq!(m.entree().avant, 1);
        let j = serde_json::to_string(&m).unwrap();
        assert!(
            j.starts_with(r#"{"id":3,"seq":42,"entree":{"avant":1,"#),
            "champs et ordre JSON inchangés : {j}"
        );
        let relu: EntreeUdp = serde_json::from_str(&j).unwrap();
        assert_eq!((relu.id(), relu.seq(), relu.entree().avant), (3, 42, 1));
        let rendu = m.into_entree();
        assert_eq!(
            serde_json::to_string(&rendu).unwrap(),
            serde_json::to_string(&entree).unwrap()
        );
        // Valeurs limites : identifiant et séquence maximaux.
        let max = EntreeUdp::new(u8::MAX, u32::MAX, EntreeJoueur::default());
        let relu: EntreeUdp = serde_json::from_str(&serde_json::to_string(&max).unwrap()).unwrap();
        assert_eq!((relu.id(), relu.seq()), (u8::MAX, u32::MAX));
        // Les trois champs restent obligatoires.
        assert!(serde_json::from_str::<EntreeUdp>(r#"{"id":1,"seq":0}"#).is_err());
        assert!(serde_json::from_str::<EntreeUdp>(r#"{"id":1,"entree":null}"#).is_err());
    }
}
