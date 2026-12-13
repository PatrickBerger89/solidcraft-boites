//! L'intérieur de la boîte : les cases creusées une à une (cloisons fixes d'une boîte carrée ou
//! rectangulaire), les cloisons en parts d'une boîte ronde ou ovale, les nervures des
//! glissières et les plaques des séparateurs amovibles. Tout est centré sur l'origine, en mm.

use crate::shape::{rounded, Shape};
use omicore::outline::{moved, polygon, Move, Outline, P};
#[cfg(test)]
use omicore::outline::Piece;
use std::f64::consts::PI;

/// Le jeu de chaque côté d'une plaque dans sa glissière, en mm.
pub const SLOT_PLAY: f64 = 0.25;
/// La largeur d'une nervure (le long de la paroi), en mm.
pub const RIB_WIDTH: f64 = 1.2;
/// De combien une nervure dépasse de la paroi vers l'intérieur, en mm.
pub const RIB_DEPTH: f64 = 1.2;
/// Le jeu entre le bout d'une plaque et la paroi, de chaque côté, en mm.
pub const PLATE_SIDE: f64 = 0.3;
/// La plus petite case, en mm.
pub const MIN_CELL: f64 = 5.0;

/// Si le point (x, y) est dans le contour extérieur de la forme.
pub fn inside(shape: &Shape, x: f64, y: f64) -> bool {
    match *shape {
        Shape::Rect { hx, hy, r } => {
            if x.abs() > hx || y.abs() > hy {
                return false;
            }
            let (dx, dy) = (x.abs() - (hx - r), y.abs() - (hy - r));
            !(dx > 0.0 && dy > 0.0) || dx * dx + dy * dy <= r * r
        }
        Shape::Round { r } => x * x + y * y <= r * r,
        Shape::Oval { a, b } => (x / a).powi(2) + (y / b).powi(2) <= 1.0,
    }
}

/// La distance de `p` (dans la boîte) au contour extérieur, le long de la direction `u`.
pub fn chord(shape: &Shape, p: P, u: P) -> f64 {
    let [w, h] = shape.size();
    let (mut lo, mut hi) = (0.0, w + h);
    for _ in 0..80 {
        let m = (lo + hi) / 2.0;
        if inside(shape, p[0] + m * u[0], p[1] + m * u[1]) {
            lo = m;
        } else {
            hi = m;
        }
    }
    lo
}

/// Une case : son centre et ses demi-côtés.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub c: P,
    pub hx: f64,
    pub hy: f64,
}

/// Les cases d'une grille `nx` × `ny` dans l'intérieur de demi-côtés `x` × `y`, séparées par des
/// cloisons d'épaisseur `d`.
pub fn grid(x: f64, y: f64, nx: u32, ny: u32, d: f64) -> Vec<Cell> {
    let w = (2.0 * x - (nx - 1) as f64 * d) / nx as f64;
    let h = (2.0 * y - (ny - 1) as f64 * d) / ny as f64;
    let mut out = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = [-x + w / 2.0 + i as f64 * (w + d), -y + h / 2.0 + j as f64 * (h + d)];
            out.push(Cell { c, hx: w / 2.0, hy: h / 2.0 });
        }
    }
    out
}

/// La largeur d'une case de la grille, selon un axe.
pub fn cell_size(inner_half: f64, n: u32, d: f64) -> f64 {
    (2.0 * inner_half - (n - 1) as f64 * d) / n as f64
}

/// Le contour de toutes les cases, coins arrondis au rayon `r`.
pub fn cells_outline(cells: &[Cell], r: f64) -> Outline {
    cells.iter().flat_map(|c| moved(&rounded(c.hx, c.hy, r), Move::at(0.0, c.c))).collect()
}

/// La direction de la part `k` sur `n` (la première selon +X).
pub fn ray(k: u32, n: u32, half: bool) -> P {
    let t = 2.0 * PI * (k as f64 + if half { 0.5 } else { 0.0 }) / n as f64;
    [t.cos(), t.sin()]
}

/// La cloison qui part du centre vers la part `k` : une bande d'épaisseur `d` qui s'arrête au
/// milieu de la paroi (`wall` / 2 avant le contour extérieur), de chaque côté.
pub fn spoke(shape: &Shape, k: u32, n: u32, d: f64, wall: f64) -> Outline {
    let u = ray(k, n, false);
    let nrm = [-u[1], u[0]];
    let side = |s: f64| -> [P; 2] {
        let p = [s * nrm[0], s * nrm[1]];
        let l = chord(shape, p, u) - wall / 2.0;
        [p, [p[0] + l * u[0], p[1] + l * u[1]]]
    };
    let [a, b] = side(-d / 2.0);
    let [c, e] = side(d / 2.0);
    vec![polygon(&[a, b, e, c].map(|p| p.map(|v| (v * 1e4).round() / 1e4)))]
}

/// Un point au milieu de chacune des deux arêtes du pied de la cloison `k`, contre le fond.
pub fn spoke_feet(shape: &Shape, k: u32, n: u32, d: f64, wall: f64) -> [P; 2] {
    let u = ray(k, n, false);
    let nrm = [-u[1], u[0]];
    [-d / 2.0, d / 2.0].map(|s| {
        let p = [s * nrm[0], s * nrm[1]];
        let l = (chord(shape, p, u) - wall) / 2.0;
        [p[0] + l * u[0], p[1] + l * u[1]]
    })
}

/// Le jeu en hauteur entre deux plaques croisées : chaque encoche descend de la moitié de la
/// plaque plus ce jeu.
pub const NOTCH_GAP: f64 = 0.1;

