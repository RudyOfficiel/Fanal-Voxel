//! Écrans de chargement : veille sur la mer, phare, barre de progression.
//!
//! Trois moments de la vie du jeu passent par cet écran : le lancement (avant la scène du
//! menu), la création d'un monde et l'ouverture d'un monde existant. La progression affichée
//! suit le vrai travail (banque de sons, chargement des colonnes autour du joueur) et ne
//! peut jamais reculer. La sortie est un fondu enchaîné vers le menu ou vers la partie.
use crate::ui::*;

/// Ce que l'écran de chargement prépare.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum But {
    /// Lancement du jeu : on arrive sur la scène du menu.
    Demarrage,
    /// Nouveau monde.
    Creation,
    /// Monde existant rouvert.
    Ouverture,
}

/// Étape du fondu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// La barre se remplit.
    Monte,
    /// Barre pleine, petit temps d'arrêt pour laisser respirer.
    Tenue,
    /// Fondu enchaîné vers le menu ou la partie.
    Sortie,
}

/// État d'un écran de chargement.
pub struct Chargement {
    pub but: But,
    pub nom: String,
    /// Temps écoulé depuis l'affichage de l'écran (secondes).
    pub t: f32,
    /// Progression réelle, jamais décroissante (0..1).
    pub cible: f32,
    /// Progression affichée, lissée (0..1).
    pub affiche: f32,
    pub phase: Phase,
    pub tenue: f32,
    /// Avancement du fondu de sortie (0..1).
    pub sortie: f32,
    /// Durée minimale de la montée : la barre ne se remplit pas d'un coup.
    pub duree_min: f32,
    /// Banque de sons prête (lancement).
    pub audio_pret: bool,
    /// Images consécutives où le monde était complet, pour laisser finir les envois GPU.
    pub calme: u32,
}

impl Chargement {
    pub fn neuf(but: But, nom: &str, duree_min: f32) -> Chargement {
        Chargement {
            but,
            nom: nom.to_string(),
            t: 0.0,
            cible: 0.0,
            affiche: 0.0,
            phase: Phase::Monte,
            tenue: 0.0,
            sortie: 0.0,
            duree_min,
            audio_pret: but != But::Demarrage,
            calme: 0,
        }
    }
    /// Lancement du jeu : sons et décor du menu.
    pub fn demarrage() -> Chargement {
        Chargement::neuf(But::Demarrage, "", 2.0)
    }
    /// Création ou ouverture d'un monde.
    pub fn monde(but: But, nom: &str) -> Chargement {
        Chargement::neuf(but, nom, 1.4)
    }
    /// Avance d'un pas. `travail` : avancement réel 0..1 ; `pret` : tout est terminé.
    /// Renvoie vrai quand le fondu de sortie est achevé.
    pub fn avancer(&mut self, dt: f32, travail: f32, pret: bool) -> bool {
        self.t += dt;
        if self.phase == Phase::Sortie {
            self.sortie = (self.sortie + dt / 0.7).min(1.0);
            return self.sortie >= 1.0;
        }
        let p_temps = (self.t / self.duree_min).clamp(0.0, 1.0);
        let travail = travail.clamp(0.0, 1.0);
        // Tant que le travail n'est pas fini, la barre plafonne sous 100 % ; la durée
        // minimale empêche qu'elle file d'un coup sur une machine rapide.
        let plafond = if pret && travail >= 0.999 {
            1.0
        } else if travail >= 0.999 {
            0.985
        } else {
            0.06 + 0.94 * travail
        };
        let c = p_temps.min(plafond);
        if c > self.cible {
            self.cible = c;
        }
        self.affiche += (self.cible - self.affiche) * (1.0 - (-dt * 3.0).exp());
        if self.affiche > self.cible {
            self.affiche = self.cible;
        }
        if self.phase == Phase::Monte && self.cible >= 1.0 && self.affiche > 0.992 {
            self.phase = Phase::Tenue;
            self.tenue = 0.0;
        } else if self.phase == Phase::Tenue {
            self.tenue += dt;
            self.affiche = (self.affiche + dt * 4.0).min(1.0);
            if self.tenue >= 0.28 {
                self.phase = Phase::Sortie;
                self.sortie = 0.0;
            }
        }
        false
    }
    /// Opacité de l'écran de chargement : 1 opaque, 0 disparu (pendant le fondu de sortie).
    pub fn opacite(&self) -> f32 {
        match self.phase {
            Phase::Monte | Phase::Tenue => 1.0,
            Phase::Sortie => 1.0 - lisse(self.sortie),
        }
    }
    pub fn pourcent(&self) -> u32 {
        (self.affiche * 100.0).round().clamp(0.0, 100.0) as u32
    }
    /// Texte de l'étape en cours.
    pub fn message(&self) -> &'static str {
        let p = self.cible;
        match self.but {
            But::Demarrage => {
                if p < 0.30 {
                    "Allumage des lanternes…"
                } else if p < 0.72 {
                    "Éveil du monde…"
                } else if p < 0.999 {
                    "Derniers préparatifs…"
                } else {
                    "Le fanal est prêt."
                }
            }
            But::Creation => {
                if p < 0.30 {
                    "La terre se lève…"
                } else if p < 0.72 {
                    "Pose des premières pierres…"
                } else if p < 0.999 {
                    "Les dernières lueurs…"
                } else {
                    "Le monde est prêt."
                }
            }
            But::Ouverture => {
                if p < 0.30 {
                    "Relecture des terres…"
                } else if p < 0.72 {
                    "Rallumage des lanternes…"
                } else if p < 0.999 {
                    "Les dernières lueurs…"
                } else {
                    "Le monde est prêt."
                }
            }
        }
    }
    pub fn genre(&self) -> &'static str {
        match self.but {
            But::Demarrage => "Démarrage",
            But::Creation => "Création du monde",
            But::Ouverture => "Chargement du monde",
        }
    }
}

