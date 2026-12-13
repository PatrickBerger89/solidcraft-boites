//! L'entrée « Boîte / Box » : son formulaire en deux langues, sa réponse au dialogue et la
//! construction de la boîte et du couvercle.
//!
//! La boîte s'imprime ouverte vers le haut : son fond sur le plateau (z = 0), sa paroi jusqu'à
//! la hauteur demandée. Le couvercle s'imprime à l'envers : son dessus sur le plateau, sa lèvre
//! vers le haut. Fermé, le dessus du couvercle prolonge la paroi de la boîte et la lèvre entre
//! dans la boîte, avec le jeu demandé tout autour.
//!
//! Le clip : un bourrelet fait le tour de la lèvre, une rainure lui répond dans la paroi. Leurs
//! flancs sont à 45° pour s'imprimer sans support. Le bourrelet dépasse la paroi intérieure du
//! serrage demandé : la lèvre plie vers l'intérieur pour passer, puis se clipse dans la rainure,
//! où il garde le même jeu que la lèvre.

use crate::langue::{Lang, KEYS, LANG};
use crate::cases::{self, Cell};
use crate::charniere::{self, Hinge, Why};
use crate::shape::{rounded, Shape};
use crate::{Failure, Host, Prefs};
use omicore::model::{Place, Run};
use omicore::outline::{Outline, Piece};
use omicore::schema::{above, choice, flag, int, num, opt, Entry, Field, Opt, Params, Ty, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Map, Value};

/// La plus mince paroi qu'on laisse derrière la rainure du clip, en mm : deux traits d'une buse
/// de 0,4.
pub const MIN_WALL: f64 = 0.8;
/// Le plat au sommet du bourrelet, en mm.
pub const BEAD_FLAT: f64 = 0.6;
/// Le flanc d'entrée du bourrelet (celui qui rencontre la paroi en fermant) est à 30° de la
/// paroi : il monte de √3 fois la saillie. Celui qui retient reste à 45°.
pub const ENTRY: f64 = 1.7320508075688772;
/// Sur une boîte carrée ou rectangulaire, le bourrelet s'arrête à cette distance avant chaque
/// coin arrondi, où la lèvre ne plie presque pas, en mm.
pub const CORNER_GAP: f64 = 3.0;
/// Le plus court bout de bourrelet sur un côté, en mm.
pub const MIN_BEAD: f64 = 5.0;
/// La marge entre le clip et les bords de la lèvre ou le fond de la boîte, en mm.
pub const MARGIN: f64 = 0.5;
/// L'écart entre la boîte et le couvercle posés côte à côte, en mm.
pub const GAP: f64 = 10.0;

const DIVIDE_FR: [Opt; 3] = [
    opt("none", "Aucun").image("pictures/compartiments-aucun.png").tip("Un seul creux."),
    opt("grid", "Cloisons fixes").image("pictures/compartiments-cloisons.png").tip("Des cases : une grille pour une boîte carrée ou rectangulaire, des parts depuis le centre pour une ronde ou une ovale."),
    opt("slots", "Séparateurs amovibles").image("pictures/compartiments-separateurs.png").tip("Des plaques à glisser dans des glissières, en travers, en long ou dans les deux sens. Boîtes carrées et rectangulaires seulement."),
];

const DIVIDE_EN: [Opt; 3] = [
    opt("none", "None").image("pictures/compartiments-aucun.png").tip("A single hollow."),
    opt("grid", "Fixed dividers").image("pictures/compartiments-cloisons.png").tip("Compartments: a grid for a square or rectangular box, slices from the centre for a round or oval one."),
    opt("slots", "Removable dividers").image("pictures/compartiments-separateurs.png").tip("Plates that slide into slots, across, lengthwise or both ways. Square and rectangular boxes only."),
];

const SLOT_DIR_FR: [Opt; 3] = [
    opt("across", "En travers").image("pictures/separateurs-travers.png").tip("Les plaques coupent la largeur ; les glissières sont sur les grandes parois."),
    opt("along", "En long").image("pictures/separateurs-long.png").tip("Les plaques suivent la longueur ; les glissières sont sur les petites parois."),
    opt("both", "Dans les deux sens").image("pictures/separateurs-deux.png").tip("Les plaques se croisent et s'emboîtent par des encoches à mi-hauteur."),
];

const SLOT_DIR_EN: [Opt; 3] = [
    opt("across", "Across").image("pictures/separateurs-travers.png").tip("The plates cross the width; the slots are on the long walls."),
    opt("along", "Lengthwise").image("pictures/separateurs-long.png").tip("The plates run along the length; the slots are on the short walls."),
    opt("both", "Both ways").image("pictures/separateurs-deux.png").tip("The plates cross and interlock through notches halfway up."),
];

const LANGS: [Opt; 2] = [opt("fr", "Français"), opt("en", "English")];

const SHAPES_FR: [Opt; 4] = [
    opt("square", "Carrée").image("pictures/forme-carree.png").tip("Un côté, des coins arrondis au rayon choisi."),
    opt("rect", "Rectangulaire").image("pictures/forme-rectangulaire.png").tip("Une longueur et une largeur, des coins arrondis au rayon choisi."),
    opt("round", "Ronde").image("pictures/forme-ronde.png").tip("Un diamètre."),
    opt("oval", "Ovale").image("pictures/forme-ovale.png").tip("Une ellipse : sa longueur et sa largeur."),
];

const SHAPES_EN: [Opt; 4] = [
    opt("square", "Square").image("pictures/forme-carree.png").tip("One side length, corners rounded to the chosen radius."),
    opt("rect", "Rectangular").image("pictures/forme-rectangulaire.png").tip("A length and a width, corners rounded to the chosen radius."),
    opt("round", "Round").image("pictures/forme-ronde.png").tip("One diameter."),
    opt("oval", "Oval").image("pictures/forme-ovale.png").tip("An ellipse: its length and width."),
];

