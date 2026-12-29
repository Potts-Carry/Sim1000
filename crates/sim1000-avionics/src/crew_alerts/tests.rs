// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use super::*;
use crate::alerts::{Kind, alerts};

fn at(micros: u64) -> Time {
    Time::from_micros(micros)
}

const fn holds(cause: Cause, level: Level) -> Option<Holds> {
    Some(Holds {
        cause,
        level,
        was_there: false,
    })
}

/// The alerts from the top: cause, level, and whether it is acknowledged.
fn shown(alerts: &CrewAlerts) -> Vec<(Cause, Level, bool)> {
    let all = alerts.all();
    all.map(|alert| (alert.cause, alert.level, alert.is_acknowledged))
        .collect()
}

/// The words of the table for each cause: the two tanks together have some of their own.
#[test]
fn there_is_a_cause_for_each_crew_alert_of_the_table() {
    let crew = |kind| {
        let kinds = [Kind::Warning, Kind::Caution, Kind::Advisory, Kind::Safe];
        kinds.contains(&kind)
    };
    let all = alerts().unwrap().map(Result::unwrap);
    let mut texts: Vec<String> = all
        .filter(|alert| crew(alert.kind))
        .map(|alert| alert.text.to_string())
        .collect();
    texts.sort_unstable();
    texts.dedup();
    assert!(texts.contains(&"LOW FUEL L-R".to_string()));
    assert_eq!(Cause::ALL.len(), texts.len() - 1);
    for (place, cause) in Cause::ALL.iter().enumerate() {
        assert!(!Cause::ALL[..place].contains(cause), "{cause:?} twice");
    }
}

#[test]
fn every_cause_at_once_has_its_place() {
    let mut alerts = CrewAlerts::default();
    let all = Cause::ALL.map(|cause| holds(cause, Level::Caution));
    alerts.follow(at(1), &all);
    let causes: Vec<_> = alerts.all().map(|alert| alert.cause).collect();
    assert_eq!(causes, Cause::ALL);
}

#[test]
fn the_heaviest_stand_on_top_and_of_one_level_the_latest() {
    use Cause::{HighVolts, LowFuelLeft, LowFuelRight, OilPressure, ProtectionOff};
    use Level::{Advisory, Caution, Warning};
    let mut alerts = CrewAlerts::default();
    let mut all = Vec::new();
    // An instant that goes back, as when the clock is set, changes nothing in the order.
    for (now, cause, level) in [
        (5, LowFuelLeft, Caution),
        (6, ProtectionOff, Advisory),
        (7, OilPressure, Warning),
        (2, LowFuelRight, Caution),
        (3, HighVolts, Warning),
    ] {
        all.push(holds(cause, level));
        alerts.follow(at(now), &all);
        assert_eq!(alerts.came(), Some(level));
    }
    let causes: Vec<_> = alerts
        .all()
        .map(|alert| (alert.cause, alert.since))
        .collect();
    let expected = [
        (HighVolts, at(3)),
        (OilPressure, at(7)),
        (LowFuelRight, at(2)),
        (LowFuelLeft, at(5)),
        (ProtectionOff, at(6)),
    ];
    assert_eq!(causes, expected);
    // What stays keeps its place and its instant.
    alerts.follow(at(9), &all);
    let still: Vec<_> = alerts
        .all()
        .map(|alert| (alert.cause, alert.since))
        .collect();
    assert_eq!((still, alerts.came()), (expected.to_vec(), None));
}

#[test]
fn a_cause_that_comes_back_is_a_new_alert() {
    let mut alerts = CrewAlerts::default();
    let oil = [holds(Cause::OilPressure, Level::Warning)];
    alerts.follow(at(1), &oil);
    alerts.acknowledge(Level::Warning);
    alerts.follow(at(2), &oil);
    assert!(!alerts.waits(Level::Warning));
    alerts.follow(at(3), &[]);
    assert_eq!(shown(&alerts), []);
    alerts.follow(at(4), &oil);
    assert!(alerts.waits(Level::Warning));
    assert_eq!(alerts.came(), Some(Level::Warning));
}

#[test]
fn the_crew_acknowledges_one_level_at_a_time() {
    let mut alerts = CrewAlerts::default();
    let all = [
        holds(Cause::OilPressure, Level::Warning),
        holds(Cause::LowFuelLeft, Level::Caution),
        holds(Cause::LowFuelRight, Level::Caution),
    ];
    alerts.follow(at(1), &all);
    alerts.acknowledge(Level::Caution);
    assert!(alerts.waits(Level::Warning) && !alerts.waits(Level::Caution));
}

