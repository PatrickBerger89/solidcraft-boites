//! Les commandes envoyées, vérifiées avec le faux hôte d'omicore, les refus dans chaque langue
//! et la réponse au dialogue.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) struct Boites;

impl Plugin for Boites {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
}

type Fake = omicore::fake::Fake<Boites>;

#[derive(Default)]
struct Memory(HashMap<String, Value>);

impl Prefs for Memory {
    fn get(&mut self, key: &str) -> Option<Value> {
        self.0.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_owned(), value);
    }
}

fn built(params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = execute(&mut h, &mut Memory::default(), "boite", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
    (h, out)
}

/// Le réglage qu'un refus nomme et sa raison, après avoir vérifié que rien n'a touché au dessin.
fn refused(params: Value) -> (&'static str, String) {
    let mut h = Fake::default();
    match execute(&mut h, &mut Memory::default(), "boite", &params) {
        Err(Failure::Input(field, why)) => {
            assert!(h.names().is_empty(), "{params} : refus après {:?}", h.names());
            (field, why)
        }
        other => panic!("{params}: {other:?}"),
    }
}

#[test]
fn chaque_forme_avec_et_sans_clip() {
    for shape in ["square", "rect", "round", "oval"] {
        for snap in [false, true] {
            let (h, out) = built(json!({"shape": shape, "snap": snap}));
            let bodies: Vec<String> = h.bodies().into_iter().map(|(n, _)| n).collect();
            assert_eq!(bodies.len(), 2, "{shape} {snap}: {bodies:?}");
            assert!(bodies[0].starts_with("Boîte"), "{bodies:?}");
            assert_eq!(out["lid"]["snap"].is_object(), snap);
            let lofts = h.names().iter().filter(|c| **c == "solid.loft").count();
            assert_eq!(lofts, if snap { 4 } else { 0 }, "{shape} {snap}");
        }
    }
}

#[test]
fn en_anglais() {
    let (h, out) = built(json!({"lang": "en", "shape_en": "round", "diameter_en": 70.0, "snap_en": true}));
    let bodies: Vec<String> = h.bodies().into_iter().map(|(n, _)| n).collect();
    assert_eq!(bodies, ["Box D70x50", "Lid D70"]);
    assert_eq!(out["box"]["outside_mm"], json!([70.0, 70.0, 50.0]));
    assert!(out["lid"]["snap"].is_object());
}

#[test]
fn sans_couvercle() {
    let (h, out) = built(json!({"shape": "round", "lid": false}));
    assert_eq!(h.bodies().len(), 1);
    assert!(out.get("lid").is_none());
}

#[test]
fn refus_dans_chaque_langue() {
    let (field, why) = refused(json!({"snap": true, "wall": 1.0}));
    assert_eq!(field, "wall");
    assert!(why.starts_with("paroi trop mince pour le clip"), "{why}");
    assert!(why.contains("0,6 mm"), "{why}");
    let (field, why) = refused(json!({"lang": "en", "snap_en": true, "wall_en": 1.0}));
    assert_eq!(field, "wall_en");
    assert!(why.starts_with("wall too thin for the snap fit"), "{why}");
    assert!(why.contains("0.6 mm"), "{why}");
    assert_eq!(refused(json!({"snap": true, "corner": 1.0})).0, "corner");
    assert_eq!(refused(json!({"height": 10.0, "lip_height": 9.0})).0, "lip_height");
    assert_eq!(refused(json!({"shape": "round", "diameter": 10.0})).0, "lip_wall");
    assert_eq!(refused(json!({"height": 5.0, "floor": 4.5})).0, "floor");
    assert_eq!(refused(json!({"corner": 40.0})).0, "corner");
    assert_eq!(refused(json!({"snap": true, "snap_position": 1.0})).0, "snap_position");
    let (field, why) = refused(json!({"wall": 50.0}));
    assert_eq!(field, "wall");
    assert!(why.contains("doit valoir au moins 0,8 et au plus 20"), "{why}");
}

#[test]
fn clip_aux_bonnes_cotes() {
    let (_, out) = built(json!({"snap": true}));
    let s = &out["lid"]["snap"];
    // Serrage 0,2 + jeu 0,2 ; flanc d'entrée 0,4 × √3, plat 0,6, flanc à 45° 0,4.
    assert_eq!(s["bead_mm"], json!(0.4));
    assert_eq!(s["wall_behind_groove_mm"], json!(1.6));
    assert_eq!(s["from_top_mm"], json!(4.0));
    assert_eq!(s["bead_height_mm"], json!(1.69));
    // Le bourrelet sur les quatre côtés, arrêté à 3 mm des coins arrondis : la lèvre fait
    // 95,6 × 55,6, coins de 2,8 ; il reste 2 × 42 devant et derrière, 2 × 22 sur les côtés.
    assert_eq!(s["bead_on"], json!("sides"));
    assert_eq!(s["bead_length_mm"], json!(256.0));
    // Avec la charnière, devant seulement.
    let (_, out) = built(json!({"snap": true, "hinge": true}));
    assert_eq!(out["lid"]["snap"]["bead_on"], json!("front"));
    assert_eq!(out["lid"]["snap"]["bead_length_mm"], json!(84.0));
    // Rond : pas de coins, le bourrelet fait le tour.
    let (_, out) = built(json!({"snap": true, "shape": "round"}));
    assert!(out["lid"]["snap"].get("bead_on").is_none());
    // Trop petite : il ne resterait pas 5 mm de bourrelet entre deux coins.
    assert_eq!(refused(json!({"snap": true, "shape": "square", "side": 20.0})).0, "snap");
}

#[test]
fn la_langue_est_retenue() {
    let mut prefs = Memory::default();
    assert_eq!(update_fields(&mut prefs, "boite", &json!({}))["lang"]["default"], "fr");
    let mut h = Fake::default();
    execute(&mut h, &mut prefs, "boite", &json!({"lang": "en"})).unwrap();
    assert_eq!(update_fields(&mut prefs, "boite", &json!({}))["lang"]["default"], "en");
}

#[test]
fn les_valeurs_passent_d_une_langue_a_l_autre() {
    let mut prefs = Memory::default();
    let patches = update_fields(&mut prefs, "boite", &json!({"lang": "en", "height": 40.0, "height_en": 50.0, "shape": "oval", "shape_en": "rect"}));
    // Chaque réglage reçoit la valeur de son jumeau : SolidCraft l'applique s'il n'a pas été modifié.
    assert_eq!(patches["height_en"]["value"], json!(40.0));
    assert_eq!(patches["height"]["value"], json!(50.0));
    assert_eq!(patches["shape_en"]["value"], json!("oval"));
}

#[test]
fn le_dialogue_montre_le_refus_sous_le_champ() {
    let mut prefs = Memory::default();
    let patches = update_fields(&mut prefs, "boite", &json!({"lang": "fr", "snap": true, "wall": 1.0, "snap_en": false, "wall_en": 2.0}));
    let hint = patches["wall"]["hint"].as_str().unwrap();
    assert!(hint.starts_with("paroi trop mince"), "{hint}");
    // Côté anglais, le clip et la paroi suivent le français (mêmes valeurs montrées) : le refus y est aussi.
    let hint = patches["wall_en"]["hint"].as_str().unwrap();
    assert!(hint.starts_with("wall too thin"), "{hint}");
    let fine = update_fields(&mut prefs, "boite", &json!({"lang": "fr"}));
    assert!(fine.as_object().unwrap().values().all(|p| p.get("hint").is_none()), "{fine}");
}

#[test]
fn conges() {
    // Avec couvercle : l'arête du dessus du couvercle, un point (boucle lisse) ; à coins vifs, un par côté.
    let (h, _) = built(json!({}));
    let f = h.args("solid.fillet");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0]["radius"], json!(0.5));
    assert_eq!(f[0]["edges"], json!([[50.0, 0.0, 0.0]]));
    let (h, _) = built(json!({"corner": 0.0}));
    assert_eq!(h.args("solid.fillet")[0]["edges"].as_array().unwrap().len(), 4);
    // Sans couvercle : le haut de la paroi, dehors et dedans.
    let (h, _) = built(json!({"shape": "round", "lid": false}));
    assert_eq!(h.args("solid.fillet")[0]["edges"], json!([[40.0, 0.0, 50.0], [38.0, 0.0, 50.0]]));
    // 0 : pas de congé.
    let (h, _) = built(json!({"fillet": 0.0}));
    assert!(h.args("solid.fillet").is_empty());
    assert_eq!(refused(json!({"lid": false, "fillet": 1.0})).0, "fillet");
    assert_eq!(refused(json!({"fillet": 2.0})).0, "fillet");
    let mut prefs = Memory::default();
    let hint = update_fields(&mut prefs, "boite", &json!({"fillet": 1.8}));
    assert!(hint["fillet"]["hint"].as_str().unwrap().contains("pend dans le vide"), "{hint}");
}

