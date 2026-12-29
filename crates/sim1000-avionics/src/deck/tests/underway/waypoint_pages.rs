// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with a waypoint of the database, with the knobs and the keys of the display.

use core::num::NonZeroU8;

use avionics_base::navdata::{
    FuelKind, NavDb, NavaidKind, RunwayLights, Site, StationClass, Usage,
};
use avionics_base::readings::{Display as Supply, Engine, Utc};

use super::*;
use crate::flight_plan::Variation;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::waypoint::tests::Failing;
use crate::waypoint_page::{AirportFacts, Cursor, Facts, Kind, WaypointPage};

mod choosing;
mod unread;
mod world;

use world::{World, at, bare, frequencies};

/// How far to the east magnetic north lies at the VOR that is nearest to the intersection, and elsewhere.
const EAST_DEG: [f64; 2] = [20.0, 10.0];
/// A second in the winter of the year 2026, and one in the summer.
const WINTER: f64 = 1_768_478_400.0;
const SUMMER: f64 = 1_784_116_800.0;

/// The pages, in the order of the small ring.
const TITLES: [&str; 5] = [
    "Airport Information",
    "Intersection Information",
    "NDB Information",
    "VOR Information",
    "VRP Information",
];

/// A crew at the display, with this database.
struct Crew {
    flight: Flight,
    world: World,
    /// In place of that one, while it cannot be read.
    broken: Option<Failing>,
    /// The speed of the engine.
    turns: Option<f64>,
    utc: Option<f64>,
    /// What the display itself is supplied with.
    volts: f64,
}

