// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod audio_panel;
mod places;

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use cockpit_link::{Hand, Movement};
use sim_avionics_bay::{
    AvionicsMaker, Ground, InstalledAvionics, PanelControl, PanelControlKind, PowerOn, Signal, Tail,
};
use sim1000_avionics::autopilot::AutopilotKey;
use sim1000_avionics::controls::{Move, Needs, controls};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::sensed::step_with_signals;
use crate::sensed::tests::shown;
use crate::{Maker, Set};

const TAIL: Tail<'static> = Tail {
    aircraft: sim1000_aircraft::ID,
    livery: "plain",
    registration: "",
};

fn named() -> Vec<PanelControl> {
    Maker::default().controls(&TAIL)
}

/// What is on the bezel and does nothing on this deck yet. One that begins to do something leaves here.
const IDLE: [&str; 1] = ["stick_push"];

/// Every key and knob that does something on a display or on the audio panel is offered to the cockpit, and of the
/// others only those that the bezel has. Those of the yoke are the last.
#[test]
fn the_cockpit_has_what_does_something_and_what_is_idle_on_the_bezel() {
    let ids: Vec<String> = named().iter().map(PanelControl::id).collect();
    let found: BTreeSet<String> = ids.iter().cloned().collect();
    assert_eq!(found.len(), ids.len(), "a name stands twice");
    let mut expected = BTreeSet::new();
    for (place, unit) in [
        (Place::LEFT, FLIGHT),
        (Place::RIGHT, MULTI_FUNCTION),
        (Place::AUDIO, audio::AUDIO),
    ] {
        for (number, way) in (0..=255).flat_map(|number| [(number, Press), (number, Turn)]) {
            let control = Control::of(number);
            // A press of the large ring is one of the small, and there are twelve softkeys.
            let is_built = match control {
                Control::Knob(_, Ring::Large) => way == Turn,
                Control::Softkey(slot) => SLOTS.contains(&slot),
                _ => true,
            };
            let movement = if way == Turn {
                Movement::Turn(1)
            } else {
                Movement::Press
            };
            let moved = Hand {
                place,
                control,
                movement,
            };
            if is_built && sim1000_cockpit::hand(&moved).is_some() {
                expected.insert(format!("{unit}.{}", Part { control, way }));
            }
        }
    }
    for (unit, idle) in [FLIGHT, MULTI_FUNCTION]
        .into_iter()
        .flat_map(|unit| IDLE.map(|idle| (unit, idle)))
    {
        let id = format!("{unit}.{idle}");
        assert!(expected.insert(id), "{idle} does something");
    }
    let yoke = ["disconnect", "trim_up", "trim_down", "go_around"];
    expected.extend(yoke.map(|name| format!("yoke.{name}")));
    assert_eq!(found, expected);
}

/// The keyboard of the simulator finds the softkeys of both displays, and each knob once.
#[test]
fn the_keyboard_finds_the_softkeys_and_what_else_it_works_on_the_flight_display() {
    let named = named();
    let used: Vec<_> = named
        .iter()
        .filter_map(|it| Some((it.id(), it.used_as?, it.kind)))
        .collect();
    let mut expected = Vec::new();
    for unit in [FLIGHT, MULTI_FUNCTION] {
        for slot in 1..=12 {
            let id = format!("{unit}.softkey_{slot}");
            expected.push((id, PanelUse::Softkey(slot), PanelControlKind::Key));
        }
        if unit == FLIGHT {
            for (name, used_as, kind) in [
                ("heading", PanelUse::Heading, PanelControlKind::Knob),
                ("heading_push", PanelUse::HeadingSync, PanelControlKind::Key),
                ("autopilot", PanelUse::Autopilot, PanelControlKind::Key),
                ("heading_mode", PanelUse::HeadingMode, PanelControlKind::Key),
                (
                    "altitude_mode",
                    PanelUse::AltitudeMode,
                    PanelControlKind::Key,
                ),
                ("nav_mode", PanelUse::NavigationMode, PanelControlKind::Key),
                (
                    "approach_mode",
                    PanelUse::ApproachMode,
                    PanelControlKind::Key,
                ),
                (
                    "vertical_speed_mode",
                    PanelUse::VerticalSpeedMode,
                    PanelControlKind::Key,
                ),
                (
                    "airspeed_mode",
                    PanelUse::AirspeedMode,
                    PanelControlKind::Key,
                ),
                (
                    "setting_and_course_large",
                    PanelUse::Baro,
                    PanelControlKind::Knob,
                ),
            ] {
                expected.push((format!("{unit}.{name}"), used_as, kind));
            }
        }
    }
    for (name, used_as) in [
        ("disconnect", PanelUse::Disconnect),
        ("go_around", PanelUse::GoAround),
    ] {
        expected.push((format!("yoke.{name}"), used_as, PanelControlKind::Key));
    }
    assert_eq!(used, expected);
}

