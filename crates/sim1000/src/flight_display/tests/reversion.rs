// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display with the engine strip at its left.

use indicate_instrument_scene::HAlign;
use sim1000_avionics::bearings::{Name, Pointer, Stations};
use sim1000_avionics::engine_strip::{EngineStrip, StripPage};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::wind_box::{Form, WindBox};

use super::*;
use crate::colours::WHITE;
use crate::seen::{crossed, right, scene, texts};

/// The scenes of the ground speed with the true airspeed, and of the temperatures.
const MOVED: [usize; 2] = [10, 13];
/// The right edge of the engine strip.
const EDGE: f32 = 151.5;

/// Everything in every scene, the lowest scene first.
fn scenes(display: &FlightDisplay) -> Vec<Vec<Seen>> {
    let frame = FlightFace::new()
        .unwrap()
        .frame(display, &Layers::NONE)
        .unwrap();
    let [instruments, _] = &frame.sheets;
    let slots = instruments.scenes.iter();
    slots.map(|slot| scene(&slot.scene)).collect()
}

/// A display with everything on it, with this strip and without one.
fn both(engine: EngineStrip, is_unusual: bool) -> [FlightDisplay; 2] {
    let pointer = |which| Pointer {
        source: Source::Radio(which),
        name: Some(Name::Frequency(113_000)),
        to: Some(Placed::Measured(45.0)),
        distance_nm: Some(Placed::Measured(120.0)),
    };
    let whole = whole(is_unusual);
    let without = FlightDisplay {
        stations: Stations {
            pointers: [Which::First, Which::Second].map(|which| Some(pointer(which))),
            dme: None,
        },
        outside: Outside {
            wind: Some(WindBox {
                form: Form::Whole,
                wind: None,
            }),
            ..whole.outside
        },
        ..whole
    };
    let with = FlightDisplay {
        engine: Some(engine),
        ..without
    };
    [with, without]
}

/// The left edge of what is seen. Letters begin at least there.
fn begins(one: &Seen) -> f32 {
    match &one.shape {
        Shape::Line(points, _) | Shape::Area(points) => {
            points.iter().map(|[x, _]| *x).fold(f32::MAX, f32::min)
        }
        Shape::Arc([x, _], radius, _) | Shape::Disc([x, _], radius) => x - radius,
        Shape::Text(text, [x, _], size, align) => match align {
            HAlign::Left => *x,
            HAlign::Center => x - size * text.chars().count() as f32 / 2.0,
            HAlign::Right => x - size * text.chars().count() as f32,
        },
    }
}

/// [2: SYS-076, EIS-061]
#[test]
fn the_engine_strip_stands_beside_the_same_instruments() {
    for page in [StripPage::Engine, StripPage::Lean, StripPage::System] {
        for is_unusual in [false, true] {
            let engine = EngineStrip {
                page,
                ..EngineStrip::default()
            };
            let [with, without] = both(engine, is_unusual).map(|display| scenes(&display));
            let (strip, instruments) = with.split_last().unwrap();
            // It is the one of the other display, and lies over the sky and the band.
            let other = right(&MultiFunctionDisplay {
                engine,
                ..MultiFunctionDisplay::default()
            });
            assert_eq!(strip, &other[5]);
            assert_eq!(instruments.len(), without.len());
            for (number, (one, other)) in instruments.iter().zip(&without).enumerate() {
                assert!(one == other || MOVED.contains(&number), "{number}");
            }
            // The ground, the sky, the radios and the softkeys have both edges of the screen, and the band lies under
            // the compass.
            for (number, scene) in instruments.iter().enumerate() {
                let covers = [0, 1, 6, 9].contains(&number);
                let band = |one: &&Seen| number == 5 && begins(one) == 0.0;
                let mut hidden = scene.iter().filter(|one| !covers && !band(one));
                let hidden = hidden.find(|one| begins(one) < EDGE);
                assert_eq!(hidden, None, "{number}");
            }
        }
    }
}

/// Where these white words stand.
fn places<const N: usize>(seen: &[Seen], names: [&str; N]) -> [[f32; 2]; N] {
    let words = texts(seen, WHITE);
    names.map(|name| {
        let its = words.iter().find(|(word, _)| word == name);
        its.unwrap_or_else(|| panic!("{name}")).1
    })
}

/// [2: PFD-293]
#[test]
fn what_stood_at_the_left_edge_stands_beside_the_strip() {
    let [with, without] = both(EngineStrip::default(), false);
    let [moved, usual] = [&with, &without].map(|display| {
        let all = scenes(display);
        MOVED.map(|number| all[number].clone()).concat()
    });
    let names = ["GS", "TAS", "OAT", "ISA"];
    let [ground, through, outside, standard] = places(&moved, names);
    let [_, through_before, _, standard_before] = places(&usual, names);
    // The ground speed below the true airspeed, and the difference from the standard below the temperature.
    assert!(near(through, through_before));
    assert!(near(ground, [through[0], 501.0]), "{ground:?}");
    assert!(near(outside, [EDGE + 2.5, 698.0]), "{outside:?}");
    assert!(near(standard, [outside[0], standard_before[1]]));
    // What is not known is crossed out where it stands then.
    let mut lost = FlightDisplay {
        over_ground: OverGround::default(),
        outside: Outside {
            true_airspeed: with.outside.true_airspeed,
            ..Outside::default()
        },
        ..with
    };
    assert!(crossed(&scenes(&lost)[10], [154.5, 488.0], [240.5, 514.2]));
    // The left bearing pointer has its window in the same line, as far as 236 units from the left edge.
    for (left, end) in [(lost.stations.pointers[0], 230.0), (None, 241.3)] {
        lost.stations.pointers[0] = left;
        let crosses = lines(&scenes(&lost)[13], Rgba8::rgb(255, 0, 0), 1.5);
        let x = EDGE + 0.5 + 38.7;
        assert!(near(crosses[0][0], [x, 689.0]) && near(crosses[2][0], [x, 717.5]));
        assert!(near(crosses[2][1], [end, 732.5]), "{crosses:?}");
        let known = FlightDisplay {
            outside: air_outside(),
            ..lost
        };
        let [unit] = places(&scenes(&known)[13], ["C"]);
        assert!(near(unit, [end, 698.4]), "{unit:?}");
    }
}
