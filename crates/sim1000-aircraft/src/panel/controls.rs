// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys and knobs on the bezels of the two displays: their shapes in the model, and the list from
//! which the simulator learns where a hand finds each and how it moves. The list also has the switches of the
//! simulator's cabin that are left in this one.
//!
//! A control is called `<screen>.<name>`, as the deck calls it. Only those that the deck names are here.
//! Where they stand is measured from 02177-03b#fig-1-2, with the screen in its true size.

use std::f64::consts::TAU;

use serde_json::{Value, json};

use super::mesh::{Edge, Mesh};
use super::words::{self, WORDS};
use super::{FRAME_FRONT, PLACES, Place, fixed};
use crate::{AircraftError, STANDBY_INSTRUMENT};

/// The material of the keys and knobs.
pub(super) const MATERIAL: &str = "MatTwoDisplaysKeys";
/// The switches below the panel that belong to the aircraft and not to its avionics, and the dimmers of its lights, as
/// the simulator calls them. The simulator passes over them in an aircraft whose electric system it does not model.
const SWITCHES: [&str; 5] = [
    "elec.battery",
    "elec.alternator",
    "elec.avionics",
    "elec.lighting.radio",
    "elec.lighting.panel",
];
/// Where the panel is in the model.
const PANEL: &str = "/C172/Cabin/InstrumentPanel/TwoDisplays";

/// The front of a key.
const KEY_FRONT: f64 = 0.661;
/// The front of the large ring of a double knob.
const LARGE_FRONT: f64 = 0.658;
/// The front of a knob, and of the small ring.
const KNOB_FRONT: f64 = 0.652;
/// The radius of the heading knob, and of the large ring.
const LARGE: f64 = 0.0088;
/// The radius of a volume knob, and of the range knob.
const VOLUME: f64 = 0.0047;
const RANGE: f64 = 0.0066;
/// A hand that pushes the range knob to a side finds it on the arrow beside it: from the middle of the knob to that of
/// the arrow, and half the depth and half the width of the field.
const TILT: f64 = RANGE + 0.0019;
const TILT_HALF: [f64; 2] = [0.0016, 0.0035];
/// The sides, right and up.
const SIDES: [(&str, [f64; 2]); 4] = [
    ("up", [0.0, 1.0]),
    ("down", [0.0, -1.0]),
    ("left", [-1.0, 0.0]),
    ("right", [1.0, 0.0]),
];
/// The radius of the small ring.
const SMALL: f64 = 0.006;
/// How far a key or a knob goes in when it is pushed.
const TRAVEL: f64 = 0.0015;
/// The clicks of a knob in one turn.
const CLICKS: f64 = 24.0;

/// Half the width and half the height of a key.
const KEY: [f64; 2] = [0.0054, 0.0035];
/// The same of a softkey.
const SOFTKEY: [f64; 2] = [0.0057, 0.003];
/// The number of softkeys below a screen.
const SOFTKEYS: u8 = 12;
/// From the middle of a softkey to that of the next.
const SOFTKEY_APART: f64 = 0.0169;
/// The height of the softkeys against the middle of the screen.
const SOFTKEY_HEIGHT: f64 = -0.0876;

/// The height of what is written on a key.
const WORD: f64 = 0.0019;

/// The height of what is written on a key for the autopilot, and of the word above it on those that have two.
const MODE_WORD: f64 = 0.0022;
const ABOVE_WORD: f64 = 0.0013;
/// The word below stands so far under the middle of its key, and that above so far over it.
const BELOW: f64 = -0.0012;
const ABOVE: f64 = 0.0015;

/// The keys for the autopilot: their columns, their lines, and what is written on them, from the left.
const COLUMNS: [f64; 2] = [-0.1343, -0.1202];
const LINES: [(f64, [(&str, &str); 2]); 6] = [
    (-0.0096, [("autopilot", "AP"), ("director", "FD")]),
    (-0.0206, [("heading_mode", "HDG"), ("altitude_mode", "ALT")]),
    (-0.0313, [("nav_mode", "NAV"), ("vertical_nav_mode", "VNV")]),
    (
        -0.0422,
        [("approach_mode", "APR"), ("back_course_mode", "BC")],
    ),
    (
        -0.0531,
        [("vertical_speed_mode", "VS"), ("nose_up", "NOSE UP")],
    ),
    (
        -0.0641,
        [("airspeed_mode", "FLC"), ("nose_down", "NOSE DN")],
    ),
];