/// What the cockpit tells: a voltage of the aircraft, and then the controls.
fn told() -> Vec<Signal> {
    let own = Signal::quantity("elec.bus.main.voltage", "V");
    let controls = named();
    let controls = controls.iter().map(PanelControl::signal);
    [own].into_iter().chain(controls).collect()
}

/// Steps `set` at `millis` with these controls moved from rest, each by its name in the cockpit.
fn step(set: &mut dyn InstalledAvionics, millis: u64, moved: &[(&str, f64)]) {
    let named = named();
    let stands = |control: &PanelControl| {
        let moved = moved.iter().find(|(id, _)| *id == control.id());
        Some(moved.map_or(0.0, |(_, value)| *value))
    };
    for (id, _) in moved {
        assert!(named.iter().any(|it| it.id() == *id), "{id}");
    }
    let values: Vec<Option<f64>> = [Some(28.0)]
        .into_iter()
        .chain(named.iter().map(stands))
        .collect();
    step_with_signals(set, millis, &values);
}

#[test]
fn a_hand_in_the_cockpit_works_the_deck_once() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    step(&mut set, 20, &[("flight_display.heading", -3.0)]);
    assert_eq!(
        shown(&set).selected_heading,
        Some(357),
        "before the first step"
    );
    step(&mut set, 40, &[("flight_display.heading", -3.0)]);
    assert_eq!(shown(&set).selected_heading, Some(357));
    // The knob of the other display turns the same heading.
    let both = [
        ("flight_display.heading", -3.0),
        ("multi_function_display.heading", 2.0),
    ];
    step(&mut set, 60, &both);
    assert_eq!(shown(&set).selected_heading, Some(359));
}

/// A flight that is taken back goes on from how the controls stood then.
#[test]
fn a_copy_of_the_set_takes_its_controls_along() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    let turned = |clicks| [("flight_display.heading", clicks)];
    step(&mut set, 20, &turned(-1.0));
    let mut back = set.copy();
    step(&mut set, 40, &turned(-5.0));
    step(back.as_mut(), 40, &turned(-2.0));
    let back: &dyn std::any::Any = back.as_ref();
    let back: &Set = back.downcast_ref().unwrap();
    assert_eq!(shown(&set).selected_heading, Some(355));
    assert_eq!(shown(back).selected_heading, Some(358));
}

/// The screens go by the dimmer behind which the lights of the radios are, also in a copy of the set, and in an aircraft
/// that tells of none they are as light as they can be.
///
/// [2: SYS-377]
#[test]
fn the_dimmer_of_the_aircraft_dims_the_screens() {
    let lines = ["radio", "panel"].map(|of| format!("elec.lighting.{of}.voltage"));
    let lines = lines.map(|name| Signal::quantity(&name, "V"));
    let controls = told();
    let light = |set: &Set| shown(set).settings.intensity.light();
    for (told_lines, wants) in [(&lines[..], 0.5), (&lines[1..], 1.0), (&[], 1.0)] {
        let told: Vec<_> = controls.iter().chain(told_lines).cloned().collect();
        let mut set = Set::switched_on(Rc::default()).with_controls(&told);
        let mut values = vec![Some(0.0); controls.len()];
        values.extend([14.0, 7.0].map(Some).into_iter().skip(2 - told_lines.len()));
        step_with_signals(&mut set, 20, &values);
        assert_eq!(light(&set), wants);
        let copy = set.copy();
        let copy: &dyn std::any::Any = copy.as_ref();
        assert_eq!(light(copy.downcast_ref().unwrap()), wants);
    }
}

/// The maker hands the signals on to the set.
#[test]
fn a_set_that_the_maker_switches_on_reads_the_cockpit() {
    let power = PowerOn {
        on_for_s: 0.0,
        ground: Ground::new(|_| None),
        signals: told().into(),
        takes: Arc::default(),
    };
    let mut set = Maker::default().switch_on(&TAIL, power);
    step(set.as_mut(), 20, &[("flight_display.heading", 4.0)]);
    let set: &dyn std::any::Any = set.as_ref();
    let set: &Set = set.downcast_ref().unwrap();
    assert_eq!(shown(set).selected_heading, Some(4));
}

