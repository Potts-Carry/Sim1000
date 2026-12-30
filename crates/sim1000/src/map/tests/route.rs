// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan on the map.

use super::*;

/// Each kind of leg has its line.
///
/// [2: MAP-011] [2: FPL-003, FPL-004, FPL-005, FPL-007, FPL-008, FPL-009, FPL-010, FPL-011]
#[test]
fn the_legs_are_told_apart() {
    let line = Line::Straight([off(270.0, 10.0), off(90.0, 10.0)]);
    let seen = |along, stands, is_next| {
        let piece = Piece {
            is_next,
            ..piece(line, along, stands)
        };
        of(&map(), Route::of([piece], []))
    };
    for (stands, colour, width) in [
        (Stands::Active, MAGENTA, 5.0),
        (Stands::Ahead, WHITE, 5.0),
        (Stands::Apart, Rgba8::rgb(200, 200, 200), 3.0),
    ] {
        let course = chains(&seen(Along::Course, stands, false), colour, width);
        assert_eq!(course.len(), 1, "{stands:?}");
        assert_eq!(
            chains(&seen(Along::Corner, stands, false), colour, 1.5).len(),
            1
        );
    }
    let long = 20.0 * 174.0 / 25.0;
    for (along, step) in [(Along::Heading, 32.0), (Along::Joining, 16.0)] {
        for (stands, colour, is_next) in [
            (Stands::Active, MAGENTA, false),
            (Stands::Ahead, WHITE, true),
        ] {
            let seen = seen(along, stands, is_next);
            let heads: Vec<_> = areas(&seen, colour)
                .into_iter()
                .filter(|corners| corners.len() == 3)
                .collect();
            let many = heads.len() as f32;
            assert!((many - long / step).abs() <= 1.0, "{along:?} {many}");
            // Fourteen long and seven wide, to the east.
            let [tip, one, other] = heads[0][..] else {
                panic!("{heads:?}")
            };
            assert_at(tip, [one[0] + 14.0, one[1] - 3.5]);
            assert_at(one, [other[0], other[1] + 7.0]);
            assert_at(heads[1][0], [tip[0] + step, tip[1]]);
        }
    }
    let squares = areas(&seen(Along::Joining, Stands::Ahead, false), WHITE);
    let squares = squares.iter().filter(|corners| {
        let wide = corners[1][0] - corners[0][0];
        corners.len() == 4 && (wide - 3.0).abs() < 0.01
    });
    assert!((squares.count() as f32 - long / 7.0).abs() <= 1.0);
}

/// The active leg lies over the others.
#[test]
fn the_active_leg_lies_on_top() {
    let line = Line::Straight([off(270.0, 10.0), off(90.0, 10.0)]);
    let pieces = [Stands::Active, Stands::Ahead, Stands::Apart];
    let route = Route::of(pieces.map(|stands| piece(line, Along::Course, stands)), []);
    let seen = of(&map(), route);
    let place = |colour| {
        seen.iter().position(|one| {
            one.colour == colour && matches!(&one.shape, Shape::Line(points, _) if points.len() > 1)
        })
    };
    assert!(place(MAGENTA) > place(WHITE));
}

/// Extended OBS course line renders in magenta across the waypoint.
///
/// [2: PFD-159]
#[test]
fn the_obs_course_line_is_drawn_in_magenta() {
    let obs = Line::Straight([off(270.0, 40.0), off(90.0, 40.0)]);
    let mut route = Route::of([], []);
    route.obs = Some(obs);
    let seen = of(&map(), route);
    assert_eq!(chains(&seen, MAGENTA, 2.0).len(), 1);
}

pub(super) fn point(at: Spot, name: LegName) -> RoutePoint {
    let sign = Sign {
        letter: None,
        kind: PointKind::Fix,
        is_towered: false,
        has_services: false,
        is_soft: false,
        sends: None,
    };
    RoutePoint {
        at,
        name,
        sign: name.ident().map(|_| sign),
        is_overflown: false,
        is_active: false,
        constraint: None,
    }
}

