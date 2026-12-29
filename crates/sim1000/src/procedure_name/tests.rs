// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::{Ident, Name as Fixed};

use super::*;

fn procedure(kind: ProcedureKind, title: &str) -> LoadedProcedure {
    LoadedProcedure {
        airport: Ident::new("KAAA").unwrap(),
        key: Fixed::new("KEY").unwrap(),
        title: Fixed::new(title).unwrap(),
        kind,
        guidance: ApproachGuidance::Visual,
        transition: Fixed::new("AROUN").ok(),
        runway: Ident::new("01").ok(),
        is_changed: false,
    }
}

#[test]
fn a_departure_and_an_arrival_have_their_parts_in_the_order_of_flight() {
    use ProcedureKind::{Arrival, Departure};
    let words = |kind, change: fn(&mut LoadedProcedure)| {
        let mut procedure = procedure(kind, "MADE4");
        change(&mut procedure);
        whole(&procedure).words()
    };
    assert_eq!(words(Departure, |_| {}), "KAAA-RW01.MADE4.AROUN");
    assert_eq!(words(Arrival, |_| {}), "KAAA-AROUN.MADE4.RW01");
    let everywhere = |procedure: &mut LoadedProcedure| procedure.runway = None;
    assert_eq!(words(Departure, everywhere), "KAAA-ALL.MADE4.AROUN");
    assert_eq!(words(Arrival, everywhere), "KAAA-AROUN.MADE4.ALL");
    let alone = |procedure: &mut LoadedProcedure| procedure.transition = None;
    assert_eq!(words(Departure, alone), "KAAA-RW01.MADE4");
    assert_eq!(words(Arrival, alone), "KAAA-MADE4.RW01");
}

/// Small letters say that satellites guide, also along the way of a radio aid, and the end says how.
///
/// [2: PRC-034] [2: PRC-035] [2: PRC-036]
#[test]
fn an_approach_says_whether_and_how_satellites_guide_on_it() {
    use ApproachGuidance::{Ils, Lnav, LnavPlusV, LnavVnav, Lp, LpPlusV, Lpv, Ndb, Visual, Vor};
    for (title, guidance, name) in [
        ("RNAV Y 35R", Lpv, ["KAAA-RNAV", "GPS", " Y 35R LPV"]),
        (
            "RNAV (GPS) Y 35R",
            Lnav,
            ["KAAA-RNAV", "GPS", " Y 35R LNAV"],
        ),
        ("RNAV 31", LpPlusV, ["KAAA-RNAV", "GPS", " 31 LP+V"]),
        ("RNAV 31", Lp, ["KAAA-RNAV", "GPS", " 31 LP"]),
        ("RNAV 31", LnavVnav, ["KAAA-RNAV", "GPS", " 31 LNAV/VNAV"]),
        ("VOR 13L", LnavPlusV, ["KAAA-VOR", "GPS", " 13L LNAV+V"]),
        ("VOR 13L", Vor, ["KAAA-VOR 13L", "", ""]),
        ("ILS 17L", Ils, ["KAAA-ILS 17L", "", ""]),
        ("NDB 35L", Ndb, ["KAAA-NDB 35L", "", ""]),
        ("VISUAL 35R", Visual, ["KAAA-VISUAL 35R", "", ""]),
    ] {
        let mut procedure = procedure(ProcedureKind::Approach, title);
        procedure.guidance = guidance;
        assert_eq!(whole(&procedure), Name(name.map(str::to_owned)));
    }
}

/// 02177-03b#fig-5-69, #fig-5-71 and #fig-5-75.
#[test]
fn above_its_points_a_procedure_says_what_it_is() {
    use ProcedureKind::{Approach, Arrival, Departure};
    let words = |kind, runway: Option<&str>| {
        let mut procedure = procedure(kind, "MADE4");
        procedure.runway = runway.and_then(|runway| Ident::new(runway).ok());
        heading(&procedure).words()
    };
    assert_eq!(
        words(Departure, Some("01")),
        "Departure - KAAA-RW01.MADE4.AROUN"
    );
    assert_eq!(
        words(Arrival, Some("01")),
        "Arrival - KAAA-AROUN.MADE4.RW01"
    );
    assert_eq!(words(Arrival, None), "Arrival - KAAA-AROUN.MADE4");
    assert_eq!(words(Approach, Some("01")), "KAAA-MADE4");
}
