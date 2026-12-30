// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What looks ahead of the aircraft, on a deck that flies and as its crew sets it.

use sim1000_avionics::map::{LookAhead, VectorSetup};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::flown::{Says, against_the_wind, deck, flown, through_air};
use super::*;
use crate::colours::GREEN;

/// How wide the lines are, and those beneath them.
const LINE: f32 = 2.0;
const DARK: f32 = 4.0;
/// Pixels of a nautical mile on a page at 25 miles.
const NM: f32 = 174.0 / 25.0;
const NONE: VectorSetup = VectorSetup {
    track: false,
    look: LookAhead::OneMinute,
    altitude: false,
    wind: false,
    fuel: false,
    reserve_min: 45,
};

/// The keys that enter so many tens and single gallons, and lead back to the map.
fn fuel(tens: usize, ones: usize) -> Vec<Act> {
    let mut acts = [1, 3, 8].map(Act::Softkey).to_vec();
    acts.extend([Act::Softkey(4)].repeat(tens));
    acts.extend([Act::Softkey(3)].repeat(ones));
    acts
}

/// One chain in this colour and of the usual width, and a wider dark one beneath it.
fn only(seen: &[Seen], colour: Rgba8) -> Vec<[f32; 2]> {
    let its = chains(seen, colour, LINE);
    assert_eq!(its.len(), 1, "{its:?}");
    let place = |colour, width| {
        seen.iter().position(|one| {
            one.colour == colour && matches!(&one.shape, Shape::Line(points, wide) if *wide == width && *points == its[0])
        })
    };
    assert!(place(BLACK, DARK).unwrap() < place(colour, LINE).unwrap());
    its[0].clone()
}

/// A line of its colour begins at the aircraft and ends where that will be, on both displays.
///
/// [2: MAP-208]
#[test]
fn the_track_goes_on_ahead() {
    let vectors = VectorSetup {
        track: true,
        look: LookAhead::TenMinutes,
        ..NONE
    };
    for (track, way) in [(0.0, [0.0, -1.0]), (90.0, [1.0, 0.0])] {
        let says = Says {
            ground: [120.0, track],
            ..against_the_wind()
        };
        let (deck, layers) = deck(vectors, says, &[]);
        for (on, scale) in [(Display::MultiFunction, NM), (Display::Flight, 91.0 / 25.0)] {
            let map = deck.over_ground(on);
            let line = only(&shows(&map, &layers), CYAN);
            let middle = Field::of(map.room).ring.0;
            assert_at(line[0], [middle.x, middle.y]);
            let [x, y] = way.map(|part| part * 20.0 * scale);
            let end = line[line.len() - 1];
            let off = (end[0] - middle.x - x).hypot(end[1] - middle.y - y);
            assert!(off < 1.0, "{end:?} {on:?}");
        }
    }
    let (_, seen) = flown(NONE, against_the_wind(), &[]);
    assert!(chains(&seen, CYAN, LINE).is_empty());
}

