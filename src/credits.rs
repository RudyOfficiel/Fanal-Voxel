//! Écran de crédits : tous les textes affichés.

/// Titre de l'écran et libellé du bouton qui l'ouvre.
pub const TITRE: &str = "CRÉDITS";
pub const BOUTON: &str = "Crédits";
pub const RETOUR: &str = "Retour";

/// Une rubrique : un titre en laiton, puis ses lignes en crème.
pub struct Section {
    pub titre: &'static str,
    pub lignes: &'static [&'static str],
}

/// Rubriques, dans l'ordre d'affichage.
pub const SECTIONS: &[Section] = &[
    Section {
        titre: "CONCEPTION ET CODE",
        lignes: &["RudyOfficiel (Rudy Gimenez)"],
    },
    Section {
        titre: "REMERCIEMENTS",
        lignes: &["nait-mp4 · FreeBuff · Claude"],
    },
    Section {
        titre: "MUSIQUE ET BRUITS",
        lignes: &["Synthétisés par le code du jeu"],
    },
    Section {
        titre: "TEXTURES, POLICE ET CRÉATURES",
        lignes: &["Produites par le code du jeu"],
    },
    Section {
        titre: "OUTILS LIBRES",
        lignes: &["Rust · wgpu · winit · cpal", "serde · flate2 · png"],
    },
];

/// Mention affichée sous les rubriques.
pub const MENTION: &str = "FANAL est un jeu original : moteur, textures, icônes, police, créatures et sons sont produits par le code du dépôt.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_credits_citent_les_auteurs_et_les_outils() {
        let mut tout = String::from(TITRE);
        for s in SECTIONS {
            tout.push_str(s.titre);
            for l in s.lignes {
                tout.push_str(l);
            }
        }
        tout.push_str(MENTION);
        for nom in ["RudyOfficiel", "nait-mp4", "FreeBuff", "Claude"] {
            assert!(tout.contains(nom), "nom absent des crédits : {nom}");
        }
        for outil in ["Rust", "wgpu", "winit", "cpal", "serde", "flate2", "png"] {
            assert!(tout.contains(outil), "outil absent des crédits : {outil}");
        }
    }
}
