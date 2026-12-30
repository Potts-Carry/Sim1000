// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path down of an approach by satellite.

mod bent;
mod sources;

use std::format;
use std::string::ToString;

use avionics_base::navdata::AltitudeLimit;

use super::*;
use crate::flight_log::Head;
use crate::flight_plan::{Glidepath, Lies};

/// The tangents of three degrees, and of a quarter of that.
const SLOPE: f64 = 0.052_407_779_283_041_2;
const OPENS: f64 = 0.013_090_717_063_334_1;
/// From the final fix to the threshold, nautical miles.
pub(super) const LENGTH_NM: f64 = 5.0;

/// How high the path of three degrees is so far behind the final fix, 50 feet above a threshold at the sea.
pub(super) fn path_ft(nm: f64) -> f64 {
    SLOPE.mul_add((LENGTH_NM - nm) * FEET_PER_NM, 50.0)
}

/// The deviation at the second dot there, where neither limit counts.
fn opened_ft(nm: f64) -> f64 {
    OPENS * ((LENGTH_NM - nm) * FEET_PER_NM + 50.0 / SLOPE)
}

/// So far behind the final fix of an approach by satellites, on its line, and how high its path is there.
pub(in crate::deck::tests::underway) fn from_a_final_fix(nm: f64) -> (Crew, f64) {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    if nm > 0.0 {
        flown.lead_to("MISSED");
    }
    flown.step(Some(behind(nm)));
    let crew = Crew {
        flight: flown.flight,
        on: Display::Flight,
        database: Box::new(flown.database),
    };
    (crew, path_ft(nm))
}

impl Approaching {
    /// The path as the flight display has it, so far behind the final fix and at this height above the sea.
    fn glidepath(&mut self, nm: f64, height_ft: f64) -> Option<Glidepath> {
        self.flight.says.height_ft = Some(height_ft);
        self.step(Some(behind(nm)));
        self.glidepath_shown()
    }

    /// The leg to this waypoint is made active so far behind the final fix. The way to the first one of an approach
    /// begins there.
    fn led_from(&mut self, nm: f64, ident: &str) {
        self.step(Some(behind(nm)));
        self.lead_to(ident);
    }

    fn glidepath_shown(&self) -> Option<Glidepath> {
        let unit = &self.flight.deck.flight_display().unwrap().unit;
        unit.shown().navigation.glidepath
    }

    /// The path that guides there.
    fn guides(&mut self, nm: f64, height_ft: f64) -> Lies {
        match self.glidepath(nm, height_ft) {
            Some(Glidepath::Guides(lies)) => lies,
            other => panic!("{other:?}"),
        }
    }

    /// Whether the deviation at the second dot is so many feet, on the path and off it on both sides.
    fn assert_full(&mut self, nm: f64, full_ft: f64) {
        for off_ft in [0.0, 60.0, -700.0] {
            let lies = self.guides(nm, path_ft(nm) - off_ft);
            assert!((lies.above_ft - off_ft).abs() < 0.5, "{nm}: {lies:?}");
            let wanted = off_ft / full_ft;
            assert!(
                (lies.above - wanted).abs() < 0.005,
                "{nm}: {lies:?}, not {wanted}"
            );
        }
    }
}

const WITH_PATH: [ApproachGuidance; 4] = [
    ApproachGuidance::LnavPlusV,
    ApproachGuidance::LnavVnav,
    ApproachGuidance::LpPlusV,
    ApproachGuidance::Lpv,
];

/// [2: PFD-063]
#[test]
fn the_path_guides_from_when_the_final_fix_is_the_active_waypoint() {
    for guidance in WITH_PATH {
        let mut flown = Approaching::new(guidance, LENGTH_NM);
        let lies = flown.guides(-7.0, path_ft(-7.0) - 100.0);
        assert!((lies.above_ft - 100.0).abs() < 0.5, "{guidance:?} {lies:?}");
        flown.lead_to("MISSED");
        let lies = flown.guides(4.0, path_ft(4.0) + 50.0);
        assert!((lies.above_ft + 50.0).abs() < 0.5, "{guidance:?} {lies:?}");
    }
}

/// [2: PFD-063 invalid]
#[test]
fn an_approach_without_a_path_down_shows_none() {
    use ApproachGuidance::{Ils, Lnav, Localizer, Lp, Ndb, Vor};
    for guidance in [Lnav, Lp, Ils, Localizer, Vor, Ndb] {
        let mut flown = Approaching::new(guidance, LENGTH_NM);
        for leg in ["BEGIN", "FINAL", "MISSED"] {
            flown.lead_to(leg);
            assert_eq!(flown.glidepath(-1.0, 2_000.0), None, "{guidance:?} {leg}");
        }
    }
}

