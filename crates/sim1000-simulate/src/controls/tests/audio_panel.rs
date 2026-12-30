// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The audio panel in the cockpit of the simulator.

use avionics_base::readings::{Message, Reading};
use sim_avionics_bay::{LampLight, PanelLamp};
use sim_geo::Geodetic;
use sim1000_avionics::audio_panel::lamps::Lamp;
use sim1000_avionics::radios::{ComSign, Which};

use super::*;
use crate::controls::audio::LAMPS;
use crate::sensed::tests::senses;
use crate::set::MOST_HANDS;

/// How bright and how blue each lamp is that is lit, by its name in the cockpit.
fn lit(set: &dyn InstalledAvionics) -> Vec<(String, LampLight)> {
    let named = Maker::default().lamps(&TAIL);
    let lights = set.lamps();
    assert_eq!(named.len(), lights.len());
    let both = named.iter().map(PanelLamp::id).zip(lights.iter().copied());
    both.filter(|(_, light)| light.brightness > 0.0).collect()
}

fn names(set: &dyn InstalledAvionics) -> Vec<String> {
    lit(set).into_iter().map(|(name, _)| name).collect()
}

const AT_FIRST: [&str; 7] = [
    "audio_panel.mic_com1",
    "audio_panel.hear_com1",
    "audio_panel.intercom_pilot",
    "audio_panel.intercom_copilot",
    "audio_panel.intercom_passengers",
    "audio_panel.speaker",
    "audio_panel.volume",
];

/// Each lamp of the panel has a name, and one that is beside a key has the name of that.
#[test]
fn each_lamp_is_named_once_and_as_its_key() {
    let named = Maker::default().lamps(&TAIL);
    assert_eq!(PanelLamp::first_repeated(&named), None);
    for lamp in Lamp::ALL {
        assert_eq!(LAMPS.iter().filter(|it| it.lamp() == lamp).count(), 1);
    }
    let keys: Vec<_> = super::named().iter().map(PanelControl::id).collect();
    let lamps = named.iter().map(PanelLamp::id);
    let without: Vec<_> = lamps.filter(|id| !keys.contains(id)).collect();
    assert_eq!(
        without,
        [
            "audio_panel.address",
            "audio_panel.volume",
            "audio_panel.squelch_level"
        ]
    );
}

#[test]
fn the_keys_in_the_cockpit_light_their_lamps() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    assert_eq!(lit(&set), [], "before the first step");
    step(&mut set, 20, &[]);
    assert_eq!(names(&set), AT_FIRST);
    step(&mut set, 40, &[("audio_panel.marker", 1.0)]);
    let mut expected = AT_FIRST.map(str::to_owned).to_vec();
    expected.insert(6, "audio_panel.marker".to_owned());
    assert_eq!(names(&set), expected);
    // The key comes back out, and a second push of another one makes its lamp blue.
    let mut millis = 40;
    for value in [0.0, 1.0, 0.0, 1.0] {
        millis += 20;
        step(&mut set, millis, &[("audio_panel.telephone", value)]);
    }
    let telephone = lit(&set)
        .into_iter()
        .find(|(name, _)| name.ends_with("telephone"));
    let (_, light) = telephone.unwrap();
    let [red, green, blue] = light.colour;
    assert!(
        light.brightness == 1.0 && blue > green && green > red,
        "{light:?}"
    );
    // The knob brings the cursor to the copilot. Its lamp is dark in the second half of each second.
    step(&mut set, 1_600, &[("audio_panel.audio_large", 2.0)]);
    assert!(!names(&set).contains(&AT_FIRST[3].to_owned()));
}

/// When a key is pressed and let go the lamp with its name changes and no other one. A key for the microphones takes
/// them away from the other radio, with its receiver.
#[test]
fn each_key_changes_the_lamp_with_its_name() {
    let own = [
        "hear_com1",
        "hear_com2",
        "hear_nav1",
        "hear_nav2",
        "intercom_pilot",
        "intercom_copilot",
        "intercom_passengers",
        "telephone",
        "music1",
        "music2",
        "speaker",
        "marker",
        "marker_sensitivity",
        "squelch",
    ];
    let microphones = vec!["hear_com1", "hear_com2", "mic_com1", "mic_com2"];
    let keys = own.map(|name| (name, vec![name])).into_iter();
    for (key, changed) in keys.chain([("mic_com2", microphones)]) {
        let mut set = Set::switched_on(Rc::default()).with_controls(&told());
        step(&mut set, 20, &[]);
        let before = names(&set);
        let key = format!("audio_panel.{key}");
        step(&mut set, 40, &[(&key, 1.0)]);
        step(&mut set, 60, &[(&key, 0.0)]);
        let after = names(&set);
        let either = before.iter().chain(&after);
        let mut differ: Vec<_> = either
            .filter(|name| before.contains(name) != after.contains(name))
            .filter_map(|name| name.strip_prefix("audio_panel."))
            .collect();
        differ.sort_unstable();
        assert_eq!(differ, changed, "{key}");
    }
}

