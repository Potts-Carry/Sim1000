// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_afcs::demand::Commands;
use avionics_afcs::shown::{Director, Disconnected, SetBack, Shown};
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{
    At, Seen, Shape, areas, attitude, instrument, is, is_of_the_screen, lines, texts, words,
};

/// The lower half of the box at the top.
fn told(autopilot: Autopilot) -> Vec<Seen> {
    let display = FlightDisplay {
        autopilot,
        ..FlightDisplay::default()
    };
    instrument(&display, 7)
}

fn with(modes: Modes) -> Vec<Seen> {
    told(Autopilot {
        modes,
        ..Autopilot::default()
    })
}

fn steady<M>(mode: M) -> Option<Active<M>> {
    let look = Look::Steady;
    Some(Active { mode, look })
}

/// The words of this colour in the lower half, from the left.
fn below(seen: &[Seen], colour: Rgba8) -> Vec<(String, At)> {
    let all = words(seen, colour).into_iter();
    let mut out: Vec<_> = all.filter(|(_, [_, y])| *y > 28.0).collect();
    out.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    out
}

fn letters(all: Vec<(String, At)>) -> Vec<String> {
    all.into_iter().map(|(word, _)| word).collect()
}

/// The box is 506 units wide and begins at 259: 02177-03b#fig-7-2.
///
/// [2: AFC-059, AFC-060, AFC-061, AFC-063, AFC-066, AFC-067, AFC-068, AFC-069, AFC-070]
#[test]
fn what_is_active_is_green_and_what_waits_white_each_in_its_place() {
    let seen = told(Autopilot {
        modes: Modes {
            lateral_armed: Some(Lateral::Localizer),
            lateral: steady(Lateral::Heading),
            vertical: steady(Vertical::VerticalSpeed),
            reference: Some(Reference::VerticalSpeed(-700.0)),
            vertical_armed: [
                Some(Waiting::One(Vertical::DescentCapture)),
                Some(Waiting::AndDescent(Vertical::Glidepath)),
            ],
        },
        sign: Some(Sign::Engaged),
        ..Autopilot::default()
    });
    let green = below(&seen, GREEN);
    assert_eq!(letters(green.clone()), ["HDG", "AP", "VS", "700", "FPM"]);
    let from_left = |[x, _]: At| x - 259.0;
    let places: Vec<_> = green.iter().map(|(_, at)| from_left(*at)).collect();
    for (place, wanted) in places.iter().zip([60.0, 173.0, 243.0]) {
        assert!((place - wanted).abs() < 2.0, "{place} {wanted}");
    }
    let white = below(&seen, WHITE);
    assert_eq!(letters(white.clone()), ["LOC", "ALTV", "GP/V"]);
    let places: Vec<_> = white.iter().map(|(_, at)| from_left(*at)).collect();
    // What stands at the right is told by its end.
    for (place, wanted) in places.iter().zip([10.0, 444.0, 496.0]) {
        assert!((place - wanted).abs() < 2.0, "{place} {wanted}");
    }
    let of_words = |one: &&Seen| matches!(one.shape, Shape::Text(..));
    let mut words = seen.iter().filter(of_words);
    assert!(words.all(|one| is_of_the_screen(one.colour)));
}

/// The line is 5 units above the lower edge of the box: 02177-03b#fig-7-2.
///
/// [2: AFC-065]
#[test]
fn every_word_stands_on_one_line() {
    let seen = told(Autopilot {
        modes: Modes {
            lateral_armed: Some(Lateral::Localizer),
            lateral: steady(Lateral::Heading),
            vertical: steady(Vertical::VerticalSpeed),
            reference: Some(Reference::VerticalSpeed(-700.0)),
            vertical_armed: [Vertical::SelectedCapture, Vertical::Glideslope]
                .map(|mode| Some(Waiting::One(mode))),
        },
        sign: Some(Sign::Engaged),
        ..Autopilot::default()
    });
    let mut heights = Vec::new();
    for one in &seen {
        let Shape::Text(word, [_, middle], tall, _) = &one.shape else {
            continue;
        };
        if *middle > 28.0 {
            let foot = middle + tall / 2.0;
            assert!((foot - 51.0).abs() < 0.1, "{word} stands at {foot}");
            heights.push((word.as_str(), *tall));
        }
    }
    let tall = |wanted: &str| {
        let all = heights.iter().filter(|(word, _)| *word == wanted);
        all.map(|(_, tall)| *tall).collect::<Vec<_>>()
    };
    for active in ["HDG", "VS", "AP"] {
        assert!(matches!(tall(active)[..], [17.0..=18.0]), "{active}");
    }
    for armed in ["LOC", "ALTS", "GS"] {
        assert_eq!(tall(armed), [13.0], "{armed}");
    }
    assert_eq!((tall("7"), tall("FPM").len()), (vec![14.0], 1));
}

