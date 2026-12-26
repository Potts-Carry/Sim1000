// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const HOUR: Duration = Duration::from_secs(3_600);

fn near(is: f64, wanted: f64) {
    assert!((is - wanted).abs() < 1e-9, "{is} {wanted}");
}

fn press(totalizer: &mut Totalizer, label: &str) {
    totalizer.enter(Entry::of(label).unwrap());
}

/// [2: EIS-034, EIS-035, EIS-036, EIS-037, EIS-038, EIS-039]
#[test]
fn each_key_changes_what_remains_and_not_what_was_used() {
    let mut fuel = Totalizer::default();
    fuel.flow(8.0, HOUR);
    for (label, left) in [
        ("35 GAL", 35.0),
        ("+10 GAL", 45.0),
        ("+1 GAL", 46.0),
        ("-10 GAL", 36.0),
        ("-1 GAL", 35.0),
        ("53 GAL", 53.0),
    ] {
        press(&mut fuel, label);
        near(fuel.remaining(), left);
        near(fuel.used(), 8.0);
    }
    assert_eq!(Entry::of("GAL REM"), None);
}

/// [2: EIS-034, EIS-037, EIS-069 limit]
#[test]
fn no_less_than_nothing_and_no_more_than_full_tanks_remain() {
    let mut fuel = Totalizer::default();
    press(&mut fuel, "-10 GAL");
    near(fuel.remaining(), 0.0);
    press(&mut fuel, "53 GAL");
    press(&mut fuel, "+1 GAL");
    near(fuel.remaining(), 53.0);
    // It is used on, though nothing is reckoned to be left.
    press(&mut fuel, "RST Fuel");
    press(&mut fuel, "+1 GAL");
    fuel.flow(10.0, HOUR);
    near(fuel.remaining(), 0.0);
    near(fuel.used(), 10.0);
}

/// [2: EIS-020, EIS-021, EIS-032, EIS-049]
#[test]
fn what_flows_is_used_and_no_longer_remains_until_a_reset() {
    let mut fuel = Totalizer::default();
    press(&mut fuel, "35 GAL");
    // In small steps, as a deck does it.
    for _ in 0..3_600 * 50 {
        fuel.flow(9.0, Duration::from_millis(20));
    }
    assert!((fuel.used() - 9.0).abs() < 1e-6 && (fuel.remaining() - 26.0).abs() < 1e-6);
    press(&mut fuel, "RST Fuel");
    assert_eq!(fuel, Totalizer::default());
}

#[test]
fn a_flow_that_makes_no_sense_changes_nothing() {
    let mut fuel = Totalizer::default();
    press(&mut fuel, "35 GAL");
    let before = fuel;
    for flow in [f64::NAN, f64::INFINITY, -3.0, 0.0] {
        fuel.flow(flow, HOUR);
        assert_eq!(fuel, before, "{flow}");
    }
}