/// Black letters on a white plate, and of the active waypoint magenta ones on a dark plate.
///
/// [2: FPL-014, FPL-016, FPL-019]
#[test]
fn the_points_have_their_signs_and_labels() {
    let there = off(90.0, 12.0);
    let plain = of(&map(), Route::of([], [point(there, called("DIGGY"))]));
    let (_, at) = texts(&plain, BLACK)
        .into_iter()
        .find(|(text, _)| text == "DIGGY")
        .unwrap();
    assert!(at[0] > 587.0 + 12.0 * 6.96 && at[1] < 393.0);
    let active = RoutePoint {
        is_active: true,
        ..point(there, called("TOP"))
    };
    let active = of(&map(), Route::of([], [active]));
    assert_eq!(texts(&active, MAGENTA)[0].0, "TOP");
    let dark = Rgba8::rgb(20, 26, 30);
    let plates = |seen: &[Seen], colour| {
        let its = areas(seen, colour).into_iter();
        its.filter(|plate| (plate[2][1] - plate[0][1] - 17.0).abs() < 0.1)
            .count()
    };
    assert_eq!([plates(&plain, WHITE), plates(&plain, dark)], [1, 0]);
    assert_eq!([plates(&active, WHITE), plates(&active, dark)], [0, 1]);
    let framed = chains(&active, WHITE, 1.5);
    assert!(framed.iter().any(|edge| edge.len() >= 4), "{framed:?}");
    let over = RoutePoint {
        is_overflown: true,
        ..point(there, called("OVER"))
    };
    let over = of(&map(), Route::of([], [over]));
    let arms = |seen: &[Seen]| {
        let black = seen.iter().filter(|one| one.colour == BLACK);
        let its = black.filter_map(|one| match &one.shape {
            Shape::Line(points, _) if points.len() == 2 => Some([points[0], points[1]]),
            _ => None,
        });
        its.map(|[from, to]| [to[0] - from[0], to[1] - from[1]].map(f32::round))
            .collect::<Vec<_>>()
    };
    assert_eq!(arms(&over), [[10.0, 0.0], [0.0, 10.0]]);
    let rings = over
        .iter()
        .filter(|one| matches!(one.shape, Shape::Arc(_, radius, _) if radius == 5.0));
    assert_eq!(rings.count(), 1);
    let discs = |seen: &[Seen], colour| {
        let its = seen.iter().filter(|one| one.colour == colour);
        its.filter_map(|one| match one.shape {
            Shape::Disc(_, radius) => Some(radius),
            _ => None,
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(discs(&over, Rgba8::rgb(0, 150, 150)), [7.5]);
    let nameless = of(&map(), Route::of([], [point(there, LegName::default())]));
    assert_eq!(
        (discs(&nameless, WHITE), discs(&nameless, BLACK)),
        (vec![4.0], vec![1.8])
    );
    assert_eq!(
        texts(&nameless, BLACK),
        texts(&of(&map(), Route::of([], [])), BLACK)
    );
    // One far away has no label.
    let far = of(
        &map(),
        Route::of([], [point(off(90.0, 100.0), called("FAR"))]),
    );
    assert!(!texts(&far, BLACK).iter().any(|(text, _)| text == "FAR"));
}

/// The altitude or the word for the crew is on a plate like those of the waypoints, and no other name goes over it.
///
/// [2: MAP-288]
#[test]
fn the_end_of_a_leg_without_a_waypoint_has_a_label() {
    let there = off(90.0, 12.0);
    let [x, y] = [587.0 + 12.0 * 6.96, 393.0];
    for (end, words) in [
        (LegEnd::Altitude(2_000), &["2000", "FT"][..]),
        (LegEnd::ByHand, &["MANSEQ"]),
    ] {
        for (is_active, colour) in [(false, BLACK), (true, MAGENTA)] {
            let name = LegName {
                end,
                ..LegName::default()
            };
            let its = RoutePoint {
                is_active,
                ..point(there, name)
            };
            let under = super::subject::mark("UNDER", PointKind::Airport, off(90.0, 13.5));
            let route = Route::of([], [its]);
            let seen = with(&map(), route, Marks::of([under], []));
            let told = texts(&seen, colour).into_iter();
            let told: Vec<_> = told
                .filter(|(word, _)| words.contains(&word.as_str()))
                .collect();
            assert_eq!(told.len(), words.len(), "{told:?}");
            for (_, at) in &told {
                assert!(at[0] > x && at[0] < x + 60.0 && at[1] < y && at[1] > y - 25.0);
            }
            let sizes = seen.iter().filter_map(|one| match &one.shape {
                Shape::Text(word, _, size, _) if words.contains(&word.as_str()) => Some(*size),
                _ => None,
            });
            assert!(sizes.is_sorted_by(|word, unit| unit < word));
            assert!(!every_word(&seen).contains(&"UNDER".to_owned()));
            let discs = seen.iter().filter(|one| {
                matches!(one.shape, Shape::Disc(_, radius) if radius == 4.0) && one.colour == WHITE
            });
            assert_eq!(discs.count(), 1);
        }
    }
}

/// A leg over the date line and one from continent to continent lie where they lead, at every range.
#[test]
fn a_long_leg_is_drawn_whole() {
    let ends = [LatLon::new(35.0, 140.0), LatLon::new(37.0, -122.0)];
    let line = Line::Straight(ends.map(Spot::of));
    for (at, clicks) in [(179.0, 10), (-179.0, 10), (179.0, 5), (-179.0, 5)] {
        let middle = ends[0].moved(ends[0].course_deg(ends[1]), 2_300.0);
        let map = Map {
            at: Placed::Measured(Some(LatLon::new(middle.lat_deg, at))),
            range: MapRange::FIRST.turned(clicks),
            ..map()
        };
        let seen = of(
            &map,
            Route::of([piece(line, Along::Course, Stands::Active)], []),
        );
        let chains = chains(&seen, MAGENTA, 5.0);
        assert!(!chains.is_empty());
        for chain in chains {
            for pair in chain.windows(2) {
                let wide = (pair[1][0] - pair[0][0]).abs();
                assert!(wide < 300.0, "{at} {clicks} {pair:?}");
            }
        }
    }
    // On the leg itself the line goes through the aircraft at the shortest range.
    let on_it = ends[0].moved(ends[0].course_deg(ends[1]), 1_234.5);
    let map = Map {
        at: Placed::Measured(Some(on_it)),
        range: MapRange::SMALLEST,
        ..map()
    };
    let seen = of(
        &map,
        Route::of([piece(line, Along::Heading, Stands::Active)], []),
    );
    let heads = areas(&seen, MAGENTA);
    assert!((10..60).contains(&heads.len()), "{}", heads.len());
    let near = heads
        .iter()
        .map(|head| (head[0][0] - 587.0).hypot(head[0][1] - 393.0));
    assert!(near.fold(f32::MAX, f32::min) < 40.0);
}

/// The two halves of a leg that passes behind the pole are beyond the left and the right edge of the map, and nothing
/// joins them across it.
#[test]
fn a_leg_on_the_other_side_of_the_earth_does_not_cross_the_map() {
    let line = Line::Straight([-20.0, 20.0].map(|east| Spot::of(LatLon::new(70.0, east))));
    let map = Map {
        at: Placed::Measured(Some(LatLon::new(70.0, 179.0))),
        range: MapRange::LARGEST,
        ..map()
    };
    let route = Route::of([piece(line, Along::Course, Stands::Active)], []);
    assert_eq!(chains(&of(&map, route), MAGENTA, 5.0).len(), 0);
}

/// Along a line that goes far beyond the window only what is seen there is worked out, and in the same places as if it
/// was all there.
#[test]
fn a_million_pixels_are_not_walked_through() {
    let window = Field::WHOLE.window;
    let far = line::beads(&[pt(-1e6, 393.0), pt(1e6, 393.0)], 32.0, window);
    assert!((27..=30).contains(&far.len()), "{}", far.len());
    let near = line::beads(&[pt(0.0, 393.0), pt(1_100.0, 393.0)], 32.0, window);
    assert_eq!(near[0].0.x, 16.0 + 32.0 * 4.0);
    assert!(line::beads(&[pt(-1e6, 9_000.0), pt(1e6, 9_000.0)], 32.0, window).is_empty());
}

/// [2: MAP-264 limit]
#[test]
fn a_plan_without_room_for_its_end_says_so() {
    let line = Line::Straight([off(270.0, 10.0), off(90.0, 10.0)]);
    let one = piece(line, Along::Course, Stands::Ahead);
    let says = |many| {
        let seen = of(&map(), Route::of(std::iter::repeat_n(one, many), []));
        texts(&seen, AMBER).len()
    };
    assert_eq!([says(200), says(201)], [0, 1]);
}
