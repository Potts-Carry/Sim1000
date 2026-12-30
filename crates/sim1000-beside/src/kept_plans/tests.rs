// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::PathBuf;
use std::time::Duration;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Airframe, Message, Reading, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::deck::{Deck, Lent};
use sim1000_cockpit::stored_plans;

use super::*;
use crate::folder::Folder;

/// A plan from A to B in the form that the files of the crews have. It is not to be written anew when this fails: those
/// files would be lost.
fn plan(ends: [(&str, f64); 2]) -> String {
    let end = |(ident, lat_deg): (&str, f64)| {
        format!(
            r#"{{"airport":{{"ident":"{ident}","region":"","kind":"Airport",
            "at":{{"lat_deg":{lat_deg:?},"lon_deg":7.0}},"is_locked":false}},
            "runway":null,"altitude":{{"low":null,"high":null,"is_level":false}}}}"#
        )
    };
    let [from, to] = ends.map(end);
    format!(r#"{{"name":"","origin":{from},"destination":{to},"legs":[],"procedures":[]}}"#)
}

/// The file with these plans.
fn text(plans: &[(&str, String)]) -> String {
    let plans = plans.iter().map(|(key, plan)| format!("\"{key}\":{plan}"));
    let plans: Vec<_> = plans.collect();
    format!(r#"{{"plans":{{{}}}}}"#, plans.join(","))
}

/// The file with a plan at the first number and one at the last.
pub fn two() -> String {
    text(&[
        ("1", plan([("AAAA", 0.0), ("BBBB", 1.0)])),
        ("99", plan([("CCCC", 2.0), ("DDDD", 3.0)])),
    ])
}

pub fn file(folder: &Folder) -> PathBuf {
    folder.file("flight_plans.json")
}

/// The numbers of the plans in the file there.
pub fn numbers_blocking(folder: &Folder) -> Vec<usize> {
    let mut stored = stored_plans().unwrap();
    KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    let all = listed(&mut stored).into_iter();
    all.map(|(number, _)| number).collect()
}

/// The numbers of the plans that there are, with their ends.
fn listed(stored: &mut StoredPlans) -> Vec<(usize, String)> {
    let plans = (0..PLANS).filter_map(|place| {
        let plan = stored.kept(place)?;
        let [from, to] = [plan.origin?, plan.destination?].map(|end| end.airport.ident);
        Some((place + 1, format!("{} {}", &*from, &*to)))
    });
    plans.collect()
}

fn named(plans: &[(usize, &str)]) -> Vec<(usize, String)> {
    let plans = plans.iter();
    plans.map(|(at, ends)| (*at, (*ends).to_owned())).collect()
}

/// What a program begins with that finds this `text`, and whether it says that something is lost.
fn found(folder: &Folder, text: &str) -> (Vec<(usize, String)>, bool) {
    std::fs::write(file(folder), text).unwrap();
    let mut stored = stored_plans().unwrap();
    let kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    (listed(&mut stored), kept.is_lost())
}

/// Each is at the number again that the crew knows it by.
///
/// [2: FPL-249 normal]
#[test]
fn what_the_crew_has_stored_is_there_with_the_next_start() {
    let folder = Folder::new("plans");
    let mut stored = stored_plans().unwrap();
    let mut kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    assert!(!kept.is_lost() && listed(&mut stored).is_empty());
    let there = named(&[(1, "AAAA BBBB"), (99, "CCCC DDDD")]);
    let other = Folder::new("plans-other");
    assert_eq!(found(&other, &two()), (there.clone(), false));
    std::fs::write(file(&other), two()).unwrap();
    let from = KeptPlans::read_blocking(Some(&other.0), Some(&mut stored));
    assert!(!from.is_lost());
    kept.keep_blocking(Some(&mut stored));
    let mut again = stored_plans().unwrap();
    let kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut again));
    assert_eq!((listed(&mut again), kept.is_lost()), (there, false));
    for place in 0..PLANS {
        assert_eq!(again.kept(place), stored.kept(place));
    }
}

