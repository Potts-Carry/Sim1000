// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The procedure that is highlighted lies on the map beside its boxes.

use super::*;
use crate::map::{Map, Orientation, Room, Stands, Subject};

impl Crew {
    fn wait_for(&mut self, long: Duration) {
        let steps = long.as_nanos().checked_div(STEP.as_nanos()).unwrap();
        (0..steps).for_each(|_| self.work(&[]));
    }

    fn map(&self) -> Map {
        self.page().map.unwrap()
    }

    /// The waypoints on the preview.
    fn previewed(&self) -> Vec<String> {
        let points = self.flight.layers.preview.route.points.iter();
        let name = |ident: &Ident| ident.as_str().to_owned();
        let named = points.filter_map(|point| point.waypoint.as_ref());
        named.map(|(ident, _)| name(ident)).collect()
    }

    /// Those of the sequence that are waypoints.
    fn waypoints(&self) -> Vec<String> {
        let lines = self.loading().sequence.lines;
        let names = lines
            .iter()
            .flatten()
            .filter_map(|line| match line.name.end {
                LegEnd::Point(ident) => Some(ident.as_str().to_owned()),
                _ => None,
            });
        names.collect()
    }
}

/// Every line that the crew highlights is drawn, in the place of the flight plan, and it is in the middle.
///
/// [2: PRC-011] [2: MAP-277 normal]
#[test]
fn what_is_highlighted_is_drawn() {
    let (mut crew, _) = crew(Display::MultiFunction, &[&two_points]);
    crew.flight.deck.counted.setup.map.orientation = Orientation::Track;
    crew.open(ProcedureKind::Departure);
    crew.work(&[Act::Enter]);
    let mut all = Vec::new();
    for (cursor, hand) in [
        (Cursor::Title, Act::Enter),
        (Cursor::Runway, Act::SmallFms(1)),
        (Cursor::Runway, Act::Enter),
        (Cursor::Transition, Act::SmallFms(1)),
        (Cursor::Transition, Act::Enter),
        (Cursor::Load, Act::LargeFms(1)),
    ] {
        assert_eq!(crew.loading().cursor, cursor);
        let drawn = crew.previewed();
        assert_eq!(drawn, crew.waypoints());
        let map = crew.map();
        assert!(matches!(map.subject, Subject::Preview(_)));
        assert_eq!(
            (map.room, map.orientation),
            (Room::BesideColumn, Orientation::North)
        );
        let route = &crew.flight.layers.preview.route;
        assert!(
            route
                .pieces
                .iter()
                .all(|piece| piece.stands == Stands::Ahead)
        );
        assert!(route.pieces.iter().count() > 0);
        all.push(drawn);
        crew.work(&[hand]);
    }
    all.dedup();
    assert_eq!(
        all,
        [
            ["RW01", "AWAY", "EAST"],
            ["RW19", "AWAY", "EAST"],
            ["RW19", "AWAY", "NORTH"]
        ]
    );
    // From the runway, 0.02 degrees from the airport, to NORTH at 0.7 degrees.
    let middle = crew.map().middle().unwrap();
    assert!((middle.lat_deg - 0.36).abs() < 1e-3, "{middle:?}");
}

/// The other kinds, and the pages on which they are only looked at. The missed approach is there only if the crew wants
/// to see it.
///
/// [2: PRC-011 limit]
#[test]
fn each_kind_of_procedure_is_drawn() {
    let (mut crew, _) = super::viewed::at_the_airport();
    for (key, all) in [
        (Act::Softkey(7), &["INTO", "BBBB"][..]),
        (Act::Softkey(8), &["FINAL", "RW36", "GOING"]),
    ] {
        crew.flight.deck.counted.setup.map.missed_approach = true;
        crew.work(&[key]);
        assert_eq!(crew.previewed(), all);
        crew.flight.deck.counted.setup.map.missed_approach = false;
        crew.work(&[]);
        let without: Vec<_> = all
            .iter()
            .copied()
            .filter(|name| *name != "GOING")
            .collect();
        assert_eq!(crew.previewed(), without);
        assert!(matches!(crew.map().subject, Subject::Preview(_)));
    }
    crew.work(&[Act::Softkey(5)]);
    assert!(matches!(crew.map().subject, Subject::Waypoint(_)));
}

/// While the database cannot tell the way of a procedure its airport is in the middle, and nothing of another
/// procedure is left. When it can again the way is drawn after a while, without a hand.
///
/// [2: PRC-011 failure] [2: MAP-277 failure]
#[test]
fn a_procedure_that_cannot_be_read_is_not_drawn() {
    for fails in [Fails::Legs, Fails::All] {
        let (mut crew, world) = crew(Display::MultiFunction, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        assert!(!crew.previewed().is_empty());
        let list = crew.loading().list;
        world.0.fails.set(fails);
        // It is to be drawn anew, and what is there is another way.
        let missed = &mut crew.flight.deck.counted.setup.map.missed_approach;
        *missed = !*missed;
        crew.work(&[]);
        assert_eq!(crew.previewed(), Vec::<String>::new());
        let Subject::Waypoint(mark) = crew.map().subject else {
            panic!("{:?}", crew.map().subject);
        };
        assert_eq!(mark.name.as_str(), "AAAA");
        world.0.fails.set(Fails::Nothing);
        let asked = world.0.asked.get();
        let almost = Duration::from_secs(9);
        crew.wait_for(almost);
        assert_eq!(world.0.asked.get(), asked, "it is asked in every step");
        assert!(crew.previewed().is_empty());
        crew.wait_for(Duration::from_secs(2));
        assert_eq!(crew.previewed(), crew.waypoints());
        assert_eq!(crew.loading().list, list);
        // What is there is not asked for again.
        let asked = world.0.asked.get();
        crew.wait_for(Duration::from_secs(11));
        assert_eq!(world.0.asked.get(), asked);
    }
}

/// The flight display chooses a procedure without a map, and the map of the pages stays that of the flight plan.
#[test]
fn the_other_display_draws_nothing_on_the_map_of_the_pages() {
    let (mut crew, _) = crew(Display::Flight, &[&two_points]);
    crew.open(ProcedureKind::Departure);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.map().subject, Subject::Aircraft);
    assert_eq!(crew.previewed(), Vec::<String>::new());
}