/// [2: AFC-062]
#[test]
fn without_a_director_the_lower_half_is_empty() {
    let seen = told(Autopilot::default());
    for colour in [GREEN, WHITE, AMBER, RANGE_RED] {
        assert_eq!(letters(below(&seen, colour)), [""; 0]);
    }
}

/// [2: AFC-094]
#[test]
fn a_reference_has_its_unit() {
    let of = |reference| {
        let seen = with(Modes {
            reference: Some(reference),
            ..Modes::default()
        });
        let arrows = lines(&seen, GREEN, 1.7);
        (letters(below(&seen, GREEN)), arrows)
    };
    let (words, arrows) = of(Reference::Altitude(11_500.0));
    assert_eq!(
        (words, arrows.len()),
        (vec!["11500".into(), "FT".into()], 0)
    );
    let (words, arrows) = of(Reference::Airspeed(128.0));
    assert_eq!((words, arrows.len()), (vec!["128".into(), "KT".into()], 0));
    let (words, arrows) = of(Reference::Pitch(5.0));
    assert_eq!((words, arrows.len()), (Vec::new(), 0));
}

/// [2: AFC-112, AFC-387]
#[test]
fn an_arrow_says_whether_the_aircraft_climbs() {
    let stem = |rate: f64| {
        let seen = with(Modes {
            reference: Some(Reference::VerticalSpeed(rate)),
            ..Modes::default()
        });
        let figures = letters(below(&seen, GREEN));
        assert_eq!(figures, [format!("{:.0}", rate.abs()), "FPM".into()]);
        let digits = below(&seen, GREEN)[0].1[0];
        lines(&seen, GREEN, 1.7).first().map(|[from, to]| {
            assert!(from[0] < digits - 3.0 && from[0] > digits - 14.0);
            to[1] - from[1]
        })
    };
    assert!(stem(500.0).unwrap() < -10.0);
    assert!(stem(-1_000.0).unwrap() > 10.0);
    assert_eq!(stem(0.0), None);
}

/// [2: AFC-094 limit]
#[test]
fn a_reference_of_nothing_has_neither_a_sign_nor_an_arrow() {
    for (reference, unit) in [
        (Reference::Altitude as fn(f64) -> Reference, "FT"),
        (Reference::VerticalSpeed, "FPM"),
        (Reference::Airspeed, "KT"),
    ] {
        for nothing in [0.0, -0.0, -0.4] {
            let seen = with(Modes {
                reference: Some(reference(nothing)),
                ..Modes::default()
            });
            assert_eq!(letters(below(&seen, GREEN)), ["0", unit]);
            assert!(lines(&seen, GREEN, 1.7).is_empty());
        }
    }
}

/// What the flight display shows of a director that is on.
fn directed(director: Director) -> Autopilot {
    let shown = Shown {
        director: Some(director),
        has_attitude: true,
        ..Shown::default()
    };
    Autopilot::of(&shown, avionics_base::time::Time::START, false)
}

/// What the aircraft comes back to afterwards is still told.
///
/// [2: AFC-383]
#[test]
fn what_a_low_airspeed_has_set_back_is_white_with_what_it_keeps() {
    let seen = |set_back| {
        told(directed(Director {
            lateral: Lateral::Heading,
            vertical: Vertical::VerticalSpeed,
            reference: Some(Reference::VerticalSpeed(500.0)),
            set_back,
            ..Director::default()
        }))
    };
    let of = |set_back, colour| {
        let seen = seen(set_back);
        let arrows = lines(&seen, colour, 1.7).len();
        (letters(below(&seen, colour)), arrows)
    };
    let nothing = || (Vec::<String>::new(), 0);
    let both = of(None, GREEN);
    assert_eq!(both.0, ["HDG", "VS", "500", "FPM"]);
    assert!(both.1 > 0, "the arrow");
    assert_eq!(of(None, WHITE), nothing());
    assert_eq!(of(Some(SetBack::Both), WHITE), both);
    assert_eq!(of(Some(SetBack::Both), GREEN), nothing());
    let places = |set_back, colour| below(&seen(set_back), colour);
    assert_eq!(places(Some(SetBack::Both), WHITE), places(None, GREEN));
    let of_one = of(Some(SetBack::Vertical), GREEN);
    assert_eq!(of_one, (vec!["HDG".into()], 0));
}

