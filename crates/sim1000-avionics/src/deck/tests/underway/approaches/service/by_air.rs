// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path down by the altimeter.

use super::*;

/// The altimeter counts a layer of air too thick where that is colder than the standard, and the path is worked out
/// for how high the aircraft is.
///
/// [2: PFD-075] [2: PFD-306] [2: PRC-031]
#[test]
fn the_path_by_the_altimeter_goes_by_the_air_outside() {
    let mut flown = Approaching::slowly(ApproachGuidance::LnavVnav, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    flown.reads();
    // At 1,000 feet above the ground the altimeter shows 190 more where it is 30 degrees below zero there.
    for (celsius, shown_ft, is_ft) in [(13.02, 1_000.0, 1_000.0), (-32.4, 1_190.0, 1_000.0)] {
        flown.flight.says.celsius = Some(celsius);
        flown.flight.says.altitude_ft = Some(shown_ft);
        flown.step(Some(behind(Near.nm())));
        let above_ft = flown.led_by_air().above_ft;
        let wanted = path_ft(Near.nm()) - is_ft;
        assert!((above_ft - wanted).abs() < 6.0, "{above_ft}, not {wanted}");
    }
}

/// [2: PFD-306 failure] [2: PFD-075 failure]
#[test]
fn without_an_altitude_or_a_temperature_the_altimeter_leads_nowhere() {
    let mut flown = Approaching::slowly(ApproachGuidance::LnavVnav, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    flown.reads();
    let says = flown.flight.says;
    for (celsius, altitude_ft, path) in [
        (None, says.altitude_ft, Path::Missing),
        (says.celsius, None, Path::Missing),
        (says.celsius, says.altitude_ft, Path::Air),
    ] {
        flown.flight.says.celsius = celsius;
        flown.flight.says.altitude_ft = altitude_ft;
        flown.lasts(Near, 0.1);
        assert_eq!(flown.sees().path, path);
    }
}

/// The air under the airport is none of its business: the altimeter is set to what is right there.
///
/// [2: PFD-306 normal]
#[test]
fn cold_air_counts_from_the_ground_at_the_threshold() {
    const HIGH_FT: f64 = 6_000.0;
    let mut flown = Approaching::new(ApproachGuidance::LnavVnav, LENGTH_NM);
    flown.database.0 = Ok(Some(PathPoint {
        elevation_ft: HIGH_FT,
        ..path_to(LENGTH_NM)
    }));
    flown.flight.says.ground_kt = Some(SLOW_KT);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    flown.reads();
    // As cold as 45 degrees below the standard there.
    flown.flight.says.celsius = Some(-44.3);
    flown.flight.says.altitude_ft = Some(HIGH_FT + 1_190.0);
    flown.step(Some(behind(Near.nm())));
    // The air is thinner up there than at the sea, so that the same cold takes nine feet more away.
    let wanted = path_ft(Near.nm()) - 995.4;
    let above_ft = flown.led_by_air().above_ft;
    assert!((above_ft - wanted).abs() < 3.0, "{above_ft}, not {wanted}");
}

/// An approach that was downgraded near the fix does not go back to more than a minute before it.
///
/// [2: PRC-065 normal]
#[test]
fn a_slower_aircraft_does_not_raise_the_level_again() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    let [before, after] = without_corrections(ApproachGuidance::Lpv, Near);
    // Fifty seconds are half a mile now.
    flown.flight.says.ground_kt = Some(SLOW_KT / 2.0);
    flown.lasts(Near, 4.0);
    assert_eq!(flown.sees(), before);
    flown.reads();
    assert_eq!(flown.sees(), after);
}

/// Without a sure place nobody knows how high the path is here, and with the place it leads on.
///
/// [2: PRC-070 invalid]
#[test]
fn the_altimeter_leads_nowhere_while_no_place_is_sure() {
    let mut flown = Approaching::slowly(ApproachGuidance::LnavVnav, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    flown.reads();
    for seconds in [0.1, 10.0] {
        for (is_sure, path) in [(false, Path::Missing), (true, Path::Air)] {
            flown.flight.says.is_vouched_for = Some(is_sure);
            flown.lasts(Near, seconds);
            assert_eq!(flown.sees().path, path, "{seconds}");
        }
    }
}
