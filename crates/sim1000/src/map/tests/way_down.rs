// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Points on the way beside a waypoint, where the way down begins and ends, and the altitudes beside the points.

use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::map::Callouts;
use sim1000_avionics::vertical_navigation::{Constraint, ConstraintKind};

use super::route::point;
use super::*;

/// Where a point lies that is twelve miles to the east of the aircraft.
const THERE: [f32; 2] = [587.0 + 12.0 * 6.96, 393.0];

/// The words of this colour with where they stand from [`THERE`].
fn beside(seen: &[Seen], colour: Rgba8) -> Vec<(String, [f32; 2])> {
    let from = |[x, y]: [f32; 2]| [x - THERE[0], y - THERE[1]];
    let words = texts(seen, colour).into_iter();
    words.map(|(word, at)| (word, from(at))).collect()
}

/// It is a square of nine pixels with a brown rim and a dark middle. Only how far it is from its waypoint is written
/// beside it, on no plate, since the waypoint has its own label.
///
/// [2: FPL-015] [2: FPL-130]
#[test]
fn a_point_beside_a_waypoint_is_a_square_with_its_distance() {
    for (nm, far) in [(-12, "-12"), (5, "+5")] {
        for (is_active, colour) in [(false, WHITE), (true, MAGENTA)] {
            let name = LegName {
                along_nm: Some(nm),
                ..called("ICT")
            };
            let its = RoutePoint {
                is_active,
                ..point(off(90.0, 12.0), name)
            };
            let seen = of(&map(), Route::of([], [its]));
            let square = |colour| {
                let its = areas(&seen, colour).into_iter();
                let its =
                    its.map(|area| (area[0], area[2][0] - area[0][0], area[2][1] - area[0][1]));
                its.filter(|([x, y], wide, high)| {
                    let middle = [x + wide / 2.0, y + high / 2.0];
                    (wide - high).abs() < 0.01
                        && (middle[0] - THERE[0]).hypot(middle[1] - THERE[1]) < 0.5
                })
                .map(|(_, wide, _)| wide.round())
                .collect::<Vec<_>>()
            };
            assert_eq!(square(BLACK), [9.0, 4.0]);
            assert_eq!(square(Rgba8::rgb(202, 121, 58)), [7.0]);
            let told = beside(&seen, colour);
            let (_, [x, y]) = told.iter().find(|(word, _)| word == far).unwrap();
            assert!(*x > 4.0 && *x < 40.0 && *y < -4.0 && *y > -25.0, "{x} {y}");
            assert!(!every_word(&seen).iter().any(|word| word.contains("ICT")));
            let plates = areas(&seen, WHITE).into_iter();
            let high = plates.map(|area| (area[2][1] - area[0][1]).round());
            assert!(!high.collect::<Vec<_>>().contains(&17.0));
        }
    }
}

/// [2: FPL-017]
#[test]
fn the_ends_of_the_descent_are_rings_with_their_words() {
    for word in ["TOD", "BOD"] {
        let mut route = Route::of([], []);
        let there = Some(off(90.0, 12.0));
        if word == "TOD" {
            route.top = there;
        } else {
            route.bottom = there;
        }
        let seen = of(&map(), route);
        let discs: Vec<_> = seen
            .iter()
            .filter_map(|one| match one.shape {
                Shape::Disc([x, y], radius) if (x - THERE[0]).hypot(y - THERE[1]) < 0.5 => {
                    Some((one.colour, radius))
                }
                _ => None,
            })
            .collect();
        assert_eq!(discs, [(WHITE, 5.5), (BLACK, 3.2)]);
        let words: Vec<_> = every_word(&seen)
            .into_iter()
            .filter(|word| word.ends_with("OD"))
            .collect();
        assert!(words.iter().all(|other| other == word), "{words:?}");
        let told = beside(&seen, WHITE);
        let (_, [x, y]) = told.iter().find(|(other, _)| other == word).unwrap();
        // It stands below, to the right.
        assert!(*x > 4.0 && *x < 40.0 && (*y - 10.0).abs() < 1.0, "{x} {y}");
    }
    assert!(
        !every_word(&alone(&map()))
            .iter()
            .any(|word| word.ends_with("OD"))
    );
}