/// Les réglages dans une langue : clés, titres et explications de cette langue, conditions
/// entre réglages de cette langue.
pub fn fields(l: Lang) -> Vec<Field> {
    let k = |key: &'static str| l.k(key);
    let t = |fr: &'static str, en: &'static str| l.t(fr, en);
    let lid = When::NotOff(k("lid"));
    let snap = || When::All(vec![When::NotOff(k("lid")), When::On(k("snap"))]);
    let grid_rect = || When::All(vec![When::Is(k("divide"), "grid"), When::NoneOf(k("shape"), &["round", "oval"])]);
    vec![
        choice(k("shape"), t("Forme", "Shape"), "rect", if l == Lang::Fr { &SHAPES_FR } else { &SHAPES_EN })
            .help(t("La forme de la boîte vue de dessus.", "The box's shape seen from above."))
            .section(t("Boîte", "Box")),
        above(k("side"), t("Côté (mm)", "Side (mm)"), 60.0, 0.0, 1000.0)
            .help(t("Le côté extérieur de la boîte carrée, en mm.", "The square box's outside side, in mm."))
            .when(When::Is(k("shape"), "square")),
        above(k("length"), t("Longueur (mm)", "Length (mm)"), 100.0, 0.0, 1000.0)
            .help(t("La longueur extérieure, selon X, en mm.", "The outside length, along X, in mm."))
            .when(When::NoneOf(k("shape"), &["square", "round"])),
        above(k("width"), t("Largeur (mm)", "Width (mm)"), 60.0, 0.0, 1000.0)
            .help(t("La largeur extérieure, selon Y, en mm.", "The outside width, along Y, in mm."))
            .when(When::NoneOf(k("shape"), &["square", "round"])),
        above(k("diameter"), t("Diamètre (mm)", "Diameter (mm)"), 80.0, 0.0, 1000.0)
            .help(t("Le diamètre extérieur, en mm.", "The outside diameter, in mm."))
            .when(When::Is(k("shape"), "round")),
        above(k("height"), t("Hauteur (mm)", "Height (mm)"), 50.0, 0.0, 1000.0)
            .help(t("La hauteur extérieure de la boîte sans son couvercle, en mm.", "The box's outside height without its lid, in mm.")),
        num(k("corner"), t("Rayon des coins (mm)", "Corner radius (mm)"), 5.0, 0.0, 500.0)
            .help(t("Le rayon des coins vus de dessus, en mm ; 0 pour des coins vifs.", "The radius of the corners seen from above, in mm; 0 for sharp corners."))
            .when(When::NoneOf(k("shape"), &["round", "oval"])),
        num(k("wall"), t("Épaisseur des parois (mm)", "Wall thickness (mm)"), 2.0, 0.8, 20.0)
            .help(t("L'épaisseur des parois, en mm. 1,6 à 2,4 est courant.", "The walls' thickness, in mm. 1.6 to 2.4 is usual.")),
        num(k("floor"), t("Épaisseur du fond (mm)", "Floor thickness (mm)"), 2.0, 0.6, 20.0).help(t("L'épaisseur du fond, en mm.", "The floor's thickness, in mm.")),
        num(k("fillet"), t("Congé du haut (mm)", "Top fillet (mm)"), 0.5, 0.0, 20.0).help(t(
            "Le rayon qui arrondit l'arête du dessus du couvercle ; sans couvercle, le haut de la paroi de la boîte, dedans et dehors. 0 pour des arêtes vives.",
            "The radius that rounds the edge of the lid's top; without a lid, the top of the box's wall, inside and out. 0 for sharp edges.",
        )),
        flag(k("lid"), t("Couvercle", "Lid"), true)
            .help(t("Fait aussi le couvercle, posé à côté de la boîte, à l'envers comme il s'imprime.", "Also makes the lid, set beside the box, upside down as it prints."))
            .section(t("Couvercle", "Lid")),
        num(k("lid_top"), t("Épaisseur du dessus (mm)", "Top thickness (mm)"), 2.0, 0.6, 20.0)
            .help(t("L'épaisseur du dessus du couvercle, en mm.", "The thickness of the lid's top, in mm."))
            .when(lid.clone()),
        num(k("lip_height"), t("Hauteur de la lèvre (mm)", "Lip height (mm)"), 8.0, 2.0, 200.0)
            .help(t("Jusqu'où la lèvre du couvercle entre dans la boîte, en mm.", "How far the lid's lip goes into the box, in mm."))
            .when(lid.clone()),
        num(k("lip_wall"), t("Épaisseur de la lèvre (mm)", "Lip thickness (mm)"), 1.6, 0.8, 10.0)
            .help(t("L'épaisseur de la lèvre, en mm. Plus mince, elle plie plus facilement pour le clip.", "The lip's thickness, in mm. Thinner, it bends more easily for the snap fit."))
            .when(lid.clone()),
        num(k("clearance"), t("Jeu (mm)", "Clearance (mm)"), 0.2, 0.0, 2.0)
            .help(t(
                "L'espace entre la lèvre et la paroi de la boîte, tout autour, en mm. 0,2 pour une imprimante bien réglée ; plus si le couvercle force.",
                "The gap between the lip and the box's wall, all round, in mm. 0.2 for a well-tuned printer; more if the lid is too tight.",
            ))
            .when(lid.clone()),
        flag(k("snap"), t("Clipser", "Snap fit"), false)
            .help(t("Un bourrelet autour de la lèvre se clipse dans une rainure de la paroi : le couvercle tient seul.", "A bead round the lip snaps into a groove in the wall: the lid holds on its own."))
            .when(lid),
        num(k("snap_grip"), t("Serrage du clip (mm)", "Snap grip (mm)"), 0.2, 0.1, 2.0)
            .help(t(
                "De combien le bourrelet dépasse la paroi, en mm : plus, le clip tient plus fort. 0,2 par défaut ; montez par 0,05 s'il ne tient pas assez.",
                "How far the bead overlaps the wall, in mm: more holds harder. 0.2 by default; go up by 0.05 if it does not hold enough.",
            ))
            .when(snap()),
        num(k("snap_position"), t("Position du clip (mm, 0 = milieu de la lèvre)", "Snap position (mm, 0 = middle of the lip)"), 0.0, 0.0, 200.0)
            .help(t("La distance entre le haut de la boîte et le milieu du clip, en mm ; 0 le met au milieu de la lèvre.", "The distance from the top of the box to the middle of the snap, in mm; 0 puts it in the middle of the lip."))
            .when(snap()),
        flag(k("hinge"), t("Charnière", "Hinge"), false)
            .help(t(
                "Le couvercle pivote sur l'arrière (un grand côté) et s'arrête un peu au-delà de l'angle droit. L'axe est un bout de filament de 1,75 mm glissé dans les anneaux de la charnière. Boîtes carrées et rectangulaires.",
                "The lid pivots on the back (a long side) and stops a little past upright. The pin is a piece of 1.75 mm filament slid through the knuckles. Square and rectangular boxes.",
            ))
            .when(When::NotOff(k("lid"))),
        choice(k("divide"), t("Compartiments", "Compartments"), "none", if l == Lang::Fr { &DIVIDE_FR } else { &DIVIDE_EN })
            .help(t("Ce qui partage l'intérieur de la boîte.", "What divides the inside of the box."))
            .section(t("Compartiments", "Compartments")),
        int(k("cells_x"), t("Cases en longueur", "Compartments along the length"), 2, 1, 30)
            .help(t("Le nombre de cases selon X.", "The number of compartments along X."))
            .when(grid_rect()),
        int(k("cells_y"), t("Cases en largeur", "Compartments along the width"), 2, 1, 30)
            .help(t("Le nombre de cases selon Y.", "The number of compartments along Y."))
            .when(grid_rect()),
        int(k("parts"), t("Parts", "Slices"), 4, 2, 12)
            .help(t("Le nombre de parts, des cloisons qui partent du centre.", "The number of slices, divided by walls running from the centre."))
            .when(When::All(vec![When::Is(k("divide"), "grid"), When::OneOf(k("shape"), &["round", "oval"])])),
        num(k("divider"), t("Épaisseur des cloisons (mm)", "Divider thickness (mm)"), 1.2, 0.8, 10.0)
            .help(t("L'épaisseur des cloisons ou des plaques, en mm.", "The thickness of the dividers or plates, in mm."))
            .when(When::OneOf(k("divide"), &["grid", "slots"])),
        num(k("divider_height"), t("Hauteur des cloisons (mm, 0 = au plus haut)", "Divider height (mm, 0 = as high as possible)"), 0.0, 0.0, 1000.0)
            .help(t(
                "La hauteur des cloisons au-dessus du fond, en mm. 0 les monte au plus haut : sous la lèvre du couvercle, ou à 1 mm du bord sans couvercle.",
                "The dividers' height above the floor, in mm. 0 raises them as high as they go: under the lid's lip, or 1 mm below the rim without a lid.",
            ))
            .when(When::OneOf(k("divide"), &["grid", "slots"])),
        choice(k("slot_dir"), t("Sens des séparateurs", "Divider direction"), "across", if l == Lang::Fr { &SLOT_DIR_FR } else { &SLOT_DIR_EN })
            .help(t("Dans quel sens les plaques partagent la boîte.", "Which way the plates divide the box."))
            .when(When::Is(k("divide"), "slots")),
        int(k("slots_across"), t("Séparateurs en travers", "Dividers across"), 2, 1, 30)
            .help(t("Le nombre de plaques en travers ; leurs glissières sont réparties pour des cases égales.", "The number of plates across; their slots are spread for equal compartments."))
            .when(When::All(vec![When::Is(k("divide"), "slots"), When::OneOf(k("slot_dir"), &["across", "both"])])),
        int(k("slots_along"), t("Séparateurs en long", "Dividers lengthwise"), 1, 1, 30)
            .help(t("Le nombre de plaques en long ; leurs glissières sont réparties pour des cases égales.", "The number of lengthwise plates; their slots are spread for equal compartments."))
            .when(When::All(vec![When::Is(k("divide"), "slots"), When::OneOf(k("slot_dir"), &["along", "both"])])),
        flag(k("scoop"), t("Fond arrondi", "Rounded floor"), false)
            .help(t("Arrondit le fond de chaque case contre ses parois, pour attraper les petites pièces du bout du doigt.", "Rounds the floor of each compartment into its walls, to pick up small parts with a fingertip."))
            .when(When::NoneOf(k("divide"), &["slots"])),
        num(k("scoop_radius"), t("Rayon du fond arrondi (mm)", "Floor round radius (mm)"), 5.0, 0.5, 50.0)
            .help(t("Le rayon de l'arrondi entre le fond et les parois, en mm.", "The radius of the round between the floor and the walls, in mm."))
            .when(When::All(vec![When::NoneOf(k("divide"), &["slots"]), When::On(k("scoop"))])),
    ]
}