/// A copy is asked for its lamps before it takes a step of its own.
#[test]
fn a_copy_of_the_set_has_its_lamps() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    step(&mut set, 20, &[("audio_panel.marker", 1.0)]);
    let copy = set.copy();
    assert_eq!(names(copy.as_ref()).len(), AT_FIRST.len() + 1);
    assert_eq!(lit(copy.as_ref()), lit(&set));
}

/// The yoke that the simulator tells of is that of the pilot. With a radio for each of the two that is the first one. No
/// radio of the simulator says that it transmits, and yet the box of that one has the sign for it.
#[test]
fn the_key_for_talking_is_that_of_the_pilot() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    let both = ["audio_panel.mic_com1", "audio_panel.mic_com2"].map(|name| (name, 1.0));
    step(&mut set, 20, &[]);
    step(&mut set, 40, &both);
    set.hold_talk_key(true);
    step(&mut set, 60, &both);
    let panel = set.deck().audio_panel();
    assert_eq!(panel.talks_on(), [true, true]);
    let transmits = [Which::First, Which::Second].map(|which| panel.transmits(which));
    assert_eq!(transmits, [true, false]);
    let coms = shown(&set).com_radios;
    let signs = [coms.first, coms.second].map(|com| com.sign);
    assert_eq!(signs, [Some(ComSign::Transmitting), None]);
}

/// The simulator tells of the key for talking whenever it likes, and the deck hears of it once in a step.
#[test]
fn the_key_for_talking_makes_the_lamp_of_the_radio_flash() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    step(&mut set, 20, &[]);
    let flashes = |set: &mut Set, from: u64| {
        let steps = (1..=50).map(|nth| from + 20 * nth);
        let lit = steps.map(|millis| {
            step(set, millis, &[]);
            names(set).contains(&AT_FIRST[0].to_owned())
        });
        lit.filter(|lit| *lit).count()
    };
    for _ in 0..1_000 {
        set.hold_talk_key(true);
    }
    assert_eq!(set.waiting().len(), 1);
    assert_eq!(flashes(&mut set, 20), 25);
    set.hold_talk_key(true);
    assert_eq!(flashes(&mut set, 1_020), 25);
    set.hold_talk_key(false);
    assert_eq!(flashes(&mut set, 2_020), 50);
    // Held and let go in one step it is not held afterwards.
    set.hold_talk_key(true);
    set.hold_talk_key(false);
    assert_eq!(flashes(&mut set, 3_020), 50);
}

/// However much there was to do in one step, a key is not held for ever.
#[test]
fn there_is_room_left_to_let_the_key_for_talking_go() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    step(&mut set, 20, &[]);
    set.hold_talk_key(true);
    step(&mut set, 40, &[]);
    assert!(set.deck().audio_panel().transmits(Which::First));
    for _ in 0..MOST_HANDS {
        set.work(Act::SmallAltitude(1));
    }
    set.hold_talk_key(false);
    step(&mut set, 60, &[]);
    assert!(!set.deck().audio_panel().transmits(Which::First));
}

/// An outer marker, and degrees of latitude that are about 330 metres.
const MARKER: [f64; 2] = [39.581_21, -75.613_89];
const BESIDE: f64 = 0.002_97;

/// [2: CNS-096]
#[test]
fn the_key_for_the_sensitivity_lets_the_receiver_hear_a_marker_from_farther() {
    let mut set = Set::switched_on(Rc::default()).with_controls(&told());
    let hears = |set: &Set, away: f64| {
        let [lat, lon] = MARKER;
        let place = Geodetic::from_degrees(lat + away, lon, 467.0);
        let sensed = senses(set, 1_000, place);
        let [markers] = sensed.readings().markers else {
            panic!("one is fitted");
        };
        let markers = markers.read_at(Message::at(markers));
        Reading::known(markers.outer)
    };
    let mut millis = 0;
    for (value, is_heard) in [(0.0, false), (1.0, true), (0.0, true), (1.0, false)] {
        millis += 20;
        step(
            &mut set,
            millis,
            &[("audio_panel.marker_sensitivity", value)],
        );
        assert_eq!(hears(&set, 0.0), Some(true));
        assert_eq!(hears(&set, BESIDE), Some(is_heard), "{millis}");
    }
}