/// In half a minute and in one it bends with the turn, and no farther than round a quarter of a circle.
///
/// [2: MAP-210]
#[test]
fn a_short_track_bends_with_the_turn() {
    // On 2.5 miles, where a mile is 69.6 pixels.
    let closer = [Act::Range(-6)];
    let ground = through_air() - 10.0;
    for (turn_deg_s, look, bend_deg) in [
        (1.0, LookAhead::HalfMinute, 30.0),
        (1.0, LookAhead::OneMinute, 60.0),
        (3.0, LookAhead::HalfMinute, 90.0),
        (3.0, LookAhead::OneMinute, 90.0),
        (6.0, LookAhead::OneMinute, 90.0),
        (-2.0, LookAhead::HalfMinute, -60.0),
        (-3.0, LookAhead::OneMinute, -90.0),
        (3.0, LookAhead::TwoMinutes, 0.0),
        (3.0, LookAhead::FiveMinutes, 0.0),
        (3.0, LookAhead::TenMinutes, 0.0),
        (3.0, LookAhead::TwentyMinutes, 0.0),
    ] {
        let vectors = VectorSetup {
            track: true,
            look,
            ..NONE
        };
        let says = Says {
            turn_deg_s: Some(turn_deg_s),
            ..against_the_wind()
        };
        let (_, seen) = flown(vectors, says, &closer);
        let line = only(&seen, CYAN);
        let end = line[line.len() - 1];
        if bend_deg == 0.0 {
            let is_ahead = |at: &[f32; 2]| (at[0] - 587.0).abs() < 0.5 && at[1] < 393.5;
            assert!(line.iter().all(is_ahead), "{look:?}");
            assert!(end[1] < 120.0, "{look:?} end={end:?}");
            continue;
        }
        let radius = ground / 3_600.0 / f64::to_radians(f64::abs(turn_deg_s)) * 69.6;
        let bend = f64::to_radians(bend_deg);
        let (x, y) = (
            radius * (1.0 - bend.cos()) * bend.signum(),
            radius * bend.sin().abs(),
        );
        let off = (f64::from(end[0]) - 587.0 - x).hypot(393.0 - f64::from(end[1]) - y);
        assert!(off < 1.0, "{turn_deg_s} {look:?} {end:?}");
    }
}

/// Turned up to 6000 feet the arc lies where the aircraft climbs through them, and across its track. An aircraft that
/// flies level or away from them does not get there.
///
/// [2: MAP-211]
#[test]
fn an_arc_lies_where_the_selected_altitude_is_reached() {
    let vectors = VectorSetup {
        altitude: true,
        ..NONE
    };
    let to = |feet| [Act::SelectAltitude(feet)];
    let ground = through_air() - 10.0;
    for (feet, climb_fpm, is_there) in [
        (6_000, 500.0, true),
        (6_000, 0.0, false),
        (6_000, -500.0, false),
        (4_000, -500.0, true),
        (4_000, 500.0, false),
    ] {
        for (track, way) in [(0.0, [0.0, -1.0]), (90.0, [1.0, 0.0])] {
            let says = Says {
                ground: [ground, track],
                climb_fpm: Some(climb_fpm),
                ..against_the_wind()
            };
            let (_, seen) = flown(vectors, says, &to(feet));
            if !is_there {
                assert!(chains(&seen, CYAN, LINE).is_empty(), "{feet} {climb_fpm}");
                continue;
            }
            let arc = only(&seen, CYAN);
            // In two minutes.
            let far = ground as f32 / 30.0 * NM;
            let [x, y] = way;
            assert_at(arc[arc.len() / 2], [587.0 + far * x, 393.0 + far * y]);
            // Both ends lie behind that, one to the left of the track and one to the right.
            let ends = [arc[0], arc[arc.len() - 1]].map(|[left, down]| {
                let (left, down) = (left - 587.0, down - 393.0);
                [left * x + down * y, down * x - left * y]
            });
            assert!(
                (ends[0][0] - ends[1][0]).abs() < 0.5 && ends[0][0] < far - 5.0,
                "{ends:?}"
            );
            assert!((ends[0][1] + ends[1][1]).abs() < 0.5, "{ends:?}");
            assert!((ends[0][1] - ends[1][1]).abs() > 50.0, "{ends:?}");
        }
    }
}

/// The figure and its unit in the box, and which way the arrow points: the farthest of its corners from its middle.
fn wind_box(seen: &[Seen]) -> Option<(String, [f32; 2])> {
    let words = texts(seen, WHITE);
    let (_, unit) = words.iter().find(|(word, _)| word == "KT")?;
    let its = words
        .iter()
        .find(|(_, at)| (at[1] - unit[1]).abs() < 3.0 && at[0] < unit[0])?;
    let arrow = seen.iter().filter(|one| one.colour == WHITE);
    let mut arrow = arrow.filter_map(|one| match &one.shape {
        Shape::Area(corners)
            if corners.len() == 8 && corners[0][0] > 940.0 && corners[0][1] < 100.0 =>
        {
            Some(corners.clone())
        }
        _ => None,
    });
    let arrow = arrow.next()?;
    // It begins and ends at its point.
    let foot = [arrow[3], arrow[4]];
    let foot = [0, 1].map(|part| (foot[0][part] + foot[1][part]) / 2.0);
    let long = (arrow[0][0] - foot[0]).hypot(arrow[0][1] - foot[1]);
    // To the left of the figures, at the upper right of the map.
    assert!(arrow[0][0] < its.1[0] && unit[0] > 940.0 && unit[1] < 100.0);
    Some((
        its.0.clone(),
        [0, 1].map(|part| ((arrow[0][part] - foot[part]) / long).round()),
    ))
}