/// [2: ANN-021, ANN-045]
#[test]
fn a_cause_at_two_levels_is_there_once_at_the_higher() {
    let mut alerts = CrewAlerts::default();
    let heat = |level| holds(Cause::PropellerHeat, level);
    alerts.follow(at(1), &[heat(Level::Safe), heat(Level::Caution)]);
    let higher = (Cause::PropellerHeat, Level::Caution, false);
    assert_eq!(shown(&alerts), [higher]);
    alerts.follow(at(2), &[heat(Level::Caution), heat(Level::Safe)]);
    assert_eq!(shown(&alerts), [higher]);
}

/// [2: ANN-023]
#[test]
fn one_that_rises_is_to_be_acknowledged_again_and_one_that_falls_is_not() {
    let mut alerts = CrewAlerts::default();
    let two = |level| {
        [
            holds(Cause::LowVacuum, level),
            holds(Cause::StandbyBattery, Level::Caution),
        ]
    };
    alerts.follow(at(1), &[holds(Cause::LowVacuum, Level::Advisory)]);
    alerts.acknowledge(Level::Advisory);
    alerts.follow(at(2), &[holds(Cause::LowVacuum, Level::Warning)]);
    let battery = (Cause::StandbyBattery, Level::Caution, true);
    let vacuum = |level, is_acknowledged| (Cause::LowVacuum, level, is_acknowledged);
    assert_eq!(shown(&alerts), [vacuum(Level::Warning, false)]);
    assert_eq!(alerts.came(), Some(Level::Warning));
    alerts.acknowledge(Level::Warning);
    alerts.follow(at(3), &two(Level::Warning));
    let risen: Vec<_> = alerts.all().map(|alert| alert.has_risen).collect();
    assert_eq!(risen, [true, false]);
    alerts.acknowledge(Level::Caution);
    // It falls to the top of its new group, though the other one there came later than it did.
    alerts.follow(at(4), &two(Level::Caution));
    assert_eq!(shown(&alerts), [vacuum(Level::Caution, true), battery]);
    assert_eq!(alerts.came(), None);
    assert!(!alerts.all().any(|alert| alert.has_risen));
}

#[test]
fn one_that_falls_before_the_crew_has_acknowledged_it_still_waits_and_does_not_come_anew() {
    let mut alerts = CrewAlerts::default();
    alerts.follow(at(1), &[holds(Cause::LowVacuum, Level::Warning)]);
    alerts.follow(at(2), &[holds(Cause::LowVacuum, Level::Caution)]);
    let low = (Cause::LowVacuum, Level::Caution, false);
    assert_eq!((shown(&alerts), alerts.came()), (std::vec![low], None));
}

#[test]
fn what_was_there_before_and_what_is_safe_need_no_acknowledgement() {
    let mut alerts = CrewAlerts::default();
    let before = Holds {
        cause: Cause::OilPressure,
        level: Level::Warning,
        was_there: true,
    };
    alerts.follow(
        at(1),
        &[Some(before), holds(Cause::PropellerHeat, Level::Safe)],
    );
    assert!(alerts.all().all(|alert| alert.is_acknowledged));
    assert_eq!((alerts.all().count(), alerts.came()), (2, None));
}

/// [2: ANN-005, ANN-011]
#[test]
fn of_four_levels_the_heavier_stands_higher_and_in_each_the_latest_on_top() {
    use Level::{Advisory, Caution, Safe, Warning};
    let mut alerts = CrewAlerts::default();
    let mut all = Vec::new();
    // The lightest come first, two of each level.
    let come = [
        (Cause::PropellerHeat, Safe),
        (Cause::ProtectionConfigured, Safe),
        (Cause::ProtectionOff, Advisory),
        (Cause::AileronTrim, Advisory),
        (Cause::LowFuelLeft, Caution),
        (Cause::LowFuelRight, Caution),
        (Cause::OilPressure, Warning),
        (Cause::HighVolts, Warning),
    ];
    for (now, (cause, level)) in (1..).zip(come) {
        all.push(holds(cause, level));
        alerts.follow(at(now), &all);
    }
    let from_the_top: Vec<_> = alerts.all().map(|alert| alert.cause).collect();
    let wanted: Vec<_> = come.iter().rev().map(|(cause, _)| *cause).collect();
    assert_eq!(from_the_top, wanted);
}
