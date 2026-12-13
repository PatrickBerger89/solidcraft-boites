//! La charnière d'une boîte carrée ou rectangulaire : des charnons sur l'arrière (le grand côté en
//! y = +hy), ceux des bouts à la boîte, ceux d'entre eux au couvercle, traversés par un bout de
//! filament de 1,75 mm. Une ailette derrière chaque charnon de la boîte arrête le couvercle un peu
//! au-delà de 90°.
//!
//! Les profils se tracent autour de l'axe, couvercle fermé : y' vers l'arrière, z' vers le haut.
//! L'axe est à `RK + PLAY` derrière la paroi, et `RK` sous le dessus du couvercle fermé : le haut
//! des charnons affleure le dessus.

use omicore::outline::{Outline, Piece, P};

/// Le rayon des charnons, en mm.
pub const RK: f64 = 3.0;
/// Le jeu entre un charnon et la paroi ou le dessus d'en face, en mm.
pub const PLAY: f64 = 0.3;
/// Le jeu entre deux charnons voisins, en mm.
pub const AXIAL: f64 = 0.4;
/// Le diamètre du trou de l'axe (pour du filament de 1,75 mm), en mm.
pub const HOLE: f64 = 2.1;
/// Le diamètre du filament qui sert d'axe, en mm.
pub const PIN: f64 = 1.75;
/// Jusqu'où l'ailette de butée va derrière l'axe, en mm.
pub const FIN: f64 = 5.4;
/// De combien le pont d'un charnon du couvercle entre dans le dessus, au moins, en mm.
pub const BAR: f64 = 0.5;
/// Le contour du dégagement passe à cette distance de la lèvre, en mm : la surface tournée coupe
/// alors la lèvre franchement au lieu de frôler ses coins arrondis (ce que SolidCraft refuse).
pub const SWING_OFF: f64 = 0.03;
/// Le plus court charnon, en mm.
pub const MIN_KNUCKLE: f64 = 6.0;
/// Au-delà de cette longueur droite, 5 charnons ; sinon 3.
pub const FIVE_FROM: f64 = 50.0;

/// La charnière d'une boîte : l'axe, les charnons, et ce qu'il faut pour les tracer.
#[derive(Clone, Debug, PartialEq)]
pub struct Hinge {
    /// L'axe, dans le repère de la boîte.
    pub ya: f64,
    pub za: f64,
    /// Les charnons le long de X, (début, fin), dans l'ordre : les pairs à la boîte.
    pub knuckles: Vec<(f64, f64)>,
    /// L'épaisseur de la paroi et du dessus, et la hauteur de la lèvre.
    pub wall: f64,
    pub top: f64,
    pub lip_height: f64,
    /// Le congé du dessus du couvercle (le pont le recomble).
    pub fillet: f64,
    /// Le rayon, autour de l'axe, de la face avant de la lèvre.
    pub swing: f64,
    /// La demi-longueur et la demi-largeur de la boîte.
    pub hx: f64,
    pub hy: f64,
    /// Le contour extérieur de la lèvre : demi-côtés et rayon des coins.
    pub lip: (f64, f64, f64),
    /// De combien le bourrelet du clip dépasse de la lèvre (0 sans clip).
    pub bead: f64,
}

/// Pourquoi la charnière ne tient pas : le réglage en cause et ce qu'il faut.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// Le dessus du couvercle est plus épais que les charnons ne le permettent : `RK` au plus.
    Top,
    /// La boîte est trop basse pour le pied des charnons : il faut `.0` mm au moins.
    Height(f64),
    /// La partie droite de l'arrière est trop courte : `.0` mm, il en faut `.1`.
    Short(f64, f64),
}

