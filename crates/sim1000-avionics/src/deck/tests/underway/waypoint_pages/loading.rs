// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A frequency goes from a page into a radio.

use super::*;
use crate::load_frequency::LoadWindow;
use crate::multi_function_unit::HELD;
use crate::tuning::Kind;

/// What a radio is asked for: its kind and number, and the frequencies of its active and its standby field.
pub(super) type Asked = (UnitKind, u8, [Option<u32>; 2]);

impl Crew {
    pub(super) fn asks(&self) -> Vec<Asked> {
        let khz = |khz: Option<Kilohertz>| khz.map(|khz| khz.0 as u32);
        let asks = self.flight.deck.asks();
        let asks = asks.map(|tune| {
            let Unit { kind, number } = tune.radio;
            (kind, number, [khz(tune.active), khz(tune.standby)])
        });
        asks.collect()
    }

    /// Goes with the cursor of the page of the airport to this frequency, and presses the key that enters.
    fn choose(&mut self, place: usize) {
        self.work(&[Act::PushFms, Act::LargeFms(3)]);
        for _ in 0..40 {
            if self.page().cursor == Some(Cursor::Frequency(place)) {
                break;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        assert_eq!(self.page().cursor, Some(Cursor::Frequency(place)));
        self.work(&[Act::Enter]);
    }
}

/// The active field gives what it had to the standby field.
///
/// [2: CNS-061] [2: CNS-066]
#[test]
fn a_frequency_of_an_airport_goes_into_the_field_that_is_chosen() {
    let (com, had) = (UnitKind::Com, 118_000);
    for (clicks, to) in [
        (0, (com, 1, [None, Some(125_000)])),
        (-1, (com, 1, [Some(125_000), Some(had)])),
        (1, (com, 2, [Some(125_000), Some(had)])),
        (2, (com, 2, [None, Some(125_000)])),
    ] {
        let mut crew = Crew::on(0, &[]);
        crew.world.fields[0].frequencies[1].khz = 125_000;
        crew.open(1);
        crew.open(0);
        crew.choose(1);
        let window = LoadWindow {
            kind: Kind::Com,
            khz: 125_000,
            highlighted: 1,
        };
        assert_eq!(crew.display().load, Some(window));
        assert_eq!(crew.asks(), []);
        crew.work(&[Act::SmallFms(clicks)]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.asks(), [to]);
        assert_eq!(crew.display().load, None);
        // Once is enough, also when another key is pressed, and the crew goes on where it was.
        for hands in [&[][..], &[Act::LargeFms(0)]] {
            crew.work(hands);
            assert_eq!(crew.asks(), []);
        }
        assert_eq!(crew.page().cursor, Some(Cursor::Frequency(1)));
    }
}

/// So does that of the lights, which a pilot switches on with the key to talk.
///
/// [2: WPT-020] [2: CNS-061]
#[test]
fn the_frequency_of_the_lights_can_be_loaded() {
    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms, Act::LargeFms(4), Act::Enter, Act::Enter]);
    assert_eq!(crew.asks(), [(UnitKind::Com, 1, [None, Some(123_000)])]);
}

/// The standby field keeps what the crew has put there.
///
/// [2: CNS-061 invalid]
#[test]
fn what_is_active_already_changes_nothing() {
    let mut crew = Crew::on(0, &[]);
    crew.world.fields[0].frequencies[1].khz = 118_000;
    crew.open(1);
    crew.open(0);
    crew.choose(1);
    crew.work(&[Act::SmallFms(-1), Act::Enter]);
    assert_eq!(crew.display().load, None);
    assert_eq!(crew.asks(), []);
}

/// The key that takes back closes the window, and is held for the map like everywhere. A window that opens while it
/// is held goes with the page below it.
///
/// [2: SYS-040]
#[test]
fn the_window_does_not_stay_over_the_map() {
    for hands in [[Act::Enter, Act::Clear], [Act::Clear, Act::Enter]] {
        let mut crew = Crew::on(0, &[]);
        crew.work(&[Act::PushFms, Act::LargeFms(5)]);
        crew.work(&hands);
        for _ in 0..HELD.as_millis().div_ceil(STEP.as_millis()) {
            assert_ne!(crew.display().title, "Navigation Map");
            crew.work(&[]);
        }
        assert_eq!(crew.display().title, "Navigation Map", "{hands:?}");
        assert_eq!(crew.display().load, None, "{hands:?}");
    }
}

/// [2: CNS-083]
#[test]
fn a_frequency_to_navigate_by_goes_into_a_nav_radio() {
    let nav = UnitKind::Nav;
    let mut crew = Crew::on(0, &[]);
    // That of an instrument landing system.
    crew.choose(2);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.asks(), [(nav, 1, [None, Some(108_900)])]);

    let mut vor = Crew::on(3, &[]);
    vor.enter("BVO");
    vor.work(&[Act::LargeFms(9)]);
    assert_eq!(vor.page().cursor, Some(Cursor::Frequency(0)));
    vor.work(&[Act::Enter, Act::LargeFms(2), Act::Enter]);
    assert_eq!(vor.asks(), [(nav, 2, [None, Some(117_900)])]);
}

/// The knob closes the window, as it says itself, and the key that takes back closes it too.
///
/// [2: CNS-066 normal]
#[test]
fn the_window_closes_without_a_change() {
    for back in [Act::PushFms, Act::Clear] {
        let mut crew = Crew::on(0, &[]);
        crew.choose(0);
        crew.work(&[back]);
        assert_eq!(crew.display().load, None);
        assert_eq!(crew.asks(), []);
        assert_eq!(crew.page().cursor, Some(Cursor::Frequency(0)), "{back:?}");
    }
    let mut crew = Crew::on(0, &[]);
    crew.choose(0);
    crew.work(&[Act::DirectTo]);
    assert_eq!(crew.display().load, None);
    assert!(crew.display().direct().is_some());
}

/// On a waypoint, a runway or a beacon the key does not open it, and neither does a frequency that no radio has.
///
/// [2: CNS-061 invalid]
#[test]
fn without_a_frequency_for_a_radio_there_is_no_window() {
    let mut crew = Crew::on(0, &[]);
    crew.world.fields[0].frequencies[0].khz = 257_800;
    crew.open(1);
    crew.open(0);
    crew.work(&[Act::PushFms, Act::LargeFms(3), Act::Enter]);
    assert_eq!(crew.display().load, None);
    crew.work(&[Act::LargeFms(2), Act::Enter]);
    assert_eq!(crew.page().cursor, Some(Cursor::Frequency(0)));
    assert_eq!(crew.display().load, None);

    let mut beacon = Crew::on(2, &[]);
    beacon
        .world
        .navaids
        .retain(|navaid| navaid.0.khz != Some(300));
    beacon.enter("TO");
    beacon.work(&[Act::LargeFms(9), Act::Enter]);
    assert_eq!(beacon.page().cursor, Some(Cursor::Waypoint));
    assert_eq!(beacon.display().load, None);
}