/// The keys beside the screen, each with what is written on it and with its place against the middle of that, x and z.
const KEYS: [(&str, &str, [f64; 2]); 8] = [
    ("nav_transfer", words::EXCHANGE, [-0.1191, 0.0648]),
    ("com_transfer", words::EXCHANGE, [0.1184, 0.0648]),
    ("direct_to", words::DIRECT, [0.1194, -0.0422]),
    ("menu", "MENU", [0.1336, -0.0422]),
    ("flight_plan", "FPL", [0.1194, -0.0531]),
    ("procedures", "PROC", [0.1336, -0.0531]),
    ("clear", "CLR", [0.1194, -0.0641]),
    ("enter", "ENT", [0.1336, -0.0641]),
];

/// A knob of the bezel. A double one has a large ring behind the small one.
struct Knob {
    /// The name of its large ring.
    large: Option<&'static str>,
    /// The name of its small ring, or of the whole knob.
    small: &'static str,
    /// The name of the button that it is when it is pushed.
    push: Option<&'static str>,
    /// It is a joystick too.
    tilts: bool,
    /// Its place against the middle of the screen, x and z.
    at: [f64; 2],
    /// Its radius, or that of its large ring.
    radius: f64,
}

const KNOBS: [Knob; 9] = [
    Knob {
        large: None,
        small: "nav_volume",
        push: Some("nav_volume_push"),
        tilts: false,
        at: [-0.1272, 0.0757],
        radius: VOLUME,
    },
    Knob {
        large: None,
        small: "com_volume",
        push: Some("com_volume_push"),
        tilts: false,
        at: [0.1262, 0.0757],
        radius: VOLUME,
    },
    Knob {
        large: None,
        small: "stick",
        push: Some("stick_push"),
        tilts: true,
        at: [0.1262, -0.0194],
        radius: RANGE,
    },
    Knob {
        large: Some("nav_large"),
        small: "nav_small",
        push: Some("nav_push"),
        tilts: false,
        at: [-0.1272, 0.0462],
        radius: LARGE,
    },
    Knob {
        large: None,
        small: "heading",
        push: Some("heading_push"),
        tilts: false,
        at: [-0.1272, 0.0125],
        radius: LARGE,
    },
    Knob {
        large: Some("altitude_large"),
        small: "altitude_small",
        push: None,
        tilts: false,
        at: [-0.1272, -0.0844],
        radius: LARGE,
    },
    Knob {
        large: Some("com_large"),
        small: "com_small",
        push: Some("com_push"),
        tilts: false,
        at: [0.1262, 0.0462],
        radius: LARGE,
    },
    Knob {
        large: Some("setting_and_course_large"),
        small: "setting_and_course_small",
        push: Some("setting_and_course_push"),
        tilts: false,
        at: [0.1262, 0.0125],
        radius: LARGE,
    },
    Knob {
        large: Some("pages_large"),
        small: "pages_small",
        push: Some("pages_push"),
        tilts: false,
        at: [0.1262, -0.0844],
        radius: LARGE,
    },
];

