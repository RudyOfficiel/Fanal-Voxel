//! Caractérisation P3.1-F3 : création d'un monde réel, écriture de `monde.json`,
//! version 1.7.1 et rechargement/sauvegarde sans changement.
//!
//! Un seul test dans ce fichier : la variable `FANAL_MONDES` est propre au
//! processus de ce binaire de test et n'interfère pas avec les autres tests.

use fanal::game::{list_worlds, Game, Meta, OptionsMonde};
use std::path::PathBuf;

struct Dossier(PathBuf);

impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let p = std::env::temp_dir().join(format!("fanal-meta-p31f3-{}-{nom}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Dossier(p)
    }
}

impl Drop for Dossier {
    fn drop(&mut self) {
        std::env::remove_var("FANAL_MONDES");
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lire_json(p: &std::path::Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

#[test]
fn creation_reelle_version_1_6_0_relecture_et_sauvegarde() {
    let d = Dossier::neuf("monde");
    std::env::set_var("FANAL_MONDES", &d.0);

    // Création par le chemin normal du jeu (écrit tout de suite `monde.json`).
    let g = Game::create_opts(
        "Version P31F3",
        "graine-p31f3",
        false,
        1,
        OptionsMonde::default(),
    );
    assert_eq!(g.meta.version, "1.7.1", "version du monde créé");
    assert_eq!(g.meta.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(g.meta.name, "Version P31F3");
    assert!(g.meta.pvp, "pvp activé par défaut à la création");
    assert!(!g.meta.fresh, "fresh retombe à false après ouverture");
    assert_eq!(
        g.meta.seed,
        fanal::gen::seed_from("graine-p31f3") & 0x7FFF_FFFF
    );
    let dir = g.dir.clone().expect("dossier du monde");
    let fichier = dir.join("monde.json");
    assert!(fichier.is_file(), "monde.json créé");
    assert!(
        !dir.join("monde.json.bak").exists(),
        "aucune sauvegarde antérieure"
    );

    let v1 = lire_json(&fichier);
    assert_eq!(v1.as_object().unwrap().len(), 52, "52 clés dans monde.json");
    assert_eq!(v1["version"], "1.7.1");
    assert_eq!(v1["pvp"], true);
    assert_eq!(v1["name"], "Version P31F3");
    assert_eq!(v1["seed"], g.meta.seed);
    let meta: Meta = serde_json::from_slice(&std::fs::read(&fichier).unwrap()).unwrap();
    let graine = meta.seed;
    assert_eq!(graine, g.meta.seed);
    assert_eq!(meta.version, "1.7.1");
    drop(g);

    // Rechargement du même monde, modification d'un champ conservé, sauvegarde.
    let mut g2 = Game::open(Some(dir.clone()), meta, 1);
    assert_eq!(
        g2.meta.version, "1.7.1",
        "version conservée au rechargement"
    );
    g2.meta.name = "Version P31F3 bis".into();
    g2.save();
    assert!(g2.derniere_sauvegarde_ok, "seconde sauvegarde réussie");

    let v2 = lire_json(&fichier);
    assert_eq!(v2.as_object().unwrap().len(), 52);
    assert_eq!(v2["version"], "1.7.1", "version conservée après sauvegarde");
    assert_eq!(v2["name"], "Version P31F3 bis");
    assert_eq!(v2["pvp"], true);
    assert_eq!(v2["seed"], graine);
    let bak = dir.join("monde.json.bak");
    assert!(bak.is_file(), "ancienne sauvegarde conservée");
    let vb = lire_json(&bak);
    assert_eq!(vb.as_object().unwrap().len(), 52);
    assert_eq!(vb["version"], "1.7.1");
    assert_eq!(vb["name"], "Version P31F3");

    // Le monde apparaît dans la liste avec la bonne version.
    let l = list_worlds();
    let (_, m) = l
        .iter()
        .find(|(p, _)| p == &dir)
        .expect("monde listé par list_worlds");
    assert_eq!(m.version, "1.7.1");
    assert_eq!(m.name, "Version P31F3 bis");
    assert!(m.pvp);

    // Relecture finale identique.
    let meta3: Meta = serde_json::from_slice(&std::fs::read(&fichier).unwrap()).unwrap();
    assert_eq!(meta3.version, "1.7.1");
    assert_eq!(meta3.name, "Version P31F3 bis");
    assert_eq!(meta3.seed, graine);
}
