//! Album photo : lister, revoir, encadrer dans le monde et supprimer les photos prises avec F2.
use crate::blocks::*;
use crate::game::Game;
use crate::items;
use crate::survie::Sfx;
use glam::IVec3;
use std::path::{Path, PathBuf};

/// Dossier des photos : `mondes/photos`.
pub fn dossier() -> PathBuf {
    crate::save::root().join("photos")
}

/// Photos présentes, de la plus récente à la plus ancienne.
pub fn liste() -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dossier()) else {
        return vec![];
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .collect();
    v.sort_by(|a, b| {
        b.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .cmp(&a.file_name().unwrap_or_default().to_string_lossy())
    });
    v
}

/// Supprime une photo de l'album (seulement un PNG du dossier des photos).
pub fn supprimer(p: &Path) -> bool {
    let Some(nom) = p.file_name() else {
        return false;
    };
    let cible = dossier().join(nom);
    if cible.is_file() {
        std::fs::remove_file(cible).is_ok()
    } else {
        false
    }
}

impl Game {
    /// Pose un cadre photo sur le mur visé (ou le sol devant soi) et retient l'image choisie.
    pub fn encadrer_photo(&mut self, photo: &Path) -> Result<IVec3, String> {
        let Some(nom) = photo.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            return Err("Photo introuvable.".into());
        };
        let eye = self.pl.eye(1.0);
        let dir = self.pl.dir();
        let hit = crate::player::raycast(
            eye,
            dir,
            6.0,
            false,
            &|x, y, z| self.world.get(x, y, z),
            &|s, _, _, _| def(s).solid,
        )
        .ok_or_else(|| "Visez un mur ou le sol pour poser le cadre.".to_string())?;
        let q = hit.pos + hit.n;
        if !self.world.loaded(q.x, q.z) {
            return Err("Cet endroit n'est pas encore chargé.".into());
        }
        let cur = self.world.get(q.x, q.y, q.z);
        if !replaceable(cur) {
            return Err("Il n'y a pas de place pour le cadre ici.".into());
        }
        if !self.meta.creative {
            if items::count(&self.inv, &|i| i == CADRE as u16) == 0 {
                return Err("Il faut un cadre photo (2 planches, 1 verre).".into());
            }
            items::take(&mut self.inv, &|i| i == CADRE as u16, 1);
        }
        self.put(q, CADRE as u16);
        self.meta.cadres.push(([q.x, q.y, q.z], nom.clone()));
        self.geste_neuf();
        self.sound(
            Sfx::Place(Snd::Wood),
            Some(q.as_dvec3() + glam::DVec3::splat(0.5)),
            0.7,
        );
        self.say(format!("Photo encadrée : {nom}"));
        Ok(q)
    }
}