/// Where a label of the plan stands there is no room for one of them, and the end has none for its own where the beginning
/// has it. The rings are there all the same.
///
/// [2: MAP-291 limit]
#[test]
fn no_word_of_the_descent_covers_another_one() {
    // The label stands a little above its point, and the words a little below theirs.
    let below = off(90.0, 8.0).place().moved(180.0, 2.5);
    let label = RoutePoint {
        at: Spot::of(below),
        ..point(off(0.0, 0.0), called("W"))
    };
    for (label, [top, bottom], wanted) in [
        (None, [8.0, 16.0], &["TOD", "BOD"][..]),
        (None, [15.0, 16.0], &["TOD"]),
        (Some(label), [8.0, 16.0], &["BOD"]),
    ] {
        let mut route = Route::of([], label);
        route.top = Some(off(90.0, top));
        route.bottom = Some(off(90.0, bottom));
        let seen = of(&map(), route);
        let rings = seen
            .iter()
            .filter(|one| matches!(one.shape, Shape::Disc(_, 5.5)));
        assert_eq!(rings.count(), 2);
        let mut told = every_word(&seen);
        told.retain(|word| word.ends_with("OD"));
        assert_eq!(told, wanted);
    }
}

fn constraint(feet: f64, kind: ConstraintKind) -> Constraint {
    Constraint {
        altitude: CrossingAltitude::Feet(feet),
        bounds: [true; 2],
        kind,
        is_barred: false,
    }
}

fn crossed(name: &str, course_deg: f64, constraint: Constraint) -> RoutePoint {
    RoutePoint {
        constraint: Some(constraint),
        ..point(off(course_deg, 12.0), called(name))
    }
}

/// The box stands up to the left of its point, with a white edge, a tail to the point, and the lines of its bounds. An
/// altitude to which no way leads down is white, and one that cannot be flown is crossed out.
///
/// [2: MAP-153] [2: MAP-292]
#[test]
fn an_altitude_stands_in_a_box_beside_its_point() {
    let map = Map {
        callouts: Callouts::All,
        ..map()
    };
    let shows = |its| of(&map, Route::of([], [crossed("DIGGY", 90.0, its)]));
    for (kind, colour) in [
        (ConstraintKind::Own, CYAN),
        (ConstraintKind::Designated, CYAN),
        (ConstraintKind::Published, WHITE),
    ] {
        for bounds in [[true, true], [true, false], [false, true]] {
            let seen = shows(Constraint {
                bounds,
                ..constraint(12_000.0, kind)
            });
            let told = beside(&seen, colour);
            let (_, [x, y]) = *told.iter().find(|(word, _)| word == "12000").unwrap();
            assert!(x < -20.0 && x > -75.0 && y < -10.0 && y > -25.0, "{x} {y}");
            assert!(told.iter().any(|(word, _)| word == "FT"));
            let bars: Vec<_> = areas(&seen, colour)
                .into_iter()
                .filter(|area| area.len() == 4 && (area[2][1] - area[0][1] - 1.5).abs() < 0.01)
                .map(|area| (area[0][1] + area[2][1]) / 2.0 - THERE[1] < y)
                .collect();
            // The one above is drawn first.
            let wanted = [true, false].into_iter().zip(bounds);
            let wanted: Vec<_> = wanted.filter(|(_, is_there)| *is_there).collect();
            assert_eq!(
                bars,
                wanted.iter().map(|(above, _)| *above).collect::<Vec<_>>()
            );
            // The tail ends at the point.
            let tail = areas(&seen, WHITE).into_iter().any(|area| {
                area.len() == 3
                    && area
                        .iter()
                        .any(|at| (at[0] - THERE[0]).hypot(at[1] - THERE[1]) < 0.5)
            });
            assert!(tail);
        }
    }
    let level = shows(Constraint {
        altitude: CrossingAltitude::Level(180),
        ..constraint(0.0, ConstraintKind::Own)
    });
    assert!(beside(&level, CYAN).iter().any(|(word, _)| word == "FL180"));
    let across = |is_barred| {
        let seen = shows(Constraint {
            is_barred,
            ..constraint(12_000.0, ConstraintKind::Own)
        });
        chains(&seen, CYAN, 1.0).len()
    };
    assert_eq!([across(false), across(true)], [0, 2]);
}