/// The arrow points where the wind blows, on the map as it is turned, and the box tells how fast. Less than one knot is
/// no wind.
///
/// [2: MAP-212]
#[test]
fn the_box_tells_of_the_wind() {
    let vectors = VectorSetup { wind: true, ..NONE };
    let air = through_air();
    for (ground, figure, way) in [
        (air - 10.0, "10", [0.0, 1.0]),
        (air + 27.0, "27", [0.0, -1.0]),
        (air - 1.0, "1", [0.0, 1.0]),
    ] {
        let says = Says {
            ground: [ground, 0.0],
            ..against_the_wind()
        };
        let (map, seen) = flown(vectors, says, &[]);
        assert_eq!(wind_box(&seen), Some((figure.to_owned(), way)));
        let turned = Map {
            orientation: Orientation::Track,
            up_deg: 90.0,
            ..map
        };
        let [x, y] = way;
        let seen = alone(&turned);
        assert_eq!(wind_box(&seen), Some((figure.to_owned(), [y, -x])));
    }
    let calm = Says {
        ground: [air - 0.9, 0.0],
        ..against_the_wind()
    };
    assert_eq!(wind_box(&flown(vectors, calm, &[]).1), None);
    assert_eq!(wind_box(&flown(NONE, against_the_wind(), &[]).1), None);
}

/// An aircraft that stands does not tell it, and the pages of a waypoint have no room for it.
///
/// [2: MAP-213]
#[test]
fn there_is_no_box_before_the_aircraft_moves_nor_on_the_pages_of_a_waypoint() {
    let vectors = VectorSetup { wind: true, ..NONE };
    let stands = Says {
        ground: [0.0, 0.0],
        ..against_the_wind()
    };
    assert_eq!(wind_box(&flown(vectors, stands, &[]).1), None);
    // The first click opens the window of the pages.
    let pages = |page: i8| [Act::LargeFms(1), Act::LargeFms(1), Act::SmallFms(page)];
    for page in 0..5 {
        let (map, seen) = flown(vectors, against_the_wind(), &pages(page));
        assert_eq!(
            (map.room, wind_box(&seen)),
            (Room::BesideColumn, None),
            "{page}"
        );
    }
}

/// How far the corners of a ring are from their middle, the least and the most, and that middle.
fn ring(corners: &[[f32; 2]]) -> ([f32; 2], [f32; 2]) {
    let mut ends = [[f32::MAX; 2], [f32::MIN; 2]];
    for at in corners {
        for part in 0..2 {
            ends[0][part] = ends[0][part].min(at[part]);
            ends[1][part] = ends[1][part].max(at[part]);
        }
    }
    let middle = [0, 1].map(|part| (ends[0][part] + ends[1][part]) / 2.0);
    let radii = corners
        .iter()
        .map(|at| (at[0] - middle[0]).hypot(at[1] - middle[1]));
    let far = radii.fold([f32::MAX, 0.0_f32], |[least, most], one| {
        [least.min(one), most.max(one)]
    });
    (middle, far)
}

