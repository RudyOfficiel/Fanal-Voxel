//! Intentions neutres d'un joueur pour la simulation (lots P3.1-A et P3.1-B1).
//!
//! Ce module ne dépend ni d'une bibliothèque de fenêtre ni du réseau. Le client
//! graphique (`Input::commandes`, `src/input.rs`) et le réseau (`EntreeJoueur`,
//! `src/reseau.rs`) remplissent `EntreeSimulation` à leur frontière ; `Game`,
//! `SessionHote` et `fanal-server` ne connaissent que lui. `CommandeJeu` et
//! `LibellesCommandes` séparent les commandes de gameplay des touches physiques : le
//! client fournit les libellés configurés, la simulation ne cite aucune touche.

/// Entrées d'un joueur traduites en intentions utilisables par la simulation.
///
/// Les champs tenus décrivent l'état continu (déplacement, saut, accroupi, course,
/// clics) ; les champs `*_presse` et les actions sont des impulsions consommées une
/// seule fois par pas. `tenue()` efface les impulsions pour les sous-pas d'un même tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntreeSimulation {
    /// avant (+1) / arrière (−1)
    pub avant: i8,
    /// droite (+1) / gauche (−1)
    pub cote: i8,
    pub saut: bool,
    pub saut_presse: bool,
    pub accroupi: bool,
    pub accroupi_presse: bool,
    pub courir: bool,
    /// clic gauche tenu
    pub gauche: bool,
    /// clic droit tenu
    pub droite: bool,
    pub gauche_pressee: bool,
    pub droite_pressee: bool,
    pub milieu_presse: bool,
    /// molette : change de case dans la barre d'objets
    pub molette: f32,
    /// mouvement brut de la souris (vue)
    pub regard: [f32; 2],
    /// case choisie (0 à 8) pendant ce pas, sinon `None`
    pub case: Option<u8>,
    pub lacher: bool,
    pub allumer: bool,
    pub annuler: bool,
    pub forme: bool,
    /// bascule le vol en créatif, la barre d'une nef en survie
    pub vol: bool,
    /// prendre ou quitter la barre d'une nef
    pub barre: bool,
    /// amarrer la nef
    pub amarrer: bool,
    /// vue extérieure (nef)
    pub sortir: bool,
}

impl EntreeSimulation {
    /// Même entrée sans les impulsions : garde l'état tenu (déplacement, saut tenu,
    /// accroupi, course, clics tenus). Sert aux sous-pas suivants d'un même tick.
    pub fn tenue(&self) -> EntreeSimulation {
        EntreeSimulation {
            avant: self.avant,
            cote: self.cote,
            saut: self.saut,
            accroupi: self.accroupi,
            courir: self.courir,
            gauche: self.gauche,
            droite: self.droite,
            ..Default::default()
        }
    }

    /// Case de barre d'objets valide (0 à 8), sinon `None`.
    pub fn case_valide(&self) -> Option<usize> {
        self.case.filter(|c| (*c as usize) < 9).map(|c| c as usize)
    }
}

/// Commandes de gameplay dont une indication destinée au joueur cite la touche.
///
/// La simulation ne connaît aucune touche physique : elle désigne la commande par
/// cette énumération et lit le libellé fourni par le client (`LibellesCommandes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandeJeu {
    /// Amarrer la nef (C par défaut).
    Amarrer,
    /// Prendre ou reprendre la barre d'une nef (V par défaut).
    Barre,
    /// Rallumer le fanal (L par défaut).
    Allumer,
}

/// Libellés des touches des commandes de gameplay, injectés par le client.
///
/// Sans client (serveur dédié, tests), les défauts sont ceux des contrôles d'origine :
/// `C`, `V`, `L`. Un libellé vide ou composé d'espaces retombe sur le défaut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibellesCommandes {
    amarrer: String,
    barre: String,
    allumer: String,
}

impl LibellesCommandes {
    /// Construit les libellés dans l'ordre : amarrer, barre, allumer.
    pub fn new(
        amarrer: impl Into<String>,
        barre: impl Into<String>,
        allumer: impl Into<String>,
    ) -> Self {
        fn complet(s: String, defaut: &str) -> String {
            if s.trim().is_empty() {
                defaut.to_string()
            } else {
                s
            }
        }
        Self {
            amarrer: complet(amarrer.into(), "C"),
            barre: complet(barre.into(), "V"),
            allumer: complet(allumer.into(), "L"),
        }
    }

    /// Libellé affiché pour une commande.
    pub fn libelle(&self, commande: CommandeJeu) -> &str {
        match commande {
            CommandeJeu::Amarrer => &self.amarrer,
            CommandeJeu::Barre => &self.barre,
            CommandeJeu::Allumer => &self.allumer,
        }
    }