/// Le formulaire de l'entrée : la langue en haut, puis les réglages français, puis les anglais,
/// chacun affiché seulement dans sa langue.
pub fn entry() -> Entry {
    let mut all = vec![choice(LANG, "Langue / Language", "fr", &LANGS).help("La langue de la fenêtre et des pièces.\nThe language of the window and the parts.")];
    for l in [Lang::Fr, Lang::En] {
        all.extend(fields(l).into_iter().map(|f| f.when(l.shown())));
    }
    Entry { name: "boite", title: "Boîte avec couvercle / Box with lid", ribbon: "Boîte / Box", group: "Boîtes / Boxes", icon: "icons/boite.svg", job: false, read: false, hook: true, fields: all }
}

/// Le formulaire « logique » : les réglages sous leurs clés françaises, sans la langue. Les
/// valeurs de l'une ou l'autre langue y sont lues ([`logical`]).
fn logical_entry() -> Entry {
    Entry { fields: fields(Lang::Fr), ..entry() }
}

/// Les valeurs de la langue `l`, sous les clés françaises.
fn logical(values: &Value, l: Lang) -> Value {
    let mut out = Map::new();
    for (fr, _) in KEYS {
        if let Some(v) = values.get(l.k(fr)).filter(|v| !v.is_null()) {
            out.insert(fr.to_owned(), v.clone());
        }
    }
    Value::Object(out)
}

