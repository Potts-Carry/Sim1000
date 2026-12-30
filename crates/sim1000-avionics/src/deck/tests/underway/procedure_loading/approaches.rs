// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Approaches: the list, what is asked before one is loaded, and the way down a visual one.

use avionics_base::earth::FEET_PER_NM;

use super::*;
use crate::flight_plan::{Approach, Phase};

impl Crew {
    /// Chooses this approach and its transition, and goes to the button.
    pub(super) fn choose_approach(&mut self, title: &str, transition: &str, button: Cursor) {
        self.open(ProcedureKind::Approach);
        self.work(&[Act::Enter]);
        self.pick(title);
        if self.loading().list.is_some() {
            self.pick(transition);
        }
        assert_eq!(self.loading().cursor, Cursor::Minimum);
        self.go_to(button);
    }

    /// Loads it, and says yes to what is asked.
    pub(super) fn load_approach(&mut self, title: &str, transition: &str, button: Cursor) {
        self.choose_approach(title, transition, button);
        self.work(&[Act::Enter]);
        if self.is_open() && !matches!(self.loading().over, Some(Over::Trouble(_))) {
            self.work(&[Act::Enter]);
        }
        assert!(!self.is_open(), "{:?}", self.loading().over);
    }
}

/// By satellites, by a radio aid and by sight; those of a radio aid stand by its kind, and by the runway among
/// themselves.
///
/// [2: PRC-037]
#[test]
fn the_list_has_all_approaches_in_the_order_of_their_aids() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        assert_eq!(
            crew.list(),
            [
                "ILS 36",
                "RNAV 18",
                "RNAV Y 36",
                "VOR 18",
                "VOR 36",
                "NDB 36",
                "VISUAL 18",
                "VISUAL 36"
            ]
        );
    }
}

/// [2: PRC-030]
#[test]
fn a_new_approach_replaces_the_one_that_is_there() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        for (title, transition) in [
            ("RNAV 18", "BEGIN"),
            ("ILS 36", "BEGIN"),
            ("VISUAL 36", "STRAIGHT"),
        ] {
            crew.load_approach(title, transition, Cursor::Load);
            assert_eq!(crew.loaded(), [None, None, Some(title.to_owned())]);
        }
    }
}

/// The one that is loaded is not flown until the crew says so. The other button begins with its first waypoint.
///
/// [2: PRC-075]
#[test]
fn an_approach_is_loaded_alone_or_flown_at_once() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.flight.activate(1);
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Load);
        assert_eq!(crew.flight.goal(), "ONE");
        assert_eq!(
            crew.legs()[3..],
            ["BBBB", "OTHER", "FINAL", "RW36", "GOING"]
        );
        crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Activate);
        assert_eq!(crew.flight.goal(), "BEGIN");
    }
}

/// Without a transition the crew is led to the final course, which begins at once.
#[test]
fn an_approach_by_vectors_begins_with_its_final_course() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_approach("RNAV Y 36", "-", Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.flight.goal(), "FINAL");
        let guidance = crew.flight.deck.navigation();
        let guidance = guidance.guidance(LatLon::new(3.0, 0.1)).unwrap();
        assert!((wrap_360(guidance.course_deg + 5.0) - 5.0).abs() < 0.1);
    }
}

/// The airport stays before the approach, and is flown over: its leg ends there and does not begin a turn before
/// it.
///
/// [2: PRC-078]
#[test]
fn without_an_arrival_the_airport_is_flown_over_before_the_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
        let plan = crew.flight.deck.navigation().plan();
        let place = crew.legs().iter().position(|name| name == "BBBB").unwrap();
        assert!(plan.legs()[place].leg().overfly);
        assert_eq!(named(&plan.legs()[place + 1]), "BEGIN");
        crew.open(ProcedureKind::Arrival);
        crew.work(&[Act::Enter]);
        crew.pick("DOWN1");
        crew.work(&[Act::Enter]);
        assert!(
            !crew.legs().contains(&"BBBB".to_owned()),
            "{:?}",
            crew.legs()
        );
    }
}

