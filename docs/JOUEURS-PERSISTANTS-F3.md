# Joueurs persistants — lot F3

Ce document décrit l'identité et le stockage séparé des joueurs réseau ajoutés au
lot F3. Les formats existants ne changent pas : `monde.json` garde ses 52 clés et le
joueur 0, les régions restent en `FANALRG1`, et le protocole réseau V2 reste intact
(aucun champ, aucune trame, aucun message JSON modifié).

## Fichiers

- `monde.json` : monde et joueur 0 (hôte ou propriétaire), comme avant.
- `regions/r.X.Z.fnl` : blocs modifiés, format `FANALRG1` inchangé.
- `joueurs/<uuid>.json` : profil d'un joueur réseau (invité d'un monde hébergé ou
  joueur d'un serveur dédié), créé seulement quand un tel joueur est sauvegardé.
  Un monde solo ne crée donc pas de dossier `joueurs/`.
- `joueurs/<uuid>.json.bak` : dernière version lisible précédente, écrite avant
  remplacement atomique (`save::ecrire_atomique`, fichier `.tmp`, `sync_all`, puis
  renommage).

Un ancien monde sans dossier `joueurs/` s'ouvre et se sauvegarde sans conversion.
Un fichier principal illisible est repris depuis `.bak` et restauré ; un fichier
portant une version de format future est ignoré sans être écrasé par le `.bak`, et
toute nouvelle écriture sur ce fichier est refusée (erreur signalée, fichier conservé).

## Format du profil

```json
{
  "version": 1,
  "id": "6f1c2c53-8a8e-5d55-9a6b-1f4f6e7d8c90",
  "nom": "Alpha",
  "pos": [12.5, 101.0, -3.25],
  "yaw": 1.25,
  "pitch": -0.5,
  "inv": [{ "id": 0, "n": 0, "d": 0 }],
  "sel": 0,
  "equipped": [
    { "id": 0, "n": 0, "d": 0 },
    { "id": 0, "n": 0, "d": 0 }
  ],
  "hp": 20.0,
  "food": 20.0,
  "air": 12.0,
  "lit": true,
  "deaths": 0
}
```

- `inv` est ramené à 36 piles ; les piles inconnues ou hors limites sont vidées par
  `items::assainir_pile`.
- `equipped` ne garde qu'un manteau (`MANTEAU_F..=MANTEAU_R`) et un fanal (`FANAL`
  ou `GRAND_FANAL`) valides.
- `hp` est borné à `1..=20` (un joueur mort est sauvegardé avec 20 et revient au point
  de réapparition du monde), `food` à `0..=20`, `air` à `0..=12`, `pitch` à
  `±1,553`, `sel` à `0..=8`, les angles non finis retombent à 0.
- `deaths` est le compteur de morts du joueur (seule statistique par joueur suivie
  aujourd'hui ; les champs futurs restent additifs grâce à `#[serde(default)]`).
- Les états transitoires (panneau ouvert, barque, néf, minage, mort en cours, etc.)
  ne sont pas persistés : le joueur revient disponible à la connexion.

Le code vit dans `src/profil_joueur.rs` (`ProfilJoueur`, `lire_profil`,
`ecrire_profil`, `chemin_profil`) et s'intègre à `Game` dans `src/joueur.rs`
(`accueillir_joueur_reseau`, `sauvegarder_profil_joueur`,
`sauvegarder_profils_reseau`).

## Identité réseau en protocole V2

`Bonjour` ne transporte que `nom`, `udp` et `proto`. Pour ne pas modifier le
protocole V2, l'identité d'un joueur réseau est un UUID déterministe dérivé de son
nom nettoyé (`identite_depuis_nom` : UUID de forme v5, hachage FNV-1a 128 bits sur
le nom sans caractères de contrôle, borné à 20 caractères, sans espaces de bord et
insensible à la casse). Le même nom retrouve donc le même fichier
`joueurs/<uuid>.json`, y compris sur une autre machine ou après un redémarrage.

Limites assumées de cette clé :

- deux joueurs qui choisissent exactement le même nom partagent le même profil ;
  s'ils sont connectés en même temps, le dernier à sauvegarder l'emporte ;
- changer de nom crée un nouveau profil (l'ancien reste dans `joueurs/`) ;
- il n'y a ni secret, ni authentification, ni jeton de reconnexion : un joueur qui
  connaît un nom peut reprendre le profil correspondant ;
- la reconnexion complète après coupure, avec identité opaque fournie par le client,
  appartient au lot F6 et demandera une décision sur l'évolution du protocole.

## Cycle de vie

1. **Connexion** (`EvtHote::Connexion { id, nom }` dans `SessionHote::evenements`) :
   `Game::accueillir_joueur_reseau(id, nom)` réinitialise le slot (un nouveau venu ne
   reprend jamais l'état d'un ancien occupant), calcule l'identité et charge le
   profil existant s'il y en a un. Le nom affiché est le nom courant.
2. **Sauvegarde** :
   - à la déconnexion, avant `retirer_joueur_reseau` ;
   - dans `Game::save` (sauvegarde manuelle, autosave de l'hôte, arrêt du serveur
     dédié) pour chaque joueur réseau actif ;
   - jamais chez un invité (`role == RoleJeu::Invite`), qui n'a pas de dossier de
     monde. Le serveur dédié partage `SessionHote` et écrit donc dans
     `joueurs/` du dossier du monde.
3. **Erreurs** : un échec d'écriture de profil est journalisé, affiché en toast et
   met `derniere_sauvegarde_ok` à faux dans `Game::save` (le serveur dédié renvoie
   alors son code d'échec de sauvegarde).

## Compatibilité et tests

- `tests/meta_p31f3.rs` vérifie toujours les 52 clés de `monde.json`.
- `tests/sauvegarde_p31c3.rs` et `tests/sauvegarde_p31c4.rs` restent les verrous des
  formats `monde.json` et `FANALRG1`.
- Nouveaux tests F3 :
  - `profil_joueur::tests` : identité stable/UUID valide, aller-retour atomique avec
    `.bak`, reprise après corruption et assainissement, refus des identités/versions
    invalides ;
  - `joueur::tests` : sauvegarde solo sans dossier `joueurs/` et 52 clés, aller-retour
    d'un invité par identité, réutilisation d'un slot sans héritage, sauvegarde à la
    déconnexion et mort au spawn, échec d'écriture signalé ;
  - `session::tests::session_accueille_et_sauvegarde_le_profil_d_un_invite` : vrai
    invité réseau accueilli par `SessionHote`, profil écrit à la déconnexion ;
  - `serveur_dedie_sauvegarde_le_profil_d_un_invite` : vrai processus
    `fanal-server`, inventaire d'un invité sauvegardé dans `joueurs/<uuid>.json`.

## Limites restantes

- Le serveur dédié conserve le joueur 0 inactif dans `Meta` (`monde.json`) pour ne pas
  changer le format ni casser les tests de compatibilité. **Décision G1
  (`docs/SAUVEGARDES-G1.md`, règle R6) : ce placeholder est maintenu** ; le retirer
  imposerait un nouveau format et une migration, hors périmètre actuel.
- Les profils ne contiennent pas encore les listes de progression du carnet ni
  d'autres statistiques par joueur qui n'existent pas encore dans `Joueur`.
- Le chargement des colonnes autour de plusieurs joueurs (F4), la synchronisation
  mesurée (F5) et la reconnexion robuste (F6) restent ouverts.