/// At first it is those of the crew alone.
///
/// [2: MAP-154]
#[test]
fn the_published_altitudes_come_with_show_all() {
    let kinds = [
        ("1000", 0.0, ConstraintKind::Own),
        ("2000", 120.0, ConstraintKind::Designated),
        ("3000", 240.0, ConstraintKind::Published),
    ];
    let points = kinds.map(|(word, course_deg, kind)| {
        crossed("ANY", course_deg, constraint(word.parse().unwrap(), kind))
    });
    for (callouts, wanted) in [
        (Callouts::Hidden, &[][..]),
        (Callouts::Own, &["1000"]),
        (Callouts::All, &["1000", "2000", "3000"]),
    ] {
        let map = Map { callouts, ..map() };
        let seen = of(&map, Route::of([], points));
        let mut told = every_word(&seen);
        told.retain(|word| word.ends_with("000"));
        assert_eq!(told, wanted);
    }
}

/// On the card of the compass the ring near the rim has no word, and an altitude that would go over the rim is not
/// there.
///
/// [2: MAP-282 limit]
#[test]
fn neither_words_nor_altitudes_go_over_the_rim() {
    let map = Map {
        room: Room::Compass,
        orientation: Orientation::Heading,
        callouts: Callouts::Own,
        ..map()
    };
    for (nm, wanted) in [(8.0, &["12000", "TOD"][..]), (22.5, &[])] {
        let its = constraint(12_000.0, ConstraintKind::Own);
        let its = RoutePoint {
            at: off(270.0, nm),
            ..crossed("W", 270.0, its)
        };
        let mut route = Route::of([], [its]);
        route.top = Some(off(90.0, nm));
        let seen = of(&map, route);
        assert!(
            seen.iter()
                .any(|one| matches!(one.shape, Shape::Disc(_, 5.5)))
        );
        let mut told = every_word(&seen);
        told.retain(|word| word == "TOD" || word == "12000");
        told.sort_unstable();
        assert_eq!(told, wanted, "{nm} miles");
    }
}

/// Of two at one place the one of the active leg stands there, and else that of the leg before. None goes over a label
/// of the plan, and no name of a symbol goes over one.
///
/// [2: MAP-292 limit]
#[test]
fn no_altitude_covers_another_word() {
    let own = |feet| constraint(feet, ConstraintKind::Own);
    let map = Map {
        callouts: Callouts::Own,
        ..map()
    };
    let told = |route, marks| {
        let mut told = every_word(&with(&map, route, marks));
        told.retain(|word| word.ends_with("000") || word == "UNDER");
        told
    };
    let none = || Marks::of([], []);
    let near = |name, nm, feet| RoutePoint {
        at: off(90.0, nm),
        ..crossed(name, 90.0, own(feet))
    };
    let (first, second) = (near("ONE", 12.0, 1_000.0), near("TWO", 13.0, 2_000.0));
    let active = RoutePoint {
        is_active: true,
        ..second
    };
    assert_eq!(told(Route::of([], [first, second]), none()), ["1000"]);
    assert_eq!(told(Route::of([], [first, active]), none()), ["2000"]);
    // The label of this one lies where the altitude would stand.
    let label = point(off(90.0, 4.0), called("WWWWW"));
    assert_eq!(told(Route::of([], [first, label]), none()), [""; 0]);
    let under = || {
        let its = super::subject::mark("UNDER", PointKind::Vor, off(90.0, 7.5));
        Marks::of([its], [])
    };
    assert_eq!(told(Route::of([], [first]), under()), ["1000"]);
    assert_eq!(told(Route::of([], []), under()), ["UNDER"]);
}
