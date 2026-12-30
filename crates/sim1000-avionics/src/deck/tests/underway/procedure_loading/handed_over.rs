// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The localizer of an approach becomes the source of the course by itself.

use super::tuned::{HAD, NOTHING};
use super::*;
use crate::navigation_source::{Deviation, Source};
use crate::radios::Which;
use crate::setup::North;

/// That of the approach, and that of another one.
pub(super) const ITS: u32 = 110_300;
pub(super) const ANOTHER: u32 = 111_100;
pub(super) const TO_IT: [[u32; 2]; 2] = [[ITS, HAD[0][1]], [ITS, HAD[1][1]]];
/// The final fix is so far north, and the line leads to the north. A nautical mile is so many degrees.
const FIX_DEG: f64 = world::FINAL_DEG;
const NM_DEG: f64 = 1.0 / 60.0;

const FIRST: Source = Source::Radio(Which::First);
const SECOND: Source = Source::Radio(Which::Second);

impl Crew {
    pub(super) fn source(&self) -> Source {
        self.flight.deck.counted.instruments.source()
    }

    /// The aircraft is so far before the final fix and so far to the right of the line, on this true track.
    pub(super) fn put(&mut self, before_nm: f64, right_nm: f64, track_deg: f64) {
        let north = FIX_DEG - before_nm * NM_DEG;
        self.flight.at = Some(LatLon::new(north, right_nm * NM_DEG));
        self.flight.says.track_deg = Some(track_deg);
    }

    /// How far the bar of the flight plan stands from the middle.
    fn beside(&self) -> f64 {
        let plan = &self.flight.deck.counted.plan;
        let course = plan.course(self.flight.at, None, North::True).unwrap();
        match course.deviation {
            Some(Deviation::Right(by)) => by.abs(),
            other => panic!("{other:?}"),
        }
    }

    /// Goes on for long enough for all that comes by itself.
    fn waits(&mut self) {
        for _ in 0..50 {
            self.work(&[]);
        }
    }
}

/// On the leg to the final fix of this approach, but far from the fix, with these frequencies in the radios.
pub(super) fn on_the_way(title: &str, nav: [[u32; 2]; 2]) -> (Crew, Shared) {
    let (mut crew, world) = crew(Display::Flight, &[&two_points]);
    crew.load_approach(title, "BEGIN", Cursor::Load);
    crew.flight.says.nav = nav.map(Some);
    crew.put(17.0, 0.0, 0.0);
    crew.fly("FINAL");
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites, "{title}");
    (crew, world)
}

/// All that the guide names has to be so. Of two radios with the frequency the first becomes the source.
///
/// [2: PFD-122 limit] [2: CNS-091] [2: PFD-299]
#[test]
fn the_localizer_becomes_the_source_near_the_final_fix_and_its_line() {
    let (sixteen, fourteen) = (15.1, 14.9);
    for (place, want) in [
        ((fourteen, 0.0, 0.0), FIRST),
        ((sixteen, 0.0, 0.0), Source::Satellites),
        ((fourteen, 0.0, 88.0), FIRST),
        ((fourteen, 0.0, 92.0), Source::Satellites),
        ((fourteen, 0.0, 180.0), Source::Satellites),
        ((5.0, 0.0, 270.0), Source::Satellites),
    ] {
        let (mut crew, _) = on_the_way("ILS 36", TO_IT);
        let (before, right, track) = place;
        crew.put(before, right, track);
        crew.waits();
        assert_eq!(crew.source(), want, "{place:?}");
    }
    for (right, is_near) in [(1.1, true), (-1.1, true), (1.3, false), (-1.3, false)] {
        let (mut crew, _) = on_the_way("ILS 36", TO_IT);
        crew.put(14.0, right, 0.0);
        crew.waits();
        assert_eq!(crew.beside() < 1.2, is_near, "{}", crew.beside());
        let want = if is_near { FIRST } else { Source::Satellites };
        assert_eq!(crew.source(), want, "{right}");
    }
}

/// The radio that is tuned to the localizer of the approach, and to none but that where the database tells which it is.
/// The tuning box goes along.
///
/// [2: PFD-122] [2: PFD-299] [2: PFD-121]
#[test]
fn only_a_radio_with_the_localizer_of_the_approach_becomes_the_source() {
    let of = |first, second| [[first, 108_000], [second, 108_000]];
    for (title, khz, nav, want) in [
        ("ILS 36", ITS, of(ANOTHER, ITS), SECOND),
        ("ILS 36", ITS, of(ANOTHER, ANOTHER), Source::Satellites),
        ("ILS 36", ITS, of(113_400, 109_200), Source::Satellites),
        // The database does not tell it.
        ("ILS 36", 0, of(ANOTHER, ITS), FIRST),
        ("ILS 36", 0, of(113_400, 109_200), Source::Satellites),
        ("VOR 36", ITS, of(ITS, ITS), Source::Satellites),
    ] {
        let (mut crew, world) = crew(Display::Flight, &[&two_points]);
        world.0.localizer_khz.set(khz);
        crew.load_approach(title, "BEGIN", Cursor::Load);
        crew.flight.says.nav = nav.map(Some);
        crew.put(10.0, 0.0, 0.0);
        crew.fly("FINAL");
        crew.waits();
        assert_eq!(crew.source(), want, "{title} {khz} {nav:?}");
        if let Source::Radio(which) = want {
            let unit = crew.flight.deck.flight_display().unwrap().unit;
            let radios = unit.shown().navigation_radios;
            let is = [Which::First, Which::Second].map(|one| one == which);
            assert_eq!((radios.tuned, radios.selected), (which, is));
        }
    }
}

