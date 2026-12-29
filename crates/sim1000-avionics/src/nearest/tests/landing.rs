// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the list has of an airport for a landing.

use super::*;

const BOTH: FrequencyUse = FrequencyUse::TalkAndListen;

fn landing(field: Field) -> Landing {
    let mut crew = Crew::new(AIRPORTS, around(vec![field], Vec::new()));
    crew.at(0.0);
    crew.nearest.chosen().unwrap().landing.unwrap()
}

/// The tower goes before the common frequency, and one on which nobody hears the crew is none.
///
/// [2: WPT-109]
#[test]
fn it_has_the_frequency_on_which_a_crew_talks() {
    let services = [
        ("ASOS", 121_225, FrequencyUse::ReceiveOnly),
        ("Ground", 121_900, BOTH),
        ("UNICOM", 122_700, BOTH),
        ("CTAF", 122_800, BOTH),
        ("Tower", 118_300, BOTH),
    ];
    // Without the last ones there is always the next.
    for (count, khz) in [
        (0, None),
        (1, None),
        (2, Some(121_900)),
        (3, Some(122_700)),
        (4, Some(122_800)),
        (5, Some(118_300)),
    ] {
        let field = Field {
            services: services[..count].to_vec(),
            ..field("KTOP", 1.0, 5_000.0)
        };
        let talk = landing(field).talk;
        assert_eq!(talk.map(|talk| talk.khz), khz, "{count}");
    }
    let field = Field {
        services: vec![("Lakes Tower", 118_300, BOTH), ("tower", 119_700, BOTH)],
        ..field("KTOP", 1.0, 5_000.0)
    };
    let talk = landing(field).talk.unwrap();
    assert_eq!((talk.service.as_str(), talk.khz), ("tower", 119_700));
}

/// The armed forces have others besides, to which no radio of the panel can be tuned.
#[test]
fn a_frequency_that_the_radios_do_not_have_is_none() {
    let of = |services: &[(&'static str, u32, FrequencyUse)]| {
        let field = Field {
            services: services.to_vec(),
            ..field("KTOP", 1.0, 5_000.0)
        };
        landing(field).talk.map(|talk| talk.khz)
    };
    let tower = ("Tower", 257_800, BOTH);
    assert_eq!(of(&[tower]), None);
    assert_eq!(of(&[tower, ("Tower", 118_300, BOTH)]), Some(118_300));
}

/// The longest runway comes first in the database.
#[test]
fn it_has_the_longest_runway() {
    let mut long = field("KTOP", 1.0, 5_700.0);
    long.runways.push((3_901.0, RunwaySurface::Hard));
    assert_eq!(landing(long).longest_ft, Some(5_700.0));
}

/// A departure is no way to approach, and an airport without an approach is one for visual rules.
///
/// [2: WPT-109]
#[test]
fn it_has_the_best_approach() {
    use ApproachGuidance::{Ils, Lnav, Localizer, Lpv, Ndb, Visual, Vor};
    let of = |all: &[(ProcedureKind, ApproachGuidance)]| {
        let field = Field {
            procedures: all.to_vec(),
            ..field("KTOP", 1.0, 5_000.0)
        };
        landing(field).approach.map(Approach::name)
    };
    assert_eq!(of(&[]), Some("VFR"));
    assert_eq!(of(&[(ProcedureKind::Departure, Ils)]), Some("VFR"));
    let approaches = [
        (Visual, "VFR"),
        (Ndb, "NDB"),
        (Vor, "VOR"),
        (Localizer, "LOC"),
        (Lnav, "RNA"),
        (Lpv, "RNA"),
        (Ils, "ILS"),
    ];
    let approaches = approaches.map(|(guidance, name)| ((ProcedureKind::Approach, guidance), name));
    for count in 1..=approaches.len() {
        let all: Vec<_> = approaches[..count].iter().map(|(one, _)| *one).collect();
        assert_eq!(of(&all), Some(approaches[count - 1].1));
    }
}

/// The installed databases do not vouch for having all approaches.
///
/// [2: WPT-109]
#[test]
fn an_approach_that_the_database_may_lack_is_not_taken_for_none() {
    use ApproachGuidance::{Ils, Visual};
    for (guidance, name) in [(Visual, None), (Ils, Some("ILS"))] {
        let procedures = vec![(ProcedureKind::Approach, guidance)];
        let field = Field {
            procedures,
            ..field("KTOP", 1.0, 5_000.0)
        };
        let database = around(vec![field], Vec::new());
        database.mood.set(Mood::IsPartial);
        let mut approach = None;
        let taken = database.airport("KTOP", &mut |airport| {
            approach = Landing::at(airport, &database).approach;
        });
        assert_eq!(taken, Ok(true));
        assert_eq!(approach.map(Approach::name), name);
    }
}

/// It may be one with instruments, unless there is such a one beside it.
///
/// [2: WPT-109]
#[test]
fn an_approach_that_cannot_be_read_is_not_taken_for_none() {
    use ApproachGuidance::{Visual, Vor};
    for (approaches, best) in [
        (vec![], None),
        (vec![Visual], None),
        (vec![Vor], Some("VOR")),
    ] {
        let of_an_approach = |guidance| (ProcedureKind::Approach, guidance);
        let field = Field {
            procedures: approaches.into_iter().map(of_an_approach).collect(),
            lacks_one: true,
            ..field("KTOP", 1.0, 5_000.0)
        };
        assert_eq!(landing(field).approach.map(Approach::name), best);
    }
}

/// Without procedures nobody knows whether there is an approach, and the list does not say that there is none.
#[test]
fn a_database_without_procedures_tells_no_approach() {
    use crate::waypoint::tests::{Few, point};
    let mut airport = point("KTOP", PointKind::Airport, 0.1);
    airport.longest_runway_ft = Some(4_000.0);
    let few = Few(vec![(airport, "")]);
    let mut landing = None;
    few.airport("KTOP", &mut |airport| {
        landing = Some(Landing::at(airport, &few));
    })
    .unwrap();
    let landing = landing.unwrap();
    assert_eq!((landing.approach, landing.talk), (None, None));
    assert_eq!(landing.longest_ft, Some(4_000.0));
}
