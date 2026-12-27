// Fabrique un fichier de ressources Windows (.res) qui contient l'icône FANAL.
// Inclus par les scripts de compilation `build.rs` du jeu et du launcher.
// `link.exe` et `lld-link` prennent un `.res` comme entrée, sans `rc.exe` ni dépendance.

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
/// MOVEABLE | DISCARDABLE, comme rc.exe pour une image d'icône.
const DRAPEAUX_ICONE: u16 = 0x1010;
/// MOVEABLE | PURE | DISCARDABLE, comme rc.exe pour un groupe d'icônes.
const DRAPEAUX_GROUPE: u16 = 0x1030;
/// Anglais (États-Unis), langue par défaut de rc.exe ; Windows prend cette ressource par repli.
const LANGUE: u16 = 0x0409;

fn lire_u16(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?))
}

fn lire_u32(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(p..p + 4)?.try_into().ok()?))
}

/// Ajoute une ressource à type et nom numérotés : en-tête de 32 octets, données,
/// puis bourrage pour aligner sur 4 octets.
fn ajouter_ressource(
    res: &mut Vec<u8>,
    genre: u16,
    nom: u16,
    drapeaux: u16,
    langue: u16,
    donnees: &[u8],
) {
    res.extend_from_slice(&(donnees.len() as u32).to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    // type et nom sous forme de nombres : 0xFFFF puis l'identifiant
    for mot in [0xFFFF, genre, 0xFFFF, nom] {
        res.extend_from_slice(&mot.to_le_bytes());
    }
    res.extend_from_slice(&0u32.to_le_bytes()); // version des données
    res.extend_from_slice(&drapeaux.to_le_bytes());
    res.extend_from_slice(&langue.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes()); // version
    res.extend_from_slice(&0u32.to_le_bytes()); // caractéristiques
    res.extend_from_slice(donnees);
    while !res.len().is_multiple_of(4) {
        res.push(0);
    }
}

/// Transforme le contenu d'un fichier `.ico` en fichier `.res` : chaque image devient
/// un `RT_ICON`, puis un `RT_GROUP_ICON` (identifiant 1) les rassemble.
pub fn ressource_icone(ico: &[u8]) -> Result<Vec<u8>, String> {
    if lire_u16(ico, 0) != Some(0) || lire_u16(ico, 2) != Some(1) {
        return Err("en-tête .ico invalide (attendu 0 puis 1)".into());
    }
    let n = lire_u16(ico, 4).ok_or("en-tête .ico tronqué")? as usize;
    if n == 0 || n > 64 {
        return Err(format!("nombre d'images .ico invalide : {n}"));
    }
    let mut res = Vec::new();
    // Un en-tête vide (32 octets) marque le fichier comme .res 32 bits ; sans lui,
    // cvtres/link.exe refuse le fichier (LNK1136).
    ajouter_ressource(&mut res, 0, 0, 0, 0, &[]);
    let mut groupe = Vec::with_capacity(6 + 14 * n);
    groupe.extend_from_slice(&0u16.to_le_bytes()); // réservé
    groupe.extend_from_slice(&1u16.to_le_bytes()); // type : icône
    groupe.extend_from_slice(&(n as u16).to_le_bytes());
    for i in 0..n {
        let e = 6 + 16 * i;
        let taille = lire_u32(ico, e + 8).ok_or("entrée .ico tronquée")? as usize;
        let decalage = lire_u32(ico, e + 12).ok_or("entrée .ico tronquée")? as usize;
        if taille == 0 {
            return Err(format!("image .ico {} vide", i + 1));
        }
        let fin = decalage.checked_add(taille).ok_or("taille d'image .ico invalide")?;
        let image = ico
            .get(decalage..fin)
            .ok_or("image .ico hors du fichier")?;
        let id = u16::try_from(i + 1).map_err(|_| "trop d'images .ico")?;
        ajouter_ressource(&mut res, RT_ICON, id, DRAPEAUX_ICONE, LANGUE, image);
        // largeur, hauteur, couleurs, réservé, plans, bits et taille : recopiés tels quels,
        // puis l'identifiant du RT_ICON à la place du décalage dans le fichier .ico.
        groupe.extend_from_slice(ico.get(e..e + 12).ok_or("entrée .ico tronquée")?);
        groupe.extend_from_slice(&id.to_le_bytes());
    }
    ajouter_ressource(
        &mut res,
        RT_GROUP_ICON,
        1,
        DRAPEAUX_GROUPE,
        LANGUE,
        &groupe,
    );
    Ok(res)
}
