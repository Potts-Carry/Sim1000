// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios are tuned to the station of an approach that is loaded or begun.

use avionics_base::readings::{Kilohertz, Unit};

use super::*;

/// The frequency of the approach, that of the other approach by radio, and what the two radios have at first.
const ITS: u32 = 110_300;
const OTHER: u32 = 113_400;
pub(super) const HAD: [[u32; 2]; 2] = [[109_900, 110_100], [111_100, 112_200]];
/// For how long an ask that comes to nothing could be made again, in steps.
const LONG: u16 = 200;

/// What a radio is asked for: its active and its standby frequency.
pub(super) type Asked = [Option<u32>; 2];
pub(super) const NOTHING: Asked = [None; 2];

/// The frequency goes into the active field, and what was there into the standby field.
pub(super) const fn active(had: u32) -> Asked {
    [Some(ITS), Some(had)]
}

pub(super) const STANDBY: Asked = [None, Some(ITS)];

impl Crew {
    /// What the two radios to navigate by are asked for in this step.
    pub(super) fn tunes(&self) -> [Asked; 2] {
        let khz = |khz: Option<Kilohertz>| khz.map(|khz| khz.0 as u32);
        let of = |number| {
            let radio = Unit {
                kind: UnitKind::Nav,
                number,
            };
            let mut asks = self.flight.deck.asks();
            let its = asks.find(|tune| tune.radio == radio);
            its.map_or(NOTHING, |tune| [khz(tune.active), khz(tune.standby)])
        };
        [of(1), of(2)]
    }

    /// The radios have these frequencies, and the source key has been pressed so often from the flight plan on.
    pub(super) fn navigates_by(&mut self, presses: usize, had: [[u32; 2]; 2]) {
        self.flight.says.nav = had.map(Some);
        self.work(&[]);
        for _ in 0..presses {
            let unit = self.flight.deck.flight_display().unwrap().unit;
            let mut keys = unit.shown().softkeys.into_iter().zip(1..);
            let key = keys.find(|(key, _)| key.is_some_and(|key| key.label == "CDI"));
            self.work_on(Display::Flight, &[Act::Softkey(key.unwrap().1)]);
        }
        self.work(&[]);
        assert_eq!(self.tunes(), [NOTHING; 2]);
    }

    /// The radios do nothing of what they are asked. For a long time nothing is asked of them any more.
    pub(super) fn asks_no_more(&mut self) {
        for _ in 0..LONG {
            self.work(&[]);
            assert_eq!(self.tunes(), [NOTHING; 2]);
        }
    }
}

/// The table of the guide. With the plan as the source it makes no difference whether the approach is flown at once.
///
/// [2: CNS-087] [2: CNS-088] [2: CNS-089]
#[test]
fn the_radios_are_tuned_for_an_approach_by_the_source_of_the_course() {
    let [[first, _], [second, _]] = HAD;
    let both = [active(first), active(second)];
    for (presses, button, asked) in [
        (0, Cursor::Load, both),
        (1, Cursor::Load, [STANDBY, active(second)]),
        (2, Cursor::Load, [active(first), STANDBY]),
        (0, Cursor::Activate, both),
        (1, Cursor::Activate, both),
        (2, Cursor::Activate, both),
    ] {
        for on in BOTH {
            let (mut crew, _) = crew(on, &[&two_points]);
            crew.navigates_by(presses, HAD);
            crew.load_approach("ILS 36", "BEGIN", button);
            assert_eq!(crew.tunes(), asked, "{presses} {button:?}");
            crew.asks_no_more();
        }
    }
}

/// A radio that has it in its standby field exchanges the two, and one that is tuned to it already keeps both.
///
/// [2: CNS-090]
#[test]
fn a_radio_that_is_ready_for_the_approach_exchanges_its_frequencies() {
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.navigates_by(0, [[109_900, ITS], [ITS, 108_000]]);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    assert_eq!(crew.tunes(), [active(109_900), NOTHING]);
}

/// The station of an approach by a radio range counts like a localizer. The radios have none for one by satellites, by
/// a beacon or by sight, nor for a departure while such an approach is in the plan.
///
/// [2: CNS-089 limit] [2: CNS-204]
#[test]
fn only_an_approach_by_a_station_that_the_radios_receive_tunes_them() {
    let [[first, _], [second, _]] = HAD;
    for (title, transition, khz) in [
        ("VOR 18", "BEGIN", Some(OTHER)),
        ("NDB 36", "-", None),
        ("RNAV Y 36", "BEGIN", None),
        ("VISUAL 18", "STRAIGHT", None),
    ] {
        let (mut crew, _) = crew(Display::Flight, &[&two_points]);
        crew.navigates_by(0, HAD);
        crew.load_approach(title, transition, Cursor::Load);
        let asked = khz.map_or([NOTHING; 2], |khz| {
            [first, second].map(|had| [Some(khz), Some(had)])
        });
        assert_eq!(crew.tunes(), asked, "{title}");
    }
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    crew.navigates_by(0, HAD);
    crew.open(ProcedureKind::Departure);
    for _ in 0..9 {
        if crew.is_open() {
            crew.work(&[Act::Enter]);
            assert_eq!(crew.tunes(), [NOTHING; 2]);
        }
    }
    assert!(crew.loaded()[0].is_some());
}

/// The approach is loaded all the same, and the radios are left alone, also once the database can be read again.
///
/// [2: CNS-204 failure]
#[test]
fn without_a_frequency_from_the_database_the_radios_stay_as_they_are() {
    let (mut crew, world) = crew(Display::Flight, &[&two_points]);
    crew.navigates_by(0, HAD);
    for khz in [0, 344, 121_500] {
        world.0.localizer_khz.set(khz);
        crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
        assert_eq!(crew.loaded()[2].as_deref(), Some("ILS 36"));
        assert_eq!(crew.tunes(), [NOTHING; 2]);
    }
    crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Load);
    world.0.localizer_khz.set(ITS);
    crew.asks_no_more();
}

/// Those are not asked when they come back.
///
/// [2: CNS-204 invalid]
#[test]
fn radios_that_cannot_be_reached_are_not_tuned_later() {
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    assert_eq!(crew.tunes(), [NOTHING; 2]);
    crew.flight.says.nav = HAD.map(Some);
    crew.asks_no_more();
}

/// Only once it is confirmed that the approach is flown again.
///
/// [2: CNS-088 normal] [2: PRC-084]
#[test]
fn the_window_with_the_options_tunes_the_radios_when_it_activates_the_approach() {
    let [[first, _], [second, _]] = HAD;
    for up in [0, -1] {
        let (mut crew, _) = crew(Display::Flight, &[&two_points]);
        crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
        crew.navigates_by(1, HAD);
        crew.work(&[Act::Procedures]);
        // Up to the vectors to the final course, or not.
        crew.work(&[Act::LargeFms(up)]);
        assert_eq!(crew.tunes(), [NOTHING; 2]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.tunes(), [active(first), active(second)], "{up}");
        crew.asks_no_more();
    }
}