impl Hinge {
    /// La charnière d'une boîte de demi-côtés `hx` × `hy`, coins de rayon `r`, haute de `h`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(hx: f64, hy: f64, r: f64, h: f64, wall: f64, top: f64, lip_height: f64, clearance: f64, fillet: f64, bead: f64) -> Result<Hinge, Why> {
        if top > RK + 1e-9 {
            return Err(Why::Top);
        }
        let za = h + top - RK;
        let foot = RK + RK + PLAY + wall / 2.0;
        if za - foot < -1e-9 {
            return Err(Why::Height(foot + RK - top));
        }
        let straight = 2.0 * (hx - r.max(0.0)) - 2.0;
        let least = 3.0 * MIN_KNUCKLE + 2.0 * AXIAL;
        if straight < least - 1e-9 {
            return Err(Why::Short(straight.max(0.0), least));
        }
        let n = if straight >= FIVE_FROM - 1e-9 && (straight - 4.0 * AXIAL) / 5.0 >= MIN_KNUCKLE { 5 } else { 3 };
        let k = (straight - (n as f64 - 1.0) * AXIAL) / n as f64;
        let x0 = -straight / 2.0;
        let knuckles = (0..n)
            .map(|i| {
                let a = x0 + i as f64 * (k + AXIAL);
                (round4(a), round4(a + k))
            })
            .collect();
        let ya = hy + RK + PLAY;
        // La lèvre avant, côté extérieur, est à y = -(hy - paroi - jeu).
        let swing = ya + hy - wall - clearance;
        let d = wall + clearance;
        let lip = (hx - d, hy - d, (r - d).max(0.0));
        Ok(Hinge { ya, za, knuckles, wall, top, lip_height, fillet, swing, hx, hy, lip, bead })
    }

    /// Les charnons de la boîte (les pairs) et ceux du couvercle.
    pub fn box_knuckles(&self) -> Vec<(f64, f64)> {
        self.knuckles.iter().step_by(2).copied().collect()
    }

    pub fn lid_knuckles(&self) -> Vec<(f64, f64)> {
        self.knuckles.iter().skip(1).step_by(2).copied().collect()
    }

    /// La longueur du bout de filament : d'un bout à l'autre des charnons.
    pub fn pin_length(&self) -> f64 {
        self.knuckles.last().unwrap().1 - self.knuckles[0].0
    }

    /// L'angle où le couvercle s'arrête sur les ailettes, en degrés : le coin arrière du dessus
    /// (arrondi du congé) vient sur le dessus de l'ailette.
    pub fn stop_deg(&self) -> f64 {
        let f = self.fillet;
        let (cy, cz) = (-(RK + PLAY) - f, RK - f);
        let rc = cy.hypot(cz);
        (cz.atan2(cy) - ((RK + f) / rc).asin()).to_degrees()
    }

    /// Le profil d'un charnon de la boîte, dans le plan (Y, Z) de la boîte : l'arc avant-haut,
    /// l'ailette plate au niveau du dessus, le dessous à 45° jusque dans la paroi, et le trou.
    pub fn box_profile(&self) -> Outline {
        let w = RK + PLAY + self.wall / 2.0;
        let at = |p: P| [round4(self.ya + p[0]), round4(self.za + p[1])];
        vec![
            Piece::Arc { c: at([0.0, 0.0]), a: at([0.0, RK]), b: at([-RK, 0.0]) },
            Piece::Line(vec![at([-RK, 0.0]), at([-w, 0.0]), at([-w, -RK - w]), at([FIN, FIN - RK]), at([FIN, RK]), at([0.0, RK])]),
            Piece::Circle { c: at([0.0, 0.0]), r: HOLE / 2.0 },
        ]
    }

    /// Le profil d'un charnon du couvercle autour de l'axe (y', z') : le cercle par le bas et
    /// l'arrière, un pan à 45° en haut à l'arrière (il s'imprime sans pendre), et le pont qui
    /// entre dans le dessus.
    pub fn lid_profile_axis(&self) -> (P, P, Vec<P>) {
        let zp = RK - self.top;
        let start = [-(RK * RK - zp * zp).sqrt(), zp];
        let s = std::f64::consts::FRAC_1_SQRT_2 * RK;
        let bar = RK + PLAY + BAR.max(self.fillet);
        (start, [s, s], vec![[s, s], [RK * 2f64.sqrt() - RK, RK], [-bar, RK], [-bar, zp], start])
    }

    /// Le profil d'un charnon du couvercle, dans le plan (Y, Z) du couvercle imprimé à l'envers.
    pub fn lid_profile(&self) -> Outline {
        let (a, b, line) = self.lid_profile_axis();
        let at = |p: P| self.to_lid(p);
        vec![
            Piece::Arc { c: at([0.0, 0.0]), a: at(a), b: at(b) },
            Piece::Line(line.into_iter().map(at).collect()),
            Piece::Circle { c: at([0.0, 0.0]), r: HOLE / 2.0 },
        ]
    }

    /// Ce qu'on enlève à la lèvre du couvercle pour qu'elle passe devant la paroi en s'ouvrant :
    /// le dehors de son contour, côté avant, tracé dans le plan horizontal de l'axe (repère du
    /// couvercle) puis tourné autour de l'axe. Chaque point de la lèvre reste alors plus près de
    /// l'axe que sa face extérieure dans le même plan, donc que la paroi d'en face.
    pub fn swing_profile(&self) -> Outline {
        let (lx, ly, lr) = self.lip;
        // Avec le clip, le contour est celui du bourrelet (gardé devant) : il force en se
        // dégageant de la rainure dans les premiers degrés, c'est le clip.
        let off = SWING_OFF + self.bead;
        let (lx, ly, lr) = (lx + off, ly + off, if lr > 1e-6 { lr + off } else { 0.0 });
        let (fx, fy) = (self.hx + 2.0, self.hy + 5.0);
        let mut out = vec![Piece::Line(vec![[lx, 0.0], [fx, 0.0], [fx, fy], [-fx, fy], [-fx, 0.0], [-lx, 0.0], [-lx, ly - lr]])];
        if lr > 1e-6 {
            out.push(Piece::Arc { c: [-(lx - lr), ly - lr], a: [-(lx - lr), ly], b: [-lx, ly - lr] });
            out.push(Piece::Line(vec![[-(lx - lr), ly], [lx - lr, ly]]));
            out.push(Piece::Arc { c: [lx - lr, ly - lr], a: [lx, ly - lr], b: [lx - lr, ly] });
            out.push(Piece::Line(vec![[lx, ly - lr], [lx, 0.0]]));
        } else {
            out.push(Piece::Line(vec![[-lx, ly], [lx, ly], [lx, 0.0]]));
        }
        out.into_iter().map(|p| round_piece(p)).collect()
    }

    /// Avec le clip, le bourrelet n'est gardé que devant : à partir de ce y du couvercle (le début
    /// des coins avant). Sur les côtés et derrière, près de l'axe, il bougerait trop peu en
    /// s'ouvrant et frotterait dans la paroi sur des dizaines de degrés.
    pub fn bead_from(&self) -> f64 {
        let (_, ly, lr) = self.lip;
        round4(ly - lr)
    }

    /// L'axe dans le repère du couvercle imprimé à l'envers.
    pub fn lid_axis(&self) -> [f64; 3] {
        [0.0, round4(-self.ya), RK]
    }

    /// De combien tourner ce contour, en degrés : vers la lèvre (assez pour passer sous son bas),
    /// et de l'autre côté sans atteindre le dessus du couvercle.
    pub fn swing_angles(&self) -> (f64, f64) {
        let zp = RK - self.top;
        let far = self.ya + self.hy + 5.0;
        let up = if zp > 0.2 { ((zp - 0.1) / far).asin().to_degrees() } else { 0.0 };
        (20.0, (up * 1e3).floor() / 1e3)
    }

    /// Un point autour de l'axe vers le repère du couvercle imprimé à l'envers (fermé, le
    /// couvercle est tourné d'un demi-tour autour de X) : un demi-tour du plan, donc les arcs
    /// gardent leur sens.
    pub fn to_lid(&self, p: P) -> P {
        [round4(-(self.ya + p[0])), round4(RK - p[1])]
    }
}

