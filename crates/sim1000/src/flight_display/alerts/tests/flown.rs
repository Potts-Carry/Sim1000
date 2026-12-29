// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The words of the messages about the way that is flown.

use sim1000_avionics::system_messages::{Bar, Lacks};

use super::*;

/// [2: ANN-287]
#[test]
fn the_message_of_the_arrival_names_the_waypoint() {
    let mut all = alerts().unwrap().map(Result::unwrap);
    let row = all.find(|alert| alert.row == "ANN-287").unwrap();
    for (waypoint, name) in [(Ident::new("KEST").ok(), "KEST"), (None, "____")] {
        let message = SystemMessage {
            about: About::Arrival,
            localizer: None,
            waypoint,
        };
        let sentence = row.detail.unwrap().replace("{waypoint}", name);
        let words = words::of(&Came::System(message), North::Magnetic);
        assert_eq!(words, [row.text.to_owned(), sentence]);
    }
}

/// [2: ANN-266 normal]
#[test]
fn the_message_of_a_steep_turn_has_the_words_of_the_guide() {
    let words = words::of(&system(About::SteepTurn), North::Magnetic);
    assert_eq!(words.join(" - "), of_the_table("ANN-266", None));
}

/// [2: ANN-282 normal] [2: ANN-283 normal] [2: ANN-284 normal] [2: ANN-286 normal]
#[test]
fn the_messages_of_the_way_down_have_the_words_of_the_guide() {
    for (about, row) in [
        (About::AltitudeOutOfReach, "ANN-282"),
        (About::NoWayDown(Bar::BesideCourse), "ANN-283"),
        (About::NoWayDown(Bar::OffTrack), "ANN-284"),
        (About::NoWayDown(Bar::Leg), "ANN-286"),
    ] {
        let words = words::of(&system(about), North::Magnetic);
        assert_eq!(words.join(" - "), of_the_table(row, None));
    }
}

/// [2: ANN-078 normal] [2: ANN-262 normal] [2: ANN-264 normal]
#[test]
fn the_messages_of_an_approach_have_the_words_of_the_guide() {
    for (lacks, row) in [
        (Lacks::Activation, "ANN-078"),
        (Lacks::Frequency, "ANN-262"),
        (Lacks::Source, "ANN-264"),
    ] {
        let words = words::of(&system(About::Approach(lacks)), North::Magnetic);
        assert_eq!(words.join(" - "), of_the_table(row, None));
    }
}
