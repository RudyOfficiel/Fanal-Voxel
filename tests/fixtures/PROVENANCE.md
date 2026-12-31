# Provenance des fixtures de sauvegarde (lot G2)

Ces fichiers sont des **sauvegardes de référence du format FANAL 1.7.0** relues par
`tests/fixtures_g2.rs`. Ne pas les modifier ni les éditer à la main. Détail complet :
[`docs/G2-FIXTURES-DURABLES.md`](../../docs/G2-FIXTURES-DURABLES.md).

- **Générées le** : 31 décembre 2026, sur VM Linux x86_64 (Ubuntu 24.04.5), Rust 1.101.0.
- **Code source** : commit `1ffa072`, paquet `fanal` 1.7.0, code de sauvegarde inchangé.
- **Générateur** : tests manuels ignorés `reference_p31c3_creer` et
  `reference_p31c4_creer` (aucune retouche des fichiers produits).

```sh
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p tests/fixtures
FANAL_P31C3_REF="$PWD/tests/fixtures/sauvegarde_p31c3" \
  cargo test --locked --test sauvegarde_p31c3 reference_p31c3_creer -- --ignored --exact
FANAL_P31C4_REF="$PWD/tests/fixtures/sauvegarde_p31c4" \
  cargo test --locked --test sauvegarde_p31c4 reference_p31c4_creer -- --ignored --exact
```

## Contenu et empreintes SHA-256

| Fichier | Taille (octets) | SHA-256 |
|---|---:|---|
| `sauvegarde_p31c3/monde.json` | 6 983 | `e9ebd390a08d9e939ab94b575ae91860b4b74db2e23884ea7880f49051d52828` |
| `sauvegarde_p31c3/regions/r.0.0.fnl` | 13 115 | `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7` |
| `sauvegarde_p31c4/monde.json` | 6 994 | `8c4fe1944be863966490547fec4b0f88bc0205f459081476767e24ab7922f894` |
| `sauvegarde_p31c4/regions/r.-1.0.fnl` | 13 284 | `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c` |
| `sauvegarde_p31c4/regions/r.0.-1.fnl` | 17 988 | `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925` |
| `sauvegarde_p31c4/regions/r.0.0.fnl` | 25 637 | `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d` |

- `sauvegarde_p31c3` : monde « Sauvegarde P3.1-C3 », graine 7, une région, une colonne.
- `sauvegarde_p31c4` : monde « Sauvegarde P3.1-C4 », graine `fanal` (1560805983), trois
  régions, quatre colonnes, foyer du premier phare généré en `(48, 90, -86)`.
- Les deux `monde.json` sont identiques aux références F3, au champ `version` près
  (`1.7.0` au lieu de `1.6.0`). Ce ne sont pas des sauvegardes historiques d'une version
  antérieure.
- `regions/r.0.0.fnl` de C4 contient deux colonnes ; l'ordre d'écriture dans le fichier
  n'est pas garanti par le format (`HashMap`). Toute régénération peut inverser les deux
  colonnes : le contenu par colonne reste identique.
- `*.fnl` est marqué `binary` dans `.gitattributes` pour préserver les octets sous Windows.
