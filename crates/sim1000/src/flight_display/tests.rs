// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::AltimeterSetting;
use sim_glass::{Rect, Rgba8, SceneSlot, Sheet};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::{Outside, OverGround};
use sim1000_avionics::glideslope::Glideslope;
use sim1000_avionics::navigation_source::{Course, Source};
use sim1000_avionics::radios::Which;
use sim1000_avionics::selected_altitude::SelectedAltitude;
use sim1000_avionics::temperatures::Temperatures;

use super::*;
use crate::colours::CYAN;
use crate::seen::{
    Seen, Shape, answering, attitude, is, is_of_the_screen, lines, near, seen, tuned, words,
};

mod failed_units;
mod metric;
mod reversion;
mod with_map;

/// Air of which both temperatures are known.
fn air_outside() -> Outside {
    let temperatures = Temperatures {
        outside: is(5.0),
        above_standard: is(0.0),
    };
    Outside {
        temperatures,
        true_airspeed: is(124.0),
        ..Outside::default()
    }
}

#[test]
fn the_picture_has_the_size_of_the_original_screen_and_covers_it() {
    let frame = FlightFace::new()
        .unwrap()
        .frame(&FlightDisplay::default(), &Layers::NONE);
    let frame = frame.unwrap();
    assert_eq!(frame.size, [1024, 768]);
    let [instruments, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let covers = |slot: &SceneSlot| slot.rect == Rect::new(0.0, 0.0, 1024.0, 768.0);
    assert!(instruments.scenes.iter().any(covers));
    assert_eq!(frame.maps().count(), 0);
}

#[test]
fn the_same_state_gives_the_same_picture_whatever_was_drawn_before() {
    let mut used = FlightFace::new().unwrap();
    for step in 0..=36 {
        let part = f64::from(step);
        let shown = attitude(part * 5.0 - 90.0, part * 10.0 - 180.0, part / 20.0 - 0.9);
        let fresh = FlightFace::new()
            .unwrap()
            .frame(&shown, &Layers::NONE)
            .unwrap();
        assert_eq!(used.frame(&shown, &Layers::NONE).unwrap(), fresh, "{step}");
    }
}

/// [2: SYS-080, SYS-084, SYS-087, SYS-088, SYS-089, SYS-090, SYS-091, SYS-092, SYS-093 failure]
#[test]
fn what_is_lost_is_crossed_out_alone() {
    let whole = FlightDisplay {
        airspeed: is(120.0),
        altitude: is(5_000.0),
        vertical_speed: is(-300.0),
        heading: is(78.0),
        navigation_radios: tuned([113_000, 117_800]),
        com_radios: tuned([121_900, 133_300]),
        over_ground: OverGround {
            speed: Placed::Measured(is(110.0)),
            ..OverGround::default()
        },
        outside: air_outside(),
        transponder: Some(answering()),
        ..attitude(5.0, 10.0, 0.0)
    };
    let crosses = |display: &FlightDisplay| {
        let all = lines(&seen(display), Rgba8::rgb(255, 0, 0), 1.5).into_iter();
        // The left upper corner of each.
        all.step_by(2).map(|[from, _]| from).collect::<Vec<_>>()
    };
    assert!(crosses(&whole).is_empty());
    let mut one = [whole; 14];
    one[0].attitude = Default::default();
    one[1].airspeed = Default::default();
    one[2].altitude = Default::default();
    one[3].vertical_speed = Default::default();
    one[4].heading = Default::default();
    one[5].navigation_radios.first = Default::default();
    one[6].navigation_radios.second = Default::default();
    one[7].com_radios.first = Default::default();
    one[8].com_radios.second = Default::default();
    one[9].over_ground = Default::default();
    one[10].outside.true_airspeed = Default::default();
    one[11].transponder = None;
    one[12].outside.temperatures.outside = Default::default();
    one[13].outside.temperatures.above_standard = Default::default();
    let corners = [
        [266.0, 67.0],
        [154.5, 115.0],
        [703.5, 115.0],
        [808.5, 132.5],
        [426.3, 396.0],
        [27.0, 3.0],
        [27.0, 27.4],
        [775.0, 3.0],
        [775.0, 27.4],
        [63.8, 454.0],
        [154.5, 455.0],
        [719.0, 715.0],
        [38.7, 717.5],
        [138.7, 717.5],
    ];
    for (display, corner) in one.iter().zip(corners) {
        let [one] = crosses(display)[..] else {
            panic!("{corner:?}");
        };
        assert!(near(one, corner), "{one:?} {corner:?}");
    }
    let all = crosses(&FlightDisplay::default());
    assert_eq!(all.len(), corners.len());
    assert!(all.iter().zip(corners).all(|(a, b)| near(*a, b)));
}

/// A display at a usual attitude or at an unusual one, with everything there that it has.
fn whole(is_unusual: bool) -> FlightDisplay {
    FlightDisplay {
        is_unusual,
        altitude: is(5_000.0),
        airspeed: is(120.0),
        heading: is(78.0),
        selected_heading: Some(123),
        course: Placed::Measured(Course {
            source: Source::Radio(Which::First),
            is_localizer: true,
            degrees: Some(234),
            ..Course::default()
        }),
        selected_altitude: SelectedAltitude {
            feet: Some(9_900),
            ..SelectedAltitude::default()
        },
        altimeter: AltimeterSetting::Hectopascals { whole: 987 },
        glideslope: Some(Glideslope::Missing),
        over_ground: OverGround {
            speed: Placed::Measured(is(110.0)),
            ..OverGround::default()
        },
        outside: air_outside(),
        transponder: Some(answering()),
        ..attitude(35.0, 0.0, 0.0)
    }
}

/// What that shows.
fn full(is_unusual: bool) -> Vec<Seen> {
    seen(&whole(is_unusual))
}

/// [2: PFD-214, PFD-216, PFD-217, PFD-218, PFD-219, PFD-223, PFD-224, PFD-226]
#[test]
fn an_unusual_attitude_clears_away_what_does_not_help_to_get_back() {
    let [usual, unusual] = [false, true].map(full);
    let has = |all: &[Seen], text: &str| {
        let is_it = |one: &Seen| matches!(&one.shape, Shape::Text(its, ..) if its == text);
        all.iter().any(is_it)
    };
    // The glideslope is one of three deviations that go: PFD-222.
    let boxes = [
        "HDG",
        "123\u{b0}",
        "CRS",
        "234\u{b0}",
        "XPDR",
        "TMR",
        "987",
        "TAS",
        "NO",
        "OAT",
        "UTC",
        "ISA",
    ];
    for text in boxes {
        assert!(has(&usual, text) && !has(&unusual, text), "{text}");
    }
    for text in ["078\u{b0}", "LOC1", "FEET", "GS", "110"] {
        assert!(has(&usual, text) && has(&unusual, text), "{text}");
    }
    // The selected altitude, whose figures stand in cells of their own.
    let is_selected = |all: &[Seen]| {
        let words = words(all, CYAN);
        words.iter().any(|(word, _)| word.starts_with("99"))
    };
    assert!(is_selected(&usual) && !is_selected(&unusual));
}

/// [2: PFD-226 failure]
#[test]
fn what_is_cleared_away_is_not_crossed_out_either() {
    let crosses = |is_unusual| {
        let display = FlightDisplay {
            is_unusual,
            ..FlightDisplay::default()
        };
        lines(&seen(&display), Rgba8::rgb(255, 0, 0), 1.5).len()
    };
    // The true airspeed, the transponder and two temperatures, with two lines each.
    assert_eq!(crosses(false) - crosses(true), 8);
}

/// [2: PFD-296]
#[test]
fn words_and_figures_have_the_pure_colours_of_the_screen() {
    for one in full(false) {
        let is_word = matches!(one.shape, Shape::Text(..));
        assert!(!is_word || is_of_the_screen(one.colour), "{one:?}");
    }
    use crate::colours as its;
    let signals = [
        its::YELLOW,
        its::AMBER,
        its::MAGENTA,
        its::CYAN,
        its::GREEN,
        its::GAUGE_AMBER,
        its::GAUGE_RED,
        its::RANGE_RED,
        its::RANGE_AMBER,
        its::CHEVRON,
        its::POINTER,
        crate::softkeys::WARNING,
        crate::softkeys::CAUTION,
    ];
    assert!(signals.into_iter().all(is_of_the_screen));
    // The bands of normal flight and the bar of a softkey that is on are green, and darker than the pure one.
    for green in [its::GAUGE_GREEN, its::RANGE_GREEN, its::KEY_ON] {
        assert!(!is_of_the_screen(green) && green.g > 100 && green.r.max(green.b) < green.g / 2);
    }
}
