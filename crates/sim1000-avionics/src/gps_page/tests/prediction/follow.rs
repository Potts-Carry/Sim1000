// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Follow-up checks for `P.POS` movement, user waypoint edits/deletion, and time format changes without a date.

use avionics_base::earth::LatLon;
use avionics_base::readings::{Range, Reading};

use super::*;
use crate::setup::TimeFormat;
use crate::user_points::{Comment, Reference, UserPoint, UserPoints};

/// Moves the first receiver to `to`.
fn place(aircraft: &mut Aircraft, to: LatLon) {
    let lat = Reading::measured(to.lat_deg, Range::new(-90.0, 90.0).unwrap());
    let lon = Reading::measured(to.lon_deg, Range::new(-180.0, 180.0).unwrap());
    aircraft.receivers[0].position = Position {
        latitude: lat,
        longitude: lon,
        ..aircraft.receivers[0].position
    };
}

/// Moving more than 1 NM clears a `P.POS` prediction; staying nearby keeps it.
///
/// [2: SYS-477]
#[test]
fn a_present_position_verdict_clears_when_the_aircraft_moves_away() {
    let mut aircraft = with(good);
    assert_eq!(aircraft.computed(), Verdict::Available);
    let start = LatLon::new(
        aircraft.receivers[0].position.latitude.valid().unwrap().0,
        aircraft.receivers[0].position.longitude.valid().unwrap().0,
    );
    place(&mut aircraft, start.moved(90.0, 0.5));
    aircraft.step(&[]);
    assert_eq!(aircraft.prediction().verdict, Verdict::Available);
    place(&mut aircraft, start.moved(90.0, 1.5));
    aircraft.step(&[]);
    assert_eq!(aircraft.prediction().verdict, Verdict::Unknown);
}

/// Moving a chosen user waypoint keeps the identifier and clears the result; deleting it clears both.
///
/// [2: SYS-477]
#[test]
fn a_chosen_user_waypoint_follows_edits_and_deletion() {
    let mut aircraft = with(good);
    let own = UserPoint {
        ident: Ident::new("OWN").unwrap(),
        at: LatLon::new(38.5, -94.5),
        reference: Reference::Place,
        comment: Comment::default(),
        is_temporary: false,
    };
    let mut points = UserPoints::default();
    assert!(points.add(own));
    aircraft.deck.take_user_points(&points);
    aircraft.go_to(Field::Waypoint);
    // `OWN` is the only waypoint beginning with `O`, so autocomplete completes it.
    aircraft.step(&[Act::SmallFms(15)]);
    aircraft.step(&[Act::Enter]);
    assert_eq!(aircraft.prediction().waypoint, End::Waypoint(own.ident));
    assert_eq!(aircraft.computed(), Verdict::Available);
    let mut moved = UserPoints::default();
    assert!(moved.add(UserPoint {
        at: LatLon::new(39.5, -94.5),
        ..own
    }));
    aircraft.deck.take_user_points(&moved);
    aircraft.step(&[]);
    assert_eq!(aircraft.prediction().waypoint, End::Waypoint(own.ident));
    assert_eq!(aircraft.prediction().verdict, Verdict::Unknown);
    assert_eq!(aircraft.computed(), Verdict::Available);
    aircraft.deck.take_user_points(&UserPoints::default());
    aircraft.step(&[]);
    assert_eq!(aircraft.prediction().waypoint, End::Unknown);
    assert_eq!(aircraft.prediction().verdict, Verdict::Unknown);
}

/// Changing the time format while the date is unknown converts the entered time instead of dropping it.
///
/// [2: SYS-477]
#[test]
fn changing_time_format_without_a_date_keeps_the_entered_time() {
    let mut aircraft = Aircraft::new();
    aircraft.almanac = Some(good);
    aircraft.receivers[0].utc_s = Some(11_432.0);
    aircraft.receivers[0].day_s = None;
    aircraft.step(&[]);
    aircraft.step(&[PREDICTION]);
    assert_eq!(aircraft.prediction().time, Some(OPENED));
    assert_eq!(aircraft.prediction().date, None);
    let setup = Setup {
        time: TimeSetting {
            format: TimeFormat::LocalTwentyFour,
            offset_min: -300,
        },
        ..*aircraft.deck.setup()
    };
    aircraft.deck.take_setup(setup);
    aircraft.step(&[]);
    assert_eq!(
        aircraft.prediction().time,
        Some(Duration::from_secs(22 * 3_600 + 10 * 60))
    );
    assert_eq!(aircraft.prediction().date, None);
}
