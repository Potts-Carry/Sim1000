// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The aircraft of this deck has a place for each key and knob that the deck names, and besides them only
//! for the switches of the aircraft itself, as the simulator finds them.

use glam::DVec3;
use sim_aircraft_systems::conventional::SwitchPanel;
use sim_aircraft_systems::{
    Cockpit, Control, ControlId, ControlKind, Detent, Panel, Positions, Travel,
};
use sim_avionics_bay::{PanelControl, PanelControlKind};
use sim_cockpit_3d::{CONTROLS_ASSET_PATH, CockpitScene, HitTarget, PoseBuffer, Ray};
use sim_core::{CockpitControls, ControlWork, CrewAction};
use sim_pack::LoadedSyspack;
use sim1000_aircraft::Aircraft;

use super::{AUTOPILOT, FLIGHT, MULTI_FUNCTION, audio, called, named};

/// The list of the places in the package, as text.
fn list() -> String {
    let package = Aircraft::of_the_simulator().unwrap().source();
    let package = LoadedSyspack::load(&package).unwrap();
    let bytes = package.asset(CONTROLS_ASSET_PATH).unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The switches of the electric system, which the simulator fits in an aircraft where it models that.
const SWITCHES: [&str; 3] = ["elec.battery", "elec.alternator", "elec.avionics"];
/// The dimmers of the lights on the panel, which come with them.
const DIMMERS: [&str; 2] = ["elec.lighting.radio", "elec.lighting.panel"];

/// A control as the simulator has it for avionics: a key is out or in, a knob has no end.
fn fitted(named: &PanelControl) -> Control {
    let detent = |name: &str, springs_back| Detent {
        name: name.to_owned(),
        springs_back,
    };
    let (kind, travel) = match named.kind {
        PanelControlKind::Key => {
            let places = vec![detent("out", false), detent("in", true)];
            (ControlKind::Button, Travel::Detents { places, rest: 0 })
        }
        PanelControlKind::Knob => (ControlKind::Knob, Travel::Endless),
    };
    Control {
        id: named.id(),
        label: named.label.clone(),
        kind,
        travel,
        guard: None,
        lamps: Vec::new(),
        role: None,
        source: String::new(),
    }
}

fn cockpit() -> Cockpit {
    let panel = Panel {
        id: "deck".to_owned(),
        controls: named().iter().map(fitted).collect(),
        ..Panel::default()
    };
    Cockpit {
        panels: vec![panel],
    }
}

struct Bench {
    cockpit: Cockpit,
    scene: CockpitScene,
}

impl Bench {
    fn new() -> Self {
        Self::of(cockpit())
    }

    fn of(cockpit: Cockpit) -> Self {
        let scene = CockpitScene::from_json(&list(), &cockpit).unwrap();
        Self { cockpit, scene }
    }

    fn id(&self, name: &str) -> ControlId {
        self.cockpit.find(name).unwrap()
    }

    fn poses(&self, positions: &Positions) -> PoseBuffer {
        let mut poses = PoseBuffer::default();
        // None of the keys and knobs stands on the column or the wheel.
        let at_rest = CockpitControls::default();
        self.scene.evaluate(positions, &at_rest, &mut poses);
        poses
    }

    /// Where the point `at` of the part of `name` is after `work` on the control `worked`.
    fn moved(&self, name: &str, at: DVec3, worked: &str, work: ControlWork) -> DVec3 {
        let mut positions = self.cockpit.at_rest();
        let id = self.id(worked);
        let action = CrewAction::WorkControl {
            panel_id: id.panel,
            control_id: id.control,
            work,
        };
        self.cockpit.carry_out(&mut positions, &action).unwrap();
        let poses = self.poses(&positions);
        let end = match name {
            "elec.battery" => "/MasterBattery".to_owned(),
            "elec.alternator" => "/MasterAlternator".to_owned(),
            "elec.avionics" => "/AvionicsSwitch".to_owned(),
            "elec.lighting.radio" => "/RadioDimmer".to_owned(),
            "elec.lighting.panel" => "/PanelDimmer".to_owned(),
            _ => {
                let (screen, part) = name.split_once('.').unwrap();
                format!("/{screen}_controls/{part}")
            }
        };
        let mut poses = self.scene.prim_poses(&poses);
        let (_, pose) = poses.find(|(path, _)| path.ends_with(&end)).unwrap();
        pose.transform_point3(at)
    }
}

/// The middle of the box where a hand finds `name`, if it has one of its own.
fn touched(list: &serde_json::Value, name: &str) -> Option<DVec3> {
    let mut entries = list["controls"].as_array().unwrap().iter();
    let entry = entries.find(|entry| entry["id"] == name).unwrap();
    let middle = entry["touch"][0]["centre"].as_array()?;
    let [x, y, z] = [0, 1, 2].map(|axis| middle[axis].as_f64().unwrap());
    Some(DVec3::new(x, y, z))
}

/// The model of the aircraft has no audio panel yet, and none of the buttons of the yoke.
fn is_on_a_display(id: &str) -> bool {
    !id.starts_with(audio::AUDIO) && !id.starts_with("yoke.")
}

#[test]
fn every_control_of_the_deck_has_a_place_and_no_place_is_without_one() {
    let bench = Bench::new();
    let names = named().iter().map(PanelControl::id).collect::<Vec<_>>();
    let (names, missing): (Vec<_>, Vec<_>) =
        names.into_iter().partition(|name| is_on_a_display(name));
    assert_eq!((names.len(), missing.len()), (116, 23 + 4));
    for name in &missing {
        assert!(!bench.scene.reaches(bench.id(name)), "{name} has a place");
    }
    for name in &names {
        assert!(bench.scene.reaches(bench.id(name)), "{name} has no place");
        assert!(bench.scene.contains_control(bench.id(name)), "{name}");
    }
    // The simulator models no electric system in this aircraft.
    let left_out: Vec<_> = SWITCHES.into_iter().chain(DIMMERS).collect();
    assert_eq!(bench.scene.left_out(), left_out);
    assert_eq!(bench.scene.control_count(), names.len());
}

/// Once the simulator fits them, a hand finds each switch and tips it, and turns each dimmer clockwise for more light.
#[test]
fn the_switches_of_the_aircraft_have_a_place_when_they_are_fitted() {
    let mut cockpit = cockpit();
    let own = SwitchPanel::new().cockpit().panels.clone();
    cockpit.panels.splice(0..0, own);
    let bench = Bench::of(cockpit);
    assert!(bench.scene.left_out().is_empty());
    let list = serde_json::from_str(&list()).unwrap();
    let positions = bench.cockpit.at_rest();
    let poses = bench.poses(&positions);
    for name in SWITCHES {
        let at = touched(&list, name).unwrap();
        let ray = Ray {
            origin: DVec3::new(at.x, -0.2, at.z),
            direction: DVec3::Y,
        };
        let hit = bench.scene.pick(ray, &positions, &poses).unwrap();
        assert_eq!(hit.control, bench.id(name), "{name}");
        // Its upper end, which goes in when it is switched on.
        let end = at + 0.015 * DVec3::Z;
        let [off, on] = [0, 1].map(|to| bench.moved(name, end, name, ControlWork::ToDetent(to)));
        assert!(on.y - off.y > 0.001, "{name}: {off} {on}");
    }
    // The dimmer of the avionics is the end of the knob, and stands before the middle of the other one.
    for (name, aside) in DIMMERS.into_iter().zip([0.0, 0.01]) {
        let at = touched(&list, name).unwrap();
        let ray = Ray {
            origin: DVec3::new(at.x + aside, -0.2, at.z),
            direction: DVec3::Y,
        };
        let hit = bench.scene.pick(ray, &positions, &poses).unwrap();
        assert_eq!(hit.control, bench.id(name), "{name}");
        let top = at + 0.005 * DVec3::Z;
        let [off, third] =
            [0.0, 100.0 / 3.0].map(|to| bench.moved(name, top, name, ControlWork::To(to)));
        assert!(third.x - off.x > 0.004, "{name}: {off} {third}");
    }
}

/// The crew looks straight ahead at each key and knob, and finds that and no other.
#[test]
fn a_hand_finds_each_control_where_it_is() {
    let bench = Bench::new();
    let list = serde_json::from_str(&list()).unwrap();
    let positions = bench.cockpit.at_rest();
    let poses = bench.poses(&positions);
    let mut found = 0;
    let names = named().into_iter().map(|named| named.id());
    for name in names.filter(|name| is_on_a_display(name)) {
        let Some(mut at) = touched(&list, &name) else {
            continue;
        };
        if name.ends_with("_large") {
            // The small ring stands before the middle of the large one.
            at.x += 0.0075;
        }
        let ray = Ray {
            origin: DVec3::new(at.x, -0.2, at.z),
            direction: DVec3::Y,
        };
        let hit = bench.scene.pick(ray, &positions, &poses).unwrap();
        assert_eq!(
            (hit.control, hit.target),
            (bench.id(&name), HitTarget::Control)
        );
        found += 1;
    }
    assert_eq!(found, 2 * (12 + 20 + 14 + 4));
}

#[test]
fn a_click_turns_a_knob_clockwise_and_a_push_takes_it_in() {
    let bench = Bench::new();
    let list = serde_json::from_str(&list()).unwrap();
    for (knob, push) in [
        ("flight_display.heading", "flight_display.heading_push"),
        (
            "multi_function_display.pages_small",
            "multi_function_display.pages_push",
        ),
    ] {
        let middle = touched(&list, knob).unwrap();
        let above = middle + 0.005 * DVec3::Z;
        // The highest point goes to the right and down, for the crew that looks ahead.
        let turned = bench.moved(knob, above, knob, ControlWork::Turn(1)) - above;
        assert!(
            turned.x > 0.001 && turned.z < 0.0 && turned.y.abs() < 1e-9,
            "{turned}"
        );
        let around = bench.moved(knob, above, knob, ControlWork::Turn(24));
        assert!(around.abs_diff_eq(above, 1e-9));
        let pushed = bench.moved(knob, above, push, ControlWork::ToDetent(1)) - above;
        assert!(pushed.abs_diff_eq(0.0015 * DVec3::Y, 1e-9), "{pushed}");
    }
    let key = "flight_display.softkey_1";
    let at = touched(&list, key).unwrap();
    let pressed = bench.moved(key, at, key, ControlWork::ToDetent(1)) - at;
    assert!(pressed.abs_diff_eq(0.0015 * DVec3::Y, 1e-9), "{pressed}");
    let large = "flight_display.nav_large";
    let at = touched(&list, large).unwrap();
    // Only the small ring goes in.
    assert_eq!(
        bench.moved(
            large,
            at,
            "flight_display.nav_push",
            ControlWork::ToDetent(1)
        ),
        at
    );
}

/// The arrows beside the range knob push it to their side.
#[test]
fn an_arrow_pushes_the_joystick_to_its_side() {
    let bench = Bench::new();
    let list = serde_json::from_str(&list()).unwrap();
    for unit in [FLIGHT, MULTI_FUNCTION] {
        let knob = format!("{unit}.stick");
        let middle = touched(&list, &knob).unwrap();
        for (name, side) in [
            ("up", DVec3::Z),
            ("down", -DVec3::Z),
            ("left", -DVec3::X),
            ("right", DVec3::X),
        ] {
            let push = format!("{knob}_{name}");
            let arrow = touched(&list, &push).unwrap() - middle;
            assert!(arrow.normalize().abs_diff_eq(side, 1e-9), "{push} {arrow}");
            let pushed = bench.moved(&knob, middle, &push, ControlWork::ToDetent(1)) - middle;
            assert!(pushed.abs_diff_eq(0.0015 * side, 1e-9), "{push} {pushed}");
        }
    }
}

/// The softkeys are counted from the left, and the flight display is the left one.
#[test]
fn the_controls_stand_in_their_order() {
    let list = serde_json::from_str(&list()).unwrap();
    let across = |unit: &str, name: &str| touched(&list, &format!("{unit}.{name}")).unwrap().x;
    let softkeys = ["flight_display", "multi_function_display"]
        .into_iter()
        .flat_map(|unit| (1..=12).map(move |number| (unit, format!("softkey_{number}"))));
    let places: Vec<f64> = softkeys.map(|(unit, name)| across(unit, &name)).collect();
    assert!(places.is_sorted_by(|left, right| left < right));
}

/// Two columns of six keys, the left one with that for the autopilot itself at the top.
#[test]
fn the_keys_for_the_autopilot_stand_in_their_two_columns() {
    let list = serde_json::from_str(&list()).unwrap();
    for unit in [FLIGHT, MULTI_FUNCTION] {
        let at = AUTOPILOT.map(|(name, _)| touched(&list, &called(unit, name)).unwrap());
        let (left, right) = at.split_at(6);
        for column in [left, right] {
            assert!(
                column.is_sorted_by(|upper, lower| upper.z > lower.z),
                "{column:?}"
            );
        }
        for (left, right) in left.iter().zip(right) {
            assert!(left.x < right.x, "{left} {right}");
            assert!((left.z - right.z).abs() < 0.001, "{left} {right}");
        }
    }
}
