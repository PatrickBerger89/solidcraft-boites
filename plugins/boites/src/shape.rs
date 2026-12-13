//! Le contour d'une boîte vu de dessus, et ses décalages vers l'intérieur : la paroi intérieure,
//! la lèvre du couvercle, le bourrelet et la rainure du clip sont tous le contour extérieur décalé
//! d'une distance donnée. Tout est centré sur l'origine, en mm.

use omicore::outline::{Outline, Piece, P};
use std::f64::consts::PI;

/// Nombre de points de l'ovale décalé, tracé en courbe lisse fermée.
pub const OVAL_POINTS: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Rectangle (ou carré) : demi-longueur, demi-largeur, rayon des coins.
    Rect { hx: f64, hy: f64, r: f64 },
    /// Cercle : rayon.
    Round { r: f64 },
    /// Ellipse : demi grand axe (selon X), demi petit axe (selon Y).
    Oval { a: f64, b: f64 },
}

impl Shape {
    /// L'encombrement extérieur : longueur selon X, largeur selon Y.
    pub fn size(&self) -> [f64; 2] {
        match *self {
            Shape::Rect { hx, hy, .. } => [2.0 * hx, 2.0 * hy],
            Shape::Round { r } => [2.0 * r, 2.0 * r],
            Shape::Oval { a, b } => [2.0 * a, 2.0 * b],
        }
    }

    /// Le plus grand décalage vers l'intérieur qui laisse un contour sans croisement : la moitié
    /// de la plus petite largeur, et pour l'ovale son plus petit rayon de courbure (b²/a).
    pub fn max_offset(&self) -> f64 {
        match *self {
            Shape::Rect { hx, hy, .. } => hx.min(hy),
            Shape::Round { r } => r,
            Shape::Oval { a, b } => (b * b / a).min(a * a / b),
        }
    }

    /// Le contour décalé de `d` mm vers l'intérieur (0 : le contour extérieur).
    pub fn offset(&self, d: f64) -> Outline {
        match *self {
            Shape::Rect { hx, hy, r } => rounded(hx - d, hy - d, (r - d).max(0.0)),
            Shape::Round { r } => vec![Piece::Circle { c: [0.0, 0.0], r: r - d }],
            Shape::Oval { a, b } => vec![Piece::Closed(oval_offset(a, b, d))],
        }
    }
}

/// Un rectangle centré, de demi-côtés `hx` × `hy`, aux coins arrondis de rayon `r` (0 : vifs).
pub fn rounded(hx: f64, hy: f64, r: f64) -> Outline {
    if r <= 1e-6 {
        return vec![Piece::Line(vec![[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy], [-hx, -hy]])];
    }
    let (ix, iy) = (hx - r, hy - r);
    vec![
        Piece::Line(vec![[-ix, -hy], [ix, -hy]]),
        Piece::Arc { c: [ix, -iy], a: [ix, -hy], b: [hx, -iy] },
        Piece::Line(vec![[hx, -iy], [hx, iy]]),
        Piece::Arc { c: [ix, iy], a: [hx, iy], b: [ix, hy] },
        Piece::Line(vec![[ix, hy], [-ix, hy]]),
        Piece::Arc { c: [-ix, iy], a: [-ix, hy], b: [-hx, iy] },
        Piece::Line(vec![[-hx, iy], [-hx, -iy]]),
        Piece::Arc { c: [-ix, -iy], a: [-hx, -iy], b: [-ix, -hy] },
    ]
}

/// Les points de l'ellipse de demi-axes `a` × `b` décalée de `d` vers l'intérieur, le long de sa
/// normale : la courbe parallèle, pas une ellipse plus petite, pour une paroi d'épaisseur égale.
pub fn oval_offset(a: f64, b: f64, d: f64) -> Vec<P> {
    (0..OVAL_POINTS)
        .map(|i| {
            let t = 2.0 * PI * i as f64 / OVAL_POINTS as f64;
            let (c, s) = (t.cos(), t.sin());
            let (nx, ny) = (b * c, a * s);
            let n = (nx * nx + ny * ny).sqrt();
            [a * c - d * nx / n, b * s - d * ny / n].map(|v| (v * 1e4).round() / 1e4)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ovale_decale_a_distance_constante() {
        // Chaque point décalé est à `d` de l'ellipse : sa distance au point d'origine le long de la
        // normale, et aucun point de l'ellipse n'est plus proche.
        let (a, b, d) = (60.0, 35.0, 2.0);
        for p in oval_offset(a, b, d) {
            let closest = (0..20000)
                .map(|i| {
                    let t = 2.0 * PI * i as f64 / 20000.0;
                    ((a * t.cos() - p[0]).powi(2) + (b * t.sin() - p[1]).powi(2)).sqrt()
                })
                .fold(f64::MAX, f64::min);
            assert!((closest - d).abs() < 0.01, "{p:?} à {closest} mm");
        }
    }

    #[test]
    fn coins_vifs_a_l_interieur() {
        assert_eq!(Shape::Rect { hx: 50.0, hy: 30.0, r: 1.0 }.offset(2.0).len(), 1);
        assert_eq!(Shape::Rect { hx: 50.0, hy: 30.0, r: 5.0 }.offset(2.0).len(), 8);
    }
}
