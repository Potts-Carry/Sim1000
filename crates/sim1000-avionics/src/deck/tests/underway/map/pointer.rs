// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew moves the map about with the joystick.

mod measured;
mod opened;
mod straight_there;

use super::*;
use crate::map::{Pointed, Room, Toward};

/// To the right and upwards.
const RIGHT: Act = Act::TiltStick(Toward { right: 1, up: 0 });
const UP: Act = Act::TiltStick(Toward { right: 0, up: 1 });
/// How many pixels the range is on a page, and on the inset map.
const RINGS: [(Display, f64); 2] = [(Display::Flight, 91.0), (Display::MultiFunction, 174.0)];

/// So many short pushes to this side, each of which moves the pointer by three pixels.
pub(super) fn taps(side: Act, count: usize) -> Vec<Act> {
    [side, Act::ReleaseStick].repeat(count)
}

pub(super) fn pointed(flight: &Flight, on: Display) -> Option<Pointed> {
    map(flight, on).unwrap().pointer
}

fn middle(flight: &Flight, on: Display) -> LatLon {
    map(flight, on).unwrap().middle().unwrap()
}

/// Lets so many seconds go by in one step.
fn wait(flight: &mut Flight, seconds: u64) {
    flight.now = flight.now.after(Duration::from_secs(seconds));
    flight.step();
}

/// Asserts that a place lies so many miles to the east and to the north of the crossing of the equator with the first
/// meridian.
fn assert_off(at: LatLon, [east, north]: [f64; 2]) {
    let off = [at.lon_deg * 60.0 - east, at.lat_deg * 60.0 - north];
    assert!(
        off.iter().all(|off| off.abs() < 0.02),
        "{at:?} {east} {north}"
    );
}

/// The pointer comes on the display whose joystick is pushed, in the middle of the map, and flashes. It is not there on
/// the other display.
///
/// [2: MAP-099] [2: SYS-026]
#[test]
fn a_push_brings_a_pointer_that_flashes() {
    for on in Display::ALL {
        let mut flight = with_both(&[]);
        assert_eq!(pointed(&flight, on), None);
        flight.work_on(on, &[Act::PushStick]);
        assert_off(pointed(&flight, on).unwrap().at, [0.0; 2]);
        assert_eq!(pointed(&flight, other(on)), None);
        let dark = (0..100).map(|_| {
            flight.step();
            pointed(&flight, on).unwrap().is_dark
        });
        let dark = dark.filter(|is_dark| *is_dark).count();
        assert!((20..=80).contains(&dark), "{dark}");
    }
}

/// Without a map, or without a place for it, there is none.
///
/// [2: MAP-099 invalid]
#[test]
fn there_is_no_pointer_without_a_middle_of_the_map() {
    let mut flight = with_both(&[]);
    flight.at = None;
    flight.step();
    for on in Display::ALL {
        flight.work_on(on, &[Act::PushStick, UP, Act::ReleaseStick]);
        assert_eq!(pointed(&flight, on), None);
    }
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.step();
    let on = Display::MultiFunction;
    flight.work_on(on, &[Act::LargeFms(1), Act::LargeFms(2)]);
    assert_eq!(flight.right().page, "Trip Planning");
    flight.work_on(on, &[Act::PushStick]);
    flight.work_on(on, &[Act::LargeFms(-2)]);
    assert_eq!(pointed(&flight, on), None);
}

/// The pointer moves over the map, which stays. Past the edge the map moves. After another push the pointer is away and
/// the aircraft in the middle again.
///
/// [2: MAP-104]
#[test]
fn the_pointer_moves_and_at_the_edge_the_map() {
    for (on, ring) in RINGS {
        let mut flight = with_both(&[]);
        let nm = |pixels: f64| pixels / ring * 25.0;
        flight.work_on(on, &[Act::PushStick]);
        flight.work_on(on, &taps(RIGHT, 10));
        flight.work_on(on, &taps(UP, 5));
        assert_off(pointed(&flight, on).unwrap().at, [nm(30.0), nm(15.0)]);
        assert_off(middle(&flight, on), [0.0; 2]);
        // The aircraft flies on, and the map stays where it is.
        flight.at = Some(LatLon::new(0.02, 0.0));
        flight.step();
        assert_off(middle(&flight, on), [0.0; 2]);
        // Beyond the edge the place goes on as evenly as before it.
        flight.work_on(on, &taps(RIGHT, 190));
        assert_off(pointed(&flight, on).unwrap().at, [nm(600.0), nm(15.0)]);
        let edge = map(&flight, on).unwrap().room.extent().unwrap().across[1];
        assert_off(middle(&flight, on), [nm(604.0 - edge), 0.0]);
        // Back from there the map stays until the pointer comes to the other edge.
        let left = Act::TiltStick(Toward { right: -1, up: 0 });
        flight.work_on(on, &taps(left, 20));
        assert_off(middle(&flight, on), [nm(604.0 - edge), 0.0]);
        assert_off(pointed(&flight, on).unwrap().at, [nm(540.0), nm(15.0)]);
        flight.work_on(on, &[Act::PushStick]);
        assert_eq!(pointed(&flight, on), None);
        assert_off(middle(&flight, on), [0.0, 1.2]);
    }
}

