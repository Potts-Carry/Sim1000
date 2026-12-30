// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The map among the instruments.

use avionics_base::earth::LatLon;
use sim_glass::SceneSlot;
use sim1000_avionics::engine_strip::EngineStrip;
use sim1000_avionics::map::Map;
use sim1000_avionics::speed_references::{Field, ReferencesWindow};

use super::*;
use crate::colours::BLACK;
use crate::seen::{Seen, scene};

/// A display on which much is seen, with its map there.
fn with(room: Option<Room>, at: Option<LatLon>) -> FlightDisplay {
    let map = room.map(|room| Map {
        room,
        at: Placed::Measured(at),
        ..Map::default()
    });
    FlightDisplay {
        airspeed: is(120.0),
        altitude: is(5_000.0),
        vertical_speed: is(-300.0),
        heading: is(78.0),
        over_ground: OverGround {
            map,
            ..OverGround::default()
        },
        outside: air_outside(),
        engine: (room == Some(Room::InsetAtRight)).then(EngineStrip::default),
        ..attitude(5.0, 10.0, 0.0)
    }
}

fn sheets(shown: &FlightDisplay) -> [Sheet; 2] {
    let mut face = FlightFace::new().unwrap();
    face.frame(shown, &Layers::NONE).unwrap().sheets
}

fn read(slot: &SceneSlot) -> Vec<Seen> {
    scene(&slot.scene)
}

const HERE: Option<LatLon> = Some(LatLon::new(39.0, -95.0));

/// Nothing of the instruments goes with the map, whatever becomes of it. Beneath an inset it is dark, so that the sky is
/// not seen where nobody draws the ground.
///
/// [2: MAP-281, MAP-287]
#[test]
fn an_inset_lies_over_the_instruments() {
    for (room, corner) in [
        (Room::Inset, Rect::new(0.0, 483.75, 241.0, 227.25)),
        (Room::InsetAtRight, Rect::new(717.0, 490.0, 306.0, 221.0)),
    ] {
        for at in [HERE, None] {
            let shown = with(Some(room), at);
            let [lower, upper] = sheets(&shown);
            let without = FlightDisplay {
                over_ground: OverGround::default(),
                ..shown
            };
            let [bare, _] = sheets(&without);
            let (dark, instruments) = lower.scenes.split_last().unwrap();
            assert_eq!(instruments, bare.scenes);
            assert!(lower.maps.is_empty());
            let Rect { x, y, w, h } = corner;
            let corners = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            let [area] = &read(dark)[..] else {
                panic!("{dark:?}")
            };
            assert_eq!(
                (&area.shape, area.colour),
                (&Shape::Area(corners.to_vec()), BLACK)
            );
            assert_eq!(upper.maps.len(), usize::from(at.is_some()));
            assert!(upper.maps.iter().all(|map| map.rect == corner));
            assert!(upper.scenes.iter().any(|slot| !read(slot).is_empty()));
        }
    }
}

/// The window that is open in the corner stands there in the place of the map, and at the other side beside it. The
/// time that runs in the corner while no window is open lies over the map.
///
/// [2: MAP-284]
#[test]
fn a_window_stands_in_the_place_of_the_map_in_its_corner() {
    let window = Some(Window::References(ReferencesWindow {
        field: Field::Time,
        entry: None,
        menu: None,
    }));
    for (room, is_there, window, title) in [
        (Room::Inset, true, window, "References"),
        (Room::InsetAtRight, false, window, "References"),
        (Room::Inset, true, None, "TMR"),
        (Room::InsetAtRight, true, None, "TMR"),
    ] {
        let shown = FlightDisplay {
            window,
            ..with(Some(room), HERE)
        };
        let [lower, upper] = sheets(&shown);
        let is_title = |one: &Seen| matches!(&one.shape, Shape::Text(word, ..) if word == title);
        if !is_there {
            // It is as without a map, which asks for no ground then.
            let mut without = shown;
            without.over_ground.map = None;
            assert_eq!(upper, Sheet::default());
            assert_eq!(lower, sheets(&without)[0]);
            let mut words = lower.scenes.iter().flat_map(read);
            assert!(words.any(|one| is_title(&one)));
            continue;
        }
        let ring = read(&upper.scenes[0])
            .into_iter()
            .find_map(|one| match one.shape {
                Shape::Arc(middle, 91.0, _) => Some(middle),
                _ => None,
            });
        let is_right = room == Room::InsetAtRight;
        assert_eq!(
            ring,
            Some(if is_right {
                [870.0, 601.0]
            } else {
                [120.0, 596.75]
            })
        );
        let over = upper.scenes.last().unwrap();
        assert_eq!(lower.scenes.contains(over), is_right);
        assert_eq!(read(over).iter().any(is_title), is_right);
    }
}

/// The map in the compass lies right below that. The other scenes stay as they are.
///
/// [2: MAP-281]
#[test]
fn the_map_in_the_compass_lies_below_it() {
    let shown = with(Some(Room::Compass), HERE);
    let [lower, upper] = sheets(&shown);
    assert_eq!(upper, Sheet::default());
    assert!(lower.maps.is_empty());
    let without = FlightDisplay {
        over_ground: OverGround::default(),
        ..shown
    };
    let [bare, _] = sheets(&without);
    let map = lower.scenes.len() - bare.scenes.len();
    assert!(map > 0);
    for (number, slot) in bare.scenes.iter().enumerate() {
        let its = if number < CARD { number } else { number + map };
        assert_eq!(lower.scenes[its] == *slot, number != CARD, "{number}");
    }
    let ground = &read(&lower.scenes[CARD])[0].shape;
    assert_eq!(*ground, Shape::Disc([460.0, 640.5], 174.5));
}