/// [2: PFD-063 limit]
#[test]
fn the_path_is_there_only_while_satellites_are_the_source() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    flown.guides(-1.0, 2_000.0);
    // Both receivers, and then the satellites again.
    for is_there in [false, false, true] {
        flown.flight.work(&[Act::Softkey(6)]);
        let is = flown.glidepath(-1.0, 2_000.0).is_some();
        assert_eq!(is, is_there);
    }
}

/// [2: PFD-064] [2: PFD-065] [2: PFD-066] [2: PFD-300]
#[test]
fn the_scale_is_a_part_of_the_angle_between_its_limits() {
    for guidance in WITH_PATH {
        let least = if guidance == ApproachGuidance::Lpv {
            49.0
        } else {
            148.0
        };
        let mut flown = Approaching::new(guidance, LENGTH_NM);
        for nm in [-20.0, -3.0] {
            assert!(opened_ft(nm) > 600.0);
            flown.assert_full(nm, 492.0);
        }
        flown.assert_full(-0.5, opened_ft(-0.5));
        flown.lead_to("MISSED");
        for nm in [0.5, 2.5] {
            assert!(opened_ft(nm) > 200.0);
            flown.assert_full(nm, opened_ft(nm));
        }
        // 92 feet here, and 20 further on.
        flown.assert_full(4.0, opened_ft(4.0).max(least));
        flown.assert_full(4.9, least);
    }
}

/// [2: PFD-069] [2: PFD-069 limit]
#[test]
fn the_window_of_75_feet_is_there_behind_the_final_fix_of_an_lnav_vnav_approach() {
    for guidance in WITH_PATH {
        let mut flown = Approaching::new(guidance, LENGTH_NM);
        assert_eq!(flown.guides(-0.1, 1_700.0).limits, None, "{guidance:?}");
        flown.lead_to("MISSED");
        for nm in [0.5, 2.5, 4.9] {
            let limits = flown.guides(nm, 1_000.0).limits;
            if guidance != ApproachGuidance::LnavVnav {
                assert_eq!(limits, None, "{guidance:?}");
                continue;
            }
            let wanted = 75.0 / opened_ft(nm).max(148.0);
            assert!(
                (limits.unwrap() - wanted).abs() < 1e-3,
                "{limits:?}, not {wanted}"
            );
        }
        for (off_ft, is_beyond) in [(74.0, false), (-74.0, false), (76.0, true), (-76.0, true)] {
            let lies = flown.guides(4.0, path_ft(4.0) + off_ft);
            let has_window = guidance == ApproachGuidance::LnavVnav;
            assert_eq!(lies.is_beyond_limits(), is_beyond && has_window, "{off_ft}");
        }
    }
}

/// The leg before the final fix shows where the path runs, and one before that nothing.
///
/// [2: PFD-068] [2: PFD-302]
#[test]
fn the_path_is_shown_before_it_guides() {
    let points = [
        ("FIRST", -14.0, FixRole::Initial),
        ("BEGIN", -9.0, FixRole::Enroute),
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", LENGTH_NM, FixRole::MissedApproachPoint),
    ];
    for guidance in WITH_PATH {
        let mut flown = Approaching::over(&points, to_36(guidance), LENGTH_NM);
        let Some(Glidepath::Preview(lies)) = flown.glidepath(-11.0, 3_000.0) else {
            panic!("{guidance:?}");
        };
        let wanted = path_ft(-11.0) - 3_000.0;
        assert!(
            (lies.above_ft - wanted).abs() < 0.5,
            "{lies:?}, not {wanted}"
        );
        assert_eq!(lies.limits, None);
        // It says nothing where it cannot be told.
        flown.flight.says.is_corrected = Some(false);
        assert_eq!(flown.glidepath(-11.0, 3_000.0), None);
        flown.flight.says.is_corrected = None;
        flown.led_from(-16.0, "FIRST");
        assert_eq!(flown.glidepath(-15.0, 3_000.0), None, "{guidance:?}");
        flown.lead_to("FINAL");
        flown.guides(-11.0, 3_000.0);
    }
}