/// `Yes` is highlighted. Loading goes on with it, and with the other answer nothing is loaded and the page stays.
///
/// [2: PRC-077]
#[test]
fn an_approach_by_a_radio_aid_is_asked_about() {
    for on in BOTH {
        for title in ["ILS 36", "VOR 18", "NDB 36"] {
            let (mut crew, _) = crew(on, &[&two_points]);
            let changes = crew.flight.deck.counted.plan.changes();
            crew.choose_approach(title, "BEGIN", Cursor::Load);
            crew.work(&[Act::Enter]);
            let asked = |is_yes| {
                Some(Over::Monitoring {
                    is_yes,
                    flies: false,
                })
            };
            assert_eq!(crew.loading().over, asked(true));
            crew.work(&[Act::LargeFms(1)]);
            assert_eq!(crew.loading().over, asked(false));
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loading().over, None);
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Clear]);
            assert_eq!((crew.is_open(), crew.loading().over), (true, None));
            assert_eq!(crew.flight.deck.counted.plan.changes(), changes);
            assert_eq!(crew.loaded(), [None, None, None]);
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loaded(), [None, None, Some(title.to_owned())]);
        }
        // One that satellites guide, by themselves or beside the aid, is not asked about.
        for title in ["RNAV 18", "VOR 36"] {
            let (mut crew, _) = crew(on, &[&two_points]);
            crew.choose_approach(title, "BEGIN", Cursor::Load);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loaded(), [None, None, Some(title.to_owned())]);
        }
    }
}

/// The threshold of runway 36 is known with its course, and that is all there is of this approach.
///
/// [2: PRC-071] [2: PRC-072] [2: PRC-073] [2: PRC-109]
#[test]
fn a_visual_approach_is_made_from_its_runway() {
    let threshold = LatLon::new(3.98, 0.0);
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        crew.pick("VISUAL 36");
        assert_eq!(crew.list(), ["STRAIGHT", "-"]);
        let lines = |crew: &Crew| -> Vec<_> {
            let lines = sequence(&crew.loading());
            lines.into_iter().map(|(word, _, nm)| (word, nm)).collect()
        };
        let line = |word: &str, nm| (word.to_owned(), nm);
        assert_eq!(
            lines(&crew),
            [
                line("STRGHT", None),
                line("FINAL", Some(2.5)),
                line("RW36", Some(1.0)),
                line("MANSEQ", None)
            ]
        );
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(
            lines(&crew)[1..],
            [line("RW36", Some(1.0)), line("MANSEQ", None)]
        );
        crew.work(&[Act::SmallFms(-1), Act::Enter]);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        let plan = crew.flight.deck.navigation().plan();
        let legs: Vec<_> = plan.legs().iter().skip(4).collect();
        let roles: Vec<_> = legs.iter().map(|leg| (named(leg), leg.role())).collect();
        let role = |name: &str, role| (name.to_owned(), role);
        assert_eq!(
            roles,
            [
                role("STRGHT", FixRole::Enroute),
                role("FINAL", FixRole::Final),
                role("RW36", FixRole::MissedApproachPoint),
                role("MANSEQ", FixRole::Missed)
            ]
        );
        for (leg, nm) in legs.iter().zip([3.5, 1.0, 0.0]) {
            let away = leg
                .point()
                .unwrap()
                .at
                .distance_nm(threshold.moved(180.0, nm));
            assert!(away < 0.01, "{away}");
        }
    }
}

/// `OK` is highlighted, and until it is confirmed nothing is loaded.
///
/// [2: PRC-074]
#[test]
fn a_visual_approach_is_loaded_once_the_crew_has_taken_note_of_the_obstacles() {
    for on in BOTH {
        for button in [Cursor::Load, Cursor::Activate] {
            let flies = button == Cursor::Activate;
            let (mut crew, _) = crew(on, &[&two_points]);
            crew.choose_approach("VISUAL 18", "STRAIGHT", button);
            crew.work(&[Act::Enter]);
            assert_eq!(
                crew.loading().over,
                Some(Over::Obstacles {
                    is_yes: true,
                    flies
                })
            );
            crew.work(&[Act::SmallFms(1), Act::Enter]);
            assert_eq!(crew.loaded(), [None, None, None]);
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loaded(), [None, None, Some("VISUAL 18".to_owned())]);
            let active = crew.flight.deck.navigation().active();
            let goal = active.map(|active| named(active.leg()));
            assert_eq!(goal, flies.then(|| "STRGHT".to_owned()));
        }
    }
}

