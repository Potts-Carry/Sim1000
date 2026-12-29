// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use super::*;
use crate::arguments::USAGE;

/// What the help calls each thing that can be written to X-Plane.
fn in_words(path: &str) -> &'static str {
    let field = path.strip_prefix("sim/cockpit2/radios/actuators/");
    match field {
        Some("transponder_code") => "its code",
        Some("transponder_mode") => "its mode",
        Some(field) if field.contains("frequency_hz") => "the frequencies",
        Some(field) if field.starts_with("audio_volume") => "the volume",
        Some(field) if field.starts_with("audio_selection") => "the letters",
        _ if path == "sim/transponder/transponder_ident" => "identify the aircraft",
        _ => panic!("the help does not say that {path} is written"),
    }
}

/// The transponder by its softkeys, which lie in a level of their own, and then every knob and key.
fn hands() -> Vec<Act> {
    let turned = [
        Act::AltimeterSetting(1),
        Act::SelectedCourse(1),
        Act::SelectedHeading(1),
        Act::LargeAltitude(1),
        Act::SmallAltitude(1),
        Act::LargeFms(1),
        Act::SmallFms(1),
    ];
    let pressed = [
        Act::PushCourse,
        Act::PushHeading,
        Act::PushFms,
        Act::Enter,
        Act::Menu,
        Act::Clear,
        Act::ClearReleased,
    ];
    let radios = [Kind::Com, Kind::Nav].into_iter().flat_map(|kind| {
        [
            tuning::Hand::Large(kind, 1),
            tuning::Hand::Small(kind, 1),
            tuning::Hand::Push(kind),
            tuning::Hand::Press(kind),
            tuning::Hand::Release(kind),
            tuning::Hand::Volume(kind, 1),
            tuning::Hand::PushVolume(kind),
        ]
    });
    let softkeys = [8, 3, 5, 7, 9].into_iter().chain(1..=12);
    softkeys
        .map(Act::Softkey)
        .chain(turned)
        .chain(pressed)
        .chain(radios.map(Act::Radios))
        .collect()
}

/// The help says all that the program writes to X-Plane, and nothing that it does not.
#[test]
fn the_help_says_what_is_written_to_x_plane() {
    let mut stand_in = StandIn::start().unwrap();
    // Another code than the visual one, which a softkey sets.
    stand_in.set("sim/cockpit2/radios/actuators/transponder_code", 4_521.0);
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let mut told = BTreeSet::new();
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        let is_there = |stand_in: &mut StandIn| {
            assert_eq!(frames(stand_in, 1), []);
            matches!(pane.news(Display::Flight), News::Picture(_))
        };
        assert!((0..6_000).any(|_| is_there(&mut stand_in)));
        let mut fly = |count| {
            let written = frames(&mut stand_in, count);
            let commands = std::mem::take(&mut stand_in.commands);
            let paths = written.into_iter().map(|(path, _)| path);
            told.extend(paths.chain(commands).map(|path| in_words(&path)));
        };
        for act in hands() {
            for on in Display::ALL {
                pane.work(Hand { on, act });
                fly(10);
            }
        }
        // A frequency and a code take effect later.
        fly(400);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    let known = [
        "the frequencies",
        "the volume",
        "the letters",
        "its code",
        "its mode",
        "identify the aircraft",
    ];
    assert_eq!(told, BTreeSet::from(known));
    let help: Vec<&str> = USAGE.split_whitespace().collect();
    let help = help.join(" ");
    for words in told {
        assert!(help.contains(words), "the help does not say: {words}");
    }
}