/// While the flight goes on they are written when one has changed, and not sooner than half a minute after the last
/// time.
///
/// [2: FPL-249 normal]
#[test]
fn a_program_that_breaks_off_loses_half_a_minute() {
    let folder = Folder::new("plans-now");
    std::fs::write(file(&folder), two()).unwrap();
    let mut stored = stored_plans().unwrap();
    let mut kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    let begun = Instant::now();
    let after = |seconds| begun + Duration::from_secs(seconds);
    // The file is as they are, and stays as somebody has written it.
    kept.go_on_blocking(begun, Some(&mut stored));
    assert_eq!(std::fs::read_to_string(file(&folder)).unwrap(), two());
    let plan = stored.kept(0).unwrap().clone();
    stored.put_back(1, &plan).unwrap();
    kept.go_on_blocking(after(1), Some(&mut stored));
    assert_eq!(numbers_blocking(&folder), [1, 2, 99]);
    stored.put_back(2, &plan).unwrap();
    kept.go_on_blocking(after(30), Some(&mut stored));
    assert_eq!(numbers_blocking(&folder), [1, 2, 99]);
    kept.go_on_blocking(after(31), Some(&mut stored));
    assert_eq!(numbers_blocking(&folder), [1, 2, 3, 99]);
}

/// The others are there, and the file is left to whoever wants to look into it.
///
/// [2: FPL-249 invalid] [2: ANN-109]
#[test]
fn one_that_cannot_be_read_is_lost_alone() {
    let folder = Folder::new("plans-damaged");
    let sound = || plan([("AAAA", 0.0), ("BBBB", 1.0)]);
    let there = named(&[(2, "AAAA BBBB")]);
    for (number, damaged) in [
        // Beyond the pole, or no plan at all.
        ("1", plan([("AAAA", 91.0), ("BBBB", 1.0)])),
        ("1", "{}".to_owned()),
        ("1", "7".to_owned()),
        ("1", sound().replace("Airport", "Harbour")),
        // There are 99, and none has the number zero.
        ("0", sound()),
        ("100", sound()),
        ("two", sound()),
    ] {
        let text = text(&[(number, damaged), ("2", sound())]);
        assert_eq!(found(&folder, &text), (there.clone(), true), "{text}");
        let aside = folder.file("flight_plans.unusable.json");
        assert_eq!(std::fs::read_to_string(aside).unwrap(), text);
        assert!(!file(&folder).exists());
    }
    // Of a file that breaks off nobody knows where.
    let cut = two();
    let (cut, _) = cut.split_at(cut.len() - 1);
    assert!(found(&folder, cut).1);
}

