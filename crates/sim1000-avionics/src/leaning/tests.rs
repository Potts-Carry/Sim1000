// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;
use crate::engine_strip::CylinderHeat;

/// The page with these exhausts.
fn with(leaning: &mut Leaning, exhausts: [Option<f32>; 4]) -> EngineStrip {
    let mut strip = EngineStrip {
        cylinders: exhausts.map(|exhaust| CylinderHeat {
            exhaust,
            head: None,
        }),
        ..EngineStrip::default()
    };
    leaning.follow(&mut strip);
    strip
}

fn selected(strip: &EngineStrip) -> Option<u8> {
    strip.selected.map(NonZeroU8::get)
}

const THIRD: [Option<f32>; 4] = [Some(1_300.0), Some(1_310.0), Some(1_320.0), Some(1_305.0)];
const FIRST: [Option<f32>; 4] = [Some(1_330.0), Some(1_310.0), Some(1_320.0), Some(1_305.0)];

/// [2: EIS-043 normal] [2: EIS-077]
#[test]
fn from_the_hottest_cylinder_the_key_goes_through_all_of_them() {
    let mut leaning = Leaning::default();
    assert_eq!(selected(&with(&mut leaning, [None; 4])), None);
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(3));
    let mut strip = with(&mut leaning, FIRST);
    assert_eq!(selected(&strip), Some(1));
    let mut seen = Vec::new();
    for _ in 0..5 {
        leaning.select_next(strip.selected);
        strip = with(&mut leaning, THIRD);
        seen.extend(selected(&strip));
    }
    assert_eq!(seen, [2, 3, 4, 1, 2]);
    assert_eq!(strip.peaks, None);
    // Two presses at once, and one when no exhaust is known.
    leaning.select_next(strip.selected);
    leaning.select_next(strip.selected);
    assert_eq!(selected(&with(&mut leaning, [None; 4])), Some(4));
    let mut leaning = Leaning::default();
    leaning.select_next(None);
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(1));
}

/// [2: EIS-045 normal] [2: EIS-077]
#[test]
fn the_assistance_keeps_the_cylinder_that_was_the_hottest_at_its_start() {
    let mut leaning = Leaning::default();
    leaning.select_next(NonZeroU8::new(3));
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(4));
    leaning.turn_assistance();
    assert!(leaning.is_assisting());
    assert_eq!(selected(&with(&mut leaning, [None; 4])), None);
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(3));
    assert_eq!(selected(&with(&mut leaning, FIRST)), Some(3));
}

/// [2: EIS-047 limit] [2: EIS-076]
#[test]
fn a_peak_is_found_when_the_exhaust_has_cooled_by_ten_degrees() {
    let mut leaning = Leaning::default();
    leaning.turn_assistance();
    let mut first = |fahrenheit: Option<f32>| {
        let [_, second, third, fourth] = THIRD;
        let peaks = with(&mut leaning, [fahrenheit, second, third, fourth]).peaks;
        let [first, others @ ..] = peaks.unwrap();
        assert_eq!(others, [None; 3]);
        first
    };
    for (now, peak) in [
        (Some(1_400.0), None),
        (Some(1_420.0), None),
        (Some(1_410.5), None),
        (None, None),
        (Some(1_410.0), Some(1_420.0)),
        // It stays when the exhaust grows warm again, and goes up with one that is hotter.
        (Some(1_415.0), Some(1_420.0)),
        (None, Some(1_420.0)),
        (Some(1_430.0), Some(1_430.0)),
    ] {
        assert_eq!(first(now), peak, "{now:?}");
    }
}

/// [2: EIS-076]
#[test]
fn a_new_flight_seeks_the_peaks_anew() {
    let mut leaning = Leaning::default();
    leaning.turn_assistance();
    with(
        &mut leaning,
        THIRD.map(|exhaust| exhaust.map(|exhaust| exhaust + 100.0)),
    );
    assert_ne!(with(&mut leaning, THIRD).peaks, Some([None; 4]));
    leaning.new_flight();
    assert!(leaning.is_assisting());
    let strip = with(&mut leaning, FIRST);
    assert_eq!((selected(&strip), strip.peaks), (Some(1), Some([None; 4])));
    // It does not turn it on, and a cylinder that was chosen stays.
    let mut leaning = Leaning::default();
    leaning.select_next(NonZeroU8::new(1));
    leaning.new_flight();
    assert!(!leaning.is_assisting());
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(2));
}

/// [2: EIS-048 normal]
#[test]
fn the_assistance_ends_with_its_key_and_with_another_page() {
    let ends: [fn(&mut Leaning); 3] = [
        Leaning::turn_assistance,
        |leaning| leaning.turn_to(StripPage::Engine),
        |leaning| leaning.turn_to(StripPage::System),
    ];
    for end in ends {
        let mut leaning = Leaning::default();
        leaning.turn_assistance();
        with(&mut leaning, THIRD);
        leaning.turn_to(StripPage::Lean);
        assert_eq!(selected(&with(&mut leaning, FIRST)), Some(3));
        end(&mut leaning);
        let strip = with(&mut leaning, FIRST);
        assert_eq!((selected(&strip), strip.peaks), (Some(1), None));
    }
    // Without the assistance a page changes nothing.
    let mut leaning = Leaning::default();
    leaning.select_next(NonZeroU8::new(1));
    leaning.turn_to(StripPage::Engine);
    assert_eq!(selected(&with(&mut leaning, THIRD)), Some(2));
}