/// Conseils affichés sous la barre, un à la fois.
const ASTUCES: &[&str] = &[
    "Les lanternes repoussent l'encre : gardez-en une allumée la nuit.",
    "Un toit suffit à vous abriter de la pluie… et de l'encre.",
    "Les lentilles courbent la lumière ; tournez-les avant de les poser.",
    "Un miroir incline un rayon, un vitrail le colore.",
    "Les éclats de luminite rallument un phare éteint.",
    "Le Léviathan craint les torches : brisez sa charge.",
    "Le carnet se remplit en explorant ; la carte suit vos pas.",
    "Offrez des baies à une moutelle : elle vous suivra.",
    "La truelle pose tout un rang d'un seul geste.",
    "Accrochez une lanterne céleste : elle monte et vous éclaire.",
    "Le gobe-lueur avale la lumière et la rend au premier coup.",
    "Les carillons accordés portent la lumière plus loin que l'œil.",
];

fn lisse(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn opacite(c: Col, a: f32) -> Col {
    [c[0], c[1], c[2], c[3] * a]
}

fn mel(a: Col, b: Col, k: f32) -> Col {
    let k = k.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
        a[3] + (b[3] - a[3]) * k,
    ]
}

/// Nombre pseudo-aléatoire stable dans 0..1 (étoiles, éclats, vagues).
fn hash(i: u32, s: u32) -> f32 {
    let mut x = i
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(s.wrapping_mul(0x85EB_CA77));
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Barre horizontale dont les deux extrémités s'effacent (reflets, brume, halos).
fn barre_douce(
    ui: &mut Ui,
    xc: f32,
    y: f32,
    demi: f32,
    haut: f32,
    c: Col,
    intensite: f32,
    op: f32,
) {
    if demi <= 0.0 || intensite <= 0.003 {
        return;
    }
    let (x0, x1) = (xc - demi, xc + demi);
    if x1 < 0.0 || x0 > ui.w {
        return;
    }
    let vide = [c[0], c[1], c[2], 0.0];
    let plein = [c[0], c[1], c[2], (intensite * op).clamp(0.0, 1.0)];
    ui.grad_h(x0, y, demi, haut, vide, plein);
    ui.grad_h(xc, y, demi, haut, plein, vide);
}

/// Petit losange en pixels (puce, extrémités de la barre).
fn losange(ui: &mut Ui, cx: f32, cy: f32, r: i32, c: Col) {
    for i in -r..=r {
        let demi = (r - i.abs()) as f32;
        ui.rect(cx - demi, (cy + i as f32).round(), demi * 2.0 + 1.0, 1.0, c);
    }
}

/// Halo rond et doux autour d'un point (franges horizontales qui s'estompent).
fn halo(ui: &mut Ui, cx: f32, cy: f32, rayon: f32, c: Col, intensite: f32, op: f32) {
    let pas = 2.0;
    let n = (rayon / pas).ceil() as i32;
    for i in -n..=n {
        let dy = i as f32 * pas;
        let k = 1.0 - (dy / rayon).powi(2);
        if k <= 0.0 {
            continue;
        }
        let demi = rayon * k.sqrt();
        barre_douce(
            ui,
            cx,
            cy + dy,
            demi * 1.15,
            pas + 0.45,
            c,
            intensite * k,
            op,
        );
    }
}

/// Faisceau du phare : cône allongé qui s'estompe avec la distance.
fn faisceau(
    ui: &mut Ui,
    lx: f32,
    ly: f32,
    dir: (f32, f32),
    longueur: f32,
    largeur: f32,
    c: Col,
    intensite: f32,
    op: f32,
) {
    let segs = 12;
    let (dx, dy) = dir;
    let (nx, ny) = (-dy, dx);
    for i in 0..segs {
        let u0 = i as f32 / segs as f32;
        let u1 = (i + 1) as f32 / segs as f32;
        let (d0, d1) = (longueur * u0, longueur * u1);
        let (h0, h1) = (0.8 + largeur * u0, 0.8 + largeur * u1);
        let a0 = (1.0 - u0).powf(1.6) * intensite * op;
        let a1 = (1.0 - u1).powf(1.6) * intensite * op;
        let (ax, ay) = (lx + dx * d0, ly + dy * d0);
        let (bx, by) = (lx + dx * d1, ly + dy * d1);
        let c0 = [c[0], c[1], c[2], a0.clamp(0.0, 1.0)];
        let c1 = [c[0], c[1], c[2], a1.clamp(0.0, 1.0)];
        ui.poly4(
            [
                (ax - nx * h0, ay - ny * h0),
                (ax + nx * h0, ay + ny * h0),
                (bx + nx * h1, by + ny * h1),
                (bx - nx * h1, by - ny * h1),
            ],
            [c0, c0, c1, c1],
        );
    }
}

/// Le phare de pierre et son rocher, dessinés en gros pixels.
fn phare(ui: &mut Ui, lx: f32, hy: f32, op: f32) {
    let ombre = opacite(hex(0x050a13, 1.0), op);
    // rocher : silhouette sombre, plus large que haute
    let demi = [22.0f32, 20.0, 17.0, 14.0, 11.0, 8.0, 5.0];
    let decal = [2.0f32, -1.0, 1.0, 0.0, 0.5, 0.0, -0.5];
    for i in 0..demi.len() {
        let u = i as f32 / (demi.len() - 1) as f32;
        let col = mel(hex(0x07101c, 1.0), hex(0x15273c, 1.0), u);
        let y = hy + 1.0 - (i as f32 + 1.0) * 2.0;
        ui.rect(
            (lx + decal[i] - demi[i]).round(),
            y,
            (demi[i] * 2.0).round(),
            2.0,
            opacite(col, op),
        );
    }
    // quelques arêtes éclairées par la lanterne
    for (dx, dy, w, h) in [
        (-9.0, -9.0, 3.0, 2.0),
        (-14.0, -5.0, 4.0, 2.0),
        (7.0, -11.0, 2.0, 2.0),
        (-19.0, -3.0, 3.0, 2.0),
    ] {
        ui.rect(lx + dx, hy + dy, w, h, opacite(hex(0x2c4258, 0.85), op));
    }

    // corps de la tour, éclairé par le haut
    let yb = hy - 11.0;
    let haut = 22.0;
    for i in 0..11 {
        let u = i as f32 / 10.0;
        let y = yb - (i as f32 + 1.0) * 2.0;
        let d = 6.0 - u;
        let col = mel(hex(0x3a4860, 1.0), hex(0xe2cda6, 1.0), u.powf(0.85));
        ui.rect(
            (lx - d).round(),
            y,
            (d * 2.0).round(),
            2.0,
            opacite(col, op),
        );
        // flanc droit à l'ombre
        ui.rect(
            (lx + d - 1.0).round(),
            y,
            1.0,
            2.0,
            opacite(hex(0x0a1322, 0.28), op),
        );
    }
    // bandes de cuivre
    for u in [0.30f32, 0.64] {
        let y = yb - u * haut - 1.0;
        let d = 6.0 - u * 0.85 - 0.15;
        ui.rect(
            (lx - d).round(),
            y.round(),
            (d * 2.0).round(),
            2.0,
            opacite(hex(0x8b5340, 1.0), op),
        );
        ui.rect(
            (lx - d).round(),
            y.round(),
            (d * 2.0).round(),
            0.8,
            opacite(hex(0xd08a62, 0.75), op),
        );
    }
    // porte et fenêtres chaudes
    ui.rect(lx - 2.0, yb - 7.0, 4.0, 7.0, ombre);
    ui.rect(
        lx - 1.0,
        yb - 5.0,
        2.0,
        2.0,
        opacite(hex(0xffd58a, 0.92), op),
    );
    ui.rect(
        lx - 1.0,
        yb - 16.0,
        2.0,
        3.0,
        opacite(hex(0xffe1a0, 0.88), op),
    );
    ui.rect(
        lx - 1.0,
        yb - 10.0,
        2.0,
        2.0,
        opacite(hex(0xffd58a, 0.8), op),
    );

    // galerie
    let yd = yb - 25.0;
    ui.rect(lx - 9.0, yd, 18.0, 3.0, opacite(hex(0xeadcc0, 1.0), op));
    ui.rect(
        lx - 9.0,
        yd + 2.0,
        18.0,
        1.0,
        opacite(hex(0x6a6252, 0.9), op),
    );
    ui.rect(lx - 9.0, yd, 18.0, 0.8, opacite(hex(0xfff4d8, 0.55), op));
    // garde-corps
    ui.rect(
        lx - 8.0,
        yd - 4.0,
        16.0,
        1.0,
        opacite(hex(0xcfc3a6, 0.9), op),
    );
    for dx in [-8.0f32, -4.0, 0.0, 4.0, 8.0] {
        ui.rect(
            lx + dx - 0.5,
            yd - 4.0,
            1.0,
            4.0,
            opacite(hex(0x27324a, 0.95), op),
        );
    }
    // lanterne : vitrage lumineux et montants
    let (yl0, yl1) = (yd - 12.0, yd - 4.0);
    ui.rect(lx - 4.0, yl0, 8.0, 8.0, opacite(hex(0xffe7aa, 1.0), op));
    ui.rect(
        lx - 2.5,
        yl0 + 1.0,
        5.0,
        6.0,
        opacite(hex(0xfff9e0, 1.0), op),
    );
    for dx in [-4.0f32, -0.5, 3.5] {
        ui.rect(lx + dx, yl0, 1.0, 8.0, opacite(hex(0x1a2334, 0.92), op));
    }
    ui.rect(
        lx - 4.5,
        yl0 - 1.0,
        9.0,
        1.0,
        opacite(hex(0x141c2b, 1.0), op),
    );
    ui.rect(lx - 4.5, yl1, 9.0, 1.0, opacite(hex(0x141c2b, 1.0), op));

    // toit de cuivre, en retrait
    let yr0 = yl0 - 1.0;
    for i in 0..5 {
        let u = i as f32 / 5.0;
        let d = 5.6 - 4.2 * u;
        let y = yr0 - (i as f32 + 1.0) * 1.3;
        let col = mel(hex(0x6c392c, 1.0), hex(0xb06a50, 1.0), 1.0 - u);
        ui.rect(
            (lx - d).round(),
            y,
            (d * 2.0).round(),
            1.4,
            opacite(col, op),
        );
    }
    // épi
    let sommet = yr0 - 5.0 * 1.3;
    ui.rect(
        lx - 0.5,
        sommet - 4.0,
        1.0,
        4.0,
        opacite(hex(0x1a2334, 1.0), op),
    );
    ui.rect(
        lx - 1.0,
        sommet - 5.0,
        2.0,
        2.0,
        opacite(hex(0xe0b566, 1.0), op),
    );
}

/// Dessine l'écran de chargement complet. `alpha` : opacité globale (1 pendant la montée,
/// décroît pendant le fondu de sortie pour révéler le menu ou la partie dessous).
pub fn dessiner(ui: &mut Ui, ch: &Chargement, alpha: f32) {
    let (w, h) = (ui.w, ui.h);
    let t = ch.t;
    let op = alpha;
    let hy = (h * 0.585).round();
    let lx = (w * 0.745).round();
    let ly = hy - 44.0;

    // --- ciel : deux dégradés superposés
    ui.grad(
        0.0,
        0.0,
        w,
        hy * 0.58,
        opacite(hex(0x04070f, 1.0), op),
        opacite(hex(0x0a1730, 1.0), op),
    );
    ui.grad(
        0.0,
        (hy * 0.58).round(),
        w,
        hy - (hy * 0.58).round(),
        opacite(hex(0x0a1730, 1.0), op),
        opacite(hex(0x15324b, 1.0), op),
    );

    let echelle = ui.s;
    let px = move |x: f32| (x * echelle).round() / echelle;

    // lueur chaude à l'horizon : colonnes fines, gaussiennes, sans marches visibles
    let respiration = 0.85 + 0.15 * (t * 0.7).sin();
    for (n, demi, haut, teinte, force) in [
        (128u32, 0.34f32, 82.0f32, 0xe8a556u32, 0.30f32),
        (80, 0.20, 54.0, 0xffd28a, 0.20),
    ] {
        for i in 0..n {
            let x0 = px(w * i as f32 / n as f32);
            let x1 = px(w * (i + 1) as f32 / n as f32);
            if x1 <= x0 {
                continue;
            }
            let xm = (x0 + x1) * 0.5;
            let dx = (xm - lx) / (w * demi);
            let k = (-dx * dx).exp() * respiration;
            if k < 0.01 {
                continue;
            }
            let c = hex(teinte, force * k);
            let zero = hex(teinte, 0.0);
            ui.grad(
                x0,
                hy - haut,
                x1 - x0,
                haut,
                opacite(zero, op),
                opacite(c, op),
            );
        }
    }

    // brume haute, très discrète, qui dérive
    for (k, &(cy, demi, a)) in [(0.40f32, 160.0f32, 0.030f32), (0.50, 120.0, 0.024)]
        .iter()
        .enumerate()
    {
        let cycle = w + demi * 2.0 + 80.0;
        let x = (hash(k as u32, 70) * cycle + t * (1.6 + k as f32 * 0.6)) % cycle;
        let xc = x - demi - 40.0;
        let y = (hy * cy).round();
        barre_douce(ui, xc, y, demi, 12.0, hex(0x9fb6c8, 1.0), a, op);
        barre_douce(
            ui,
            xc + 24.0,
            y + 5.0,
            demi * 0.7,
            9.0,
            hex(0x7f9bb0, 1.0),
            a,
            op,
        );
    }

    // --- étoiles
    for i in 0..88u32 {
        let x = hash(i, 1) * w;
        let y = hash(i, 2) * (hy - 26.0);
        let teinte = hash(i, 3);
        let base = if teinte > 0.84 {
            hex(0xbfe6e0, 1.0)
        } else if teinte > 0.64 {
            hex(0xf0d8a8, 1.0)
        } else {
            hex(0xe8eefc, 1.0)
        };
        let sp = 0.55 + hash(i, 4) * 1.9;
        let ph = hash(i, 5) * std::f32::consts::TAU;
        let lum = 0.22 + 0.65 * (0.5 + 0.5 * (t * sp + ph).sin()).powi(2);
        let taille = if hash(i, 6) > 0.88 {
            2.0
        } else if hash(i, 6) > 0.38 {
            1.0
        } else {
            0.75
        };
        // on éteint les étoiles dans le halo du phare
        let d = ((x - lx) / 58.0).powi(2) + ((y - ly) / 46.0).powi(2);
        let att = ((d - 0.45) / 0.5).clamp(0.0, 1.0);
        if att > 0.04 {
            let c = opacite(base, op * lum * att);
            ui.rect(x.round(), y.round(), taille, taille, c);
            if taille >= 2.0 {
                let r = 2.0;
                ui.rect(
                    x.round() - r,
                    y.round() + 0.5,
                    r,
                    1.0,
                    [c[0], c[1], c[2], c[3] * 0.45],
                );
                ui.rect(
                    x.round() + taille + r - 1.0,
                    y.round() + 0.5,
                    r,
                    1.0,
                    [c[0], c[1], c[2], c[3] * 0.45],
                );
                ui.rect(
                    x.round() + 0.5,
                    y.round() - r,
                    1.0,
                    r,
                    [c[0], c[1], c[2], c[3] * 0.45],
                );
                ui.rect(
                    x.round() + 0.5,
                    y.round() + taille + r - 1.0,
                    1.0,
                    r,
                    [c[0], c[1], c[2], c[3] * 0.45],
                );
            }
        }
    }

    // --- mer
    ui.grad(
        0.0,
        hy,
        w,
        h - hy,
        opacite(hex(0x0f2436, 1.0), op),
        opacite(hex(0x050912, 1.0), op),
    );
    // rivage lointain à gauche, avec quelques fenêtres allumées
    for (k, &(dy, demi)) in [(-3.0f32, 22.0f32), (-6.0, 14.0), (-9.0, 7.0)]
        .iter()
        .enumerate()
    {
        let y = hy + dy;
        let col = mel(hex(0x081320, 1.0), hex(0x0f1f31, 1.0), k as f32 / 2.0);
        ui.rect(0.0, y, demi * 2.0 + w * 0.10, 4.0, opacite(col, op));
    }
    for i in 0..6u32 {
        let x = (w * 0.045 + hash(i, 21) * w * 0.17).round();
        let y = (hy - 5.0 - hash(i, 22) * 6.0).round();
        let lum = 0.45 + 0.4 * (t * (0.9 + hash(i, 23)) + hash(i, 24) * 6.0).sin().abs();
        ui.rect(x, y, 1.0, 1.0, opacite(hex(0xffd68c, lum), op));
    }
    // ligne d'horizon, plus claire près du phare
    for i in 0..24 {
        let x0 = w * i as f32 / 24.0;
        let dx = (x0 - lx) / (w * 0.22);
        let a = 0.10 + 0.30 * (-dx * dx * 1.5).exp();
        let (a0, b0) = (px(x0), px(x0 + w / 24.0 + 0.5));
        ui.rect(a0, hy, b0 - a0, 1.0, opacite(hex(0x6f97a8, a), op));
    }
    // vagues courtes, qui respirent
    for i in 0..26u32 {
        let bx = hash(i, 31) * w;
        let by = hy + 7.0 + hash(i, 32) * (h - hy - 16.0);
        let demi = 4.0 + hash(i, 33) * 10.0;
        let xc = bx + (t * (0.35 + hash(i, 34) * 0.3) + hash(i, 35) * 20.0).sin() * 2.5;
        let lum =
            0.5 + 0.5 * (t * (0.5 + hash(i, 36) * 0.6) + hash(i, 37) * std::f32::consts::TAU).sin();
        let a = 0.04 + 0.08 * lum;
        let teinte = if hash(i, 38) > 0.8 {
            hex(0x9fc9c4, 1.0)
        } else {
            hex(0x6f9ab0, 1.0)
        };
        barre_douce(ui, xc, by.round(), demi, 1.0, teinte, a, op);
    }
    // reflet du phare sur l'eau : colonne de barres dorées qui tremblent
    let bas = (h - hy) * 0.48;
    for k in 0..18 {
        let u = k as f32 / 17.0;
        let y = hy + 2.0 + u * bas;
        let wob = (t * 1.25 + k as f32 * 0.85).sin();
        let demi = (3.5 + 13.0 * u) * (0.72 + 0.28 * wob);
        let lum = 0.55 + 0.45 * (t * 1.9 + k as f32 * 1.1).sin();
        let a = 0.42 * (1.0 - u).powf(1.5) * lum * (0.85 + 0.15 * (t * 0.9 + k as f32).sin());
        let c = mel(hex(0xffd98c, 1.0), hex(0xe0b566, 1.0), u);
        barre_douce(ui, lx, y.round(), demi, 1.4 + 1.8 * u, c, a, op);
    }

    // --- halo du phare, faisceaux, phare
    let pulse = 0.88 + 0.12 * (t * 1.6).sin();
    halo(ui, lx, ly, 40.0, hex(0xffcf78, 1.0), 0.12 * pulse, op);
    let angle = 0.05 + 0.17 * (t * 0.42).sin();
    let (ca, sa) = (angle.cos(), angle.sin());
    let faisceau_c = hex(0xffe2a4, 1.0);
    faisceau(
        ui,
        lx,
        ly,
        (-ca, -sa),
        w * 0.64,
        0.055,
        faisceau_c,
        0.17 * pulse,
        op,
    );
    faisceau(
        ui,
        lx,
        ly,
        (-ca, -sa),
        w * 0.46,
        0.017,
        faisceau_c,
        0.13 * pulse,
        op,
    );
    faisceau(
        ui,
        lx,
        ly,
        (ca, sa),
        w * 0.28,
        0.040,
        faisceau_c,
        0.10 * pulse,
        op,
    );
    phare(ui, lx, hy, op);
    // petite lueur par-dessus la lanterne
    halo(ui, lx, ly, 13.0, hex(0xfff2c8, 1.0), 0.30 * pulse, op);

    // --- braises qui montent
    for i in 0..24u32 {
        let vie = 0.018 + 0.020 * hash(i, 52);
        let ph = (hash(i, 51) + t * vie) % 1.0;
        let bx = w * (0.30 + 0.50 * hash(i, 53));
        let x = bx + (t * 0.7 + hash(i, 54) * std::f32::consts::TAU).sin() * 4.5;
        let y = h * 0.60 - ph * h * 0.46;
        let a = (std::f32::consts::PI * ph).sin().powf(1.2) * 0.55;
        if a < 0.01 {
            continue;
        }
        let taille = 0.9 + 1.3 * hash(i, 55);
        let c = if hash(i, 56) > 0.82 {
            hex(0xa9e3d8, a)
        } else {
            hex(0xffcf7a, a)
        };
        ui.rect(x.round(), y.round(), taille, taille, opacite(c, op));
        if taille > 1.6 {
            ui.rect(x.round(), y.round(), taille, taille, opacite(c, op * 0.9));
            barre_douce(ui, x + taille * 0.5, y.round(), 4.0, taille, c, 0.35, op);
        }
    }

    // --- voiles de lisibilité (haut pour le logo, bas pour les textes)
    ui.grad(
        0.0,
        0.0,
        w,
        h * 0.34,
        opacite(hex(0x04070f, 0.58), op),
        opacite(hex(0x04070f, 0.0), op),
    );
    ui.grad(
        0.0,
        h * 0.54,
        w,
        h * 0.46,
        opacite(hex(0x04070f, 0.0), op),
        opacite(hex(0x04070f, 0.88), op),
    );

    // --- titre et textes
    let cx = (w / 2.0).round();
    let y_logo = (h * 0.085).round();
    crate::app::logo_a(ui, cx, y_logo, t, op);
    let y = match ch.but {
        But::Demarrage => y_logo + 55.0,
        _ => y_logo + 60.0,
    };
    match ch.but {
        But::Demarrage => {
            ui.center(
                cx,
                y,
                "Ici, la lumière est une matière.",
                opacite(CREAM, 0.95 * op),
            );
        }
        But::Creation | But::Ouverture => {
            let titre = if ch.but == But::Creation {
                "NOUVEAU MONDE"
            } else {
                "OUVERTURE DU MONDE"
            };
            ui.center(cx, y - 9.0, titre, opacite(BRASS, 0.95 * op));
            let largeur = ui.width(titre);
            losange(
                ui,
                (cx - largeur / 2.0 - 9.0).round(),
                y - 6.0,
                1,
                opacite(BRASS, 0.8 * op),
            );
            losange(
                ui,
                (cx + largeur / 2.0 + 9.0).round(),
                y - 6.0,
                1,
                opacite(BRASS, 0.8 * op),
            );
            // nom du monde en gros pixels
            let nom: String = if ch.nom.chars().count() > 20 {
                ch.nom.chars().take(19).chain(['…']).collect()
            } else {
                ch.nom.clone()
            };
            let k = 2.0;
            let wn = ui.width(&nom) * k;
            ui.text_k(
                (cx - wn / 2.0).round(),
                y + 7.0,
                &nom,
                opacite(CREAM, op),
                k,
                true,
            );
        }
    }

    // --- barre de progression
    let bw = (w * 0.52).clamp(200.0, 300.0).round();
    let bx = (cx - bw / 2.0).round();
    let by = (h - 80.0).round();
    let bh = 6.0;
    let p = ch.affiche;
    let pleine = p >= 0.995;
    ui.text(
        bx,
        by - 13.0,
        ch.message(),
        opacite(hex(0xeee6d6, 0.95), op),
    );
    ui.right(
        bx + bw,
        by - 13.0,
        &format!("{} %", ch.pourcent()),
        opacite(BRASS, op),
    );
    // piste
    ui.rect(
        bx - 2.0,
        by - 2.0,
        bw + 4.0,
        bh + 4.0,
        opacite(hex(0x04070d, 0.62), op),
    );
    ui.rect(bx, by, bw, bh, opacite(hex(0x0c1423, 0.96), op));
    ui.grad(
        bx,
        by,
        bw,
        bh,
        opacite(hex(0x26364f, 0.60), op),
        opacite(hex(0x050a12, 0.30), op),
    );
    let bord = if pleine {
        opacite(BRASS, op)
    } else {
        opacite(mel(LINE, BRASS, 0.22 + 0.30 * (t * 1.4).sin().max(0.0)), op)
    };
    ui.frame(bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, bord);
    // graduations
    for i in 0..=10 {
        let x = (bx + (bw - 1.0) * i as f32 / 10.0).round();
        let (haut, a) = if i % 5 == 0 { (3.0, 0.45) } else { (2.0, 0.22) };
        ui.rect(x, by + bh + 4.0, 1.0, haut, opacite(hex(0xa9b0c4, a), op));
    }
    // remplissage
    let fx = bx + 1.0;
    let fh = bh - 2.0;
    let fw = ((bw - 2.0) * p).round();
    if fw > 0.0 {
        ui.grad_h(
            fx,
            by + 1.0,
            fw,
            fh,
            opacite(hex(0x98713a, 1.0), op),
            opacite(hex(0xf6d58a, 1.0), op),
        );
        ui.rect(fx, by + 1.0, fw, 1.0, opacite(hex(0xfff3cf, 0.38), op));
        // reflet qui glisse doucement le long de la barre remplie
        let gx = ((t * 0.24) % 1.0) * (bw + 40.0) - 20.0;
        for j in 0..6 {
            let x = fx + gx + j as f32 * 2.0;
            if x >= fx && x + 2.0 <= fx + fw {
                let a = 0.20 * (std::f32::consts::PI * (j as f32 + 0.5) / 6.0).sin();
                ui.rect(x, by + 1.0, 2.0, fh, opacite(hex(0xfff6dc, a), op));
            }
        }
        // tête lumineuse
        let hx = fx + fw;
        let battement = 0.72 + 0.28 * (t * 5.0).sin();
        ui.rect(
            hx - 4.0,
            by - 2.0,
            8.0,
            bh + 4.0,
            opacite(hex(0xffd98a, 0.11 * battement), op),
        );
        ui.rect(
            hx - 2.0,
            by - 1.0,
            4.0,
            bh + 2.0,
            opacite(hex(0xffe7b0, 0.26 * battement), op),
        );
        ui.rect(
            hx - 1.0,
            by - 1.0,
            2.0,
            bh + 2.0,
            opacite(hex(0xfff8e2, 0.95 * battement), op),
        );
        if pleine {
            ui.rect(
                bx - 2.0,
                by - 2.0,
                bw + 4.0,
                bh + 4.0,
                opacite(hex(0xe0b566, 0.10 * battement), op),
            );
        }
    }
    // extrémités en losange
    losange(ui, bx - 8.0, by + bh / 2.0, 1, opacite(BRASS, 0.75 * op));
    losange(
        ui,
        bx + bw + 8.0,
        by + bh / 2.0,
        1,
        opacite(BRASS, 0.75 * op),
    );

    // --- astuce en rotation douce : chargement d'une partie ou création,
    // mais pas au démarrage du jeu
    if ch.but != But::Demarrage {
        let duree = 5.0f32;
        let k = (t / duree) as usize % ASTUCES.len();
        let local = t % duree;
        let ta = (local / 0.6).min((duree - local) / 0.6).clamp(0.0, 1.0);
        if ta > 0.01 {
            ui.center(
                cx,
                by + 19.0,
                ASTUCES[k],
                opacite(hex(0xc4cadb, 0.9 * ta), op),
            );
        }
    }

    // --- pied de page
    ui.text(
        9.0,
        h - 11.0,
        concat!("FANAL ", env!("CARGO_PKG_VERSION")),
        opacite(hex(0xa9b0c4, 0.62), op),
    );
    ui.right(
        w - 9.0,
        h - 11.0,
        ch.genre(),
        opacite(hex(0xe0b566, 0.60), op),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pas(c: &mut Chargement, n: u32, travail: f32, pret: bool) -> bool {
        let mut fin = false;
        for _ in 0..n {
            fin |= c.avancer(1.0 / 60.0, travail, pret);
        }
        fin
    }

    #[test]
    fn la_barre_ne_se_remplit_pas_sans_travail_ni_avant_le_temps() {
        let mut c = Chargement::monde(But::Creation, "Essai");
        // travail bloqué à 20 % : la barre plafonne sous 30 %
        assert!(!pas(&mut c, 600, 0.2, false));
        assert!(
            c.affiche <= 0.06 + 0.94 * 0.2 + 0.001,
            "affiche {}",
            c.affiche
        );
        assert!(c.pourcent() < 30);
        // travail fini mais pas prêt : la barre ne dépasse pas 99 %
        let mut d = Chargement::neuf(But::Ouverture, "Essai", 1.0);
        assert!(!pas(&mut d, 600, 1.0, false));
        assert!(d.affiche < 0.995 && d.pourcent() <= 99, "{}", d.pourcent());
        assert_eq!(d.phase, Phase::Monte);
    }

    #[test]
    fn la_barre_ne_recule_jamais_et_finit_par_le_fondu() {
        let mut c = Chargement::demarrage();
        let mut last = 0.0f32;
        let mut mont = 0.0f32;
        // travail qui monte par paliers, avec une pause
        for i in 0..900 {
            let travail = ((i as f32 / 240.0) * 0.7).clamp(0.0, 0.7);
            let pret = i > 400;
            let travail = if pret { 1.0 } else { travail };
            let fini = c.avancer(1.0 / 60.0, travail, pret);
            assert!(c.affiche + 1e-6 >= last, "recul à l'image {i}");
            last = c.affiche;
            mont += 1.0 / 60.0;
            if fini {
                break;
            }
        }
        assert_eq!(c.phase, Phase::Sortie);
        assert!(mont >= 2.0 + 0.28 + 0.7 - 0.05, "sortie trop tôt : {mont}");
        assert!(c.affiche >= 0.999);
        // le fondu se termine et l'opacité tombe à zéro
        assert!(pas(&mut c, 120, 1.0, true));
        assert_eq!(c.opacite(), 0.0);
        assert_eq!(c.pourcent(), 100);
    }

    #[test]
    fn les_textes_suivent_le_but() {
        let c = Chargement::monde(But::Creation, "Les rives");
        assert_eq!(c.genre(), "Création du monde");
        assert!(c.message().contains("terre"));
        let o = Chargement::monde(But::Ouverture, "Les rives");
        assert_eq!(o.genre(), "Chargement du monde");
        assert!(o.message().contains("Relecture"));
        let mut d = Chargement::demarrage();
        assert!(!d.audio_pret);
        d.avancer(1.0, 0.0, false);
        assert!(d.message().contains("lanternes"));
        assert_eq!(o.opacite(), 1.0);
    }
}