/// The station and its frequency stand on the page where the database tells them, and a radio here can be tuned to it.
///
/// [2: PRC-079]
#[test]
fn the_page_has_the_frequency_of_the_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Approach);
        assert_eq!(crew.loading().frequency, None);
        crew.work(&[Act::Enter]);
        let told = |crew: &Crew| {
            let (name, khz) = crew.loading().frequency?;
            Some((name.as_str().to_owned(), khz))
        };
        assert_eq!(told(&crew), Some(("ILOC".to_owned(), 110_300)));
        crew.work(&[Act::SmallFms(3)]);
        assert_eq!(crew.chosen()[0], "VOR 18");
        assert_eq!(told(&crew), Some(("VVV".to_owned(), 113_400)));
        crew.work(&[Act::SmallFms(-1)]);
        assert_eq!(told(&crew), None);
    }
}

/// Its one option is highlighted. An approach by a radio aid is asked about here too.
///
/// [2: PRC-085]
#[test]
fn the_menu_loads_and_flies_the_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_approach("RNAV Y 36", "BEGIN", Cursor::Load);
        crew.work(&[Act::Menu]);
        let menu = crew.loading().menu().unwrap();
        assert_eq!(menu.chosen(), Some("Load & Activate Approach"));
        crew.work(&[Act::Clear]);
        assert_eq!(crew.loading().menu(), None);
        crew.work(&[Act::Menu]);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        assert_eq!(crew.flight.goal(), "BEGIN");
        crew.choose_approach("ILS 36", "BEGIN", Cursor::Load);
        crew.work(&[Act::Menu]);
        crew.work(&[Act::Enter]);
        let asked = Some(Over::Monitoring {
            is_yes: true,
            flies: true,
        });
        assert_eq!(crew.loading().over, asked);
    }
}

/// Nothing is chosen yet, and the other pages have no menu.
///
/// [2: PRC-085 invalid]
#[test]
fn the_menu_loads_nothing_before_an_approach_is_chosen() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Menu]);
        assert_eq!(crew.loading().menu().unwrap().chosen(), None);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().menu(), None);
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Clear]);
        crew.open(ProcedureKind::Arrival);
        crew.work(&[Act::Menu]);
        assert_eq!(crew.loading().menu(), None);
    }
}

/// From the page to the threshold: the approach begins two miles before the final fix, and beside the threshold the
/// scale is that of 350 feet, which the path point has here and which one without it gets.
///
/// [2: PFD-266]
#[test]
fn an_approach_from_the_page_is_flown_with_its_own_scale() {
    const BESIDE_NM: f64 = 0.03;
    const FAR_NM: f64 = 0.1;
    for (title, transition, level) in [
        ("RNAV Y 36", "BEGIN", Approach::Lpv),
        ("VISUAL 36", "STRAIGHT", Approach::Visual),
    ] {
        let (mut crew, _) = crew(Display::Flight, &[&two_points]);
        crew.load_approach(title, transition, Cursor::Activate);
        let course = |crew: &Crew| {
            let unit = crew.flight.deck.flight_display().unwrap().unit;
            unit.shown().course.either()
        };
        let mut phases = Vec::new();
        let mut at = LatLon::new(3.4, 0.0);
        while at.lat_deg < 3.979 {
            at = at.moved(0.0, FAR_NM);
            crew.flight.at = Some(at);
            crew.work(&[]);
            let phase = course(&crew).phase.unwrap();
            if phases.last() != Some(&phase) {
                phases.push(phase);
            }
        }
        assert_eq!(
            phases.last(),
            Some(&Phase::Approach(level)),
            "{title}: {phases:?}"
        );
        assert_eq!(crew.flight.goal(), "RW36");
        crew.flight.at = Some(LatLon::new(3.98, 0.0).moved(90.0, BESIDE_NM));
        crew.work(&[]);
        let now = course(&crew);
        let full_nm = now.across_nm.unwrap() / -now.deviation.unwrap().right();
        assert!(
            (full_nm * FEET_PER_NM - 350.0).abs() < 2.0,
            "{title}: {full_nm}"
        );
    }
}
