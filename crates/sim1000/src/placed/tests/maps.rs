// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the maps of both displays say of the place, while the deck flies.

use core::ops::ControlFlow;

use avionics_base::navdata::{Count, Found, NavDbError, NavPoint, PointKind};
use sim1000_avionics::flight_plan::Phase;

use super::*;
use crate::seen::seen;

/// The middle of the ring of the inset, of the map in the compass and of the page.
const INSET: At = [120.0, 596.75];
const CARD: At = [460.0, 652.5];
const PAGE: At = [587.0, 393.0];

/// What a map with the aircraft at this place says of it: the sign over it, or that there is none, and whether an
/// aircraft is there.
fn told(seen: &[Seen], [x, y]: At) -> (Vec<String>, bool) {
    let beside = |at: &At| ((at[0] - x).abs(), (at[1] - y).abs());
    let mut words = texts(seen, AMBER);
    words.retain(|(word, at)| match (word.as_str(), beside(at)) {
        ("DR", (aside, off)) => aside < 25.0 && off < 3.0,
        ("NO GPS POSITION", (aside, _)) => aside < 250.0,
        _ => false,
    });
    let is_there = areas(seen, WHITE).iter().any(|corners| {
        let middle = |axis: usize| {
            let all = || corners.iter().map(|at| at[axis]);
            let ends = [
                all().fold(f32::MAX, f32::min),
                all().fold(f32::MIN, f32::max),
            ];
            ends[0].midpoint(ends[1])
        };
        let (aside, off) = beside(&[middle(0), middle(1)]);
        corners.len() >= 6 && aside < 1.0 && off < 3.0
    });
    (words.into_iter().map(|(word, _)| word).collect(), is_there)
}

/// What the maps say: the inset, that in the compass, and the page.
fn maps(flight: &mut Flight) -> [(Vec<String>, bool); 3] {
    let [inset, card] = [("Inset Map", INSET), ("HSI Map", CARD)].map(|(key, middle)| {
        flight.press(&["Map/HSI", "Layout", key, "Back", "Back"]);
        told(&seen(&flight.left()), middle)
    });
    let page: Vec<_> = right(&flight.right()).into_iter().flatten().collect();
    [inset, card, told(&page, PAGE)]
}

/// A database that covers all the world, with one airport or none.
struct World(Option<NavPoint>);

impl World {
    /// Gives the airport if it is `meant`.
    fn give(
        &self,
        is_meant: impl Fn(&NavPoint) -> bool,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Found {
        let mut count = Count::of(most);
        if let Some(airport) = self.0.iter().find(|airport| is_meant(airport)) {
            // There is no other one that could be wanted.
            let _flow = count.give(|| each(airport));
        }
        count.found()
    }
}

impl NavDb for World {
    fn named(
        &self,
        ident: &str,
        _: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        Ok(self.give(|airport| *airport.ident == *ident, most, each))
    }

    fn starting_with(
        &self,
        prefix: &str,
        _: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        Ok(self.give(|airport| airport.ident.starts_with(prefix), most, each))
    }

    fn nearest(
        &self,
        kind: PointKind,
        _: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        Ok(self.give(|airport| airport.kind == kind, most, each))
    }
}

/// On the way and over an ocean the aircraft goes on with the sign over it. Near the destination there is no
/// reckoning: no map has an aircraft then, or says where it could be. With the first place that is measured again all is as
/// it was.
///
/// [2: MAP-207, MAP-223]
#[test]
fn a_lost_place_is_told_on_every_map() {
    let destination = NavPoint::new(
        Ident::new("D").unwrap(),
        PointKind::Airport,
        LatLon::new(1.7, 0.0),
    );
    let with_airport: &'static World = Box::leak(Box::new(World(Some(destination))));
    let ways: [(&str, &'static dyn NavDb, Phase); 3] = [
        ("ABC", &EmptyNavDb, Phase::Enroute),
        ("ABC", &World(None), Phase::Oceanic),
        ("AD", with_airport, Phase::Terminal),
    ];
    for (points, database, phase) in ways {
        let mut flight = Flight::through(points, database);
        let known = [(); 3].map(|()| (Vec::new(), true));
        assert_eq!(maps(&mut flight), known);
        let course = flight.left().course.measured().unwrap();
        assert_eq!(course.phase, Some(phase));
        flight.has_receiver = false;
        (0..20).for_each(|_| flight.go_on());
        let is_there = phase != Phase::Terminal;
        assert_eq!(flight.deck.is_reckoning(), is_there);
        let says = if is_there { "DR" } else { "NO GPS POSITION" };
        let lost = [(); 3].map(|()| (vec![says.to_owned()], is_there));
        assert_eq!(maps(&mut flight), lost, "{phase:?}");
        flight.has_receiver = true;
        flight.go_on();
        assert_eq!(maps(&mut flight), known);
    }
}