/// How a part moves.
enum Motion {
    /// In and out again, with what is written on it.
    Key(&'static str),
    /// The same of a key for the autopilot, with its own letters.
    ModeKey(&'static str),
    /// Around, in with the button of this name, and to the sides if it `tilts`.
    Knob {
        push: Option<&'static str>,
        tilts: bool,
    },
}

/// A part that a hand works.
struct Part {
    name: String,
    /// Its middle on the panel, x and z.
    middle: [f64; 2],
    /// Half its width and half its height.
    half: [f64; 2],
    /// Its front and its back.
    depth: [f64; 2],
    motion: Motion,
}

/// The displays, which have keys and knobs.
fn displays() -> impl Iterator<Item = &'static Place> {
    PLACES
        .iter()
        .filter(|place| place.screen != STANDBY_INSTRUMENT)
}

/// The parts on the bezel of a display.
fn parts(display: &Place) -> Vec<Part> {
    let [x, z] = display.middle;
    let on_panel = |[aside, up]: [f64; 2]| [x + aside, z + up];
    let key = |name: String, motion, at, half| Part {
        name,
        middle: on_panel(at),
        half,
        depth: [KEY_FRONT, FRAME_FRONT],
        motion,
    };
    let softkeys = (1..=SOFTKEYS).map(|number| {
        let from_middle = f64::from(number) - (f64::from(SOFTKEYS) + 1.0) / 2.0;
        let at = [from_middle * SOFTKEY_APART, SOFTKEY_HEIGHT];
        key(
            format!("softkey_{number}"),
            Motion::Key(words::UP),
            at,
            SOFTKEY,
        )
    });
    let keys = KEYS.map(|(name, word, at)| key(name.to_owned(), Motion::Key(word), at, KEY));
    let modes = LINES.iter().flat_map(|(up, line)| {
        let line = COLUMNS.into_iter().zip(line);
        line.map(|(aside, (name, word))| {
            key((*name).to_owned(), Motion::ModeKey(word), [aside, *up], KEY)
        })
    });
    let knobs = KNOBS.iter().flat_map(|knob| {
        let ring = |name: &str, radius, depth, (push, tilts)| Part {
            name: name.to_owned(),
            middle: on_panel(knob.at),
            half: [radius; 2],
            depth,
            motion: Motion::Knob { push, tilts },
        };
        let large = knob
            .large
            .map(|name| ring(name, knob.radius, [LARGE_FRONT, FRAME_FRONT], (None, false)));
        let (radius, back) = match large {
            Some(_) => (SMALL, LARGE_FRONT),
            None => (knob.radius, FRAME_FRONT),
        };
        let works = (knob.push, knob.tilts);
        let small = ring(knob.small, radius, [KNOB_FRONT, back], works);
        large.into_iter().chain([small])
    });
    softkeys.chain(keys).chain(modes).chain(knobs).collect()
}

impl Part {
    fn mesh(&self) -> Mesh {
        let mut mesh = Mesh::default();
        let ([x, z], [aside, up]) = (self.middle, self.half);
        match self.motion {
            Motion::Key(_) | Motion::ModeKey(_) => {
                let edge = |x| Edge {
                    x,
                    bottom: z - up,
                    top: z + up,
                };
                mesh.slab([edge(x - aside), edge(x + aside)], self.depth);
            }
            Motion::Knob { .. } => mesh.knob(self.middle, aside, self.depth),
        }
        mesh
    }

    /// What is written on it, as a part of its own for its colour, which moves with it.
    fn written(&self) -> Option<(String, Mesh)> {
        let mut mesh = Mesh::default();
        let ([front, _], [x, z]) = (self.depth, self.middle);
        let mut write = |word, up, height| {
            words::write(&mut mesh, word, [x, z + up], height, front);
        };
        match self.motion {
            Motion::Key(word) => write(word, 0.0, WORD),
            Motion::ModeKey(words) => match words.split_once(' ') {
                Some((above, below)) => {
                    write(above, ABOVE, ABOVE_WORD);
                    write(below, BELOW, MODE_WORD);
                }
                None => write(words, 0.0, MODE_WORD),
            },
            Motion::Knob { .. } => return None,
        }
        Some((format!("{}_word", self.name), mesh))
    }