/// The file with the active plan, changed so many seconds ago.
fn active_since(seconds: u64) -> String {
    let changed = clock().as_secs() - seconds;
    let plan = plan([("AAAA", 0.0), ("BBBB", 1.0)]);
    format!(r#"{{"plans":{{}},"active":{{"plan":{plan},"changed_utc_s":{changed}}}}}"#)
}

/// How long ago the active plan was changed that a program begins with, which finds this `text`, in whole minutes.
fn active_found(folder: &Folder, text: &str) -> Option<u64> {
    std::fs::write(file(folder), text).unwrap();
    let mut stored = stored_plans().unwrap();
    KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    let (plan, age) = stored.active()?;
    assert_eq!(&*plan.origin.unwrap().airport.ident, "AAAA");
    Some(age.as_secs() / 60)
}

/// The time goes on while no program runs, and a program that has not touched the plan leaves its time as it is.
///
/// [2: FPL-250 normal]
#[test]
fn the_active_plan_is_kept_with_the_time_of_its_last_change() {
    let folder = Folder::new("plans-active");
    let hour = 3_600;
    assert_eq!(active_found(&folder, &active_since(hour)), Some(60));
    let mut stored = stored_plans().unwrap();
    let mut kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    // It is written with the others, as one of those is another one now.
    let plan = stored.active().unwrap().0.clone();
    stored.put_back(0, &plan).unwrap();
    kept.keep_blocking(Some(&mut stored));
    let text = std::fs::read_to_string(file(&folder)).unwrap();
    assert_eq!(numbers_blocking(&folder), [1]);
    assert_eq!(active_found(&folder, &text), Some(60));
    // The clock was set back.
    let later = active_since(hour).replace("\"changed_utc_s\":", "\"changed_utc_s\":9");
    assert_eq!(active_found(&folder, &later), Some(0));
}

/// The deck of an aircraft that is in the air as it gets its power has no use for the plan of before, and it goes from
/// the file too.
///
/// [2: FPL-250 failure]
#[test]
fn an_active_plan_that_the_deck_drops_is_kept_no_longer() {
    let folder = Folder::new("plans-active-dropped");
    std::fs::write(file(&folder), active_since(60)).unwrap();
    let mut stored = stored_plans().unwrap();
    let mut kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    assert!(stored.active().is_some());
    let airframe = Airframe {
        on_ground: Reading::told(false),
        ..Airframe::default()
    };
    let now = Time::START;
    let readings = Readings {
        airframe: Some(Message::measured(now, UnitKind::Airframe, 1, airframe)),
        ..Readings::NONE
    };
    let lent = Lent {
        stored: Some(&mut stored),
        ..Lent::default()
    };
    let handed = HandedOver::new(Events::new().last(), &readings);
    let mut deck = Box::<Deck>::default();
    deck.step_with(now, handed, &[], &EmptyNavDb, lent).unwrap();
    assert!(stored.active().is_none());
    kept.keep_blocking(Some(&mut stored));
    let text = std::fs::read_to_string(file(&folder)).unwrap();
    assert_eq!(active_found(&folder, &text), None);
}

/// The stored ones are there, and the crew is told.
///
/// [2: FPL-250 invalid]
#[test]
fn an_active_plan_that_cannot_be_read_is_lost_alone() {
    let folder = Folder::new("plans-active-damaged");
    let sound = text(&[("2", plan([("AAAA", 0.0), ("BBBB", 1.0)]))]);
    let north = plan([("AAAA", 91.0), ("BBBB", 1.0)]);
    for damaged in [
        "7".to_owned(),
        format!(r#"{{"plan":{north},"changed_utc_s":1}}"#),
    ] {
        let plans = sound.trim_end_matches('}').to_owned();
        let closes = "}".repeat(sound.len() - plans.len() - 1);
        let text = format!(r#"{plans}{closes},"active":{damaged}}}"#);
        assert_eq!(found(&folder, &text), (named(&[(2, "AAAA BBBB")]), true));
        assert_eq!(active_found(&folder, &text), None);
    }
}

/// What is left of a damaged file is in the next one at once.
///
/// [2: FPL-249 invalid]
#[test]
fn what_is_left_is_kept_again() {
    let folder = Folder::new("plans-left");
    let sound = plan([("AAAA", 0.0), ("BBBB", 1.0)]);
    let text = text(&[("1", "7".to_owned()), ("2", sound)]);
    std::fs::write(file(&folder), text).unwrap();
    let mut stored = stored_plans().unwrap();
    let mut kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut stored));
    kept.go_on_blocking(Instant::now(), Some(&mut stored));
    let mut again = stored_plans().unwrap();
    let kept = KeptPlans::read_blocking(Some(&folder.0), Some(&mut again));
    let there = named(&[(2, "AAAA BBBB")]);
    assert_eq!((listed(&mut again), kept.is_lost()), (there, false));
}

/// Without a folder, with one that cannot be, and without the room for plans the program flies all the same.
///
/// [2: FPL-249 failure]
#[test]
fn without_a_place_for_them_nothing_stops() {
    let folder = Folder::new("plans-nowhere");
    let taken = folder.file("taken");
    std::fs::write(&taken, "a file").unwrap();
    let inside = taken.join("memory");
    let mut stored = stored_plans().unwrap();
    for place in [None, Some(inside.as_path())] {
        for mut stored in [Some(&mut *stored), None] {
            let mut kept = KeptPlans::read_blocking(place, stored.as_deref_mut());
            let begun = Instant::now();
            kept.go_on_blocking(begun, stored.as_deref_mut());
            kept.go_on_blocking(begun + Duration::from_secs(60), stored.as_deref_mut());
            kept.keep_blocking(stored);
        }
    }
    assert_eq!(folder.count(), 1);
}