/// From the autopilot's own words to the instruments.
///
/// [2: AFC-084 invalid] [2: AFC-109 invalid] [2: AFC-115 invalid]
#[test]
fn an_autopilot_that_says_no_number_leaves_each_instrument_as_it_is() {
    let plain = FlightDisplay {
        airspeed: is(110.0),
        vertical_speed: is(200.0),
        ..attitude(2.0, 5.0, 0.0)
    };
    let [bars, tape, scale] = [1, 2, 4];
    for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (reference, place) in [
            (Reference::Pitch(odd), bars),
            (Reference::Airspeed(odd), tape),
            (Reference::VerticalSpeed(odd), scale),
        ] {
            let autopilot = directed(Director {
                commands: Some(Commands {
                    roll_deg: 0.0,
                    pitch_deg: odd,
                }),
                reference: Some(reference),
                ..Director::default()
            });
            let display = FlightDisplay { autopilot, ..plain };
            for number in [bars, tape, scale] {
                let [seen, usual] = [&display, &plain].map(|of| instrument(of, number));
                assert_eq!(seen, usual, "{odd} in {place}, seen in {number}");
            }
            let box_at_the_top = instrument(&display, 7);
            assert_eq!(letters(below(&box_at_the_top, GREEN)), ["ROL", "PIT"]);
        }
    }
}

/// The plate goes beyond the word at both sides: 02177-03b#fig-7-3 and #fig-7-6.
///
/// [2: AFC-074, AFC-076, AFC-081, AFC-384]
#[test]
fn the_look_of_an_active_mode_says_what_has_become_of_it() {
    let of = |look, colour: Rgba8, plate: Option<Rgba8>| {
        let mode = Lateral::Gps;
        let seen = with(Modes {
            lateral: Some(Active { mode, look }),
            ..Modes::default()
        });
        assert_eq!(letters(below(&seen, colour)), ["GPS"], "{look:?}");
        let areas = plate.map(|plate| areas(&seen, plate)).unwrap_or_default();
        let corners = areas.concat();
        let ends = |axis: usize| {
            let all = || corners.iter().map(|at| at[axis]);
            [
                all().fold(f32::INFINITY, f32::min),
                all().fold(f32::NEG_INFINITY, f32::max),
            ]
        };
        plate.map(|_| (ends(0), ends(1)))
    };
    for (look, plate) in [(Look::Plate, GREEN), (Look::Lost { on_plate: true }, AMBER)] {
        let ([left, right], [top, foot]) = of(look, BLACK, Some(plate)).unwrap();
        for (is, wanted) in [(left, 58.0), (right, 105.0)] {
            assert!((is - 259.0 - wanted).abs() < 2.5, "{is} {wanted}");
        }
        for (is, wanted) in [(top, 2.0), (foot, 26.0)] {
            assert!((is - 28.5 - wanted).abs() < 1.0, "{is} {wanted}");
        }
    }
    of(Look::Steady, GREEN, None);
    of(Look::SetBack, WHITE, None);
    of(Look::Lost { on_plate: false }, AMBER, None);
}

/// [2: AFC-198, AFC-203, AFC-205]
#[test]
fn the_word_in_the_middle_says_who_flies() {
    let of = |sign| {
        let seen = told(Autopilot {
            sign: Some(sign),
            ..Autopilot::default()
        });
        let colours = [GREEN, WHITE, AMBER, RANGE_RED];
        let mut all = colours.into_iter().flat_map(|colour| {
            let words = texts(&seen, colour).into_iter();
            words
                .filter(|(_, [_, y])| *y > 28.0)
                .map(move |(word, [x, _])| (word, x, colour))
        });
        let one = all.next();
        assert_eq!(all.next(), None);
        one
    };
    let word = |word: &str, colour| Some((word.to_owned(), 432.0, colour));
    assert_eq!(of(Sign::Engaged), word("AP", GREEN));
    assert_eq!(of(Sign::ByHand), word("CWS", WHITE));
    let by_hand = |is_dark| of(Sign::Disconnected { is_dark });
    assert_eq!(by_hand(false), word("AP", AMBER));
    assert_eq!(by_hand(true), None);
    let let_go = |is_warning| of(Sign::LetGo { is_warning });
    assert_eq!(let_go(true), word("AP", RANGE_RED));
    assert_eq!(let_go(false), word("AP", WHITE));
}