/// [2: PFD-062] [2: PFD-062 failure] [2: PFD-067] [2: PFD-302 failure]
#[test]
fn without_a_height_that_counts_there_is_no_path() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    for leg in ["FINAL", "MISSED"] {
        flown.lead_to(leg);
        for is_corrected in [None, Some(true)] {
            flown.flight.says.is_corrected = is_corrected;
            flown.guides(-0.5, 1_800.0);
        }
        flown.flight.says.is_corrected = Some(false);
        assert_eq!(flown.glidepath(-0.5, 1_800.0), Some(Glidepath::Missing));
        flown.flight.says.is_corrected = None;
        flown.flight.says.is_vouched_for = Some(false);
        assert_eq!(flown.glidepath(-0.5, 1_800.0), Some(Glidepath::Missing));
        flown.flight.says.is_vouched_for = None;
        flown.flight.says.height_ft = None;
        flown.step(Some(behind(-0.5)));
        assert_eq!(flown.glidepath_shown(), Some(Glidepath::Missing));
        flown.flight.says.height_ft = Some(1_800.0);
        flown.step(None);
        assert_eq!(flown.glidepath_shown(), Some(Glidepath::Missing));
        flown.guides(-0.5, 1_800.0);
    }
}

/// On this meridian the corrections are those of Europe. The place stays, and so does the course.
///
/// [2: PFD-302 invalid] [2: SYS-139] [2: SYS-473]
#[test]
fn a_service_that_the_crew_has_turned_off_gives_no_path() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    // The deck knows the path before a hand does something: hands have no database here.
    flown.guides(-0.5, 1_800.0);
    let open = [Act::LargeFms(3), Act::SmallFms(2)];
    flown.flight.work_on(Display::MultiFunction, &open);
    for is_corrected in [None, Some(true)] {
        flown.flight.says.is_corrected = is_corrected;
        flown.guides(-0.5, 1_800.0);
        for is_off in [true, false] {
            let turn = [Act::PushFms, Act::Enter, Act::PushFms];
            flown.flight.work_on(Display::MultiFunction, &turn);
            let shown = flown.glidepath(-0.5, 1_800.0);
            assert_eq!(shown == Some(Glidepath::Missing), is_off, "{shown:?}");
        }
    }
}

/// It leads to the ground a sixth of a mile behind the threshold, and it is not the path of the missed approach.
///
/// [2: PFD-302 limit]
#[test]
fn the_path_ends_at_the_ground_and_with_the_approach() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    flown.lead_to("MISSED");
    flown.guides(LENGTH_NM + 0.15, 0.0);
    assert_eq!(flown.glidepath(LENGTH_NM + 0.17, 0.0), None);
    flown.guides(4.0, 300.0);
    let points = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", LENGTH_NM, FixRole::MissedApproachPoint),
        ("AWAY", LENGTH_NM + 9.0, FixRole::Missed),
    ];
    let mut flown = Approaching::over(&points, to_36(ApproachGuidance::Lpv), LENGTH_NM);
    flown.lead_to("MISSED");
    flown.guides(4.0, 300.0);
    flown.lead_to("AWAY");
    assert_eq!(flown.glidepath(4.0, 300.0), None);
}

/// [2: ADD-245 normal] [2: ADD-320]
#[test]
fn the_flight_record_has_the_deviation_from_the_path() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, LENGTH_NM);
    let full = opened_ft(1.0);
    let half = format!("{:.3}", 100.0 / full);
    for (height_ft, is_corrected, wanted) in [
        (path_ft(1.0) - 100.0, None, half.as_str()),
        (path_ft(1.0) - 1_200.0, None, "1.000"),
        (path_ft(1.0) + 1_200.0, None, "-1.000"),
        (path_ft(1.0), Some(false), ""),
    ] {
        flown.lead_to("MISSED");
        flown.flight.says.is_corrected = is_corrected;
        assert_eq!(flown.recorded(1.0, height_ft), wanted, "{height_ft}");
    }
}

impl Approaching {
    /// What the record of the flight has for the vertical deviation at the end of the next second.
    fn recorded(&mut self, nm: f64, height_ft: f64) -> String {
        let flight = &mut self.flight;
        flight.says.height_ft = Some(height_ft);
        let at = Some(behind(nm));
        let mut last_line = None;
        for _ in 0..=50 {
            flight.now = flight.now.after(STEP);
            let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
            let lent = Lent {
                has_card: true,
                ..Lent::default()
            };
            let line = flight.says.hand(at, now, |readings| {
                let handed = HandedOver::new(last, readings);
                deck.step_with(now, handed, &[], &self.database, lent)
                    .unwrap();
                deck.log(readings, &self.database, 0.0)
                    .map(|logged| logged.line.to_string())
            });
            last_line = line.or(last_line);
        }
        let head = Head.to_string();
        let place = head
            .split(',')
            .position(|column| column.starts_with("VDI/GP/GS"));
        let line = last_line.unwrap();
        line.split(',').nth(place.unwrap()).unwrap().to_owned()
    }
}