/// La valeur par défaut d'un réglage, telle que la fenêtre l'envoie.
fn default_of(field: &Field) -> Value {
    match &field.ty {
        Ty::Num { default, .. } => json!(default),
        Ty::Int { default, .. } => json!(default),
        Ty::Choice { default, .. } => json!(default),
        Ty::Flag { default } => json!(default),
        _ => Value::Null,
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

/// La réponse au dialogue (`dialog@0.1`), à chaque ouverture de la fenêtre et à chaque
/// changement :
///
/// - la langue s'ouvre sur la dernière employée ;
/// - chaque réglage prend la valeur de son jumeau de l'autre langue : SolidCraft n'applique pas
///   une valeur proposée à un réglage que l'utilisateur a modifié, donc une valeur tapée dans une
///   langue passe dans l'autre tant qu'on n'y a pas touché là-bas ;
/// - un réglage qui empêche de construire reçoit la raison, dans sa langue, sous son champ.
pub fn hook(prefs: &mut dyn Prefs, values: &Value) -> Value {
    let remembered = Lang::named(prefs.get(LANG).as_ref().and_then(Value::as_str));
    let mut out = Map::new();
    out.insert(LANG.into(), json!({"default": remembered.code()}));
    let declared = fields(Lang::Fr);
    // Ce que chaque langue montre : sa valeur, ou celle de son jumeau qui la remplace.
    let mut shown = [Map::new(), Map::new()];
    for (fr, en) in KEYS {
        let default = declared.iter().find(|f| f.key == fr).map(default_of).unwrap_or(Value::Null);
        let (vf, ve) = (values.get(fr).filter(|v| !v.is_null()), values.get(en).filter(|v| !v.is_null()));
        if let Some(ve) = ve {
            out.insert(fr.into(), json!({"value": ve}));
        }
        if let Some(vf) = vf {
            out.insert(en.into(), json!({"value": vf}));
        }
        let pick = |own: Option<&Value>, twin: Option<&Value>| match (own, twin) {
            (Some(o), Some(t)) if same(o, &default) && !same(t, &default) => Some(t.clone()),
            (Some(o), _) => Some(o.clone()),
            (None, t) => t.cloned(),
        };
        if let Some(v) = pick(vf, ve) {
            shown[0].insert(fr.into(), v);
        }
        if let Some(v) = pick(ve, vf) {
            shown[1].insert(fr.into(), v);
        }
    }
    let logical = logical_entry();
    for (i, l) in [Lang::Fr, Lang::En].into_iter().enumerate() {
        let values = Value::Object(shown[i].clone());
        let refused = Params::check(&logical, &values).map_err(|e| said(e, l)).and_then(|p| plan(&p, l));
        match refused {
            Err(Failure::Input(key, why)) => {
                let patch = out.entry(l.k(key).to_owned()).or_insert_with(|| json!({}));
                patch["hint"] = json!(why);
            }
            Ok(plan) if plan.lid.is_some() && plan.fillet > FILLET_PRINTS + 1e-9 => {
                let patch = out.entry(l.k("fillet").to_owned()).or_insert_with(|| json!({}));
                patch["hint"] = json!(l.t(
                    "au-delà de 1,5 mm, le bas de l'arrondi, posé sur le plateau, pend dans le vide à l'impression",
                    "above 1.5 mm, the bottom of the round, on the print bed, hangs in the air when printing",
                ));
            }
            _ => {}
        }
    }
    Value::Object(out)
}

/// Un refus du contrôle des bornes dit dans la langue `l`.
fn said(e: Failure, l: Lang) -> Failure {
    match e {
        Failure::Input(key, why) => Failure::Input(key, l.bounds(&why)),
        other => other,
    }
}

/// Un nombre en mm comme chaque langue l'écrit : 0,2 en français, 0.2 en anglais.
fn mm(l: Lang, x: f64) -> String {
    let s = format!("{}", (x * 100.0).round() / 100.0);
    if l == Lang::Fr {
        s.replace('.', ",")
    } else {
        s
    }
}

/// Un nombre arrondi au centième, pour la réponse.
fn round(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Ce que l'entrée fabrique, tiré des valeurs du formulaire et vérifié avant tout changement du
/// dessin.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub shape: Shape,
    pub kind: &'static str,
    pub height: f64,
    pub wall: f64,
    pub floor: f64,
    /// Le congé du haut : l'arête du dessus du couvercle, ou sans couvercle le haut de la paroi.
    pub fillet: f64,
    pub lid: Option<Lid>,
    pub inside: Inside,
    /// La charnière du couvercle.
    pub hinge: Option<Hinge>,
}

/// L'intérieur de la boîte.
#[derive(Clone, Debug, PartialEq)]
pub struct Inside {
    pub kind: Divide,
    /// L'épaisseur des cloisons ou des plaques.
    pub divider: f64,
    /// La hauteur (z) du haut des cloisons, des nervures, ou des cases creusées.
    pub top: f64,
    /// Le rayon du fond arrondi.
    pub scoop: Option<f64>,
    /// Quand le bas de la boîte est creusé en cases : le rayon de leurs coins.
    pub pocket: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Divide {
    None,
    Grid { nx: u32, ny: u32 },
    Parts { n: u32 },
    /// Les centres des séparateurs en travers (selon X) et en long (selon Y).
    Slots { xs: Vec<f64>, ys: Vec<f64> },
}

/// Au-delà de ce congé, le bas de l'arrondi du couvercle, posé sur le plateau, pend dans le vide.
pub const FILLET_PRINTS: f64 = 1.5;

#[derive(Clone, Debug, PartialEq)]
pub struct Lid {
    pub top: f64,
    pub lip_height: f64,
    pub lip_wall: f64,
    pub clearance: f64,
    pub snap: Option<Snap>,
}

/// Le clip : la saillie du bourrelet sur la lèvre (le serrage plus le jeu), qui est aussi la
/// profondeur de la rainure, et la distance du haut de la boîte au milieu du clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Snap {
    pub grip: f64,
    pub depth: f64,
    pub from_top: f64,
}

impl Snap {
    /// La hauteur du bourrelet : le flanc d'entrée à 30°, le plat, le flanc qui retient à 45°.
    pub fn bead_height(&self) -> f64 {
        self.depth * (1.0 + ENTRY) + BEAD_FLAT
    }
    /// La hauteur de la rainure : celle du bourrelet plus le jeu dessus et dessous.
    pub fn groove_height(&self, clearance: f64) -> f64 {
        self.bead_height() + 2.0 * clearance
    }
}

impl Lid {
    /// Le décalage de la face extérieure de la lèvre depuis le contour extérieur.
    pub fn lip_out(&self, wall: f64) -> f64 {
        wall + self.clearance
    }
    /// Celui de sa face intérieure.
    pub fn lip_in(&self, wall: f64) -> f64 {
        wall + self.clearance + self.lip_wall
    }
}

/// Lit et vérifie les valeurs (sous leurs clés françaises) : toute combinaison impossible est
/// refusée ici, dans la langue `l`, en nommant le réglage à changer par sa clé française, avant
/// la première commande qui touche au dessin.
pub fn plan(p: &Params, l: Lang) -> Result<Plan, Failure> {
    let refuse = |field: &'static str, fr: String, en: String| Failure::Input(field, if l == Lang::Fr { fr } else { en });
    let f = |x: f64| mm(Lang::Fr, x);
    let e = |x: f64| mm(Lang::En, x);
    let kind = match p.choice("shape") {
        "square" => "square",
        "round" => "round",
        "oval" => "oval",
        _ => "rect",
    };
    let shape = match kind {
        "square" => Shape::Rect { hx: p.num("side") / 2.0, hy: p.num("side") / 2.0, r: p.num("corner") },
        "round" => Shape::Round { r: p.num("diameter") / 2.0 },
        "oval" => Shape::Oval { a: p.num("length") / 2.0, b: p.num("width") / 2.0 },
        _ => Shape::Rect { hx: p.num("length") / 2.0, hy: p.num("width") / 2.0, r: p.num("corner") },
    };
    let (height, wall, floor) = (p.num("height"), p.num("wall"), p.num("floor"));
    if let Shape::Rect { hx, hy, r } = shape {
        let half = hx.min(hy);
        if r > half + 1e-9 {
            return Err(refuse("corner", format!("vaut {} mm, plus que la moitié de la largeur ({} mm)", f(r), f(half)), format!("is {} mm, more than half the width ({} mm)", e(r), e(half))));
        }
    }
    if floor > height - 1.0 + 1e-9 {
        return Err(refuse(
            "floor",
            format!("vaut {} mm : il faut au moins 1 mm de moins que la hauteur ({} mm)", f(floor), f(height)),
            format!("is {} mm: it must be at least 1 mm less than the height ({} mm)", e(floor), e(height)),
        ));
    }
    let lid = if p.flag("lid") {
        let lid = Lid { top: p.num("lid_top"), lip_height: p.num("lip_height"), lip_wall: p.num("lip_wall"), clearance: p.num("clearance"), snap: None };
        let room = height - floor - MARGIN;
        if lid.lip_height > room + 1e-9 {
            return Err(refuse(
                "lip_height",
                format!("vaut {} mm : la lèvre doit tenir dans la boîte, {} mm au plus", f(lid.lip_height), f(room)),
                format!("is {} mm: the lip must fit in the box, {} mm at most", e(lid.lip_height), e(room)),
            ));
        }
        Some(lid)
    } else {
        None
    };
    // Le contour le plus à l'intérieur doit laisser au moins 2 mm d'ouverture de chaque côté du centre.
    let fillet = p.num("fillet");
    match &lid {
        Some(lid) if fillet > 1e-9 && fillet > lid.top - 0.1 + 1e-9 => {
            return Err(refuse(
                "fillet",
                format!("vaut {} mm : le dessus du couvercle ({} mm) en demande moins, {} mm au plus", f(fillet), f(lid.top), f(lid.top - 0.1)),
                format!("is {} mm: the lid's top ({} mm) takes less, {} mm at most", e(fillet), e(lid.top), e(lid.top - 0.1)),
            ));
        }
        None if fillet > wall / 2.0 - 0.05 + 1e-9 && fillet > 1e-9 => {
            return Err(refuse(
                "fillet",
                format!("vaut {} mm : sans couvercle, il arrondit les deux bords de la paroi et doit rester sous la moitié de son épaisseur, {} mm au plus", f(fillet), f(wall / 2.0 - 0.05)),
                format!("is {} mm: without a lid it rounds both sides of the wall and must stay under half its thickness, {} mm at most", e(fillet), e(wall / 2.0 - 0.05)),
            ));
        }
        _ => {}
    }
    let deepest = lid.as_ref().map_or(wall, |l| l.lip_in(wall));
    if deepest > shape.max_offset() - 2.0 {
        let field = if lid.is_some() { "lip_wall" } else { "wall" };
        return Err(refuse(
            field,
            format!("la boîte est trop petite pour ces épaisseurs : la paroi, le jeu et la lèvre font {} mm et ne laissent pas de place à l'intérieur", f(deepest)),
            format!("the box is too small for these thicknesses: the wall, clearance and lip take {} mm and leave no room inside", e(deepest)),
        ));
    }
    let inside = inside(p, l, &shape, kind, height, wall, floor, lid.as_ref())?;
    let mut plan = Plan { shape, kind, height, wall, floor, fillet, lid, inside, hinge: None };
    if let Some(lid) = plan.lid.as_mut() {
        if p.flag("snap") {
            let grip = p.num("snap_grip");
            let depth = grip + lid.clearance;
            let left = wall - depth;
            if left < MIN_WALL - 1e-9 {
                return Err(refuse(
                    "wall",
                    format!("paroi trop mince pour le clip : la rainure ({} mm) n'en laisse que {} mm ; il faut une paroi de {} mm au moins", f(depth), f(left), f(depth + MIN_WALL)),
                    format!("wall too thin for the snap fit: the groove ({} mm) leaves only {} mm; the wall needs {} mm at least", e(depth), e(left), e(depth + MIN_WALL)),
                ));
            }
            if let Shape::Rect { r, .. } = plan.shape {
                // Un coin arrondi doit le rester jusqu'au fond de la rainure et au bourrelet.
                let least = wall + lid.clearance + MARGIN;
                if r > 1e-9 && r < least - 1e-9 {
                    return Err(refuse(
                        "corner",
                        format!("vaut {} mm : avec le clip, mettez 0 (coins vifs) ou {} mm au moins", f(r), f(least)),
                        format!("is {} mm: with the snap fit, use 0 (sharp corners) or {} mm at least", e(r), e(least)),
                    ));
                }
            }
            if let Some((x0, y0)) = bead_ends(&plan.shape, lid.lip_out(wall)) {
                if x0.min(y0) < MIN_BEAD / 2.0 - 1e-9 {
                    return Err(refuse(
                        "snap",
                        format!("la boîte est trop petite pour le clip : le bourrelet s'arrête à {} mm des coins et il ne resterait pas {} mm sur chaque côté", f(CORNER_GAP), f(MIN_BEAD)),
                        format!("the box is too small for the snap fit: the bead stops {} mm from the corners and less than {} mm would be left on a side", e(CORNER_GAP), e(MIN_BEAD)),
                    ));
                }
            }
            let mut snap = Snap { grip, depth, from_top: p.num("snap_position") };
            if snap.from_top <= 1e-9 {
                snap.from_top = lid.lip_height / 2.0;
            }
            let half = snap.bead_height() / 2.0;
            if snap.from_top - half < MARGIN - 1e-9 || snap.from_top + half > lid.lip_height - MARGIN + 1e-9 {
                let field = if p.num("snap_position") > 1e-9 { "snap_position" } else { "lip_height" };
                let (b, lh, s) = (snap.bead_height(), lid.lip_height, snap.from_top);
                return Err(refuse(
                    field,
                    format!("le clip ({} mm de haut) ne tient pas sur la lèvre ({} mm) à {} mm du haut", f(b), f(lh), f(s)),
                    format!("the snap ({} mm high) does not fit on the lip ({} mm) at {} mm from the top", e(b), e(lh), e(s)),
                ));
            }
            let groove_low = height - snap.from_top - snap.groove_height(lid.clearance) / 2.0;
            if groove_low < floor + MARGIN - 1e-9 {
                return Err(refuse("snap_position", "la rainure du clip descend jusqu'au fond de la boîte".into(), "the snap groove reaches the box's floor".into()));
            }
            lid.snap = Some(snap);
        }
    }
    if let (Some(lid), true) = (&plan.lid, p.flag("hinge")) {
        let Shape::Rect { hx, hy, r } = plan.shape else {
            return Err(refuse(
                "hinge",
                "la charnière demande une boîte carrée ou rectangulaire".into(),
                "the hinge needs a square or rectangular box".into(),
            ));
        };
        let rk = charniere::RK;
        let bead = lid.snap.as_ref().map_or(0.0, |s| s.depth);
        plan.hinge = Some(Hinge::new(hx, hy, r, height, wall, lid.top, lid.lip_height, lid.clearance, fillet, bead).map_err(|why| match why {
            Why::Top => refuse(
                "lid_top",
                format!("vaut {} mm : avec la charnière, {} mm au plus (le rayon des anneaux de la charnière)", f(lid.top), f(rk)),
                format!("is {} mm: with the hinge, {} mm at most (the knuckles' radius)", e(lid.top), e(rk)),
            ),
            Why::Height(least) => refuse(
                "height",
                format!("vaut {} mm : le pied des anneaux de la charnière demande une boîte de {} mm au moins", f(height), f(least)),
                format!("is {} mm: the knuckles' foot needs a box {} mm high at least", e(height), e(least)),
            ),
            Why::Short(got, least) => refuse(
                "hinge",
                format!("l'arrière n'a que {} mm de droit entre les coins arrondis, il en faut {} : allongez la boîte ou diminuez le rayon des coins", f(got), f(least)),
                format!("the back has only {} mm of straight between the rounded corners, it needs {}: make the box longer or the corners smaller", e(got), e(least)),
            ),
        })?);
    }
    Ok(plan)
}

/// Lit et vérifie l'intérieur de la boîte : compartiments et fond arrondi.
#[allow(clippy::too_many_arguments)]
fn inside(p: &Params, l: Lang, shape: &Shape, kind: &str, height: f64, wall: f64, floor: f64, lid: Option<&Lid>) -> Result<Inside, Failure> {
    let refuse = |field: &'static str, fr: String, en: String| Failure::Input(field, if l == Lang::Fr { fr } else { en });
    let f = |x: f64| mm(Lang::Fr, x);
    let e = |x: f64| mm(Lang::En, x);
    let round_shape = matches!(kind, "round" | "oval");
    let divide = p.choice("divide");
    let scoop = (divide != "slots" && p.flag("scoop")).then(|| p.num("scoop_radius"));
    let d = p.num("divider");
    // Le plus haut que montent les cloisons : sous la lèvre (avec sa marge), ou à 1 mm du bord.
    let highest = match lid {
        Some(lid) => height - lid.lip_height - MARGIN,
        None => height - 1.0,
    };
    let top = if divide == "none" {
        highest
    } else {
        let asked = p.num("divider_height");
        if highest - floor < 1.0 - 1e-9 {
            return Err(refuse(
                "divider_height",
                "il ne reste pas de place pour des cloisons sous la lèvre du couvercle : baissez la lèvre ou montez la boîte".into(),
                "there is no room left for dividers under the lid's lip: lower the lip or raise the box".into(),
            ));
        }
        if asked <= 1e-9 {
            highest
        } else if floor + asked > highest + 1e-9 {
            let why_fr = if lid.is_some() { "elles doivent s'arrêter sous la lèvre du couvercle" } else { "elles doivent s'arrêter à 1 mm du bord" };
            let why_en = if lid.is_some() { "they must stop under the lid's lip" } else { "they must stop 1 mm below the rim" };
            return Err(refuse(
                "divider_height",
                format!("vaut {} mm : {why_fr}, {} mm au plus", f(asked), f(highest - floor)),
                format!("is {} mm: {why_en}, {} mm at most", e(asked), e(highest - floor)),
            ));
        } else if asked < 1.0 - 1e-9 {
            return Err(refuse("divider_height", format!("vaut {} mm : 1 mm au moins", f(asked)), format!("is {} mm: 1 mm at least", e(asked))));
        } else {
            floor + asked
        }
    };
    if let Some(s) = scoop {
        let depth = if divide == "none" && lid.is_none() { height - floor } else { top - floor };
        if s > depth - 0.5 + 1e-9 {
            return Err(refuse(
                "scoop_radius",
                format!("vaut {} mm : plus que la hauteur des parois au-dessus du fond ({} mm)", f(s), f(depth)),
                format!("is {} mm: more than the height of the walls above the floor ({} mm)", e(s), e(depth)),
            ));
        }
    }
    // Le rayon des coins intérieurs de la boîte, et des cases qui le reprennent : un fond arrondi
    // ne passe pas dans un coin plus serré que lui, les cases ont alors des coins plus larges (la
    // paroi s'épaissit dans les coins, sous la lèvre).
    let (inner_r, x, y) = match *shape {
        Shape::Rect { hx, hy, r } => ((r - wall).max(0.0), hx - wall, hy - wall),
        _ => (0.0, 0.0, 0.0),
    };
    let pocket_r = |s: Option<f64>| match s {
        _ if inner_r <= 1e-6 => 0.0,
        Some(s) if inner_r < s + 0.5 => s + 0.5,
        _ => inner_r,
    };
    let kind = match (divide, round_shape) {
        ("slots", true) => {
            return Err(refuse(
                "divide",
                "les séparateurs amovibles demandent une boîte carrée ou rectangulaire".into(),
                "removable dividers need a square or rectangular box".into(),
            ))
        }
        ("slots", false) => {
            let Shape::Rect { hx, hy, r } = *shape else { unreachable!() };
            let dir = p.choice("slot_dir");
            let reach = d / 2.0 + cases::SLOT_PLAY + cases::RIB_WIDTH;
            // Entre deux glissières voisines, les nervures laissent au moins 2 mm.
            let least = cases::MIN_CELL.max(2.0 * (cases::SLOT_PLAY + cases::RIB_WIDTH) + 2.0);
            let spread = |field: &'static str, n: u32, half: f64, outer: f64| -> Result<Vec<f64>, Failure> {
                let w = cases::cell_size(half, n + 1, d);
                if w < least - 1e-9 {
                    return Err(refuse(
                        field,
                        format!("{n} séparateurs : chaque case ferait {} mm, il en faut {} au moins", f(w), f(least)),
                        format!("{n} dividers: each compartment would be {} mm, they need {} at least", e(w), e(least)),
                    ));
                }
                let at = cases::spread(half, n, d);
                let straight = outer - r.max(wall);
                let far = at.iter().fold(0.0f64, |m, x| m.max(x.abs()));
                if far + reach > straight + 1e-9 {
                    return Err(refuse(
                        field,
                        format!("{n} séparateurs : celui du bout tombe dans l'arrondi des coins ; mettez-en moins ou diminuez le rayon des coins"),
                        format!("{n} dividers: the end one falls in the rounded corners; use fewer or a smaller corner radius"),
                    ));
                }
                Ok(at)
            };
            let xs = if matches!(dir, "across" | "both") { spread("slots_across", p.int("slots_across"), hx - wall, hx)? } else { vec![] };
            let ys = if matches!(dir, "along" | "both") { spread("slots_along", p.int("slots_along"), hy - wall, hy)? } else { vec![] };
            Divide::Slots { xs, ys }
        }
        ("grid", false) => {
            let (nx, ny) = (p.int("cells_x"), p.int("cells_y"));
            let rho = pocket_r(scoop);
            let least = min_cell_for(rho, scoop);
            for (field, half, n) in [("cells_x", x, nx), ("cells_y", y, ny)] {
                let w = cases::cell_size(half, n, d);
                if w < least - 1e-9 {
                    return Err(refuse(
                        field,
                        format!("{n} cases : chacune ferait {} mm, il en faut {} au moins", f(w), f(least)),
                        format!("{n} compartments: each would be {} mm, they need {} at least", e(w), e(least)),
                    ));
                }
            }
            Divide::Grid { nx, ny }
        }
        ("grid", true) => {
            let n = p.int("parts");
            let inner = shape.size()[0].min(shape.size()[1]) / 2.0 - wall;
            let arc = 2.0 * std::f64::consts::PI * inner / n as f64 - d;
            if arc < 2.0 * cases::MIN_CELL - 1e-9 {
                return Err(refuse(
                    "parts",
                    format!("{n} parts : chacune ferait {} mm de large contre la paroi, il en faut {} au moins", f(arc), f(2.0 * cases::MIN_CELL)),
                    format!("{n} slices: each would be {} mm wide at the wall, they need {} at least", e(arc), e(2.0 * cases::MIN_CELL)),
                ));
            }
            Divide::Parts { n }
        }
        _ => Divide::None,
    };
    // Le fond arrondi le long d'une paroi courbe : il doit rester sous le plus petit rayon de
    // courbure de la paroi intérieure.
    if let Some(s) = scoop {
        let bend = match *shape {
            Shape::Round { r } => r - wall,
            Shape::Oval { a, b } => (b * b / a).min(a * a / b) - wall,
            Shape::Rect { hx, hy, .. } => hx.min(hy) - wall,
        };
        if s > bend - 0.5 + 1e-9 {
            return Err(refuse(
                "scoop_radius",
                format!("vaut {} mm : la paroi intérieure de cette boîte tourne trop serré, {} mm au plus", f(s), f(bend - 0.5)),
                format!("is {} mm: this box's inner wall turns too tightly, {} mm at most", e(s), e(bend - 0.5)),
            ));
        }
        if let Divide::Parts { n } = kind {
            // Près du centre, deux cloisons voisines se rapprochent : l'arrondi doit tenir dans la part.
            let inner = shape.size()[0].min(shape.size()[1]) / 2.0 - wall;
            let room = inner * (std::f64::consts::PI / n as f64).sin() / 2.0 - d / 2.0;
            if s > room + 1e-9 {
                return Err(refuse(
                    "scoop_radius",
                    format!("vaut {} mm : avec {n} parts, {} mm au plus", f(s), f(room)),
                    format!("is {} mm: with {n} slices, {} mm at most", e(s), e(room)),
                ));
            }
        }
    }
    let pocket = match (&kind, round_shape) {
        (Divide::Grid { .. }, false) => Some(pocket_r(scoop)),
        (Divide::None, false) if scoop.is_some() && pocket_r(scoop) > inner_r + 1e-9 => Some(pocket_r(scoop)),
        _ => None,
    };
    if let Some(rho) = pocket {
        if rho > x.min(y) - 0.5 + 1e-9 {
            return Err(refuse(
                "scoop_radius",
                format!("la boîte est trop petite pour un fond arrondi de {} mm", f(scoop.unwrap_or(0.0))),
                format!("the box is too small for a {} mm floor round", e(scoop.unwrap_or(0.0))),
            ));
        }
    }
    let top = if matches!(kind, Divide::None) && lid.is_none() { height } else { top };
    Ok(Inside { kind, divider: d, top, scoop, pocket })
}

/// La plus petite case avec des coins de rayon `rho` et un fond arrondi `scoop`.
fn min_cell_for(rho: f64, scoop: Option<f64>) -> f64 {
    cases::MIN_CELL.max(2.0 * rho + 0.5).max(scoop.map_or(0.0, |s| 2.0 * s + 1.0))
}

/// Ce que fait une extrusion au corps de la pièce en cours.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    New,
    Join,
    Cut,
}

