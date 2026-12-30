// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The boxes of the second page: how the knob goes from page to page, and what is set of the things that are heard.

use std::time::Duration;

use super::*;
use crate::pages::Group;
use crate::setup::{Audio, Headset, PageNavigation, Voice};
use crate::setup_page::{AudioField, PageField};

const FIRST_CLICK: Field = Field::Pages(PageField::FirstClick);
const TIMEOUT: Field = Field::Pages(PageField::Timeout);

/// A deck with the second page open.
fn second() -> Flight {
    let mut flight = opened();
    flight.set_up(&[Act::Softkey(SECOND_PAGE)]);
    flight
}

impl Flight {
    fn way(&self) -> PageNavigation {
        self.deck.setup().pages
    }

    /// Lets this time go by, and says whether the window of the page groups is open then.
    fn window_after(&mut self, time: Duration) -> bool {
        let steps = time.as_micros().div_euclid(STEP.as_micros());
        for _ in 0..steps {
            self.step();
        }
        self.right().window.is_some()
    }
}

/// [2: SYS-350] [2: SYS-351 limit]
#[test]
fn the_window_of_the_page_groups_stays_from_two_to_ten_seconds() {
    let mut flight = second();
    assert_eq!(flight.way().seconds, 3);
    flight.go_to(TIMEOUT);
    for (clicks, seconds) in [(-1, 2), (-1, 2), (5, 7), (100, 10), (1, 10), (-100, 2)] {
        flight.set_up(&[Act::SmallFms(clicks)]);
        // It counts at once: the box has no `ENT`.
        assert_eq!(flight.way().seconds, seconds, "{clicks}");
    }
    for seconds in [2, 10] {
        flight.go_to(TIMEOUT);
        flight.set_up(&[Act::SmallFms(-100), Act::SmallFms(seconds - 2)]);
        flight.set_up(&[Act::PushFms, Act::SmallFms(1)]);
        let whole = Duration::from_secs(u64::try_from(seconds).unwrap());
        assert!(flight.window_after(whole - STEP), "{seconds}");
        assert!(!flight.window_after(STEP), "{seconds}");
        flight.set_up(&[Act::Softkey(SECOND_PAGE)]);
    }
}

/// [2: SYS-349] [2: SYS-350] [2: SYS-479]
#[test]
fn the_first_click_goes_on_when_the_crew_has_set_it_so() {
    for is_on in [false, true] {
        let mut flight = second();
        flight.go_to(FIRST_CLICK);
        flight.set_up(&[Act::SmallFms(-1)]);
        assert!(!flight.way().changes_at_once);
        if is_on {
            flight.set_up(&[Act::SmallFms(1)]);
        }
        assert_eq!(flight.way().changes_at_once, is_on);
        flight.set_up(&[Act::PushFms]);
        // The small knob goes to a page of the group, and the large one to the next group.
        let before = flight.right().title;
        flight.set_up(&[Act::SmallFms(-1)]);
        assert!(flight.right().window.is_some());
        let expected = if is_on { "GPS Status" } else { before };
        assert_eq!(flight.right().title, expected);
        assert!(!flight.window_after(Duration::from_secs(3)));
        flight.set_up(&[Act::LargeFms(-1)]);
        let expected = if is_on {
            Group::Waypoint
        } else {
            Group::Auxiliary
        };
        assert_eq!(flight.right().group, expected);
    }
}

/// [2: SYS-352] [2: CNS-150] [2: CNS-151]
#[test]
fn the_voice_and_the_switches_of_each_headset_wait_for_the_key() {
    let mut flight = second();
    let first = Audio::default();
    assert_eq!(first.voice, Voice::Female);
    flight.go_to(Field::Audio(AudioField::Voice));
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(flight.setup_page().setup.audio.voice, Voice::Male);
    assert_eq!(flight.deck.setup().audio, first);
    flight.set_up(&[Act::Enter]);
    let man = Audio {
        voice: Voice::Male,
        ..first
    };
    assert_eq!(flight.deck.setup().audio, man);
    let [spatial, swapped] = [
        Headset {
            is_spatial: true,
            is_swapped: false,
        },
        Headset {
            is_spatial: false,
            is_swapped: true,
        },
    ];
    let (pilot, copilot) = (
        |pilot| Audio { pilot, ..man },
        |copilot| Audio { copilot, ..man },
    );
    for (field, expected) in [
        (AudioField::PilotSpatial, pilot(spatial)),
        (AudioField::PilotSwap, pilot(swapped)),
        (AudioField::CopilotSpatial, copilot(spatial)),
        (AudioField::CopilotSwap, copilot(swapped)),
    ] {
        flight.go_to(Field::Audio(field));
        let mut counts = man;
        for (clicks, expected) in [(1, expected), (1, expected), (-1, man)] {
            flight.set_up(&[Act::SmallFms(clicks)]);
            let shown = flight.setup_page().setup.audio;
            assert_eq!(shown, expected, "{field:?} {clicks}");
            assert_eq!(flight.deck.setup().audio, counts, "{field:?} {clicks}");
            flight.set_up(&[Act::Enter]);
            assert_eq!(flight.deck.setup().audio, expected, "{field:?} {clicks}");
            counts = expected;
            flight.go_to(Field::Audio(field));
        }
    }
}

/// [2: SYS-310]
#[test]
fn the_defaults_of_a_page_are_those_of_its_own_boxes() {
    let other = |mut setup: Setup| {
        setup.pages.changes_at_once = true;
        setup.pages.seconds = 9;
        setup.audio.voice = Voice::Male;
        setup.audio.copilot.is_swapped = true;
        setup
    };
    for (page, left) in [
        (SECOND_PAGE, fahrenheit()),
        (FIRST_PAGE, other(Setup::default())),
    ] {
        let mut flight = opened();
        flight.deck.take_setup(other(fahrenheit()));
        flight.set_up(&[Act::Softkey(page), Act::Softkey(DEFAULTS), Act::Enter]);
        assert_eq!(*flight.deck.setup(), left, "{page}");
    }
}

/// What is set for the maps is in no box of these pages.
///
/// [2: SYS-310]
#[test]
fn the_defaults_leave_the_maps_as_they_are() {
    for page in [FIRST_PAGE, SECOND_PAGE] {
        let mut flight = opened();
        let mut setup = Setup::default();
        setup.map.missed_approach = !setup.map.missed_approach;
        flight.deck.take_setup(setup);
        flight.set_up(&[Act::Softkey(page), Act::Softkey(DEFAULTS), Act::Enter]);
        assert_eq!(*flight.deck.setup(), setup, "{page}");
    }
}
