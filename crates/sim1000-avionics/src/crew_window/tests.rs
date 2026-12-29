// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use avionics_base::readings::Readings;
use avionics_base::time::{STEP, Time};

use super::*;
use crate::alerts::{Kind, alerts};
use crate::crew_alerts::Holds;
use crate::engine_strip::Counted;
use crate::unit::{Act, FlightUnit};

const fn holds(cause: Cause, level: Level) -> Option<Holds> {
    Some(Holds {
        cause,
        level,
        was_there: false,
    })
}

/// These alerts, all of which came at once.
fn with(all: &[Option<Holds>]) -> CrewAlerts {
    let mut alerts = CrewAlerts::default();
    alerts.follow(Time::START, all);
    alerts
}

fn said(window: &CrewWindow) -> Vec<&'static str> {
    let lines = window.lines.iter().flatten();
    lines.map(|line| line.words).collect()
}

/// Two warnings over thirteen others: every cause but the one that shares its line with the other tank.
fn too_many() -> CrewAlerts {
    let level = |cause| match cause {
        Cause::OilPressure | Cause::LowVolts => Level::Warning,
        _ => Level::Advisory,
    };
    let but = Cause::ALL.map(|cause| {
        let is_there = cause != Cause::LowFuelRight;
        holds(cause, level(cause)).filter(|_| is_there)
    });
    with(&but)
}

/// Each cause says what the table has for it, and the table has nothing else for the crew.
#[test]
fn an_alert_has_the_words_of_the_table() {
    let mut ours: Vec<_> = Cause::ALL.map(words).to_vec();
    ours.push(BOTH_TANKS);
    let kinds = [Kind::Warning, Kind::Caution, Kind::Advisory, Kind::Safe];
    let all = alerts().unwrap().map(Result::unwrap);
    let mut table: Vec<_> = all
        .filter(|alert| kinds.contains(&alert.kind))
        .map(|alert| alert.text)
        .collect();
    for all in [&mut ours, &mut table] {
        all.sort_unstable();
    }
    table.dedup();
    assert_eq!(ours, table);
}

/// [2: ANN-331]
#[test]
fn both_tanks_have_one_line_which_waits_until_both_are_acknowledged() {
    let [left, right] =
        [Cause::LowFuelLeft, Cause::LowFuelRight].map(|cause| holds(cause, Level::Caution));
    let mut alerts = with(&[left]);
    let shown = |alerts: &CrewAlerts| {
        let window = Scroll::default().window(alerts, false);
        let lines = window.lines.into_iter().flatten();
        lines
            .map(|line| (line.words, line.is_acknowledged))
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(&alerts), [("LOW FUEL L", false)]);
    alerts.acknowledge(Level::Caution);
    alerts.follow(Time::START, &[left, right]);
    assert_eq!(shown(&alerts), [("LOW FUEL L-R", false)]);
    alerts.acknowledge(Level::Caution);
    assert_eq!(shown(&alerts), [("LOW FUEL L-R", true)]);
    // The tank that is still low is nothing new.
    alerts.follow(Time::START, &[right]);
    assert_eq!(shown(&alerts), [("LOW FUEL R", true)]);
}

/// [2: ANN-002 limit]
#[test]
fn twelve_lines_have_room_and_nothing_to_scroll() {
    let all: Vec<_> = Cause::ALL[4..]
        .iter()
        .map(|cause| holds(*cause, Level::Advisory))
        .collect();
    // Of these twelve both tanks have one line, and with one more there are twelve.
    let mut twelve = all.clone();
    twelve.push(holds(Cause::HighVolts, Level::Advisory));
    let alerts = with(&twelve);
    let window = Scroll::default().window(&alerts, false);
    assert_eq!((said(&window).len(), window.away), (12, [0, 0]));
    for key in [KEY, UP, DOWN] {
        let state = Scroll::default().state(key, &alerts);
        assert_eq!(state, Some(KeyState::Unavailable), "{key}");
    }
}

/// [2: ANN-012] [2: SYS-159] [2: SYS-160]
#[test]
fn the_warnings_stay_while_the_others_scroll() {
    let alerts = too_many();
    let mut scroll = Scroll::default();
    let states = |scroll: Scroll| [KEY, UP, DOWN].map(|key| scroll.state(key, &alerts));
    let [ready, not] = [KeyState::Ready, KeyState::Unavailable].map(Some);
    let first = scroll.window(&alerts, false);
    assert_eq!(first.away, [0, 3]);
    assert_eq!(states(scroll), [ready, not, ready]);
    let warnings = ["LOW VOLTS", "OIL PRESSURE"];
    assert_eq!(said(&first)[..2], warnings);
    for below in [2, 1, 0, 0] {
        scroll.press(DOWN, &alerts);
        let window = scroll.window(&alerts, false);
        assert_eq!(window.away, [3 - below, below]);
        let lines = said(&window);
        assert_eq!((lines.len(), &lines[..2]), (12, &warnings[..]));
        assert_eq!(lines[2], said(&first)[5 - below]);
    }
    assert_eq!(states(scroll), [ready, ready, not]);
    assert_eq!(said(&scroll.window(&alerts, false))[11], "ESP OFF");
    for _ in 0..5 {
        scroll.press(UP, &alerts);
    }
    assert_eq!(scroll.window(&alerts, false), first);
}