#[test]
fn manifeste() {
    let text = plugin_json();
    assert!(text.len() < 64 * 1024, "{}", text.len());
    let m: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(m["id"], "boites");
    assert_eq!(m["updates"], serde_json::json!({"github": "PatrickBerger89/solidcraft-boites"}));
    assert!(m["runtime"].get("ribbon_groups").is_none(), "un bouton simple, sans menu");
    assert!(m["runtime"]["entries"][0]["input_schema"]["x-solidcraft-icon"].as_str().unwrap().starts_with("icons/"));
    let caps: Vec<&str> = m["capabilities"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(caps.contains(&"dialog@0.1") && caps.contains(&"user-storage@0.1"), "{caps:?}");
}

#[test]
fn compartiments() {
    // Grille : les cases creusées d'un coup (une découpe), puis le haut d'un seul tenant.
    let (h, out) = built(json!({"divide": "grid", "cells_x": 3, "cells_y": 2}));
    assert_eq!(out["inside"]["cells"], json!([3, 2]));
    assert_eq!(out["inside"]["compartment_corner_mm"], json!(3.0));
    assert_eq!(out["inside"]["divider_height_mm"], json!(39.5));
    assert!(h.args("solid.fillet").len() == 1, "seulement le congé du couvercle");
    // Fond arrondi plus large que les coins intérieurs : les cases prennent des coins plus larges.
    let (h, out) = built(json!({"divide": "grid", "scoop": true}));
    assert_eq!(out["inside"]["compartment_corner_mm"], json!(5.5));
    assert_eq!(h.args("solid.fillet")[0]["faces"].as_array().unwrap().len(), 4);
    // Parts : une cloison par part, le pied de la paroi arrondi avant les cloisons, puis leur pied.
    let (h, out) = built(json!({"shape": "oval", "divide": "grid", "parts": 5, "scoop": true, "scoop_radius": 3.0}));
    assert_eq!(out["inside"]["slices"], json!(5));
    let fillets = h.args("solid.fillet");
    assert_eq!(fillets[0]["faces"], json!([[0.0, 0.0, 2.0]]));
    assert_eq!(fillets[1]["edges"].as_array().unwrap().len(), 10);
    // Glissières et plaques.
    // Par défaut, 2 séparateurs en travers : 3 cases égales, 2 glissières, 2 plaques.
    let (h, out) = built(json!({"divide": "slots"}));
    assert_eq!(out["inside"]["across_x_mm"], json!([-16.2, 16.2]));
    assert_eq!(out["inside"]["lengthwise_y_mm"], json!([]));
    assert_eq!(out["inside"]["plates"].as_array().unwrap().len(), 2);
    assert_eq!(out["components"].as_array().unwrap().len(), 4);
    assert!(h.args("solid.extrude").iter().any(|a| a["name"].as_str().unwrap().ends_with("glissières en travers")));
    // Le nombre suit le réglage, en anglais aussi.
    let (_, out) = built(json!({"lang": "en", "divide_en": "slots", "slots_across_en": 4}));
    assert_eq!(out["inside"]["across_x_mm"].as_array().unwrap().len(), 4);
    assert_eq!(out["inside"]["plates"].as_array().unwrap().len(), 4);
    // En long seulement.
    let (_, out) = built(json!({"divide": "slots", "slot_dir": "along", "slots_along": 3}));
    assert_eq!(out["inside"]["across_x_mm"], json!([]));
    assert_eq!(out["inside"]["lengthwise_y_mm"], json!([-14.3, 0.0, 14.3]));
    // Dans les deux sens : chaque plaque a une encoche par plaque de l'autre sens.
    let (_, out) = built(json!({"divide": "slots", "slot_dir": "both", "slots_across": 2, "slots_along": 1}));
    let plates = out["inside"]["plates"].as_array().unwrap();
    assert_eq!(plates.len(), 3);
    assert_eq!(plates[0]["notches"], json!(1));
    assert_eq!(plates[2]["lengthwise"], json!(true));
    assert_eq!(plates[2]["notches"], json!(2));
}

#[test]
fn compartiments_refuses() {
    assert_eq!(refused(json!({"shape": "round", "divide": "slots"})).0, "divide");
    assert_eq!(refused(json!({"divide": "grid", "cells_x": 20})).0, "cells_x");
    assert_eq!(refused(json!({"divide": "grid", "cells_y": 9})).0, "cells_y");
    assert_eq!(refused(json!({"divide": "grid", "divider_height": 45.0})).0, "divider_height");
    assert_eq!(refused(json!({"shape": "round", "divide": "grid", "parts": 12, "scoop": true, "scoop_radius": 8.0})).0, "scoop_radius");
    assert_eq!(refused(json!({"divide": "slots", "slots_across": 30})).0, "slots_across");
    assert_eq!(refused(json!({"divide": "slots", "slot_dir": "both", "slots_along": 12})).0, "slots_along");
    let (field, why) = refused(json!({"divide": "slots", "slot_dir": "along", "slots_along": 3, "corner": 20.0}));
    assert_eq!(field, "slots_along");
    assert!(why.contains("arrondi"), "{why}");
    let (field, why) = refused(json!({"lang": "en", "shape_en": "oval", "divide_en": "slots"}));
    assert_eq!(field, "divide_en");
    assert!(why.contains("square or rectangular"), "{why}");
}

#[test]
fn ordre_des_reglages() {
    // La fenêtre montre les réglages dans l'ordre du manifeste (« declared ») : il doit rester
    // celui de la déclaration, pas l'ordre alphabétique.
    let m: Value = serde_json::from_str(&crate::plugin_json()).unwrap();
    let props = &m["runtime"]["entries"][0]["input_schema"]["properties"];
    let written: Vec<&str> = props.as_object().unwrap().keys().map(String::as_str).collect();
    let declared: Vec<&str> = crate::boite::entry().fields.iter().map(|f| f.key).collect();
    assert_eq!(written, declared);
    assert_eq!(&written[..3], &["lang", "shape", "side"]);
}

#[test]
fn charniere() {
    let (h, out) = built(json!({"hinge": true}));
    let hinge = &out["lid"]["hinge"];
    assert_eq!(hinge["knuckles"], json!(5));
    assert_eq!(hinge["box_knuckles"], json!(3));
    assert_eq!(hinge["pin_length_mm"], json!(88.0));
    assert_eq!(hinge["opens_to_deg"], json!(96.0));
    let names: Vec<String> = h.args("solid.extrude").iter().map(|a| a["name"].as_str().unwrap().to_string()).collect();
    let pos = |end: &str| names.iter().position(|n| n.ends_with(end)).unwrap_or_else(|| panic!("{end} : {names:?}"));
    // Les charnons impairs à la boîte, les pairs au couvercle, après le dégagement de la lèvre.
    assert!(names.iter().filter(|n| n.starts_with("Boîte") && n.contains("anneau de charnière")).count() == 3);
    assert!(names.iter().filter(|n| n.starts_with("Couvercle") && n.contains("anneau de charnière")).count() == 2);
    let _ = pos;
    // Le dégagement de la lèvre : le contour avant tourné de 20° vers la lèvre autour de l'axe.
    let rev = h.args("solid.revolve");
    assert_eq!(rev.len(), 1);
    assert_eq!(rev[0]["angle"], json!(20.0));
    assert_eq!(rev[0]["axis"]["origin"], json!([0.0, -33.3, 3.0]));
    // Le congé du couvercle est fait avant ses charnons.
    assert_eq!(h.args("solid.fillet").len(), 1);
    // Sans couvercle, la charnière ne compte pas.
    let (_, out) = built(json!({"hinge": true, "lid": false}));
    assert!(out.get("lid").is_none());
    // En anglais.
    // Carrée de 60 : 48 mm de droit, moins de 50, donc 3 charnons.
    let (_, out) = built(json!({"lang": "en", "hinge_en": true, "shape_en": "square"}));
    assert_eq!(out["lid"]["hinge"]["knuckles"], json!(3));
}

#[test]
fn charniere_refusee() {
    assert_eq!(refused(json!({"hinge": true, "shape": "round"})).0, "hinge");
    assert_eq!(refused(json!({"hinge": true, "lid_top": 3.5})).0, "lid_top");
    let (field, why) = refused(json!({"hinge": true, "length": 30.0, "corner": 8.0}));
    assert_eq!(field, "hinge");
    assert!(why.contains("coins"), "{why}");
    assert_eq!(refused(json!({"lang": "en", "hinge_en": true, "shape_en": "oval"})).0, "hinge_en");
}