    /// Phrase d'indication affichée au joueur pour une commande.
    pub fn indication(&self, commande: CommandeJeu) -> String {
        match commande {
            CommandeJeu::Amarrer => format!(
                "Amarrez la nef ({}) pour la modifier ou ouvrir ses coffres.",
                self.libelle(commande)
            ),
            CommandeJeu::Barre => format!(
                "Barre lâchée : la nef reste en l'air. {} pour la reprendre.",
                self.libelle(commande)
            ),
            CommandeJeu::Allumer => {
                format!(
                    "Fanal soufflé ! {} pour le rallumer.",
                    self.libelle(commande)
                )
            }
        }
    }
}

impl Default for LibellesCommandes {
    fn default() -> Self {
        Self::new("C", "V", "L")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entree_par_defaut_est_neutre() {
        let e = EntreeSimulation::default();
        assert_eq!(e.avant, 0);
        assert_eq!(e.cote, 0);
        assert!(!e.saut && !e.saut_presse && !e.accroupi && !e.accroupi_presse && !e.courir);
        assert!(!e.gauche && !e.droite);
        assert!(!e.gauche_pressee && !e.droite_pressee && !e.milieu_presse);
        assert_eq!(e.molette, 0.0);
        assert_eq!(e.regard, [0.0, 0.0]);
        assert_eq!(e.case, None);
        assert_eq!(e.case_valide(), None);
        assert!(
            !e.lacher
                && !e.allumer
                && !e.annuler
                && !e.forme
                && !e.vol
                && !e.barre
                && !e.amarrer
                && !e.sortir
        );
    }

    #[test]
    fn tenue_garde_l_etat_tenu_et_efface_les_impulsions() {
        let e = EntreeSimulation {
            avant: 1,
            cote: -1,
            saut: true,
            saut_presse: true,
            accroupi: true,
            accroupi_presse: true,
            courir: true,
            gauche: true,
            droite: true,
            gauche_pressee: true,
            droite_pressee: true,
            milieu_presse: true,
            molette: 2.0,
            regard: [3.0, -4.0],
            case: Some(4),
            lacher: true,
            allumer: true,
            annuler: true,
            forme: true,
            vol: true,
            barre: true,
            amarrer: true,
            sortir: true,
        };
        let t = e.tenue();
        assert_eq!((t.avant, t.cote), (1, -1));
        assert!(t.saut && t.accroupi && t.courir && t.gauche && t.droite);
        assert!(
            !t.saut_presse
                && !t.accroupi_presse
                && !t.gauche_pressee
                && !t.droite_pressee
                && !t.milieu_presse
        );
        assert_eq!(t.molette, 0.0);
        assert_eq!(t.regard, [0.0, 0.0]);
        assert_eq!(t.case, None);
        assert!(
            !t.lacher
                && !t.allumer
                && !t.annuler
                && !t.forme
                && !t.vol
                && !t.barre
                && !t.amarrer
                && !t.sortir
        );
    }

    #[test]
    fn case_valide_borne_les_cases() {
        let mut e = EntreeSimulation {
            case: Some(8),
            ..Default::default()
        };
        assert_eq!(e.case_valide(), Some(8));
        e.case = Some(9);
        assert_eq!(e.case_valide(), None);
    }

    #[test]
    fn commande_jeu_et_libelles_par_defaut_sans_client() {
        let l = LibellesCommandes::default();
        assert_eq!(l.libelle(CommandeJeu::Amarrer), "C");
        assert_eq!(l.libelle(CommandeJeu::Barre), "V");
        assert_eq!(l.libelle(CommandeJeu::Allumer), "L");
        assert_eq!(
            l.indication(CommandeJeu::Amarrer),
            "Amarrez la nef (C) pour la modifier ou ouvrir ses coffres."
        );
        assert_eq!(
            l.indication(CommandeJeu::Barre),
            "Barre lâchée : la nef reste en l'air. V pour la reprendre."
        );
        assert_eq!(
            l.indication(CommandeJeu::Allumer),
            "Fanal soufflé ! L pour le rallumer."
        );
    }

    #[test]
    fn libelles_personnalises_et_libelle_absent() {
        let l = LibellesCommandes::new("K", "", "  ");
        assert_eq!(l.libelle(CommandeJeu::Amarrer), "K");
        assert_eq!(l.libelle(CommandeJeu::Barre), "V", "libellé vide : défaut");
        assert_eq!(
            l.libelle(CommandeJeu::Allumer),
            "L",
            "libellé blanc : défaut"
        );
        assert_eq!(
            l.indication(CommandeJeu::Amarrer),
            "Amarrez la nef (K) pour la modifier ou ouvrir ses coffres."
        );
        assert_eq!(
            l.indication(CommandeJeu::Barre),
            "Barre lâchée : la nef reste en l'air. V pour la reprendre."
        );
        assert_eq!(
            l.indication(CommandeJeu::Allumer),
            "Fanal soufflé ! L pour le rallumer."
        );
    }
}