/// The words of the guide for each mode that this autopilot has: 02177-03b#tab-7-2 and #tab-7-3.
///
/// [2: AFC-087, AFC-088, AFC-089, AFC-090, AFC-091]
#[test]
fn each_mode_has_its_word() {
    for (mode, word) in [
        (Lateral::Roll, "ROL"),
        (Lateral::Heading, "HDG"),
        (Lateral::Gps, "GPS"),
        (Lateral::Vor, "VOR"),
        (Lateral::VorApproach, "VAPP"),
        (Lateral::Localizer, "LOC"),
        (Lateral::BackCourse, "BC"),
        (Lateral::Level, "LVL"),
        (Lateral::GoAround, "GA"),
    ] {
        let seen = with(Modes {
            lateral: steady(mode),
            ..Modes::default()
        });
        assert_eq!(letters(below(&seen, GREEN)), [word]);
    }
    for (mode, word) in [
        (Vertical::Pitch, "PIT"),
        (Vertical::SelectedCapture, "ALTS"),
        (Vertical::DescentCapture, "ALTV"),
        (Vertical::Altitude, "ALT"),
        (Vertical::VerticalSpeed, "VS"),
        (Vertical::Airspeed, "FLC"),
        (Vertical::Descent, "VPTH"),
        (Vertical::Glidepath, "GP"),
        (Vertical::Glideslope, "GS"),
        (Vertical::Level, "LVL"),
        (Vertical::GoAround, "GA"),
    ] {
        let seen = with(Modes {
            vertical: steady(mode),
            ..Modes::default()
        });
        assert_eq!(letters(below(&seen, GREEN)), [word]);
    }
}

/// No word runs into the line beside it or into its neighbour, however long both are.
#[test]
fn the_longest_words_have_room() {
    let mut buffers = sim_glass::CanvasBuffers::new(sim_glass::Faces::load().unwrap());
    let measured = |canvas: &mut Canvas<'_>| {
        let mut wide = |style, word: &str| canvas.width(style, word);
        // The lines that divide the box stand at 381 and 497.
        assert!(LATERAL_ARMED + wide(ARMED, "VAPP") < LATERAL - BEYOND);
        assert!(LATERAL + wide(ACTIVE, "VAPP") + BEYOND < 381.0);
        let half = wide(ACTIVE, "CWS") / 2.0;
        assert!(SIGN - half > 381.0 && SIGN + half < 497.0);
        const { assert!(VERTICAL - BEYOND > 497.0) };
        let word = VERTICAL + wide(ACTIVE, "VPTH") + BEYOND;
        let rate = wide(FIGURES, "2000") + wide(UNIT, "FPM") + 10.0;
        let level = wide(FIGURES, "14000") + wide(UNIT, "FT");
        assert!(word < REFERENCE - level);
        assert!(VERTICAL + wide(ACTIVE, "VS") + BEYOND < REFERENCE - rate);
        let [first, second] = VERTICAL_ARMED;
        assert!(REFERENCE < first - wide(ARMED, "VPTH"));
        assert!(first < second - wide(ARMED, "GP/V"));
        Ok(())
    };
    crate::screen::instrument(&mut buffers, crate::screen::SCREEN, measured).unwrap();
}

/// From the autopilot's own words to the letters on the screen.
#[test]
fn an_autopilot_that_is_disconnected_shows_an_amber_word() {
    let shown = Shown {
        disconnected: Some(Disconnected {
            by_itself: false,
            since: std::time::Duration::ZERO,
            flashes: true,
            sounds: true,
        }),
        ..Shown::default()
    };
    let now = avionics_base::time::Time::START;
    let seen = told(Autopilot::of(&shown, now, false));
    assert_eq!(letters(below(&seen, AMBER)), ["AP"]);
}
