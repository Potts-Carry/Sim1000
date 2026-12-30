// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

extern crate std;

use std::string::ToString;

use avionics_systems::light::DIMMEST;

use super::*;

/// [2: SYS-375] [2: SYS-461 limit]
#[test]
fn an_intensity_has_two_decimals_and_keeps_within_what_can_be_read() {
    let words = |of: Intensity| of.to_string();
    assert_eq!(words(Intensity::FULL), "100.00%");
    assert_eq!(words(Intensity(4_219)), "42.19%");
    assert_eq!(words(Intensity(4_219).turned(10)), "52.19%");
    assert_eq!(words(Intensity(4_219).turned(-1)), "41.19%");
    assert_eq!(words(Intensity(605).turned(-1)), "5.05%");
    assert_eq!(words(Intensity(505).turned(-1)), "5.00%");
    for far in [-1_000, i32::MIN] {
        assert_eq!(Intensity::FULL.turned(far), Intensity::LEAST);
    }
    for far in [1_000, i32::MAX] {
        assert_eq!(Intensity::LEAST.turned(far), Intensity::FULL);
    }
    // A screen can be read as far down as units dim one by themselves.
    assert_eq!(Intensity::LEAST.light(), DIMMEST);
}

/// [2: SYS-462]
#[test]
fn the_share_is_one_of_the_light() {
    let shares = [
        (Intensity::FULL, 1.0),
        (Intensity(5_000), 0.5),
        (Intensity(2_500), 0.25),
    ];
    for (set, light) in shares {
        assert_eq!(set.light(), light);
    }
}

/// [2: SYS-463]
#[test]
fn each_thing_is_dimmed_by_itself_and_at_first_not_at_all() {
    let things = Display::ALL.map(|display| [Lit::Screen, Lit::Keys].map(|lit| (display, lit)));
    for (display, lit) in things.into_iter().flatten() {
        let mut all = Backlights::default();
        let half = Backlight::Manual(Intensity(5_000));
        all.set(display, lit, half);
        for (other, part) in things.into_iter().flatten() {
            let is_it = (other, part) == (display, lit);
            let as_it_is = if is_it { half } else { Backlight::Automatic };
            assert_eq!(all.of(other, part), as_it_is);
        }
        assert_eq!(all.intensity(display, lit), Intensity(5_000));
        all.set(display, lit, Backlight::Automatic);
        assert_eq!(all.intensity(display, lit), Intensity::FULL);
    }
}

/// [2: SYS-478 limit] [2: SYS-463]
#[test]
fn what_goes_by_a_dimmer_has_its_share_and_all_of_it_where_that_is_off() {
    for (turned_up, percent) in [
        (None, "100.00%"),
        (Some(f32::NAN), "100.00%"),
        (Some(-0.5), "100.00%"),
        (Some(0.0), "100.00%"),
        (Some(0.099), "100.00%"),
        (Some(0.1), "10.00%"),
        (Some(0.421_9), "42.19%"),
        (Some(1.0), "100.00%"),
        (Some(1.2), "100.00%"),
    ] {
        let mut all = Backlights::default();
        all.set(
            Display::Flight,
            Lit::Keys,
            Backlight::Manual(Intensity(5_000)),
        );
        all.go_by(turned_up);
        let words = |display, lit| all.intensity(display, lit).to_string();
        assert_eq!(
            words(Display::Flight, Lit::Screen),
            percent,
            "{turned_up:?}"
        );
        assert_eq!(words(Display::MultiFunction, Lit::Keys), percent);
        assert_eq!(words(Display::Flight, Lit::Keys), "50.00%");
    }
}