/// [2: ANN-340]
#[test]
fn a_new_alert_brings_the_window_back_to_its_top() {
    let mut alerts = too_many();
    let mut scroll = Scroll::default();
    alerts.forget();
    scroll.press(DOWN, &alerts);
    scroll.press(DOWN, &alerts);
    scroll.follow(&alerts);
    assert_eq!(scroll.window(&alerts, false).away, [2, 1]);
    let more = Cause::ALL.map(|cause| {
        let level = match cause {
            Cause::OilPressure | Cause::LowVolts => Level::Warning,
            Cause::LowFuelLeft => Level::Caution,
            _ => Level::Advisory,
        };
        holds(cause, level).filter(|_| cause != Cause::LowFuelRight)
    });
    alerts.follow(Time::START, &more);
    scroll.follow(&alerts);
    let window = scroll.window(&alerts, false);
    assert_eq!((window.away, said(&window)[2]), ([0, 3], "LOW FUEL L"));
}

/// A window that is scrolled to its end does not stay beyond it when lines go.
#[test]
fn a_list_that_becomes_short_is_no_longer_scrolled() {
    let mut alerts = too_many();
    let mut scroll = Scroll::default();
    for _ in 0..3 {
        scroll.press(DOWN, &alerts);
    }
    alerts.follow(Time::START, &[holds(Cause::LowVacuum, Level::Advisory)]);
    scroll.follow(&alerts);
    assert_eq!(scroll.window(&alerts, false).away, [0, 0]);
    let mut again = too_many();
    again.forget();
    assert_eq!(scroll.window(&again, false).away, [0, 3]);
}

/// [2: ANN-022]
#[test]
fn one_that_has_risen_flashes_until_it_is_acknowledged() {
    let mut alerts = with(&[holds(Cause::LowVacuum, Level::Caution)]);
    let is_dark = |alerts: &CrewAlerts, half| {
        let [first, ..] = Scroll::default().window(alerts, half).lines;
        first.unwrap().is_dark
    };
    assert!(!is_dark(&alerts, true));
    alerts.acknowledge(Level::Caution);
    alerts.follow(Time::START, &[holds(Cause::LowVacuum, Level::Warning)]);
    assert!(is_dark(&alerts, true) && !is_dark(&alerts, false));
    assert!(acknowledge(&mut alerts));
    assert!(!is_dark(&alerts, true));
}

/// [2: ANN-338]
#[test]
fn a_press_acknowledges_every_advisory_and_only_one_of_the_heavier_levels() {
    let mut alerts = with(&[
        holds(Cause::OilPressure, Level::Warning),
        holds(Cause::LowFuelLeft, Level::Caution),
        holds(Cause::ProtectionOff, Level::Advisory),
    ]);
    let waits = |alerts: &CrewAlerts| {
        [Level::Warning, Level::Caution, Level::Advisory].map(|level| alerts.waits(level))
    };
    assert!(acknowledge(&mut alerts));
    assert_eq!(waits(&alerts), [false, true, false]);
    assert!(acknowledge(&mut alerts));
    assert_eq!(waits(&alerts), [false; 3]);
    assert!(!acknowledge(&mut alerts));
}

/// No readings bring so many alerts, so the unit is given a list that has them.
///
/// [2: ANN-003]
#[test]
fn the_softkeys_of_the_display_scroll_its_window() {
    let mut counted = Counted::default();
    counted.crew.alerts = too_many();
    counted.crew.alerts.forget();
    let mut unit = FlightUnit::new(Time::START);
    let mut now = Time::START;
    let mut press = |slot| {
        now = now.after(STEP);
        let acts = [Act::Softkey(slot)];
        let went = unit.step(now, &Readings::NONE, &mut counted, acts);
        went.unwrap();
        let shown = unit.shown();
        let [up, down] = [0, 1].map(|key| shown.softkeys[key].map(|key| key.look));
        (shown.crew.away, [up, down])
    };
    let [ready, unavailable] = [Some(Look::Plain), Some(Look::Subdued)];
    // The first softkey opens the level with the two others.
    assert_eq!(press(1), ([0, 3], [unavailable, ready]));
    for (slot, away, is_ready) in [
        (2, [1, 2], [true, true]),
        (2, [2, 1], [true, true]),
        (2, [3, 0], [true, false]),
        (2, [3, 0], [true, false]),
        (1, [2, 1], [true, true]),
    ] {
        let states = is_ready.map(|is_ready| if is_ready { ready } else { unavailable });
        assert_eq!(press(slot), (away, states));
    }
}