/// Les centres de `n` séparateurs d'épaisseur `d` qui partagent l'intérieur de demi-longueur
/// `half` en `n + 1` cases égales.
pub fn spread(half: f64, n: u32, d: f64) -> Vec<f64> {
    let w = cell_size(half, n + 1, d);
    (1..=n).map(|i| -half + i as f64 * w + (i as f64 - 0.5) * d).map(|x| (x * 1e4).round() / 1e4).collect()
}

/// Les nervures des glissières des séparateurs en long, sur les deux petites parois (intérieur à
/// `x` du centre) : celles de [`ribs`] tournées d'un quart de tour.
pub fn ribs_along(ys: &[f64], d: f64, x: f64, wall: f64) -> Outline {
    moved(&ribs(ys, d, x, wall), Move::turn(PI / 2.0))
}

/// Le contour d'une plaque, à plat : sa longueur `len` selon x (centrée), sa hauteur `ph` selon y
/// (centrée), et une encoche de largeur `nw` et de profondeur `nd` à chaque position de `cuts`,
/// depuis le haut (`from_top`) ou depuis le bas.
pub fn plate(len: f64, ph: f64, cuts: &[f64], from_top: bool, nw: f64, nd: f64) -> Outline {
    let (l, h) = (len / 2.0, ph / 2.0);
    let mut cuts = cuts.to_vec();
    cuts.sort_by(f64::total_cmp);
    let mut pts: Vec<P> = vec![[-l, -h]];
    if !from_top {
        for &u in &cuts {
            pts.extend([[u - nw / 2.0, -h], [u - nw / 2.0, -h + nd], [u + nw / 2.0, -h + nd], [u + nw / 2.0, -h]]);
        }
    }
    pts.extend([[l, -h], [l, h]]);
    if from_top {
        for &u in cuts.iter().rev() {
            pts.extend([[u + nw / 2.0, h], [u + nw / 2.0, h - nd], [u - nw / 2.0, h - nd], [u - nw / 2.0, h]]);
        }
    }
    pts.push([-l, h]);
    vec![polygon(&pts.iter().map(|p| p.map(|v| (v * 1e4).round() / 1e4)).collect::<Vec<_>>())]
}

/// Les nervures des glissières `xs`, sur les deux grandes parois (intérieur à `y` du centre,
/// paroi d'épaisseur `wall`) : chacune entre dans la paroi jusqu'à son milieu.
pub fn ribs(xs: &[f64], d: f64, y: f64, wall: f64) -> Outline {
    let gap = d / 2.0 + SLOT_PLAY;
    let mut out = Vec::new();
    for &x in xs {
        for (x0, x1) in [(x + gap, x + gap + RIB_WIDTH), (x - gap - RIB_WIDTH, x - gap)] {
            for s in [1.0, -1.0] {
                let (y0, y1) = (s * (y - RIB_DEPTH), s * (y + wall / 2.0));
                out.push(polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|p| p.map(|v| (v * 1e4).round() / 1e4))));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corde_jusqu_au_contour() {
        let s = Shape::Rect { hx: 50.0, hy: 30.0, r: 5.0 };
        assert!((chord(&s, [0.0, 0.0], [1.0, 0.0]) - 50.0).abs() < 1e-9);
        // Dans l'arrondi du coin : x = 48, le coin a son centre en (45, 25).
        let y = chord(&s, [48.0, 0.0], [0.0, 1.0]);
        assert!((y - (25.0 + (25.0f64 - 9.0).sqrt())).abs() < 1e-9, "{y}");
        let o = Shape::Oval { a: 50.0, b: 30.0 };
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let l = chord(&o, [0.0, 0.0], [h, h]);
        assert!(((l * h / 50.0).powi(2) + (l * h / 30.0).powi(2) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn grille_reguliere() {
        let cells = grid(48.0, 28.0, 3, 2, 1.2);
        assert_eq!(cells.len(), 6);
        let w = (96.0 - 2.4) / 3.0;
        assert!((cells[0].hx * 2.0 - w).abs() < 1e-9);
        assert!((cells[0].c[0] - (-48.0 + w / 2.0)).abs() < 1e-9);
        assert!((cells[2].c[0] + cells[2].hx - 48.0).abs() < 1e-9);
        assert!((cells[1].c[0] - cells[0].c[0] - w - 1.2).abs() < 1e-9);
    }

    #[test]
    fn separateurs_repartis() {
        // 2 séparateurs de 1,2 dans 96 mm : 3 cases de (96 - 2,4) / 3 = 31,2 mm.
        let xs = spread(48.0, 2, 1.2);
        assert_eq!(xs, vec![-16.2, 16.2]);
        assert_eq!(spread(28.0, 1, 1.2), vec![0.0]);
        assert_eq!(ribs(&xs, 1.2, 28.0, 2.0).len(), 8);
        // Les nervures en long : sur les petites parois (x = ±48), aux positions y.
        let along = ribs_along(&[0.0], 1.2, 48.0, 2.0);
        assert_eq!(along.len(), 4);
    }

    #[test]
    fn plaque_a_encoches() {
        let Piece::Line(pts) = &plate(56.0, 40.0, &[0.0], true, 1.7, 20.1)[0] else { panic!() };
        assert_eq!(pts.len(), 9);
        assert!(pts.contains(&[0.85, 20.0]) && pts.contains(&[0.85, -0.1]));
        let Piece::Line(pts) = &plate(96.0, 40.0, &[-16.2, 16.2], false, 1.7, 20.1)[0] else { panic!() };
        assert_eq!(pts.len(), 13);
        assert!(pts.contains(&[-17.05, -20.0]) && pts.contains(&[-17.05, 0.1]));
    }
}
