//! Compatibilité inter-crates entre `fanal` et `fanal-protocol`
//! (lots P3.1-C1 à P3.1-C3).

use fanal::blocks::Snd;
use fanal::entree_simulation::EntreeSimulation;
use fanal::items::{self, Stack};
use fanal::nef::{Nef, NefS};
use fanal::reseau;
use fanal::stats;
use fanal::survie::{Furnace, Open, Sfx};
use fanal_protocol as proto;

#[test]
fn reexports_de_reseau_et_stats_restent_compatibles() {
    assert_eq!(reseau::VERSION_PROTOCOLE, proto::VERSION_PROTOCOLE);
    assert_eq!(reseau::VERSION_PROTOCOLE, 2);
    assert_eq!(reseau::PORT_DEFAUT, proto::PORT_DEFAUT);
    assert_eq!(reseau::PORT_DEFAUT, 7777);
    assert_eq!(reseau::MAX_JOUEURS, proto::MAX_JOUEURS);
    assert_eq!(reseau::MAX_JOUEURS, 4);
    assert_eq!(proto::TAILLE_MAX_TRAME, 16 * 1024 * 1024);

    // Même type BlocReseau des deux côtés : affectation directe, sans conversion.
    let b: reseau::BlocReseau = proto::BlocReseau {
        x: 1,
        y: -2,
        z: 3,
        s: 400,
    };
    let p: proto::BlocReseau = b;
    assert_eq!(
        serde_json::to_string(&p).unwrap(),
        r#"{"x":1,"y":-2,"z":3,"s":400}"#
    );

    // Même type InstantaneIgnore via stats et via fanal_protocol.
    let i: stats::InstantaneIgnore = proto::InstantaneIgnore::Doublon;
    assert_eq!(i, proto::InstantaneIgnore::Doublon);
    let s = stats::StatsReseau::new();
    s.instantane_ignore(i);
    assert_eq!(s.resume().inst_doublons, 1);
}

#[test]
fn trames_et_filtrage_protocole_utilises_avec_le_jeu() {
    let b = proto::BlocReseau {
        x: -5,
        y: 64,
        z: 9,
        s: 17,
    };
    let mut buf = proto::trame(&b).unwrap();
    buf.extend_from_slice(&proto::trame(&b).unwrap());
    let d1 = proto::extraire_trame(&mut buf).unwrap().unwrap();
    let relu: reseau::BlocReseau = serde_json::from_slice(&d1).unwrap();
    assert_eq!((relu.x, relu.y, relu.z, relu.s), (-5, 64, 9, 17));
    let d2 = proto::extraire_trame(&mut buf).unwrap().unwrap();
    assert_eq!(d1, d2);
    assert!(buf.is_empty());

    let mut dernier = None;
    assert!(proto::instantane_plus_recent(&mut dernier, 10));
    assert!(!proto::instantane_plus_recent(&mut dernier, 10));
    assert_eq!(
        proto::classer_instantane(dernier, 9),
        Some(proto::InstantaneIgnore::Obsolete)
    );
    assert_eq!(reseau::RoleJeu::default(), reseau::RoleJeu::Solo);
}