impl Op {
    fn word(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Join => "join",
            Op::Cut => "cut",
        }
    }
}

/// Extrude `outline`, tracé à la hauteur `z`, sur `distance` vers le haut.
fn extrude(run: &mut Run, part: &str, what: &str, z: f64, outline: &Outline, distance: f64, op: Op) -> Result<(), Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} 0"), Plane::Across(round4(z)), outline))?;
    let mut args = json!({"sketch": sketch, "distance": round4(distance), "operation": op.word(), "name": format!("{part} {what}")});
    if op == Op::New {
        args["body_name"] = json!(part);
    } else {
        args["targets"] = json!([run.body()]);
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

/// Une extrusion selon +X depuis `x0`, d'un contour tracé dans le plan (Y, Z) de la pièce.
fn extrude_x(run: &mut Run, part: &str, what: &str, x0: f64, outline: &Outline, distance: f64, op: Op) -> Result<(), Failure> {
    let plane = Plane::Custom { origin: [round4(x0), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} 0"), plane, outline))?;
    let mut args = json!({"sketch": sketch, "distance": round4(distance), "operation": op.word(), "name": format!("{part} {what}")});
    if op == Op::New {
        args["body_name"] = json!(part);
    } else {
        args["targets"] = json!([run.body()]);
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

/// Un lissage entre deux contours tracés aux hauteurs `z0` et `z1` : les flancs à 45° du clip.
#[allow(clippy::too_many_arguments)]
fn loft(run: &mut Run, part: &str, what: &str, z0: f64, low: &Outline, z1: f64, high: &Outline, op: Op) -> Result<(), Failure> {
    let a = run.sketch(&Sketch::of(format!("{part} {what} 1"), Plane::Across(round4(z0)), low))?;
    let b = run.sketch(&Sketch::of(format!("{part} {what} 2"), Plane::Across(round4(z1)), high))?;
    let args = json!({"sections": [{"sketch": a}, {"sketch": b}], "operation": op.word(), "targets": [run.body()], "name": format!("{part} {what}")});
    run.feature("solid.loft", args)?;
    Ok(())
}

fn round4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

/// Le bourrelet ou la rainure : un flanc qui monte de `low`, un plat, un flanc qui monte de
/// `high`, de `base` (le décalage de la face où il naît) à `base - depth`, entre les hauteurs `z0`
/// et `z0 + h`. Les noms des étapes sont dans la langue `l`.
#[allow(clippy::too_many_arguments)]
fn ring(run: &mut Run, l: Lang, part: &str, what: &str, shape: &Shape, base: f64, depth: f64, z0: f64, h: f64, low: f64, high: f64, op: Op) -> Result<(), Failure> {
    let (outer, inner) = (shape.offset(base), shape.offset(base - depth));
    loft(run, part, &format!("{what} {}", l.t("flanc bas", "lower flank")), z0, &outer, z0 + low, &inner, op)?;
    extrude(run, part, &format!("{what} {}", l.t("plat", "flat")), z0 + low, &inner, h - low - high, op)?;
    loft(run, part, &format!("{what} {}", l.t("flanc haut", "upper flank")), z0 + h - high, &inner, z0 + h, &outer, op)?;
    Ok(())
}

/// Où s'arrête le bourrelet d'une boîte carrée ou rectangulaire, dont la lèvre a son contour
/// extérieur au décalage `base` : à `CORNER_GAP` avant les coins, en x sur l'avant et l'arrière,
/// en y sur les côtés.
pub fn bead_ends(shape: &Shape, base: f64) -> Option<(f64, f64)> {
    let Shape::Rect { hx, hy, r } = *shape else { return None };
    let lr = (r - base).max(0.0);
    Some((round4(hx - base - lr - CORNER_GAP), round4(hy - base - lr - CORNER_GAP)))
}

/// Des points sur la boucle d'arêtes du contour décalé de `d`, à la hauteur `z` : un seul quand
/// la boucle est lisse (le congé suit sa chaîne tangente), un par côté pour un rectangle à coins vifs.
fn loop_points(shape: &Shape, d: f64, z: f64) -> Vec<[f64; 3]> {
    match *shape {
        Shape::Rect { hx, hy, r } if r - d <= 1e-6 => vec![[hx - d, 0.0, z], [-(hx - d), 0.0, z], [0.0, hy - d, z], [0.0, -(hy - d), z]],
        Shape::Rect { hx, .. } => vec![[hx - d, 0.0, z]],
        Shape::Round { r } => vec![[r - d, 0.0, z]],
        Shape::Oval { a, .. } => vec![[a - d, 0.0, z]],
    }
}

/// Arrondit les arêtes passant par `points` de la pièce en cours.
fn fillet(run: &mut Run, part: &str, what: &str, points: &[[f64; 3]], radius: f64) -> Result<(), Failure> {
    let edges: Vec<[f64; 3]> = points.iter().map(|p| run.world(*p)).map(|p| p.map(round4)).collect();
    let args = json!({"edges": edges, "radius": round4(radius), "body": run.body(), "name": format!("{part} {what}")});
    run.feature("solid.fillet", args)?;
    Ok(())
}

/// Arrondit toutes les arêtes des faces passant par `points` de la pièce en cours.
fn fillet_faces(run: &mut Run, part: &str, what: &str, points: &[[f64; 3]], radius: f64) -> Result<(), Failure> {
    let faces: Vec<[f64; 3]> = points.iter().map(|p| run.world(*p)).map(|p| p.map(round4)).collect();
    let args = json!({"faces": faces, "radius": round4(radius), "body": run.body(), "name": format!("{part} {what}")});
    run.feature("solid.fillet", args)?;
    Ok(())
}

/// Les noms des pièces : le mot de la langue, puis les dimensions extérieures.
fn names(plan: &Plan, l: Lang) -> (String, String) {
    let [a, b] = plan.shape.size();
    let n = |x: f64| mm(Lang::En, x);
    let dims = match plan.kind {
        "round" => format!("D{}", n(a)),
        "square" => n(a),
        _ => format!("{}x{}", n(a), n(b)),
    };
    (format!("{} {dims}x{}", l.t("Boîte", "Box"), n(plan.height)), format!("{} {dims}", l.t("Couvercle", "Lid")))
}

/// Une plaque de séparateur : son nom, son sens, sa position (x pour une plaque en travers, y pour
/// une en long), sa longueur, sa hauteur, et ses encoches (là où elle croise les plaques de
/// l'autre sens : depuis le haut pour une plaque en travers, depuis le bas pour une en long).
#[derive(Clone, Debug, PartialEq)]
pub struct Plate {
    pub name: String,
    pub along: bool,
    pub at: f64,
    pub len: f64,
    pub height: f64,
    pub notches: Vec<f64>,
}

impl Plate {
    /// La largeur des encoches et leur profondeur.
    pub fn notch(&self, d: f64) -> (f64, f64) {
        (d + 2.0 * cases::SLOT_PLAY, self.height / 2.0 + cases::NOTCH_GAP)
    }
}

/// Les plaques : d'une paroi à l'autre moins le jeu, du fond au haut des nervures ; « Séparateur
/// en travers 1 55.4x39.5 »…
pub fn plates(plan: &Plan, l: Lang) -> Vec<Plate> {
    let Divide::Slots { xs, ys } = &plan.inside.kind else { return vec![] };
    let [a, b] = plan.shape.size();
    let ph = plan.inside.top - plan.floor;
    let n = |x: f64| mm(Lang::En, x);
    let mut out = Vec::new();
    for (along, at, len, cross, word) in [
        (false, xs, b - 2.0 * plan.wall - 2.0 * cases::PLATE_SIDE, ys, l.t("Séparateur en travers", "Divider across")),
        (true, ys, a - 2.0 * plan.wall - 2.0 * cases::PLATE_SIDE, xs, l.t("Séparateur en long", "Divider lengthwise")),
    ] {
        for (i, &p) in at.iter().enumerate() {
            let name = format!("{word} {} {}x{}", i + 1, n(round(len)), n(round(ph)));
            out.push(Plate { name, along, at: p, len, height: ph, notches: cross.clone() });
        }
    }
    out
}

/// L'intérieur, pour la réponse.
fn inside_report(plan: &Plan) -> Value {
    let ins = &plan.inside;
    let mut out = match &ins.kind {
        Divide::None => json!({"divide": "none"}),
        Divide::Grid { nx, ny } => {
            let [a, b] = plan.shape.size().map(|v| v / 2.0 - plan.wall);
            json!({"divide": "grid", "cells": [nx, ny], "cell_mm": [round(cases::cell_size(a, *nx, ins.divider)), round(cases::cell_size(b, *ny, ins.divider))]})
        }
        Divide::Parts { n } => json!({"divide": "slices", "slices": n}),
        Divide::Slots { xs, ys } => {
            let list: Vec<Value> = plates(plan, Lang::En)
                .iter()
                .map(|p| json!({"name": p.name, "lengthwise": p.along, "at_mm": p.at, "size_mm": [round(p.len), round(p.height), ins.divider], "notches": p.notches.len()}))
                .collect();
            json!({"divide": "slots", "across_x_mm": xs, "lengthwise_y_mm": ys, "plates": list})
        }
    };
    if !matches!(ins.kind, Divide::None) {
        out["divider_mm"] = json!(ins.divider);
        out["divider_height_mm"] = json!(round(ins.top - plan.floor));
    }
    if let Some(s) = ins.scoop {
        out["floor_round_mm"] = json!(s);
    }
    if let Some(rho) = ins.pocket {
        out["compartment_corner_mm"] = json!(round(rho));
    }
    out
}

/// Construit la boîte et son couvercle, dans la langue que nomment les valeurs, et retient
/// cette langue pour la prochaine ouverture de la fenêtre.
pub fn build(host: &mut dyn Host, prefs: &mut dyn Prefs, values: &Value) -> Result<Value, Failure> {
    let l = Lang::of(values);
    prefs.set(LANG, json!(l.code()));
    let entry = logical_entry();
    let values = logical(values, l);
    let at = |e: Failure| match e {
        Failure::Input(key, why) => Failure::Input(l.k(key), why),
        other => other,
    };
    let p = Params::check(&entry, &values).map_err(|e| at(said(e, l)))?;
    let plan = plan(&p, l).map_err(at)?;
    let (box_name, lid_name) = names(&plan, l);
    let mut stems = vec![box_name.clone()];
    if plan.lid.is_some() {
        stems.push(lid_name.clone());
    }
    stems.extend(plates(&plan, l).into_iter().map(|p| p.name));
    let shape = plan.shape;
    let (h, t, f) = (plan.height, plan.wall, plan.floor);
    let mut run = Run::start_in_design(host, &stems, "XY")?;

    // La boîte, ouverte vers le haut.
    let (_, name) = run.part(&box_name)?;
    extrude(&mut run, &name, l.t("corps", "body"), 0.0, &shape.offset(0.0), h, Op::New)?;
    let ins = &plan.inside;
    let [ax, by] = shape.size().map(|v| v / 2.0 - t);
    if let Some(rho) = ins.pocket {
        // Le bas creusé en cases, puis le haut (la place de la lèvre) creusé d'un seul tenant.
        let outline = match ins.kind {
            Divide::Grid { nx, ny } => cases::cells_outline(&cases::grid(ax, by, nx, ny, ins.divider), rho),
            _ => rounded(ax, by, rho),
        };
        let deep = if ins.top >= h - 1e-9 { h - f + 1.0 } else { ins.top - f };
        extrude(&mut run, &name, l.t("cases", "compartments"), f, &outline, deep, Op::Cut)?;
        if ins.top < h - 1e-9 {
            extrude(&mut run, &name, l.t("creux", "hollow"), ins.top, &shape.offset(t), h - ins.top + 1.0, Op::Cut)?;
        }
    } else {
        extrude(&mut run, &name, l.t("creux", "hollow"), f, &shape.offset(t), h - f + 1.0, Op::Cut)?;
    }
    match &ins.kind {
        Divide::Parts { n } => {
            // Le fond arrondi d'abord le long de la paroi, d'un seul tenant, puis les cloisons, puis
            // le pied des cloisons : l'arrondi pris face par face casse sur la paroi d'un ovale.
            if let Some(s) = ins.scoop {
                fillet_faces(&mut run, &name, l.t("fond arrondi", "rounded floor"), &[[0.0, 0.0, f]], s)?;
            }
            for k in 0..*n {
                let what = format!("{} {}", l.t("cloison", "divider"), k + 1);
                extrude(&mut run, &name, &what, f / 2.0, &cases::spoke(&shape, k, *n, ins.divider, t), ins.top - f / 2.0, Op::Join)?;
            }
            if let Some(s) = ins.scoop {
                let feet: Vec<[f64; 3]> = (0..*n).flat_map(|k| cases::spoke_feet(&shape, k, *n, ins.divider, t)).map(|p| [p[0], p[1], f]).collect();
                fillet(&mut run, &name, l.t("pied des cloisons", "divider feet"), &feet, s)?;
            }
        }
        Divide::Slots { xs, ys } => {
            if !xs.is_empty() {
                extrude(&mut run, &name, l.t("glissières en travers", "slots across"), f / 2.0, &cases::ribs(xs, ins.divider, by, t), ins.top - f / 2.0, Op::Join)?;
            }
            if !ys.is_empty() {
                extrude(&mut run, &name, l.t("glissières en long", "lengthwise slots"), f / 2.0, &cases::ribs_along(ys, ins.divider, ax, t), ins.top - f / 2.0, Op::Join)?;
            }
        }
        _ => {}
    }
    if let Some(s) = ins.scoop {
        let floors: Vec<[f64; 3]> = match &ins.kind {
            Divide::Grid { nx, ny } => cases::grid(ax, by, *nx, *ny, ins.divider).iter().map(|c: &Cell| [c.c[0], c.c[1], f]).collect(),
            Divide::Parts { .. } => vec![],
            _ => vec![[0.0, 0.0, f]],
        };
        if !floors.is_empty() {
            fillet_faces(&mut run, &name, l.t("fond arrondi", "rounded floor"), &floors, s)?;
        }
    }
    if let Some((snap, c)) = plan.lid.as_ref().and_then(|lid| lid.snap.as_ref().map(|s| (s, lid.clearance))) {
        let hg = snap.groove_height(c);
        // Boîte debout : le flanc du bas est celui d'entrée (30°), celui du haut retient (45°).
        ring(&mut run, l, &name, l.t("rainure", "groove"), &shape, t, snap.depth, h - snap.from_top - hg / 2.0, hg, snap.depth * ENTRY, snap.depth, Op::Cut)?;
    }
    if let Some(hinge) = &plan.hinge {
        let profile = hinge.box_profile();
        for (i, (x0, x1)) in hinge.box_knuckles().into_iter().enumerate() {
            let what = format!("{} {}", l.t("anneau de charnière", "knuckle"), 2 * i + 1);
            extrude_x(&mut run, &name, &what, x0, &profile, x1 - x0, Op::Join)?;
        }
    }
    if plan.lid.is_none() && plan.fillet > 1e-9 {
        let mut points = loop_points(&shape, 0.0, h);
        match plan.inside.pocket {
            // Les cases montent jusqu'au bord : leur contour fait le bord intérieur.
            Some(rho) if plan.inside.top >= h - 1e-9 => points.extend(loop_points(&Shape::Rect { hx: ax, hy: by, r: rho }, 0.0, h)),
            _ => points.extend(loop_points(&shape, t, h)),
        }
        fillet(&mut run, &name, l.t("congé du haut", "top fillet"), &points, plan.fillet)?;
    }
    // Pas de face à poser : SolidCraft centrerait chaque pièce sur le même point à l'envoi au
    // trancheur, le couvercle dans la boîte. Les deux pièces sont déjà posées, côte à côte.

    // Le couvercle, à l'envers : le dessus sur le plateau, la lèvre vers le haut.
    if let Some(lid) = &plan.lid {
        let (index, name) = run.part(&lid_name)?;
        extrude(&mut run, &name, l.t("dessus", "top"), 0.0, &shape.offset(0.0), lid.top, Op::New)?;
        extrude(&mut run, &name, l.t("lèvre", "lip"), lid.top, &shape.offset(lid.lip_out(t)), lid.lip_height, Op::Join)?;
        if let Some(snap) = &lid.snap {
            let hb = snap.bead_height();
            // Couvercle à l'envers : le flanc du bas retient (45°), celui du haut, vers le bout de
            // la lèvre, entre le premier dans la boîte (30°).
            let zb = lid.top + snap.from_top - hb / 2.0;
            ring(&mut run, l, &name, l.t("bourrelet", "bead"), &shape, lid.lip_out(t), snap.depth, zb, hb, snap.depth, snap.depth * ENTRY, Op::Join)?;
            if let (Some((x0, y0)), Shape::Rect { hx, hy, .. }) = (bead_ends(&shape, lid.lip_out(t)), shape) {
                // Le bourrelet enlevé dans les coins (et derrière avec la charnière), puis la
                // lèvre remise, lisse, à sa place.
                let (z0, fx, fy) = (zb - 0.05, hx + 2.0, hy + 2.0);
                let corners: Outline = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                    .iter()
                    .map(|&(sx, sy)| Piece::Line(vec![[sx * x0, sy * y0], [sx * fx, sy * y0], [sx * fx, sy * fy], [sx * x0, sy * fy], [sx * x0, sy * y0]]))
                    .collect();
                extrude(&mut run, &name, l.t("bourrelet des coins", "corner bead"), z0, &corners, hb + 0.1, Op::Cut)?;
                if let Some(hinge) = &plan.hinge {
                    let ys = hinge.bead_from();
                    let band = vec![Piece::Line(vec![[-fx, -fy], [fx, -fy], [fx, ys], [-fx, ys], [-fx, -fy]])];
                    extrude(&mut run, &name, l.t("bourrelet arrière", "back bead"), z0, &band, hb + 0.1, Op::Cut)?;
                }
                extrude(&mut run, &name, l.t("lèvre sous le bourrelet", "lip under the bead"), z0, &shape.offset(lid.lip_out(t)), hb + 0.1, Op::Join)?;
            }
        }
        extrude(&mut run, &name, l.t("creux de la lèvre", "lip hollow"), lid.top, &shape.offset(lid.lip_in(t)), lid.lip_height + 1.0, Op::Cut)?;
        if plan.fillet > 1e-9 {
            fillet(&mut run, &name, l.t("congé du dessus", "top fillet"), &loop_points(&shape, 0.0, 0.0), plan.fillet)?;
        }
        if let Some(hinge) = &plan.hinge {
            // La lèvre avant arrondie autour de l'axe, puis les charnons (après le congé, que leur
            // pont recomble).

            let sketch = run.sketch(&Sketch::of(format!("{name} {} 0", l.t("dégagement de la lèvre", "lip swing")), Plane::Across(charniere::RK), &hinge.swing_profile()))?;
            let (down, up) = hinge.swing_angles();
            let mut args = json!({
                "sketch": sketch,
                "axis": {"origin": hinge.lid_axis(), "dir": [1.0, 0.0, 0.0]},
                "angle": down,
                "operation": "cut",
                "targets": [run.body()],
                "name": format!("{name} {}", l.t("dégagement de la lèvre", "lip swing")),
            });
            if up > 0.0 {
                args["angle2"] = json!(up);
            }
            run.feature("solid.revolve", args)?;
            let profile = hinge.lid_profile();
            for (i, (x0, x1)) in hinge.lid_knuckles().into_iter().enumerate() {
                let what = format!("{} {}", l.t("anneau de charnière", "knuckle"), 2 * i + 2);
                extrude_x(&mut run, &name, &what, x0, &profile, x1 - x0, Op::Join)?;
            }
        }
        let [a, _] = shape.size();
        run.place(index, Place::shift([a + GAP, 0.0, 0.0]));
    }

    // Les plaques des séparateurs, à plat devant la boîte.
    {
        let [a, b] = shape.size();
        let d = plan.inside.divider;
        let mut x = -a / 2.0;
        // Les charnons du couvercle dépassent devant lui : les plaques reculent d'autant.
        let back = if plan.hinge.is_some() { charniere::RK + charniere::PLAY + charniere::RK } else { 0.0 };
        for plate in plates(&plan, l) {
            let (index, name) = run.part(&plate.name)?;
            let (nw, nd) = plate.notch(d);
            let outline = cases::plate(plate.len, plate.height, &plate.notches, !plate.along, nw, nd);
            extrude(&mut run, &name, l.t("plaque", "plate"), 0.0, &outline, d, Op::New)?;
            run.place(index, Place::shift([round4(x + plate.len / 2.0), round4(-b / 2.0 - back - GAP - plate.height / 2.0), 0.0]));
            x += plate.len + GAP;
        }
    }

    let [a, b] = shape.size();
    let mut out = json!({
        "lang": l.code(),
        "shape": plan.kind,
        "box": {"name": box_name, "outside_mm": [round(a), round(b), round(h)], "wall_mm": t, "floor_mm": f, "inside_depth_mm": round(h - f)},
        "top_fillet_mm": plan.fillet,
        "inside": inside_report(&plan),
        "print": l.t(
            "La boîte s'imprime sur son fond, ouverte vers le haut ; le couvercle sur son dessus, lèvre vers le haut.",
            "The box prints on its floor, open side up; the lid on its top, lip up.",
        ),
    });
    if let Some(lid) = &plan.lid {
        let mut l_out = json!({
            "name": lid_name,
            "top_mm": lid.top,
            "lip_height_mm": lid.lip_height,
            "lip_wall_mm": lid.lip_wall,
            "clearance_mm": lid.clearance,
            "closed_height_mm": round(h + lid.top),
        });
        if let Some(snap) = &lid.snap {
            l_out["snap"] = json!({
                "grip_mm": snap.grip,
                "bead_mm": round(snap.depth),
                "groove_depth_mm": round(snap.depth),
                "wall_behind_groove_mm": round(t - snap.depth),
                "from_top_mm": round(snap.from_top),
                "bead_height_mm": round(snap.bead_height()),
                "groove_height_mm": round(snap.groove_height(lid.clearance)),
                "entry_flank_deg": 30,
            });
            if let Some((x0, y0)) = bead_ends(&shape, lid.lip_out(t)) {
                let (length, on) = if plan.hinge.is_some() { (2.0 * x0, "front") } else { (4.0 * x0 + 4.0 * y0, "sides") };
                l_out["snap"]["bead_on"] = json!(on);
                l_out["snap"]["bead_length_mm"] = json!(round(length));
                l_out["snap"]["bead_stops_before_corners_mm"] = json!(CORNER_GAP);
            }
        }
        if let Some(hinge) = &plan.hinge {
            let knuckle = hinge.knuckles[0].1 - hinge.knuckles[0].0;
            l_out["hinge"] = json!({
                "knuckles": hinge.knuckles.len(),
                "box_knuckles": hinge.box_knuckles().len(),
                "lid_knuckles": hinge.lid_knuckles().len(),
                "knuckle_mm": round(knuckle),
                "axis_mm": [0.0, round(hinge.ya), round(hinge.za)],
                "hole_mm": charniere::HOLE,
                "pin": if l == Lang::Fr {
                    format!("un bout de filament de {} mm, long de {} mm", mm(Lang::Fr, charniere::PIN), mm(Lang::Fr, round(hinge.pin_length())))
                } else {
                    format!("a piece of {} mm filament, {} mm long", mm(Lang::En, charniere::PIN), mm(Lang::En, round(hinge.pin_length())))
                },
                "pin_length_mm": round(hinge.pin_length()),
                "opens_to_deg": hinge.stop_deg().round(),
            });
        }
        out["lid"] = l_out;
    }
    run.finish(&mut out)?;
    Ok(out)
}
