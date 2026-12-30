// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::levels::{Look, Softkey};

mod beside_a_map;

use super::*;
use crate::colours::{CYAN, WHITE};
use crate::seen::{lines, right, texts, tuned};

#[test]
fn the_picture_has_the_size_of_the_other_display_and_nothing_over_it() {
    let mut face = MultiFunctionFace::new().unwrap();
    let frame = face
        .frame(&MultiFunctionDisplay::default(), &Layers::NONE)
        .unwrap();
    assert_eq!(frame.size, [1024, 768]);
    let [scenes, over] = &frame.sheets;
    assert_eq!(scenes.scenes.len(), 6);
    assert!(over.scenes.is_empty());
}

/// [2: SYS-073]
#[test]
fn it_has_the_radios_and_the_softkeys_of_the_flight_display() {
    let mut shown = MultiFunctionDisplay {
        navigation_radios: tuned([113_000, 117_800]),
        com_radios: tuned([121_900, 133_300]),
        ..MultiFunctionDisplay::default()
    };
    shown.softkeys[0] = Some(Softkey {
        label: "Engine",
        look: Look::Plain,
        bar: None,
        choice: None,
    });
    let [_, _, navigation, talking, softkeys, _] = &right(&shown)[..] else {
        panic!();
    };
    let red = Rgba8::rgb(255, 0, 0);
    assert!(lines(navigation, red, 1.5).is_empty());
    assert!(lines(talking, red, 1.5).is_empty());
    assert_eq!(texts(softkeys, WHITE)[0].0, "Engine");
    // Without a word from them all four are crossed out.
    let dark = right(&MultiFunctionDisplay::default());
    assert_eq!(lines(&dark[2], red, 1.5).len(), 4);
    assert_eq!(lines(&dark[3], red, 1.5).len(), 4);
}

#[test]
fn the_same_state_gives_the_same_picture_whatever_was_drawn_before() {
    let mut used = MultiFunctionFace::new().unwrap();
    for title in ["Navigation Map", "Traffic Map", "", "Navigation Map"] {
        let shown = MultiFunctionDisplay {
            title,
            ..MultiFunctionDisplay::default()
        };
        let fresh = MultiFunctionFace::new()
            .unwrap()
            .frame(&shown, &Layers::NONE)
            .unwrap();
        assert_eq!(used.frame(&shown, &Layers::NONE).unwrap(), fresh);
    }
    // The last had a title.
    let shown = MultiFunctionDisplay {
        title: "Navigation Map",
        ..MultiFunctionDisplay::default()
    };
    assert_eq!(texts(&right(&shown)[1], CYAN).len(), 1);
}