#[test]
fn types_deplaces_identiques_et_message_invite_entree() {
    // Mêmes types des deux côtés : affectation directe, sans conversion.
    let e: reseau::EntreeJoueur = proto::EntreeJoueur {
        avant: 1,
        renaitre: true,
        ..Default::default()
    };
    let e_proto: proto::EntreeJoueur = e.clone();
    let u: reseau::EntreeUdp = proto::EntreeUdp::new(2, 9, e_proto);
    let u_proto: proto::EntreeUdp = u.clone();
    assert_eq!(
        (u_proto.id(), u_proto.seq(), u_proto.entree().renaitre),
        (2, 9, true)
    );

    let p: reseau::PanneauReseau = proto::PanneauReseau::Coffre([1, -2, 3]);
    let p_proto: proto::PanneauReseau = p;
    assert_eq!(p_proto, proto::PanneauReseau::Coffre([1, -2, 3]));

    let nef: proto::NefReseau = reseau::NefReseau {
        pos: [1.0, 2.0, 3.0],
        prev: [0.0; 3],
        turn: 0.5,
    };
    let _nef_fanal: reseau::NefReseau = nef;
    let barque: reseau::BarqueReseau = proto::BarqueReseau {
        p: [0.0; 3],
        yaw: 0.0,
        v: [0.0; 3],
        ram: [0.0; 2],
        amp: [0.0; 2],
        flot: false,
        houle: 0.0,
    };
    let _barque_proto: proto::BarqueReseau = barque;
    let levi: proto::LeviReseau = reseau::LeviReseau {
        p: [0.0; 3],
        vel: [0.0; 3],
        path: Vec::new(),
        st: 0,
        t: 0.0,
        jaw: 0.0,
        flash: [0.0; 5],
        gone: 0,
        turn: 0.0,
        age: 0.0,
    };
    let _levi_fanal: reseau::LeviReseau = levi;
    let dard: reseau::DardReseau = proto::DardReseau {
        p: [0.0; 3],
        v: [0.0; 3],
    };
    let _dard_proto: proto::DardReseau = dard;
    let mob_json = r#"{"k":1,"var":2,"p":[0.0,0.0,0.0],"yaw":0.0,"hp":1.0,"tame":false,"seed":0.0,"st":0,"st_t":0.0,"age":0.0,"walk":0.0,"amp":0.0,"hurt":0.0,"dead":0.0,"size":1.0,"wet":false,"ground":true,"home":[0,0,0]}"#;
    let mob: proto::MobReseau = serde_json::from_str(mob_json).unwrap();
    let mob_fanal: reseau::MobReseau = mob;
    assert_eq!(serde_json::to_string(&mob_fanal).unwrap(), mob_json);

    // MessageInvite::Entree avec le type du protocole : JSON et trame TCP inchangés.
    let m = reseau::MessageInvite::Entree(proto::EntreeUdp::new(
        3,
        42,
        proto::EntreeJoueur {
            avant: -1,
            ..Default::default()
        },
    ));
    let json = serde_json::to_vec(&m).unwrap();
    let relu: reseau::MessageInvite = serde_json::from_slice(&json).unwrap();
    match relu {
        reseau::MessageInvite::Entree(e) => {
            assert_eq!((e.id(), e.seq(), e.entree().avant), (3, 42, -1));
            let s = std::str::from_utf8(&json).unwrap();
            assert!(s.starts_with(r#"{"t":"Entree","id":3,"seq":42,"entree":{"avant":-1,"#));
        }
        _ => panic!("variante Entree attendue"),
    }
    let mut buf = proto::trame(&m).unwrap();
    let d = proto::extraire_trame(&mut buf).unwrap().unwrap();
    assert_eq!(d, json);
}

#[test]
fn conversions_entrees_et_panneaux_cote_fanal() {
    let c = EntreeSimulation {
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
        molette: 2.0,
        regard: [3.0, -4.0],
        case: Some(5),
        lacher: true,
        allumer: true,
        annuler: true,
        forme: true,
        vol: true,
        ..Default::default()
    };
    let e = reseau::entree_depuis_commandes(&c);
    assert_eq!((e.avant, e.cote, e.case), (-1, 1, 5));
    assert!(e.saut && e.saut_presse && e.gauche_pressee && e.forme && e.vol);
    assert_eq!(
        (e.molette, e.regard, e.lacher && e.allumer && e.annuler),
        (2.0, [3.0, -4.0], true)
    );
    assert!(!e.renaitre);
    let r = reseau::entree_vers_commandes(&e);
    assert_eq!((r.avant, r.cote, r.case), (-1, 1, Some(5)));
    assert!(r.saut && r.saut_presse && r.gauche_pressee && r.milieu_presse);
    assert_eq!((r.molette, r.regard), (2.0, [3.0, -4.0]));

    // Saut pressé sans saut tenu : impulsion ignorée, comme avant.
    let mut sans_saut = e.clone();
    sans_saut.saut = false;
    assert!(!reseau::entree_vers_commandes(&sans_saut).saut_presse);
    // Case hors 0..=8 : ignorée.
    let mut case_haute = e.clone();
    case_haute.case = 9;
    assert_eq!(reseau::entree_vers_commandes(&case_haute).case, None);
    let mut case_neg = e.clone();
    case_neg.case = -1;
    assert_eq!(reseau::entree_vers_commandes(&case_neg).case, None);

    // Panneaux : les 8 variantes font l'aller-retour sans perte.
    let cas = [
        (None, proto::PanneauReseau::Aucun),
        (Some(Open::Bag), proto::PanneauReseau::Sac),
        (Some(Open::Bench), proto::PanneauReseau::Etabli),
        (
            Some(Open::Chest(glam::IVec3::new(1, -2, 3))),
            proto::PanneauReseau::Coffre([1, -2, 3]),
        ),
        (
            Some(Open::Furnace(glam::IVec3::new(4, 5, 6))),
            proto::PanneauReseau::Fourneau([4, 5, 6]),
        ),
        (
            Some(Open::Phare(glam::IVec3::new(7, 8, 9))),
            proto::PanneauReseau::Phare([7, 8, 9]),
        ),
        (Some(Open::Book), proto::PanneauReseau::Carnet),
        (
            Some(Open::Troc([1, 2, 3], 4)),
            proto::PanneauReseau::Troc([1, 2, 3], 4),
        ),
    ];
    for (open, attendu) in cas {
        let p = reseau::panneau_depuis_open(open);
        assert_eq!(p, attendu);
        assert_eq!(reseau::panneau_vers_open(p), open);
    }
}

#[test]
fn types_p31c3_identiques_et_fonctions_cote_fanal() {
    // Mêmes types des deux côtés : affectation directe, sans DTO ni conversion.
    let s: Stack = proto::Stack::new(items::BAIES, 12);
    let s_proto: proto::Stack = s;
    assert_eq!(s_proto.id, items::BAIES);
    assert_eq!(s_proto.n, 12);
    let s_back: Stack = s_proto;
    assert_eq!(s_back, s);

    // La règle de fusion des piles reste dans fanal (`items::fits`), plus en méthode.
    assert!(items::fits(
        &Stack::new(items::BAIES, 2),
        &Stack::new(items::BAIES, 3)
    ));
    assert!(!items::fits(
        &Stack::new(items::BAIES, 2),
        &Stack::new(items::HOUILLE, 3)
    ));
    assert!(!items::fits(
        &Stack {
            id: items::BAIES,
            n: 2,
            d: 1
        },
        &Stack::new(items::BAIES, 3)
    ));
    let outil = Stack::new(items::tool_id(0, 0), 1);
    assert!(!items::fits(&outil, &outil), "outil non empilable");
    // `assainir_pile` reste dans fanal et refuse les identifiants inconnus.
    assert!(items::assainir_pile(&Stack::new(999, 1)).is_none());
    assert!(items::assainir_pile(&Stack::new(items::BAIES, 65)).is_none());

    let f_fanal: Furnace = proto::Furnace {
        s: [
            proto::Stack::new(items::BAIES, 2),
            proto::Stack::default(),
            proto::Stack::default(),
        ],
        burn: 1.0,
        burn_max: 80.0,
        cook: 0.5,
    };
    let f_proto: proto::Furnace = f_fanal;
    assert_eq!(f_proto.burn_max, 80.0);
    let smd_fanal: Snd = proto::Snd::Wood;
    let smd_proto: proto::Snd = smd_fanal;
    assert_eq!(smd_proto, proto::Snd::Wood);
    let sfx_fanal: Sfx = proto::Sfx::Step(proto::Snd::Wood);
    let sfx_proto: proto::Sfx = sfx_fanal;
    assert_eq!(sfx_proto, proto::Sfx::Step(proto::Snd::Wood));
    let nef_fanal: NefS = proto::NefS {
        pos: [1.0, 2.0, 3.0],
        blocks: vec![([0, 0, 0], 5)],
        chests: vec![([0, 0, 0], vec![proto::Stack::new(items::BAIES, 2)])],
        furnaces: vec![([1, 0, 0], f_proto.clone())],
    };
    let nef_proto: proto::NefS = nef_fanal.clone();
    assert_eq!(nef_proto.pos, [1.0, 2.0, 3.0]);
    assert_eq!(nef_proto.blocks, nef_fanal.blocks);
    // `fanal::nef::Nef::load` et `store` restent le passage jeu <-> données.
    let n = Nef::load(&nef_fanal);
    let store: NefS = n.store();
    assert_eq!(store.pos, nef_fanal.pos);
    assert_eq!(store.chests, nef_fanal.chests);
    assert_eq!(store.furnaces, nef_fanal.furnaces);
    assert_eq!(store.blocks, nef_fanal.blocks);

    let _: reseau::ConteneurReseau = proto::ConteneurReseau {
        pos: [0, 0, 0],
        coffre: None,
        fourneau: None,
    };
    let _: proto::EtatLocalInvite = serde_json::from_str("{}").unwrap();
    let _: reseau::DropReseau = proto::DropReseau {
        p: [0.0; 3],
        s: proto::Stack::default(),
        age: 0.0,
    };
    let _: proto::EtatJoueur = serde_json::from_str(
        r#"{"id":0,"pos":[0.0,0.0,0.0],"prev":[0.0,0.0,0.0],"yaw":0.0,"pitch":0.0,"sel":0,"hp":20.0,"food":20.0,"air":10.0,"lit":true,"inv":[],"equipped":[{"id":0,"n":0,"d":0},{"id":0,"n":0,"d":0}],"swing":0.0,"sneak":0.0,"tenue":0}"#,
    )
    .unwrap();
    let _: proto::EtatReseau = proto::EtatReseau::default();
    let _: reseau::MessageInvite =
        proto::MessageInvite::EtatLocal(serde_json::from_str("{}").unwrap());
}

#[test]
fn messages_complets_p31c3_tcp_et_udp() {
    // MessageInvite::EtatLocal complet, avec conteneur et piles, encodé en trame TCP.
    let etat = proto::EtatLocalInvite {
        seq: 11,
        inv: vec![proto::Stack::new(items::BAIES, 3)],
        equipped: [
            proto::Stack::new(items::MANTEAU_F, 1),
            proto::Stack::new(items::FANAL, 1),
        ],
        open: proto::PanneauReseau::Coffre([1, 2, 3]),
        conteneur: Some(proto::ConteneurReseau {
            pos: [1, 2, 3],
            coffre: Some(vec![proto::Stack::new(items::BAIES, 3)]),
            fourneau: None,
        }),
    };
    let msg = reseau::MessageInvite::EtatLocal(etat.clone());
    let msg_proto: proto::MessageInvite = msg.clone();
    let json = serde_json::to_vec(&msg_proto).unwrap();
    let relu: reseau::MessageInvite = serde_json::from_slice(&json).unwrap();
    match relu {
        reseau::MessageInvite::EtatLocal(e) => {
            assert_eq!(e, etat);
            let c = e.conteneur.as_ref().unwrap();
            let ok = reseau::assainir_conteneur(c).unwrap();
            let ch = ok.coffre.unwrap();
            assert_eq!(ch.len(), 27);
            assert_eq!(ch[0], proto::Stack::new(items::BAIES, 3));
        }
        _ => panic!("variante EtatLocal attendue"),
    }
    let mut buf = proto::trame(&msg).unwrap();
    let d = proto::extraire_trame(&mut buf).unwrap().unwrap();
    assert_eq!(d, json);

    // La désérialisation réussit pour des données métier invalides ; c'est
    // `assainir_conteneur` côté fanal qui les refuse ensuite.
    let brut: proto::ConteneurReseau =
        serde_json::from_str(r#"{"pos":[1,2,3],"coffre":[{"id":999,"n":1}]}"#).unwrap();
    assert!(reseau::assainir_conteneur(&brut).is_none());
    let deux: proto::ConteneurReseau = serde_json::from_str(
        r#"{"pos":[1,2,3],"coffre":[],"fourneau":{"burn":0.0,"burn_max":0.0,"cook":0.0}}"#,
    )
    .unwrap();
    assert!(reseau::assainir_conteneur(&deux).is_none());
    let msg_brut = proto::MessageInvite::EtatLocal(proto::EtatLocalInvite {
        seq: 1,
        inv: vec![proto::Stack::new(999, 1)],
        equipped: [proto::Stack::default(); 2],
        open: proto::PanneauReseau::Aucun,
        conteneur: None,
    });
    let relu: proto::MessageInvite =
        serde_json::from_str(&serde_json::to_string(&msg_brut).unwrap()).unwrap();
    match relu {
        proto::MessageInvite::EtatLocal(e) => assert_eq!(e.inv[0].id, 999),
        _ => panic!("variante EtatLocal attendue"),
    }

    // MessageHote::Nefs complet, avec NefS et ses fourneaux/coffres.
    let nef_s = proto::NefS {
        pos: [20.0, 108.0, 20.0],
        blocks: vec![([0, 0, 0], 5), ([1, 0, 0], 12)],
        chests: vec![([1, 0, 0], vec![proto::Stack::new(items::ECLAT, 4)])],
        furnaces: vec![(
            [0, 0, 1],
            proto::Furnace {
                s: [
                    proto::Stack::new(items::FER_BRUT, 2),
                    proto::Stack::new(items::HOUILLE, 1),
                    proto::Stack::default(),
                ],
                burn: 20.0,
                burn_max: 80.0,
                cook: 0.5,
            },
        )],
    };
    let mh = reseau::MessageHote::Nefs { nefs: vec![nef_s] };
    let jh = serde_json::to_string(&mh).unwrap();
    let relu_h: reseau::MessageHote = serde_json::from_str(&jh).unwrap();
    assert_eq!(serde_json::to_string(&relu_h).unwrap(), jh);
    match relu_h {
        reseau::MessageHote::Nefs { nefs } => {
            assert_eq!(nefs.len(), 1);
            assert_eq!(nefs[0].pos, [20.0, 108.0, 20.0]);
            assert_eq!(nefs[0].blocks, vec![([0, 0, 0], 5), ([1, 0, 0], 12)]);
            assert_eq!(
                nefs[0].furnaces[0].1.s[1],
                proto::Stack::new(items::HOUILLE, 1)
            );
            let recharge = Nef::load(&nefs[0]).store();
            assert_eq!(recharge.chests, nefs[0].chests);
        }
        _ => panic!("variante Nefs attendue"),
    }

    // MessageHote::Etat (repli TCP) avec un EtatReseau complet, joueur, conteneur, son.
    let etat_json = r#"{"t":"Etat","tick":3,"temps":12.5,"joueurs":[{"open":{"Fourneau":[4,5,6]},"seq_invite":4,"id":0,"pos":[1.0,2.0,3.0],"prev":[1.0,2.0,2.5],"yaw":0.5,"pitch":-0.25,"sel":2,"hp":19.0,"food":18.0,"air":10.0,"lit":true,"inv":[{"id":264,"n":3,"d":0}],"equipped":[{"id":0,"n":0,"d":0},{"id":0,"n":0,"d":0}],"swing":0.0,"sneak":0.0,"tenue":1,"bord":null,"mort":""}],"conteneurs":[{"pos":[4,5,6],"coffre":null,"fourneau":{"s":[{"id":258,"n":2,"d":0},{"id":257,"n":1,"d":0},{"id":0,"n":0,"d":0}],"burn":5.0,"burn_max":80.0,"cook":1.5}}],"drops":[{"p":[1.0,2.0,3.0],"s":{"id":264,"n":3,"d":0},"age":0.5}],"sons":[[{"Step":"Wood"},[1.0,2.0,3.0],0.25]]}"#;
    let relu_h: reseau::MessageHote = serde_json::from_str(etat_json).unwrap();
    let reencode = serde_json::to_string(&relu_h).unwrap();
    match serde_json::from_str::<reseau::MessageHote>(&reencode).unwrap() {
        reseau::MessageHote::Etat(e) => {
            assert_eq!(e.tick, 3);
            assert_eq!(e.temps, 12.5);
            assert_eq!(e.joueurs.len(), 1);
            assert_eq!(e.joueurs[0].inv[0], proto::Stack::new(items::BAIES, 3));
            assert_eq!(e.conteneurs.len(), 1);
            assert_eq!(e.conteneurs[0].pos, [4, 5, 6]);
            assert_eq!(e.drops[0].s, proto::Stack::new(items::BAIES, 3));
            assert_eq!(e.sons[0].0, proto::Sfx::Step(proto::Snd::Wood));
            assert_eq!(e.sons[0].1, Some([1.0, 2.0, 3.0]));
            // Le conteneur désérialisé passe la validation métier côté fanal.
            assert!(reseau::assainir_conteneur(&e.conteneurs[0]).is_some());
        }
        _ => panic!("variante Etat attendue"),
    }
    // Les champs par défaut de l'instantané restent acceptés (anciens hôtes).
    let minimal: reseau::MessageHote = serde_json::from_str(r#"{"t":"Etat","tick":1}"#).unwrap();
    match minimal {
        reseau::MessageHote::Etat(e) => {
            assert_eq!(e.tick, 1);
            assert!(e.joueurs.is_empty());
            assert!(e.sons.is_empty());
        }
        _ => panic!("variante Etat attendue"),
    }
}
