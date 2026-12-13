//! La langue de la fenêtre : chaque réglage existe en français (sa clé simple) et en anglais (sa
//! clé suivie de `_en`). Le choix « Langue / Language », en haut, n'affiche que ceux de la langue
//! choisie : SolidCraft ne laisse pas un plugin changer le titre d'un réglage, seulement l'afficher
//! ou le cacher.

use omicore::schema::When;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

/// La clé du choix de la langue.
pub const LANG: &str = "lang";

/// Chaque clé française et sa jumelle anglaise.
pub const KEYS: [(&str, &str); 30] = [
    ("shape", "shape_en"),
    ("side", "side_en"),
    ("length", "length_en"),
    ("width", "width_en"),
    ("diameter", "diameter_en"),
    ("height", "height_en"),
    ("corner", "corner_en"),
    ("wall", "wall_en"),
    ("floor", "floor_en"),
    ("fillet", "fillet_en"),
    ("lid", "lid_en"),
    ("lid_top", "lid_top_en"),
    ("lip_height", "lip_height_en"),
    ("lip_wall", "lip_wall_en"),
    ("clearance", "clearance_en"),
    ("snap", "snap_en"),
    ("snap_grip", "snap_grip_en"),
    ("snap_position", "snap_position_en"),
    ("divide", "divide_en"),
    ("cells_x", "cells_x_en"),
    ("cells_y", "cells_y_en"),
    ("parts", "parts_en"),
    ("divider", "divider_en"),
    ("divider_height", "divider_height_en"),
    ("hinge", "hinge_en"),
    ("slot_dir", "slot_dir_en"),
    ("slots_across", "slots_across_en"),
    ("slots_along", "slots_along_en"),
    ("scoop", "scoop_en"),
    ("scoop_radius", "scoop_radius_en"),
];

impl Lang {
    /// La langue que nomment les valeurs : le français sauf `lang: "en"`.
    pub fn of(values: &serde_json::Value) -> Lang {
        Lang::named(values.get(LANG).and_then(serde_json::Value::as_str))
    }

    pub fn named(name: Option<&str>) -> Lang {
        if name == Some("en") {
            Lang::En
        } else {
            Lang::Fr
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }

    /// Le texte de cette langue.
    pub fn t(self, fr: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Fr => fr,
            Lang::En => en,
        }
    }

    /// La clé d'un réglage dans cette langue, depuis sa clé française.
    pub fn k(self, key: &'static str) -> &'static str {
        match self {
            Lang::Fr => key,
            Lang::En => KEYS.iter().find(|(fr, _)| *fr == key).map_or(key, |(_, en)| *en),
        }
    }

    /// La condition qui n'affiche que les réglages de cette langue. Le français s'affiche aussi
    /// quand la langue manque (un script qui ne la donne pas).
    pub fn shown(self) -> When {
        match self {
            Lang::Fr => When::NoneOf(LANG, &["en"]),
            Lang::En => When::Is(LANG, "en"),
        }
    }

    /// Un refus d'omicore (contrôle des bornes), en anglais, dit dans cette langue.
    pub fn bounds(self, why: &str) -> String {
        if self == Lang::En {
            return why.to_owned();
        }
        let why = why
            .replace("must be more than ", "doit valoir plus de ")
            .replace("must be at least ", "doit valoir au moins ")
            .replace(" and at most ", " et au plus ")
            .replace("must be a number", "doit être un nombre")
            .replace("must be one of: ", "doit être l'un de : ")
            .replace("must be true or false", "doit être vrai ou faux");
        // Virgule décimale.
        let c: Vec<char> = why.chars().collect();
        c.iter()
            .enumerate()
            .map(|(i, &ch)| if ch == '.' && i > 0 && i + 1 < c.len() && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit() { ',' } else { ch })
            .collect()
    }
}
