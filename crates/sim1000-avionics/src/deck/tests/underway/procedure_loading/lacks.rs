// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew is told while the approach in the plan still wants something of them.

use super::handed_over::{ANOTHER, ITS, on_the_way};
use super::tuned::HAD;
use super::*;
use crate::messages::Notice;
use crate::navigation_source::Source;
use crate::radios::Which;
use crate::system_messages::{About, Lacks};

/// Of both radios the first or the second one is tuned to the localizer, or none.
const TO_IT: [[u32; 2]; 2] = [[ITS, 108_000], [ANOTHER, 108_000]];

impl Crew {
    /// What is told of the approach once this has lasted. The crew reads the messages, and those whose cause is gone go
    /// with that.
    fn lacks(&mut self) -> Option<Lacks> {
        for _ in 0..155 {
            self.work(&[]);
        }
        for _opens_and_closes in 0..2 {
            self.work_on(Display::Flight, &[Act::Softkey(12)]);
        }
        self.work(&[]);
        let notices = self.flight.deck.counted.utility.messages().system.notices;
        let mut told = About::ALL.into_iter().zip(notices);
        told.find_map(|(about, notice)| match (about, notice) {
            (About::Approach(lacks), Some(_)) => Some(lacks),
            _ => None,
        })
    }
}

/// The approach is in the plan, and the aircraft flies to the first of its waypoints that are no part of it.
///
/// [2: ANN-078] [2: ANN-357]
#[test]
fn an_approach_that_nobody_flies_is_told_near_its_final_fix() {
    for (before_nm, track_deg, on_ground, want) in [
        (15.1, 0.0, false, None),
        (14.9, 0.0, false, Some(Lacks::Activation)),
        (14.9, 100.0, false, None),
        (14.9, 0.0, true, None),
    ] {
        let (mut crew, _) = crew(Display::Flight, &[&two_points]);
        crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
        crew.fly("TWO");
        crew.put(before_nm, 0.0, track_deg);
        crew.flight.says.on_ground = Some(on_ground);
        assert_eq!(crew.lacks(), want, "{before_nm} {track_deg} {on_ground}");
        crew.fly("BEGIN");
        crew.flight.says.nav = TO_IT.map(Some);
        assert_eq!(crew.lacks(), None);
    }
}

/// In a hold near the fix the aircraft flies towards it and away from it again and again.
///
/// [2: ANN-357 normal]
#[test]
fn an_idle_approach_is_told_once_to_an_aircraft_that_flies_about_near_it() {
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    crew.fly("TWO");
    crew.put(10.0, 0.0, 0.0);
    let read = |crew: &Crew| {
        let notices = crew.flight.deck.counted.utility.messages().system.notices;
        let mut told = About::ALL.into_iter().zip(notices);
        let it = told.find(|(about, _)| *about == About::Approach(Lacks::Activation));
        it.unwrap().1
    };
    assert_eq!(crew.lacks(), Some(Lacks::Activation));
    for track_deg in [180.0, 0.0, 180.0, 0.0] {
        crew.flight.says.track_deg = Some(track_deg);
        for _ in 0..155 {
            crew.work(&[]);
        }
        assert_eq!(read(&crew), Some(Notice::Left), "{track_deg}");
    }
    // It has been away from there.
    crew.put(20.0, 0.0, 0.0);
    assert_eq!(crew.lacks(), None);
    crew.put(10.0, 0.0, 0.0);
    for _ in 0..155 {
        crew.work(&[]);
    }
    assert_eq!(read(&crew), Some(Notice::Waits));
}

/// A radio is to be tuned to the localizer. Of an approach by satellites nothing of the kind is told.
///
/// [2: ANN-262] [2: ANN-357]
#[test]
fn a_frequency_that_no_radio_has_is_told() {
    for (title, before_nm, nav, want) in [
        ("ILS 36", 15.1, HAD, None),
        ("ILS 36", 14.9, HAD, Some(Lacks::Frequency)),
        ("ILS 36", 14.9, TO_IT, None),
        ("ILS 36", 14.9, [HAD[0], TO_IT[0]], None),
        ("RNAV Y 36", 14.9, HAD, None),
        ("VOR 18", 14.9, HAD, None),
    ] {
        let (mut crew, _) = on_the_way(title, nav);
        crew.put(before_nm, 0.0, 0.0);
        assert_eq!(crew.lacks(), want, "{title} {before_nm} {nav:?}");
    }
}

/// The localizer becomes the source by itself before the fix. Whoever leaves it is told, and so is whoever comes
/// behind the fix without it.
///
/// [2: ANN-264] [2: ANN-357]
#[test]
fn a_source_that_is_not_the_localizer_is_told() {
    let (mut crew, _) = on_the_way("ILS 36", TO_IT);
    // Too far beside the line for the change.
    crew.put(10.0, 3.0, 0.0);
    assert_eq!((crew.lacks(), crew.source()), (None, Source::Satellites));
    crew.fly("RW36");
    crew.put(-2.0, 0.0, 0.0);
    assert_eq!(crew.lacks(), Some(Lacks::Source));
    // Neither far behind it nor on the runway.
    crew.put(-16.0, 0.0, 0.0);
    assert_eq!(crew.lacks(), None);
    crew.put(-2.0, 0.0, 0.0);
    crew.flight.says.on_ground = Some(true);
    assert_eq!(crew.lacks(), None);
    crew.flight.says.on_ground = Some(false);
    assert_eq!(crew.lacks(), Some(Lacks::Source));
    crew.navigates_by(1, TO_IT);
    assert_eq!(crew.lacks(), None);
    let (mut crew, _) = on_the_way("ILS 36", TO_IT);
    crew.put(10.0, 0.0, 0.0);
    assert_eq!(
        (crew.lacks(), crew.source()),
        (None, Source::Radio(Which::First))
    );
    // The next press of the key leads to the other radio.
    crew.navigates_by(1, TO_IT);
    assert_eq!(crew.lacks(), Some(Lacks::Source));
}

/// Neither on the missed approach nor without a place.
///
/// [2: ANN-357 invalid]
#[test]
fn nothing_is_told_where_no_final_course_is_flown() {
    let (mut crew, _) = on_the_way("ILS 36", HAD);
    crew.fly("GOING");
    crew.put(-8.0, 0.0, 0.0);
    assert_eq!(crew.lacks(), None);
    let (mut crew, _) = on_the_way("ILS 36", HAD);
    crew.put(10.0, 0.0, 0.0);
    crew.flight.at = None;
    assert_eq!(crew.lacks(), None);
}