/// Ten gallons last an hour, of which three quarters are kept back. The outer ring is as far away as the aircraft gets
/// in the hour and the inner one, of dots, as in the rest of it. Both lie downwind, the outer one farther, and the time
/// stands at the inner one.
///
/// [2: MAP-214, MAP-215, MAP-217, MAP-218] [2: EIS-050, EIS-051, EIS-052, EIS-054]
#[test]
fn two_rings_tell_how_far_the_fuel_lasts() {
    let vectors = VectorSetup {
        fuel: true,
        ..VectorSetup::default()
    };
    assert_eq!(vectors.reserve_min, 45);
    // On 150 miles: 1.16 pixels a mile.
    let mut acts = fuel(1, 0);
    acts.push(Act::Range(5));
    let air = through_air() as f32;
    for (ground, wind) in [(-10.0, 10.0_f32), (20.0, -20.0)] {
        let says = Says {
            ground: [through_air() + ground, 0.0],
            ..against_the_wind()
        };
        let (map, seen) = flown(vectors, says, &acts);
        assert_eq!(map.range.figure(), 150.0);
        let scale = 174.0 / 150.0;
        let near = |one: f32, other: f32| (one / other - 1.0).abs() < 0.05;
        let outer = chains(&seen, GREEN, LINE);
        let outer: Vec<_> = outer.into_iter().filter(|chain| chain.len() > 2).collect();
        assert_eq!(outer.len(), 1);
        let (middle, [least, most]) = ring(&outer[0]);
        assert!(
            near(least, air * scale) && near(most, air * scale),
            "{least} {most}"
        );
        assert!((middle[1] - 393.0 - wind * scale).abs() < 6.0, "{middle:?}");
        let dots: Vec<_> = seen
            .iter()
            .filter(|one| one.colour == GREEN)
            .filter_map(|one| match &one.shape {
                Shape::Line(ends, _) if ends.len() == 2 => Some(ends[0]),
                _ => None,
            })
            .collect();
        assert!(dots.len() > 20, "{}", dots.len());
        let (middle, [least, most]) = ring(&dots);
        assert!(
            least > air * scale / 4.0 - 3.0 && most < air * scale / 4.0 + 3.0,
            "{least} {most}"
        );
        assert!(
            (middle[1] - 393.0 - wind * scale / 4.0).abs() < 3.0,
            "{middle:?}"
        );
        let words = texts(&seen, GREEN);
        assert_eq!(words.len(), 1);
        let (time, at) = &words[0];
        assert!(time == "00h 14m" || time == "00h 15m", "{time}");
        let off = (at[0] - middle[0]).hypot(at[1] - middle[1]);
        assert!((off - most).abs() < 6.0 && at[1] < middle[1], "{at:?}");
        assert!(chains(&seen, AMBER, LINE).is_empty());
    }
}

/// With less than the reserve there is one ring, amber and whole.
///
/// [2: MAP-216] [2: EIS-053]
#[test]
fn the_ring_is_amber_when_only_the_reserve_is_left() {
    let vectors = VectorSetup { fuel: true, ..NONE };
    let mut acts = fuel(0, 7);
    acts.push(Act::Range(5));
    let (_, seen) = flown(vectors, against_the_wind(), &acts);
    let (_, [least, most]) = ring(&only(&seen, AMBER));
    let far = through_air() as f32 * 0.7 * 174.0 / 150.0;
    assert!((least / far - 1.0).abs() < 0.05 && (most / far - 1.0).abs() < 0.05);
    assert!(seen.iter().all(|one| one.colour != GREEN));
}

/// The time goes round the ring to where that is seen, and is not there while nothing of the ring is.
#[test]
fn the_time_stands_where_the_ring_is_seen() {
    let vectors = VectorSetup { fuel: true, ..NONE };
    for (clicks, is_seen) in [(4, true), (1, true), (0, true), (-3, false)] {
        let mut acts = fuel(1, 0);
        acts.push(Act::Range(clicks));
        let (deck, layers) = deck(vectors, against_the_wind(), &acts);
        for on in Display::ALL {
            let map = deck.over_ground(on);
            let map = Map {
                range: MapRange::FIRST.turned(clicks),
                ..map
            };
            let window = Field::of(map.room).window;
            let words = texts(&shows(&map, &layers), GREEN);
            assert_eq!(words.len(), usize::from(is_seen), "{clicks} {on:?}");
            assert!(
                words
                    .iter()
                    .all(|(_, [x, y])| window.inset(6.0).contains(pt(*x, *y)))
            );
        }
    }
}