/// Without its controls in the cockpit the deck flies, and the keys of the keyboard still reach it.
#[test]
fn a_cockpit_without_the_controls_moves_nothing() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&[]);
    step(&mut set, 20, &[("flight_display.heading", 4.0)]);
    assert_eq!(shown(&set).selected_heading, Some(360));
    set.press(sim_avionics_bay::PanelKey::HeadingRight);
    step(&mut set, 40, &[]);
    assert_eq!(shown(&set).selected_heading, Some(1));
}

#[test]
fn a_softkey_belongs_to_its_own_display() {
    for (unit, on) in [
        (FLIGHT, Display::Flight),
        (MULTI_FUNCTION, Display::MultiFunction),
    ] {
        let mut set = Set::switched_on(Rc::default()).with_controls(&told());
        let id = format!("{unit}.softkey_8");
        let values: Vec<Option<f64>> = [Some(28.0)]
            .into_iter()
            .chain(named().iter().map(|it| Some(f64::from(it.id() == id))))
            .collect();
        set.take_hands(&values);
        let act = Act::Softkey(8);
        assert_eq!(set.waiting(), [sim1000_avionics::deck::Hand { on, act }]);
    }
}

/// The keys for the autopilot by the names that they have in the table of the bezel, in the order of their numbers
/// there: from the left column down to the right one.
pub(super) const AUTOPILOT: [(&str, AutopilotKey); 12] = [
    ("AP key", AutopilotKey::Autopilot),
    ("HDG key", AutopilotKey::Heading),
    ("NAV key", AutopilotKey::Navigation),
    ("APR key", AutopilotKey::Approach),
    ("VS key", AutopilotKey::VerticalSpeed),
    ("FLC key", AutopilotKey::LevelChange),
    ("FD key", AutopilotKey::Director),
    ("ALT key", AutopilotKey::Altitude),
    ("VNV key", AutopilotKey::VerticalNavigation),
    ("BC key", AutopilotKey::BackCourse),
    ("NOSE UP key", AutopilotKey::NoseUp),
    ("NOSE DN key", AutopilotKey::NoseDown),
];

/// The control on this display that a person calls by this name.
pub(super) fn called(unit: &str, name: &str) -> String {
    let named = named().into_iter();
    let ids = named.filter(|it| it.label == name).map(|it| it.id());
    let mut ids = ids.filter(|id| id.starts_with(unit));
    let id = ids.next().unwrap();
    assert_eq!(ids.next(), None, "{name}");
    id
}

/// What the crew reads on the key is what the deck hears.
#[test]
fn each_key_for_the_autopilot_does_what_is_written_on_it() {
    let table = controls().unwrap().map(Result::unwrap);
    let keys = table.filter(|it| it.needs != Needs::Nothing && it.how == Move::Press);
    let names: Vec<&str> = keys.map(|it| it.name).collect();
    assert_eq!(names, AUTOPILOT.map(|(name, _)| name));
    for (unit, on) in [
        (FLIGHT, Display::Flight),
        (MULTI_FUNCTION, Display::MultiFunction),
    ] {
        for (name, key) in AUTOPILOT {
            let mut set = Set::switched_on(Rc::default()).with_controls(&told());
            let id = called(unit, name);
            let values: Vec<Option<f64>> = [Some(28.0)]
                .into_iter()
                .chain(named().iter().map(|it| Some(f64::from(it.id() == id))))
                .collect();
            set.take_hands(&values);
            let act = Act::Autopilot(key);
            let hand = sim1000_avionics::deck::Hand { on, act };
            assert_eq!(set.waiting(), [hand], "{unit}: {name}");
        }
    }
}

/// A hand on what is idle moves it, and the deck does nothing.
#[test]
fn an_idle_key_asks_nothing_of_the_deck() {
    for idle in IDLE {
        let mut set = Set::switched_on(Rc::default()).with_controls(&told());
        let id = format!("{FLIGHT}.{idle}");
        let values: Vec<Option<f64>> = [Some(28.0)]
            .into_iter()
            .chain(named().iter().map(|it| Some(f64::from(it.id() == id))))
            .collect();
        assert_eq!(
            values.iter().filter(|value| **value == Some(1.0)).count(),
            1
        );
        set.take_hands(&values);
        assert!(set.waiting().is_empty(), "{idle}");
    }
}

/// Moving every control in the cockpit at once keeps every active control's hand.
#[test]
fn all_controls_moved_at_once_fit_without_dropping() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    set.take_hands(&vec![Some(1.0); told().len()]);
    assert!(named().len() > 64);
    // The autopilot hears those of the yoke by themselves.
    let yoke = named()
        .iter()
        .filter(|it| it.id().starts_with("yoke."))
        .count();
    assert_eq!(yoke, 4);
    assert_eq!(set.waiting().len(), named().len() - 2 * IDLE.len() - yoke);
}