fn round4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn round_piece(p: Piece) -> Piece {
    let r = |q: P| q.map(round4);
    match p {
        Piece::Line(pts) => Piece::Line(pts.into_iter().map(r).collect()),
        Piece::Arc { c, a, b } => Piece::Arc { c: r(c), a: r(a), b: r(b) },
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hinge() -> Hinge {
        Hinge::new(50.0, 30.0, 5.0, 50.0, 2.0, 2.0, 8.0, 0.2, 0.5, 0.0).unwrap()
    }

    #[test]
    fn cinq_charnons_sur_une_boite_de_100() {
        let h = hinge();
        // Partie droite : 2 × (50 - 5) - 2 = 88 ; 5 charnons de (88 - 1,6) / 5 = 17,28.
        assert_eq!(h.knuckles.len(), 5);
        assert_eq!(h.knuckles[0], (-44.0, -26.72));
        assert_eq!(h.box_knuckles().len(), 3);
        assert_eq!(h.lid_knuckles().len(), 2);
        assert!((h.pin_length() - 88.0).abs() < 1e-9);
        assert_eq!((h.ya, h.za), (33.3, 49.0));
        // La lèvre avant (y = -27,8) est à 33,3 + 27,8 de l'axe ; son contour : 47,8 × 27,8, coins de 2,8.
        assert!((h.swing - 61.1).abs() < 1e-9);
        assert_eq!(h.lip, (47.8, 27.8, 2.8));
        let (down, up) = h.swing_angles();
        assert_eq!(down, 20.0);
        // Le haut du dégagement reste sous le dessus (z' = 1) jusqu'au bout du contour (68,3 de l'axe).
        assert!(68.3 * up.to_radians().sin() < 1.0 && up > 0.7, "{up}");
        assert_eq!(h.swing_profile().len(), 5);
        // Le coin arrondi du dessus touche l'ailette vers 96°.
        assert!((h.stop_deg() - 96.4).abs() < 0.1, "{}", h.stop_deg());
    }

    #[test]
    fn trois_charnons_sur_une_petite_boite() {
        let h = Hinge::new(20.0, 20.0, 3.0, 30.0, 2.0, 2.0, 6.0, 0.2, 0.5, 0.0).unwrap();
        assert_eq!(h.knuckles.len(), 3);
        assert_eq!(Hinge::new(11.0, 20.0, 3.0, 30.0, 2.0, 2.0, 6.0, 0.2, 0.5, 0.0), Err(Why::Short(14.0, 18.8)));
        assert_eq!(Hinge::new(50.0, 30.0, 5.0, 50.0, 2.0, 3.5, 8.0, 0.2, 0.5, 0.0), Err(Why::Top));
        assert_eq!(Hinge::new(50.0, 30.0, 5.0, 8.0, 2.0, 2.0, 4.0, 0.2, 0.5, 0.0), Err(Why::Height(8.3)));
    }

    #[test]
    fn profils_fermes() {
        let h = hinge();
        // Le charnon de la boîte : l'arc va du haut (0, 3) à l'avant (-3, 0), la ligne revient.
        let Piece::Arc { a, b, .. } = &h.box_profile()[0] else { panic!() };
        assert_eq!((*a, *b), ([33.3, 52.0], [30.3, 49.0]));
        let Piece::Line(pts) = &h.box_profile()[1] else { panic!() };
        assert_eq!(pts[0], *b);
        assert_eq!(*pts.last().unwrap(), *a);
        assert_eq!(pts[2], [29.0, 49.0 - 7.3]);
        // Le charnon du couvercle : dans le repère du couvercle, l'axe est à (-33,3, 3).
        let Piece::Arc { c, a, b } = &h.lid_profile()[0] else { panic!() };
        assert_eq!(*c, [-33.3, 3.0]);
        let Piece::Line(pts) = &h.lid_profile()[1] else { panic!() };
        assert_eq!(pts[0], *b);
        assert_eq!(*pts.last().unwrap(), *a);
        // Le pont entre de 0,5 dans le dessus (bord arrière en y = -30) et le touche de z = 0 à 2.
        assert!(pts.contains(&[-29.5, 0.0]) && pts.contains(&[-29.5, 2.0]));
    }
}