impl Crew {
    fn new(changes: &[Change<'_>]) -> Self {
        let mut flight = Flight::new(changes);
        flight.says.east_deg = Some(10.0);
        let [there, elsewhere] = EAST_DEG;
        assert_ne!(there, elsewhere);
        flight.deck.set_variation(Variation(|at| {
            let [there, elsewhere] = EAST_DEG;
            Some(if at.lat_deg == 1.0 && at.lon_deg == 0.0 {
                there
            } else {
                elsewhere
            })
        }));
        Self {
            flight,
            world: World::new(),
            broken: None,
            turns: Some(700.0),
            utc: Some(WINTER),
            volts: 28.0,
        }
    }

    /// With this page of the waypoints open, counted from the first.
    fn on(page: usize, changes: &[Change<'_>]) -> Self {
        let mut crew = Self::new(changes);
        crew.open(page);
        crew
    }

    /// Turns the knob until this page is open.
    fn open(&mut self, page: usize) {
        // The display comes with the first step.
        self.work(&[]);
        for _ in 0..20 {
            let title = self.display().title;
            let at = TITLES.iter().position(|one| *one == title);
            let click = match at {
                None => Act::LargeFms(1),
                Some(at) if at == page => return,
                Some(at) => Act::SmallFms(if at < page { 1 } else { -1 }),
            };
            self.work(&[click]);
        }
        panic!("{}", self.display().title);
    }

    fn work(&mut self, acts: &[Act]) {
        let on = Display::MultiFunction;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let flight = &mut self.flight;
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let engine = Engine {
            speed: is(self.turns, 0.0, 3_000.0),
            ..Engine::of(NonZeroU8::MIN)
        };
        let engines = [Message::measured(now, UnitKind::EngineInterface, 1, engine)];
        let supply = Supply {
            supply: is(Some(self.volts), 0.0, 40.0),
            ..Supply::default()
        };
        let displays = [Message::measured(now, UnitKind::Display, 2, supply)];
        let utc = self.utc.map(Utc::of);
        let utc = utc.map(|utc| Message::measured(now, UnitKind::SatelliteReceiver, 1, utc));
        let database: &dyn NavDb = match &self.broken {
            Some(broken) => broken,
            None => &self.world,
        };
        flight.says.hand(flight.at, now, |readings| {
            let readings = Readings {
                engines: &engines,
                utc: utc.as_slice(),
                displays: &displays,
                ..*readings
            };
            let handed = HandedOver::new(last, &readings);
            deck.step(now, handed, &hands, database).unwrap();
        });
    }

    fn display(&self) -> MultiFunctionDisplay {
        let unit = self.flight.deck.multi_function_display().unwrap().unit;
        *unit.shown()
    }

    fn page(&self) -> WaypointPage {
        self.display().waypoint.unwrap()
    }

    fn ident(&self) -> Option<String> {
        let waypoint = self.page().waypoint?;
        Some(waypoint.ident.as_str().to_owned())
    }

    fn airport(&self) -> AirportFacts {
        match self.page().facts {
            Some(Facts::Airport(airport)) => airport,
            other => panic!("{other:?}"),
        }
    }

    /// The designation of the runway that is shown.
    fn runway(&self) -> [String; 2] {
        let runway = self.airport().runway.unwrap();
        runway.ends.map(|end| end.as_str().to_owned())
    }

    /// The first frequency that is shown, and how many of them are.
    fn lines(&self) -> (u32, usize) {
        let shown = self.airport().frequencies;
        let lines = shown.iter().flatten().count();
        (shown[0].unwrap().khz, lines)
    }
}

fn some(ident: &str) -> Option<String> {
    Some(ident.to_owned())
}

/// The end of a plan at this airport.
fn end(ident: &str, place: [f64; 2]) -> Option<PlanEnd> {
    Some(PlanEnd::at(at(ident, PointKind::Airport, place)))
}

/// Over one airport to another.
fn over_the_large_to_the_bare(
    plan: &mut Plan<LEGS>,
    numbers: &mut Numbers,
) -> Result<(), PlanRefusal> {
    plan.set_origin(end("KBEG", [-1.0, 0.0]), numbers)?;
    plan.set_destination(end("KEST", [0.0, 0.9]), numbers)?;
    plan.add(at("KLSD", PointKind::Airport, [0.5, 0.0]), numbers)
}

/// While the engine stands still there is none, and while nobody knows where the aircraft is.
///
/// [2: WPT-010] [2: WPT-011]
#[test]
fn the_first_page_opens_with_the_airport_where_the_aircraft_is() {
    let mut crew = Crew::new(&[]);
    crew.turns = Some(0.0);
    crew.open(0);
    assert_eq!(crew.display().title, "Airport Information");
    assert_eq!(crew.ident(), None);
    assert_eq!(crew.page().facts, None);
    crew.turns = Some(700.0);
    // The heliport is nearer, and it is none for an aeroplane.
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KLSD"));
    // It stays while the page is open.
    crew.flight.at = Some(LatLon::new(0.0, 0.8));
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KLSD"));
    crew.open(1);
    crew.open(0);
    assert_eq!(crew.ident(), some("KEST"));

    let mut lost = Crew::new(&[]);
    lost.flight.at = None;
    lost.open(0);
    assert_eq!(lost.ident(), None);
}

/// The use of a private one is no matter where the aircraft stands on it.
///
/// [2: WPT-011]
#[test]
fn the_airport_where_the_aircraft_is_may_be_a_private_one() {
    let mut crew = Crew::new(&[]);
    crew.world.fields[0].usage = Usage::Private;
    crew.open(0);
    assert_eq!(crew.ident(), some("KLSD"));
}

/// It is asked for again only after some way: a database can take long to say that there is none.
#[test]
fn where_there_is_no_airport_one_is_found_later() {
    let mut crew = Crew::new(&[]);
    crew.world
        .fields
        .retain(|field| field.point.ident == *"KEST");
    crew.flight.at = Some(LatLon::new(0.0, -5.0));
    crew.open(0);
    assert_eq!(crew.ident(), None);
    crew.flight.at = Some(LatLon::new(0.0, 0.8));
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KEST"));
}

/// [2: WPT-012]
#[test]
fn with_a_plan_it_shows_the_active_airport_or_the_one_at_the_end() {
    let mut crew = Crew::on(0, &[&over_the_large_to_the_bare]);
    assert_eq!(crew.ident(), some("KEST"));
    crew.flight.activate(1);
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KLSD"));

    // On the way to a VOR it is the one at the end again.
    let over_a_range = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(end("KBEG", [-1.0, 0.0]), numbers)?;
        plan.set_destination(end("KEST", [0.0, 0.9]), numbers)?;
        plan.add(at("TOP", PointKind::Vor, [1.0, 0.0]), numbers)
    };
    let mut crew = Crew::on(0, &[&over_a_range]);
    crew.flight.activate(1);
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KEST"));
}

/// Nor does the runway or the line of the frequencies that was chosen on the one before.
#[test]
fn the_cursor_does_not_stay_on_a_line_of_the_airport_before() {
    let mut crew = Crew::new(&[&over_the_large_to_the_bare]);
    for field in &mut crew.world.fields {
        field.frequencies = frequencies(12);
        field.runways = world::large().runways;
    }
    crew.open(0);
    crew.work(&[Act::PushFms, Act::LargeFms(3), Act::SmallFms(1)]);
    assert_eq!(crew.runway(), ["15", "33"]);
    crew.work(&[Act::LargeFms(10)]);
    assert_eq!(crew.page().cursor, Some(Cursor::Frequency(9)));
    assert_eq!(crew.airport().above, 2);
    crew.flight.activate(1);
    crew.work(&[]);
    assert_eq!(crew.ident(), some("KLSD"));
    assert_eq!(crew.page().cursor, Some(Cursor::Waypoint));
    assert_eq!(crew.airport().above, 0);
    assert_eq!(crew.runway(), ["01", "19"]);
}

/// The page that is opened anew begins as if it had not been open.
#[test]
fn nothing_but_the_waypoint_stays_when_the_page_is_left() {
    let there_and_back = [Act::FlightPlan; 2];
    for at_once in [false, true] {
        let mut crew = Crew::on(0, &[]);
        crew.work(&[Act::PushFms, Act::LargeFms(3), Act::SmallFms(1)]);
        assert_eq!(crew.runway(), ["15", "33"]);
        for keys in there_and_back.chunks(if at_once { 2 } else { 1 }) {
            crew.work(keys);
        }
        assert_eq!(crew.page().cursor, None);
        assert_eq!(crew.runway(), ["01", "19"], "{at_once}");
    }
}

/// [2: WPT-014] [2: WPT-015] [2: WPT-018] [2: WPT-020]
#[test]
fn it_has_all_that_the_database_says_of_an_airport() {
    let crew = Crew::on(0, &[]);
    let airport = crew.airport();
    let waypoint = crew.page().waypoint.unwrap();
    assert_eq!((&*waypoint.name, &*waypoint.city), ("Lake Side", "Lakes"));
    assert_eq!(&*waypoint.region, "N CEN USA");
    assert_eq!(waypoint.elevation_ft(), Some(833.0));
    assert_eq!(airport.kind, Some(Kind::Public));
    let fuels = [Some(FuelKind::Avgas), Some(FuelKind::Jet), None];
    assert_eq!((airport.fuels, airport.has_fuel), (fuels, Some(true)));
    let runway = airport.runway.unwrap();
    assert_eq!(crew.runway(), ["01", "19"]);
    assert_eq!(runway.size_ft, [3_901.0, 75.0]);
    assert_eq!(runway.surface.word(), "Hard");
    assert_eq!(runway.lights, RunwayLights::Piloted(123_000));
    assert_eq!((runway.place, runway.all), (0, 2));
}

/// What the database does not have is not known, and nothing is made up for it.
///
/// [2: WPT-107]
#[test]
fn of_a_bare_airport_nothing_is_known() {
    let mut crew = Crew::new(&[]);
    crew.world.fields = std::vec![bare("KEST", Site::Land, [0.0, 0.9])];
    crew.open(0);
    let airport = crew.airport();
    assert_eq!(airport.kind, None);
    assert_eq!((airport.has_fuel, airport.time_zone), (None, None));
    assert_eq!((airport.runway, airport.all), (None, 0));
    assert_eq!(crew.page().offset, None);
}

/// Without the date nobody knows whether they are put forward.
#[test]
fn the_clocks_of_the_airport_are_put_forward_in_summer() {
    let mut crew = Crew::on(0, &[]);
    let mut at = |utc| {
        crew.utc = utc;
        crew.work(&[]);
        crew.page().offset.map(|offset| offset.as_str().to_owned())
    };
    assert_eq!(at(Some(WINTER)), some("UTC-6"));
    assert_eq!(at(Some(SUMMER)), some("UTC-5"));
    assert_eq!(at(None), None);
}

/// [2: WPT-031]
#[test]
fn the_small_ring_chooses_the_runway_at_the_cursor() {
    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms]);
    // Behind the identifier, the facility and the city.
    crew.work(&[Act::LargeFms(3)]);
    assert_eq!(crew.page().cursor, Some(Cursor::Runway));
    crew.work(&[Act::SmallFms(-1)]);
    assert_eq!(crew.runway(), ["01", "19"]);
    crew.work(&[Act::SmallFms(3)]);
    assert_eq!(crew.runway(), ["15", "33"]);
    crew.work(&[Act::SmallFms(-1)]);
    assert_eq!(crew.runway(), ["01", "19"]);
}