    /// What the list says of it, of the button that it is when it is pushed, and of those that it is when it is pushed
    /// to the sides. The first of them has no box of its own: a hand reaches it through the knob, which it carries in.
    fn entries(&self, screen: &str) -> Vec<Value> {
        let ([x, z], [aside, up], [front, back]) = (self.middle, self.half, self.depth);
        let path = |part: &str| format!("{PANEL}/{screen}_controls/{part}");
        let word = self.written().map(|(word, _)| path(&word));
        let moving: Vec<String> = [path(&self.name)].into_iter().chain(word).collect();
        let name = |name: &str| format!("{screen}.{name}");
        let into_the_panel = |kind: &str, travel: Value| json!([{ "type": kind, "origin": [x, front, z], "axis": [0, 1, 0], "travel": travel }]);
        let pushed = || into_the_panel("slide", json!({ "out": 0, "in": TRAVEL }));
        let mut entry = json!({
            "id": name(&self.name),
            // Another deck may fly in this aircraft, which has no such control.
            "avionics": true,
            "prims": { "moving": moving },
            "touch": [{
                "centre": [x, f64::midpoint(front, back), z],
                "axes": [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
                "half": [aside, (back - front) / 2.0, up],
            }],
        });
        let (motion, push, tilts) = match self.motion {
            Motion::Key(_) | Motion::ModeKey(_) => (pushed(), None, false),
            // Clockwise, as the crew sees it.
            Motion::Knob { push, tilts } => (
                into_the_panel("turn", json!({ "step": TAU / CLICKS })),
                push,
                tilts,
            ),
        };
        let more = |entry: &mut Value, key: &str, value| {
            if let Some(entry) = entry.as_object_mut() {
                entry.insert(key.to_owned(), value);
            }
        };
        more(&mut entry, "motion", motion);
        let Some(push) = push.map(name) else {
            return vec![entry];
        };
        more(&mut entry, "push", json!(push));
        let button = json!({ "id": push, "avionics": true, "motion": pushed() });
        let sides = SIDES.iter().filter(|_| tilts);
        let sides = sides.map(|side| self.to_a_side(screen, side));
        let buttons: Vec<Value> = [button].into_iter().chain(sides).collect();
        let carriers: Vec<&Value> = buttons.iter().filter_map(|one| one.get("id")).collect();
        more(&mut entry, "carried_by", json!(carriers));
        [entry].into_iter().chain(buttons).collect()
    }

    /// The button that a knob is when it is pushed to this side.
    fn to_a_side(&self, screen: &str, (side, [right, up]): &(&str, [f64; 2])) -> Value {
        let ([x, z], [front, back]) = (self.middle, self.depth);
        let middle = [x + right * TILT, f64::midpoint(front, back), z + up * TILT];
        let [deep, wide] = TILT_HALF;
        let half = |along: f64| if along == 0.0 { wide } else { deep };
        json!({
            "id": format!("{screen}.{}_{side}", self.name),
            "avionics": true,
            "touch": [{
                "centre": middle,
                "axes": [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
                "half": [half(*right), (back - front) / 2.0, half(*up)],
            }],
            "motion": [{
                "type": "slide",
                "origin": [x, front, z],
                "axis": [right, 0, up],
                "travel": { "out": 0, "in": TRAVEL },
            }],
        })
    }
}

/// The words on the bezel itself.
fn beside(display: &Place) -> Mesh {
    let mut mesh = Mesh::default();
    let [x, z] = display.middle;
    for word in &WORDS {
        let [aside, up] = word.at;
        words::write(
            &mut mesh,
            word.text,
            [x + aside, z + up],
            word.height,
            FRAME_FRONT,
        );
    }
    mesh
}

/// The keys and knobs as parts of the model.
pub(super) fn models() -> String {
    displays()
        .map(|display| {
            let name = display.screen.name;
            let parts: String = parts(display)
                .iter()
                .map(|part| {
                    let body = fixed(&part.name, MATERIAL, &part.mesh());
                    let word = part.written();
                    let word = word.map(|(word, mesh)| fixed(&word, words::MATERIAL, &mesh));
                    body + &word.unwrap_or_default()
                })
                .collect();
            let words = fixed("words", words::MATERIAL, &beside(display));
            format!("def Xform \"{name}_controls\"\n{{\n{parts}{words}}}\n")
        })
        .collect()
}

/// The list of the places, as the simulator reads it. The switches stand in it as in `theirs`, the list of the
/// simulator's own aircraft.
pub(crate) fn manifest(theirs: &Value) -> Result<Value, AircraftError> {
    let theirs = theirs.get("controls").and_then(Value::as_array);
    let switch = |id| {
        let mut entries = theirs.into_iter().flatten();
        let entry = entries.find(|entry| entry.get("id").and_then(Value::as_str) == Some(id));
        entry.cloned().ok_or(AircraftError::NoControl { id })
    };
    let switches = SWITCHES.map(switch).into_iter();
    let on_one = |display: &'static Place| {
        let parts = parts(display).into_iter();
        parts.flat_map(|part| part.entries(display.screen.name))
    };
    let ours = displays().flat_map(on_one).map(Ok);
    let controls: Vec<Value> = ours.chain(switches).collect::<Result<_, _>>()?;
    Ok(json!({ "schema_version": 1, "controls": controls }))
}

#[cfg(test)]
mod tests;