/// It goes sixty seconds after the hand has left the joystick, however long that was held.
///
/// [2: MAP-102] [2: MAP-102, MAP-304 limit]
#[test]
fn the_pointer_goes_a_minute_after_the_last_hand() {
    for (on, _) in RINGS {
        let mut flight = with_both(&[]);
        flight.work_on(on, &[Act::PushStick]);
        wait(&mut flight, 59);
        flight.work_on(on, &[UP]);
        wait(&mut flight, 90);
        assert!(pointed(&flight, on).is_some());
        flight.work_on(on, &[Act::ReleaseStick]);
        wait(&mut flight, 59);
        assert!(pointed(&flight, on).is_some());
        wait(&mut flight, 1);
        assert_eq!(pointed(&flight, on), None);
        assert_off(middle(&flight, on), [0.0; 2]);
    }
}

/// A short push moves it by three pixels. Held for longer than 300 ms it runs, 150 pixels a second, slantwise as fast.
///
/// [2: MAP-304]
#[test]
fn the_pointer_runs_while_the_joystick_is_held() {
    let on = Display::MultiFunction;
    let nm = |pixels: f64| pixels / 174.0 * 25.0;
    let mut flight = Flight::new(&[]);
    flight.step();
    let slant = |pixels: f64| [nm(pixels * 0.5_f64.sqrt()); 2];
    flight.work_on(on, &[Act::PushStick]);
    flight.work_on(on, &[Act::TiltStick(Toward { right: 1, up: 1 })]);
    let at = |flight: &Flight| pointed(flight, on).unwrap().at;
    assert_off(at(&flight), slant(3.0));
    flight.now = flight.now.after(Duration::from_millis(280));
    flight.step();
    assert_off(at(&flight), slant(3.0));
    for steps in 1..=50 {
        flight.step();
        assert_off(at(&flight), slant(3.0 + 3.0 * f64::from(steps)));
    }
    flight.work_on(on, &[Act::ReleaseStick]);
    let there = at(&flight);
    assert_off(there, slant(156.0));
    wait(&mut flight, 5);
    assert_eq!(at(&flight), there);
}

/// What was up when the pointer came stays up, wherever the aircraft turns, and the joystick moves it on the screen.
///
/// [2: MAP-304]
#[test]
fn the_top_of_the_map_stays_while_the_pointer_is_out() {
    let mut flight = with_both(&[]);
    flight.deck.counted.setup.map.orientation = Orientation::Track;
    flight.says.track_deg = Some(90.0);
    flight.step();
    for (on, ring) in RINGS {
        flight.says.track_deg = Some(90.0);
        flight.step();
        flight.work_on(on, &[Act::PushStick]);
        flight.says.track_deg = Some(200.0);
        flight.work_on(on, &taps(UP, 10));
        let up = |flight: &Flight, on| map(flight, on).unwrap().up_deg;
        assert_eq!((up(&flight, on), up(&flight, other(on))), (90.0, 200.0));
        // East is up.
        assert_off(pointed(&flight, on).unwrap().at, [30.0 / ring * 25.0, 0.0]);
        flight.work_on(on, &[Act::PushStick]);
        assert_eq!(up(&flight, on), 200.0);
    }
}

/// With another direction up than north the map does not say which one it is. It tells of the wind only where it does.
///
/// [2: MAP-073]
#[test]
fn the_directions_go_with_the_pointer_unless_north_is_up() {
    let tells = |flight: &Flight, on| map(flight, on).unwrap().tells_directions();
    for (on, _) in RINGS {
        for (up, is_there) in [
            (Orientation::North, true),
            (Orientation::Track, false),
            (Orientation::Heading, false),
        ] {
            let mut flight = with_both(&[]);
            flight.deck.counted.setup.map.orientation = up;
            (flight.says.nose_deg, flight.says.east_deg) = (Some(40.0), Some(0.0));
            flight.step();
            assert!(tells(&flight, on));
            flight.work_on(on, &[Act::PushStick]);
            assert_eq!(
                (tells(&flight, on), tells(&flight, other(on))),
                (is_there, true)
            );
            flight.work_on(on, &[Act::PushStick]);
            assert!(tells(&flight, on));
        }
    }
}