/// The lights that no pilot switches on have no frequency to stand on.
#[test]
fn the_large_ring_goes_through_what_can_be_chosen_and_back() {
    let mut crew = Crew::on(0, &[]);
    crew.work(&[Act::PushFms, Act::LargeFms(3)]);
    let mut cursor = |clicks| {
        crew.work(&[Act::LargeFms(clicks)]);
        crew.page().cursor.unwrap()
    };
    assert_eq!(cursor(1), Cursor::Lights);
    assert_eq!(cursor(1), Cursor::Frequency(0));
    assert_eq!(cursor(5), Cursor::Frequency(2));
    assert_eq!(cursor(-2), Cursor::Frequency(0));
    assert_eq!(cursor(-1), Cursor::Lights);
    assert_eq!(cursor(-1), Cursor::Runway);
    crew.work(&[Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(crew.page().cursor, Some(Cursor::Frequency(0)));
    crew.work(&[Act::LargeFms(-1)]);
    assert_eq!(crew.page().cursor, Some(Cursor::Runway));
    crew.work(&[Act::LargeFms(-1)]);
    let page = crew.page();
    assert_eq!(page.cursor, Some(Cursor::Waypoint));
    assert_eq!(page.search.field, crate::waypoint::Field::City);
}

/// [2: WPT-016] [2: WPT-021]
#[test]
fn the_frequencies_scroll_with_the_cursor() {
    let mut crew = Crew::on(0, &[]);
    let shown = crew.airport().frequencies.map(|line| {
        let line = line?;
        let name = line.service.as_str().to_owned();
        Some((name, line.usable.mark(), line.is_part_time, line.has_notes))
    });
    let one = |name: &str, mark, part, notes| Some((name.to_owned(), mark, part, notes));
    assert_eq!(shown[0], one("ASOS", Some("RX"), false, false));
    assert_eq!(shown[1], one("Approach", None, true, true));
    assert_eq!(shown[2], one("ILS 33", None, false, false));
    assert_eq!(shown[3], None);

    crew.world.fields[0].frequencies = frequencies(10);
    crew.open(1);
    crew.open(0);
    crew.work(&[Act::PushFms, Act::LargeFms(5)]);
    assert_eq!(crew.lines(), (118_000, 8));
    crew.work(&[Act::LargeFms(7)]);
    assert_eq!(crew.lines(), (118_000, 8));
    crew.work(&[Act::LargeFms(1)]);
    assert_eq!(crew.lines(), (118_025, 8));
    crew.work(&[Act::LargeFms(9)]);
    assert_eq!(crew.page().cursor, Some(Cursor::Frequency(9)));
    assert_eq!(crew.lines(), (118_050, 8));
    crew.work(&[Act::LargeFms(-7)]);
    assert_eq!(crew.lines(), (118_050, 8));
    crew.work(&[Act::LargeFms(-1)]);
    assert_eq!(crew.lines(), (118_025, 8));
}

/// The radial is counted from the magnetic north at the VOR, and not at the intersection.
///
/// [2: WPT-053]
#[test]
fn an_intersection_has_the_nearest_vor_with_its_radial() {
    let mut crew = Crew::on(1, &[]);
    assert_eq!(crew.page().facts, None);
    crew.enter("HORRO");
    let Some(Facts::Intersection(Some(nearest))) = crew.page().facts else {
        panic!("{:?}", crew.page().facts);
    };
    assert_eq!(nearest.waypoint.ident, *"TOP");
    let [there, _] = EAST_DEG;
    let radial = nearest.way.bearing.unwrap().0;
    // Half a degree along a parallel: the great circle begins less than half a minute of arc aside.
    assert!((radial - (90.0 - there)).abs() < 0.01, "{radial}");
    let far = nearest.way.distance_nm.unwrap();
    assert!((far - 30.0).abs() < 0.1, "{far}");

    // One that is farther than any list goes is none.
    let is_far = |navaid: &world::Navaid| navaid.0.at.lat_deg == 3.0;
    crew.world.navaids.retain(is_far);
    let at_the_edge = |north| NavPoint {
        khz: None,
        ..at("EDGE", PointKind::Vor, [north, 0.2])
    };
    crew.world
        .others
        .push(at("ALONE", PointKind::Fix, [0.0, 0.2]));
    crew.work(&[Act::PushFms]);
    // The VOR that is left is more than 200 nautical miles away, or just not.
    for (north, is_there) in [(3.4, false), (3.3, true)] {
        crew.world.navaids[0].0 = at_the_edge(north);
        crew.enter("ALONE");
        let Some(Facts::Intersection(nearest)) = crew.page().facts else {
            panic!("{:?}", crew.page().facts);
        };
        assert_eq!(nearest.is_some(), is_there);
        // What the page has stays until it is opened anew.
        crew.work(&[Act::PushFms, Act::FlightPlan]);
        crew.work(&[Act::FlightPlan]);
    }
}

/// [2: WPT-054] [2: WPT-057] [2: WPT-058]
#[test]
fn a_navaid_has_its_class_what_it_sends_and_the_nearest_airport() {
    let mut crew = Crew::on(3, &[]);
    for (ident, khz, sent, of) in [
        ("TOP", 117_800, NavaidKind::Vortac, Some(StationClass::Low)),
        ("BVO", 117_900, NavaidKind::VorDme, None),
    ] {
        crew.enter(ident);
        crew.work(&[Act::PushFms]);
        let waypoint = crew.page().waypoint.unwrap();
        assert_eq!((waypoint.khz(), waypoint.sends), (Some(khz), Some(sent)));
        let Some(Facts::Navaid {
            class,
            variation_deg,
            airport,
        }) = crew.page().facts
        else {
            panic!("{:?}", crew.page().facts);
        };
        assert_eq!(class, of);
        let [there, elsewhere] = EAST_DEG;
        let east = if ident == "TOP" { there } else { elsewhere };
        assert_eq!(variation_deg, Some(east));
        let nearest = airport.unwrap();
        assert_eq!(nearest.waypoint.ident, *"KLSD");
        // It lies to the south.
        let bearing = nearest.way.bearing.unwrap().0;
        assert!((bearing - (180.0 - east)).abs() < 1e-6, "{bearing}");
    }
}

/// Another navaid at the same place has another name, or another kind.
///
/// [2: WPT-064]
#[test]
fn a_navaid_sends_what_it_sends_itself_and_not_what_another_does_there() {
    for (ident, kind) in [("ILS", PointKind::Vor), ("TOP", PointKind::Ndb)] {
        let mut crew = Crew::on(3, &[]);
        let beside = world::Navaid(at(ident, kind, [1.0, 0.0]), NavaidKind::Dme, "", None);
        crew.world.navaids.insert(0, beside);
        crew.enter("TOP");
        let sends = crew.page().waypoint.unwrap().sends;
        assert_eq!(sends, Some(NavaidKind::Vortac), "{ident}");
    }
}

/// The way to a visual reporting point is that from the aircraft.
#[test]
fn a_visual_point_has_the_way_to_it() {
    let mut crew = Crew::on(4, &[]);
    crew.enter("AADIV");
    let page = crew.page();
    assert_eq!(page.facts, Some(Facts::VisualPoint));
    assert_eq!(&*page.waypoint.unwrap().name, "Old Mill");
    let far = page.way.distance_nm.unwrap();
    assert!((far - 30.0).abs() < 0.1, "{far}");
    assert!((page.way.bearing.unwrap().0 - 80.0).abs() < 1e-6);
}
