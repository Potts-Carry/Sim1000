// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

/// A name that stands here twice would mean only its first line, and a movement with two names is only right where
/// the sources differ.
#[test]
fn every_name_stands_for_one_movement() {
    let mut twice = Vec::new();
    for (place, one) in NAMES.iter().enumerate() {
        for other in &NAMES[..place] {
            assert_ne!(one.name, other.name);
            if (one.control, one.does) == (other.control, other.does) {
                twice.push([other.name, one.name]);
            }
        }
    }
    assert_eq!(twice, [["BTN_ALT_SEL", "BTN_ALT_SYNC"]]);
}

/// A ring that turns only one way was forgotten in the list.
#[test]
fn every_ring_turns_both_ways_and_no_key_turns() {
    for one in NAMES {
        let base = one
            .name
            .strip_suffix("_UP")
            .or(one.name.strip_suffix("_DN"));
        match one.does {
            Does::Turn(clicks) => {
                assert_eq!(clicks, if one.name.ends_with("_UP") { 1 } else { -1 });
                let ways = NAMES
                    .iter()
                    .filter(|it| it.control == one.control && it.name.starts_with(base.unwrap()));
                assert_eq!(ways.count(), 2, "{}", one.name);
                assert!(one.name.starts_with("ENC_"));
            }
            Does::Press | Does::Tilt(_) => assert!(one.name.starts_with("BTN_")),
        }
    }
    let keys = (1..=12).map(Control::Softkey);
    for key in keys {
        assert!(NAMES.iter().any(|it| it.control == key));
    }
}

fn of(name: &str) -> (Control, Does) {
    let named = NAMES.iter().find(|it| it.name == name).unwrap();
    (named.control, named.does)
}

/// Each name says in words which key it is. Two that were exchanged in the list would work, and work the wrong one.
#[test]
fn a_name_is_the_key_that_it_says() {
    for (word, key) in [
        ("NAV_FF", Key::NavTransfer),
        ("COM_FF", Key::ComTransfer),
        ("NAV_VOL", Key::NavVolume),
        ("COM_VOL", Key::ComVolume),
        ("HDG_SYNC", Key::Heading),
        ("PAN_SYNC", Key::Stick),
        ("DIRECT", Key::DirectTo),
        ("MENU", Key::Menu),
        ("FPL", Key::FlightPlan),
        ("PROC", Key::Procedures),
        ("CLR", Key::Clear),
        ("ENT", Key::Enter),
        ("AP", Key::Autopilot),
        ("FD", Key::Director),
        ("HDG", Key::HeadingMode),
        ("ALT", Key::AltitudeMode),
        ("NAV", Key::NavMode),
        ("VNAV", Key::VerticalNavMode),
        ("APR", Key::ApproachMode),
        ("BC", Key::BackCourseMode),
        ("VS", Key::VerticalSpeedMode),
        ("FLC", Key::AirspeedMode),
        ("NOSE_UP", Key::NoseUp),
        ("NOSE_DN", Key::NoseDown),
        ("MIC1", Key::MicCom1),
        ("MIC2", Key::MicCom2),
        ("COM1", Key::HearCom1),
        ("COM2", Key::HearCom2),
        ("NAV1", Key::HearNav1),
        ("NAV2", Key::HearNav2),
        ("DME", Key::HearDme),
        ("ADF", Key::HearAdf),
        ("MKR", Key::Marker),
        ("REVERSION", Key::Backup),
    ] {
        let name = format!("BTN_{word}");
        assert_eq!(of(&name), (Control::Key(key), Does::Press), "{name}");
    }
    for number in 1..=12 {
        let name = format!("BTN_SOFT_{number}");
        assert_eq!(of(&name), (Control::Softkey(number), Does::Press), "{name}");
    }
}

/// And which knob, which of its rings, and to which side the stick is pushed.
#[test]
fn a_name_is_the_knob_that_it_says() {
    for (word, side) in [
        ("UP", Direction::Up),
        ("DN", Direction::Down),
        ("LEFT", Direction::Left),
        ("RIGHT", Direction::Right),
    ] {
        let name = format!("BTN_PAN_{word}");
        assert_eq!(of(&name), (Control::Key(Key::Stick), Does::Tilt(side)));
    }
    for (word, pushed, knob, ring) in [
        ("NAV_OUTER", None, TwoRings::Nav, Ring::Large),
        ("NAV_INNER", Some("NAV_TOG"), TwoRings::Nav, Ring::Small),
        ("COM_OUTER", None, TwoRings::Com, Ring::Large),
        ("COM_INNER", Some("COM_TOG"), TwoRings::Com, Ring::Small),
        ("FMS_OUTER", None, TwoRings::Pages, Ring::Large),
        ("FMS_INNER", Some("FMS"), TwoRings::Pages, Ring::Small),
        ("ALT_OUTER", None, TwoRings::Altitude, Ring::Large),
        (
            "ALT_INNER",
            Some("ALT_SEL"),
            TwoRings::Altitude,
            Ring::Small,
        ),
        ("BARO", None, TwoRings::SettingAndCourse, Ring::Large),
        (
            "CRS",
            Some("CRS_SYNC"),
            TwoRings::SettingAndCourse,
            Ring::Small,
        ),
    ] {
        let knob = Control::Knob(knob, ring);
        let turned = of(&format!("ENC_{word}_UP"));
        assert_eq!(turned, (knob, Does::Turn(1)), "{word}");
        if let Some(pushed) = pushed {
            assert_eq!(of(&format!("BTN_{pushed}")), (knob, Does::Press), "{word}");
        }
    }
    for (word, key) in [
        ("NAV_VOL", Key::NavVolume),
        ("COM_VOL", Key::ComVolume),
        ("HDG", Key::Heading),
        ("RANGE", Key::Stick),
    ] {
        let turned = of(&format!("ENC_{word}_UP"));
        assert_eq!(turned, (Control::Key(key), Does::Turn(1)), "{word}");
    }
}