/// The map goes round what the pointer points at when its range changes.
///
/// [2: MAP-304]
#[test]
fn another_range_brings_the_place_into_the_middle() {
    for (on, ring) in RINGS {
        let mut flight = with_both(&[]);
        flight.work_on(on, &[Act::PushStick]);
        flight.work_on(on, &taps(UP, 20));
        let there = [0.0, 60.0 / ring * 25.0];
        flight.work_on(on, &[Act::Range(-3)]);
        assert_ne!(range(&flight, on), MapRange::FIRST);
        assert_off(middle(&flight, on), there);
        assert_off(pointed(&flight, on).unwrap().at, there);
        // At the end of the ranges it stays where it is.
        flight.work_on(on, &[Act::Range(-128)]);
        flight.work_on(on, &taps(UP, 5));
        let before = pointed(&flight, on).unwrap();
        flight.work_on(on, &[Act::Range(-1)]);
        assert_eq!(pointed(&flight, on).unwrap().middle, before.middle);
    }
}

/// With another page, with the inset map at another place, and on the card of the compass it is gone.
///
/// [2: MAP-304]
#[test]
fn the_pointer_belongs_to_its_map() {
    let on = Display::MultiFunction;
    let mut flight = with_both(&[]);
    flight.work_on(on, &[Act::PushStick]);
    flight.work_on(on, &[Act::FlightPlan]);
    assert_eq!(flight.right().page, "Active Flight Plan");
    assert_eq!(pointed(&flight, on), None);
    flight.work_on(on, &[Act::FlightPlan]);
    assert_eq!(
        (flight.right().page, pointed(&flight, on)),
        ("Navigation Map", None)
    );
    // On the flight display the key that turns the map off takes the pointer away too.
    let on = Display::Flight;
    flight.work_on(on, &[Act::PushStick]);
    assert!(pointed(&flight, on).is_some());
    flight.work_on(on, &[Act::Softkey(2), Act::Softkey(1), Act::Softkey(1)]);
    assert!(map(&flight, on).is_none_or(|map| map.pointer.is_none()));
    assert!(Room::Compass.extent().is_none());
}

/// The map keeps the range that it had when the pointer came, however near the waypoint comes. After that it chooses
/// again.
///
/// [2: MAP-089]
#[test]
fn the_map_chooses_no_range_while_the_pointer_is_out() {
    for on in Display::ALL {
        let mut flight = super::auto_zoom::flight(59.0);
        let ranges = |flight: &Flight| {
            (
                range(flight, on).figure(),
                range(flight, other(on)).figure(),
            )
        };
        assert_eq!(ranges(&flight), (75.0, 75.0));
        flight.work_on(on, &[Act::PushStick]);
        super::auto_zoom::before(&mut flight, 9.0);
        assert_eq!(ranges(&flight), (75.0, 10.0));
        flight.work_on(on, &[Act::PushStick]);
        flight.step();
        assert_eq!(ranges(&flight), (10.0, 10.0));
    }
}

/// The pointer reports resident terrain elevation in feet when available, and refreshes when moved.
///
/// [2: MAP-101]
#[test]
fn the_pointer_reads_terrain_elevation_under_it() {
    use avionics_base::navdata::{NavDb, NavDbError};
    struct Hills;
    impl NavDb for Hills {
        fn terrain_ft(&self, at: LatLon) -> Result<Option<f64>, NavDbError> {
            let feet = if at.lon_deg > 0.01 { 2_400.0 } else { 1_254.6 };
            Ok(Some(feet))
        }
    }
    let step = |flight: &mut Flight, db: &dyn NavDb, acts: &[Act]| {
        flight.now = flight.now.after(STEP);
        let hands: Vec<_> = acts
            .iter()
            .map(|act| Hand {
                on: Display::MultiFunction,
                act: *act,
            })
            .collect();
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let lent = lent(&mut flight.stored, &mut flight.layers);
        flight.says.hand(flight.at, now, |readings| {
            let handed = HandedOver::new(last, readings);
            deck.step_with(now, handed, &hands, db, lent).unwrap();
        });
    };
    let mut flight = with_both(&[]);
    step(&mut flight, &Hills, &[Act::PushStick]);
    assert_eq!(
        pointed(&flight, Display::MultiFunction).unwrap().elev_ft,
        Some(1_254.6)
    );
    step(&mut flight, &Hills, &taps(RIGHT, 20));
    assert_eq!(
        pointed(&flight, Display::MultiFunction).unwrap().elev_ft,
        Some(2_400.0)
    );
    step(&mut flight, &EmptyNavDb, &taps(RIGHT, 10));
    assert_eq!(
        pointed(&flight, Display::MultiFunction).unwrap().elev_ft,
        None
    );
}