/// Without a radio that is reached, or a place that is measured, nothing changes.
///
/// [2: PFD-122 invalid] [2: PFD-299 invalid]
#[test]
fn nothing_changes_without_a_radio_or_a_place() {
    let (mut crew, _) = on_the_way("ILS 36", TO_IT);
    crew.flight.says.nav = [None; 2];
    crew.put(10.0, 0.0, 0.0);
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites);
    crew.flight.says.nav = TO_IT.map(Some);
    crew.flight.says.track_deg = None;
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites);
    crew.flight.at = None;
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites);
    crew.put(10.0, 0.0, 0.0);
    crew.waits();
    assert_eq!(crew.source(), FIRST);
}

/// What the crew chooses after the change stays, until the leg is activated anew. It is the same where the localizer
/// was its choice already when it would have come by itself.
///
/// [2: PFD-299]
#[test]
fn the_crew_goes_back_to_the_satellites_and_stays_with_them() {
    for by_hand in [false, true] {
        let (mut crew, _) = on_the_way("ILS 36", TO_IT);
        if by_hand {
            crew.navigates_by(1, TO_IT);
        }
        crew.put(10.0, 0.0, 0.0);
        crew.waits();
        assert_eq!(crew.source(), FIRST);
        crew.navigates_by(2, TO_IT);
        assert_eq!(crew.source(), Source::Satellites);
        crew.waits();
        assert_eq!(crew.source(), Source::Satellites, "{by_hand}");
        crew.fly("FINAL");
        crew.waits();
        assert_eq!(crew.source(), FIRST, "{by_hand}");
    }
}

/// A source that is no localizer is the choice of the crew, and the change comes once it goes by the satellites. That
/// it had the localizer for a moment while the fix was far says nothing.
///
/// [2: PFD-299]
#[test]
fn another_station_stays_the_source_until_the_crew_leaves_it() {
    let nav = [[ITS, 108_000], [113_400, 108_000]];
    let (mut crew, _) = on_the_way("ILS 36", nav);
    crew.navigates_by(2, nav);
    crew.put(10.0, 0.0, 0.0);
    crew.waits();
    assert_eq!(crew.source(), SECOND);
    crew.navigates_by(1, nav);
    assert_eq!(crew.source(), FIRST);
}

/// An approach that is loaded again is another one, and its localizer comes by itself like that of the first.
///
/// [2: PFD-299 normal]
#[test]
fn an_approach_that_is_loaded_anew_changes_the_source_anew() {
    let (mut crew, _) = on_the_way("ILS 36", TO_IT);
    crew.put(10.0, 0.0, 0.0);
    crew.waits();
    crew.navigates_by(2, TO_IT);
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    crew.waits();
    assert_eq!(crew.flight.goal(), "FINAL");
    assert_eq!(crew.source(), FIRST);
}

/// A database that could not be read is asked again. Until it tells the frequency that of any localizer counts.
///
/// [2: PFD-299 failure]
#[test]
fn a_frequency_that_the_database_could_not_tell_is_asked_for_again() {
    let nav = [[ANOTHER, 108_000], [ITS, 108_000]];
    let (mut crew, world) = on_the_way("RNAV Y 36", nav);
    world.0.fails.set(Fails::Stations);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    crew.work(&[]);
    world.0.fails.set(Fails::Nothing);
    crew.waits();
    crew.waits();
    crew.put(10.0, 0.0, 0.0);
    crew.fly("FINAL");
    crew.waits();
    assert_eq!(crew.source(), SECOND);
}

/// An approach that begins with the course to its final fix is one with vectors, however it is activated.
///
/// [2: PFD-299 limit]
#[test]
fn an_approach_that_begins_with_vectors_changes_the_source_at_once() {
    for (transition, want) in [("-", FIRST), ("BEGIN", Source::Satellites)] {
        let (mut crew, _) = crew(Display::Flight, &[&two_points]);
        crew.navigates_by(0, TO_IT);
        crew.put(30.0, 8.0, 180.0);
        crew.load_approach("ILS 36", transition, Cursor::Load);
        crew.waits();
        assert_eq!(crew.source(), Source::Satellites);
        crew.work(&[Act::Procedures]);
        crew.work(&[Act::Enter]);
        crew.waits();
        assert_eq!(crew.source(), want, "{transition}");
    }
}

/// Vectors to the final course change it wherever the aircraft is, as soon as a radio has taken the frequency. The
/// course that the crew has selected stays.
///
/// [2: PFD-299]
#[test]
fn vectors_to_the_final_course_change_the_source_at_once() {
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.load_approach("ILS 36", "BEGIN", Cursor::Load);
    crew.navigates_by(0, HAD);
    crew.put(30.0, 8.0, 180.0);
    crew.work(&[Act::Procedures, Act::LargeFms(-1)]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.flight.goal(), "FINAL");
    assert_ne!(crew.tunes(), [NOTHING; 2]);
    assert_eq!(crew.source(), Source::Satellites);
    let selected = [(1, 77), (2, 210)];
    crew.work(&selected.map(|(nav, degrees)| Act::SelectCourse { nav, degrees }));
    // Without a measured place, too.
    crew.flight.at = None;
    crew.flight.says.nav = TO_IT.map(Some);
    crew.work(&[]);
    assert_eq!(crew.source(), FIRST);
    let courses = &crew.flight.deck.counted.instruments.courses;
    assert_eq!(courses.selected(), [77, 210]);
    crew.navigates_by(2, TO_IT);
    crew.waits();
    assert_eq!(crew.source(), Source::Satellites);
}
