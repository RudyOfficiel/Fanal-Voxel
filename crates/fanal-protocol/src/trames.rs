//! Trames TCP : longueur JSON en `u32` little-endian, puis JSON UTF-8.

use serde::Serialize;

/// Taille maximale du JSON d'une trame, hors en-tête de 4 octets : 16 Mio.
pub const TAILLE_MAX_TRAME: usize = 16 * 1024 * 1024;

/// Encode un message en trame : `[longueur u32 LE][JSON]`.
///
/// Retourne `"message trop long"` si le JSON dépasse [`TAILLE_MAX_TRAME`].
pub fn trame(v: &impl Serialize) -> Result<Vec<u8>, String> {
    let j = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    if j.len() > TAILLE_MAX_TRAME {
        return Err("message trop long".into());
    }
    let mut t = Vec::with_capacity(4 + j.len());
    t.extend_from_slice(&(j.len() as u32).to_le_bytes());
    t.extend_from_slice(&j);
    Ok(t)
}

/// Extrait une trame complète du tampon de lecture, après contrôle de sa taille.
///
/// - `Ok(None)` : moins de 4 octets, ou trame encore incomplète ; le tampon n'est pas
///   modifié.
/// - `Ok(Some(donnees))` : trame complète retirée du tampon (en-tête compris).
/// - `Err("trame trop grande")` : longueur annoncée supérieure à [`TAILLE_MAX_TRAME`] ;
///   le tampon n'est pas modifié.
///
/// Le contenu JSON n'est pas analysé ici : ce sont les appelants qui désérialisent.
pub fn extraire_trame(buf: &mut Vec<u8>) -> Result<Option<Vec<u8>>, String> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let n = u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize;
    if n > TAILLE_MAX_TRAME {
        return Err("trame trop grande".into());
    }
    if buf.len() < 4 + n {
        return Ok(None);
    }
    let data = buf[4..4 + n].to_vec();
    buf.drain(..4 + n);
    Ok(Some(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Essai {
        a: u8,
        b: String,
    }

    #[test]
    fn encodage_et_decodage_simple() {
        let m = Essai {
            a: 7,
            b: "bonjour".into(),
        };
        let t = trame(&m).unwrap();
        let json = serde_json::to_vec(&m).unwrap();
        assert_eq!(&t[..4], &(json.len() as u32).to_le_bytes());
        assert_eq!(&t[4..], &json[..]);
        let mut buf = t;
        let d = extraire_trame(&mut buf).unwrap().unwrap();
        assert_eq!(d, json);
        assert!(buf.is_empty());
        let relu: Essai = serde_json::from_slice(&d).unwrap();
        assert_eq!(relu, m);
    }

    #[test]
    fn plusieurs_trames_consecutives() {
        let mut buf = trame(&1u32).unwrap();
        buf.extend_from_slice(&trame(&"deux").unwrap());
        buf.extend_from_slice(&trame(&vec![3u8, 4]).unwrap());
        assert_eq!(extraire_trame(&mut buf).unwrap().unwrap(), b"1");
        assert_eq!(extraire_trame(&mut buf).unwrap().unwrap(), b"\"deux\"");
        assert_eq!(extraire_trame(&mut buf).unwrap().unwrap(), b"[3,4]");
        assert!(buf.is_empty());
        assert_eq!(extraire_trame(&mut buf).unwrap(), None);
    }

    #[test]
    fn en_tete_incomplet_sans_consommation() {
        for len in 0..=3 {
            let mut buf = vec![0xAAu8; len];
            let avant = buf.clone();
            assert_eq!(extraire_trame(&mut buf).unwrap(), None);
            assert_eq!(buf, avant, "en-tête de {len} octet(s) laissé intact");
        }
    }

    #[test]
    fn donnees_incompletes_puis_completees() {
        let t = trame(&"salut").unwrap();
        let mut buf = t[..5].to_vec();
        let avant = buf.clone();
        assert_eq!(extraire_trame(&mut buf).unwrap(), None);
        assert_eq!(buf, avant, "trame partielle laissée intacte");
        buf.extend_from_slice(&t[5..]);
        assert_eq!(extraire_trame(&mut buf).unwrap().unwrap(), b"\"salut\"");
        assert!(buf.is_empty());
    }

    #[test]
    fn donnees_vides_supportees() {
        let mut buf = 0u32.to_le_bytes().to_vec();
        let d = extraire_trame(&mut buf).unwrap().unwrap();
        assert!(d.is_empty(), "longueur zéro : contenu vide");
        assert!(buf.is_empty(), "les 4 octets d'en-tête sont consommés");
        assert_eq!(extraire_trame(&mut buf).unwrap(), None);
    }

    #[test]
    fn taille_maximale_et_depassement() {
        // Longueur annoncée juste au maximum, sans contenu : trame incomplète, pas d'erreur.
        let mut buf = (TAILLE_MAX_TRAME as u32).to_le_bytes().to_vec();
        assert_eq!(extraire_trame(&mut buf).unwrap(), None);
        assert_eq!(buf.len(), 4, "tampon non consommé");
        // Un octet de plus que le maximum : refus immédiat, tampon intact.
        let mut trop = ((TAILLE_MAX_TRAME as u32) + 1).to_le_bytes().to_vec();
        trop.extend_from_slice(&[1, 2, 3]);
        let avant = trop.clone();
        assert_eq!(extraire_trame(&mut trop).unwrap_err(), "trame trop grande");
        assert_eq!(trop, avant, "tampon non consommé après refus");
        // Longueur u32 maximale : refus sans panique ni débordement.
        let mut max = u32::MAX.to_le_bytes().to_vec();
        assert_eq!(extraire_trame(&mut max).unwrap_err(), "trame trop grande");
        // Encodage d'un message dont le JSON dépasse la limite.
        let grand = "a".repeat(TAILLE_MAX_TRAME);
        assert_eq!(trame(&grand).unwrap_err(), "message trop long");
    }

    #[test]
    fn contenu_non_json_transporte_tel_quel() {
        // Le cadrage ne valide pas le JSON : les octets sont rendus tels quels.
        let mut buf = 2u32.to_le_bytes().to_vec();
        buf.extend_from_slice(&[0xFF, 0x00]);
        assert_eq!(extraire_trame(&mut buf).unwrap().unwrap(), vec![0xFF, 0x00]);
        assert!(buf.is_empty());
    }
}
