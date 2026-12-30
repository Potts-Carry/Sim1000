// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Everything that goes by the place of the aircraft, while the deck flies.

mod maps;

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{EmptyNavDb, NavDb};
use avionics_base::readings::{
    AirData, Attitude, Heading, Message, Position, Readings, Track, UnitKind,
    Variation as FieldThere,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim_glass::Rgba8;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::flight_plan::Variation;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint, UserPoints};

use crate::colours::{AMBER, GREEN, MAGENTA, WHITE};
use crate::seen::{At, Seen, areas, instrument, is, lines, near, right, texts};

/// The scenes of the flight display that are looked at here.
const COMPASS: usize = 5;
const STATUS: usize = 7;
const SPEEDS: usize = 10;
/// The lower right corner, with the window of the plan.
const WINDOW: usize = 12;
const WIND: usize = 15;
/// That of the title of the other display.
const TITLE: usize = 1;
const SECOND: Duration = Duration::from_secs(1);
/// The middle of the compass.
const MIDDLE: At = [460.0, 581.0];

/// An aircraft on its way from A over B to C, waypoints of the crew that lie on one meridian. It is 12 miles
/// before B and a little to the west of the course, with a wind from the left.
struct Flight {
    deck: Box<Deck>,
    now: Time,
    /// Degrees to the east of the course.
    east: f64,
    bank: f64,
    has_receiver: bool,
    database: &'static dyn NavDb,
}

impl Flight {
    fn new() -> Self {
        Self::through("ABC", &EmptyNavDb)
    }

    /// Through the waypoints with these letters. Those that the crew has not made are in the database.
    fn through(names: &str, database: &'static dyn NavDb) -> Self {
        let mut points = UserPoints::default();
        for (name, north) in [("A", 1.0), ("B", 1.7), ("C", 5.0)] {
            assert!(points.add(UserPoint {
                ident: Ident::new(name).unwrap(),
                at: LatLon::new(north, 0.0),
                reference: Reference::Place,
                comment: Comment::new("").unwrap(),
                is_temporary: false,
            }));
        }
        let mut deck = Box::<Deck>::default();
        deck.take_user_points(&points);
        deck.set_variation(Variation(|_| Some(0.0)));
        let mut flight = Self {
            deck,
            now: Time::START,
            east: -0.01,
            bank: 0.0,
            has_receiver: true,
            database,
        };
        flight.act(&[Act::FlightPlan]);
        for name in names.bytes() {
            let clicks = i8::try_from(name - b'A').unwrap() + 2;
            flight.act(&[Act::SmallFms(clicks), Act::Enter]);
        }
        assert_eq!(flight.deck.navigation().active_place(), Some(1));
        flight.act(&[Act::FlightPlan]);
        flight
    }

    fn act(&mut self, acts: &[Act]) {
        for act in acts {
            self.step(Display::Flight, &[*act]);
        }
    }

    /// Presses the softkeys with these labels.
    fn press(&mut self, labels: &[&str]) {
        for label in labels {
            let keys = (1..).zip(self.left().softkeys);
            let mut keys = keys.filter_map(|(slot, key)| Some((slot, key?)));
            let (slot, _) = keys.find(|(_, key)| key.label == *label).unwrap();
            self.act(&[Act::Softkey(slot)]);
        }
    }

    /// A second goes by, in which this is done on that display.
    fn step(&mut self, on: Display, acts: &[Act]) {
        const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
        self.now = self.now.after(SECOND);
        let now = self.now;
        let position = Position {
            latitude: is(1.5),
            longitude: is(self.east),
            ..Position::default()
        };
        let track = Track {
            true_track: is(5.0),
            ground_speed: is(120.0),
        };
        let heading = Heading {
            magnetic: is(0.0),
            ..Heading::default()
        };
        let attitude = Attitude {
            pitch: is(0.0),
            bank: is(self.bank),
            ..Attitude::default()
        };
        let air = AirData {
            mach: is(0.2),
            pressure_altitude: is(5_000.0),
            outside_temperature: is(15.0),
            ..AirData::default()
        };
        let none = usize::from(!self.has_receiver);
        let position = [Message::measured(now, RECEIVER, 1, position)];
        let track = [Message::measured(now, RECEIVER, 1, track)];
        let field = Message::measured(now, RECEIVER, 1, FieldThere { east: is(0.0) });
        let readings = Readings {
            position: &position[none..],
            track: &track[none..],
            variation: self.has_receiver.then_some(field),
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
            air: &[Message::measured(now, UnitKind::AirData, 1, air)],
            ..Readings::NONE
        };
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(Events::new().last(), &readings);
        self.deck.step(now, handed, &hands, self.database).unwrap();
    }

    fn go_on(&mut self) {
        self.step(Display::Flight, &[]);
    }

    /// Goes on for so many times ten seconds with nothing from the receiver.
    fn lose(&mut self, tens: u32) {
        self.has_receiver = false;
        for _ in 0..tens {
            self.now = self.now.after(Duration::from_secs(9));
            self.go_on();
        }
        assert!(self.deck.is_reckoning());
    }

    fn left(&self) -> FlightDisplay {
        *self.deck.flight_display().unwrap().unit.shown()
    }

    fn right(&self) -> MultiFunctionDisplay {
        *self.deck.multi_function_display().unwrap().unit.shown()
    }

    fn scene(&self, number: usize) -> Vec<Seen> {
        instrument(&self.left(), number)
    }
}

/// The words of this colour, in the order in which they are drawn.
fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(word, _)| word).collect()
}

/// Whether there is a deviation bar of this colour: it lies across the middle of the pointer, which shows
/// nearly straight up.
fn has_bar(seen: &[Seen], colour: Rgba8) -> bool {
    areas(seen, colour).iter().any(|corners| {
        let [a, _, c, _] = corners[..] else {
            return false;
        };
        let middle = (a[1] + c[1]) / 2.0;
        (middle - MIDDLE[1]).abs() < 2.0 && (a[1] - c[1]).abs() > 50.0
    })
}

/// The places of the sign.
fn signs(flight: &Flight) -> Vec<At> {
    let all = texts(&flight.scene(COMPASS), AMBER).into_iter();
    let signs = all.filter(|(word, _)| word == "DR").map(|(_, at)| at);
    signs.collect()
}

/// The sign stands to the left of the aircraft symbol and below it, in amber, as soon as the place is reckoned,
/// and it is gone with the first one that is measured. Meanwhile B is passed, and the way is that to C.
///
/// [2: PFD-200, MAP-222]
#[test]
fn the_sign_stands_beside_the_aircraft_symbol() {
    let mut flight = Flight::new();
    assert_eq!(signs(&flight), [] as [At; 0]);
    flight.lose(1);
    let [[x, y]] = signs(&flight)[..] else {
        panic!("{:?}", signs(&flight));
    };
    assert!((-60.0..-20.0).contains(&(x - MIDDLE[0])), "{x}");
    assert!((30.0..80.0).contains(&(y - MIDDLE[1])), "{y}");
    let status = |flight: &Flight| {
        let seen = flight.scene(STATUS);
        let all = [MAGENTA, AMBER].map(|colour| words(&seen, colour).join(" "));
        all.join(" ")
    };
    assert_eq!(status(&flight), "A B 11.7 NM 003\u{b0}");
    flight.lose(40);
    assert_eq!(signs(&flight).len(), 1);
    assert_eq!(status(&flight), "B C 197 NM 360\u{b0}");
    flight.has_receiver = true;
    flight.go_on();
    assert_eq!(signs(&flight), [] as [At; 0]);
}

/// The pointer of the course says nothing of the place, and stays as it is.
///
/// [2: PFD-201, MAP-224] [2: PFD-201, MAP-224 limit]
#[test]
fn the_bar_turns_amber_and_goes_after_twenty_minutes() {
    let mut flight = Flight::new();
    let bars = |flight: &Flight| {
        let seen = flight.scene(COMPASS);
        [MAGENTA, AMBER].map(|colour| has_bar(&seen, colour))
    };
    assert_eq!(bars(&flight), [true, false]);
    flight.lose(1);
    assert_eq!(bars(&flight), [false, true]);
    // The pointer stays as it was.
    let heads = |colour| {
        let mut all = areas(&flight.scene(COMPASS), colour);
        all.retain(|corners| corners.len() == 3);
        all.len()
    };
    assert!(heads(MAGENTA) > 0);
    // 19 minutes and 59 seconds after the last measured place.
    flight.lose(118);
    for _ in 0..9 {
        flight.go_on();
    }
    assert_eq!(bars(&flight), [false, true]);
    flight.go_on();
    assert_eq!(bars(&flight), [false, false]);
    flight.has_receiver = true;
    flight.go_on();
    assert_eq!(bars(&flight), [true, false]);
}

/// The mark of the track on the card, whose middle is as far to the right as the track is from the nose.
///
/// [2: PFD-202]
#[test]
fn the_mark_of_the_track_turns_amber() {
    let mut flight = Flight::new();
    let marks = |flight: &Flight| {
        let seen = flight.scene(COMPASS);
        [MAGENTA, AMBER].map(|colour| {
            let mut all = areas(&seen, colour);
            all.retain(|corners| corners.len() == 4 && corners.iter().all(|[_, y]| *y < 500.0));
            all.len()
        })
    };
    let [measured, 0] = marks(&flight) else {
        panic!("{:?}", marks(&flight));
    };
    flight.lose(1);
    let [left, reckoned] = marks(&flight);
    assert_eq!((left + 1, reckoned), (measured, 1));
}

/// Of the course only the figures: the word beside them names the field.
///
/// [2: PFD-207]
#[test]
fn the_desired_track_turns_amber() {
    let mut flight = Flight::new();
    let course = |flight: &Flight| {
        let seen = flight.scene(COMPASS);
        assert!(words(&seen, WHITE).contains(&"DTK".to_owned()));
        [MAGENTA, AMBER].map(|colour| words(&seen, colour).contains(&"360\u{b0}".to_owned()))
    };
    assert_eq!(course(&flight), [true, false]);
    flight.lose(1);
    assert_eq!(course(&flight), [false, true]);
    assert!(words(&flight.scene(COMPASS), AMBER).contains(&"ENR".to_owned()));
}

/// All of it, in each of the three forms that the box has.
///
/// [2: PFD-203]
#[test]
fn the_wind_turns_amber() {
    let mut flight = Flight::new();
    flight.press(&["PFD Opt", "Wind"]);
    let of = |flight: &Flight, colour| {
        let seen = flight.scene(WIND);
        words(&seen, colour).len() + areas(&seen, colour).len()
    };
    for form in ["Option 1", "Option 2", "Option 3"] {
        flight.has_receiver = true;
        flight.press(&[form]);
        let all = of(&flight, WHITE);
        assert!(all > 1 && of(&flight, AMBER) == 0, "{form}: {all}");
        flight.lose(1);
        assert_eq!(of(&flight, AMBER), all, "{form}");
        assert_eq!(of(&flight, WHITE), 0, "{form}");
    }
}

/// The airspeed beside it is measured all the time.
///
/// [2: PFD-204]
#[test]
fn the_ground_speed_turns_amber() {
    let mut flight = Flight::new();
    let known = ["GS", "KT", "120", "TAS", "KT", "132"];
    assert_eq!(words(&flight.scene(SPEEDS), WHITE), known);
    flight.lose(1);
    assert_eq!(words(&flight.scene(SPEEDS), AMBER), known[..3]);
    assert_eq!(words(&flight.scene(SPEEDS), WHITE), known[3..]);
}

/// Each of the two, when it shows to the waypoint, with the bearing and the distance in its window.
///
/// [2: PFD-205, PFD-206]
#[test]
fn the_pointers_to_the_waypoint_turn_amber() {
    let mut flight = Flight::new();
    flight.press(&["PFD Opt"]);
    let widths = |flight: &Flight| lines(&flight.scene(COMPASS), AMBER, 1.7).len();
    for key in ["Bearing 1", "Bearing 2"] {
        flight.has_receiver = true;
        flight.press(&[key, key, key]);
        assert_eq!(widths(&flight), 0);
        flight.lose(1);
        assert!(widths(&flight) >= 3, "{key}");
        let seen = flight.scene(COMPASS);
        let below = |colour| {
            let mut all = texts(&seen, colour);
            all.retain(|(_, [_, y])| *y > 690.0);
            all.into_iter().map(|(word, _)| word).collect::<Vec<_>>()
        };
        assert_eq!(below(AMBER), ["11.7", "NM", "003\u{b0}"]);
        assert!(below(MAGENTA).is_empty());
        flight.press(&[key]);
    }
}

/// The way to the waypoint above the attitude, and the four values above the other display. The names of the
/// fields and of the waypoints stay as they are.
#[test]
fn the_figures_of_both_displays_turn_amber() {
    let mut flight = Flight::new();
    let title = |flight: &Flight| right(&flight.right()).swap_remove(TITLE);
    let before = [flight.scene(STATUS), title(&flight)].map(|seen| words(&seen, MAGENTA));
    let [status, data] = &before;
    assert!(
        status.ends_with(&["NM".to_owned(), "003\u{b0}".to_owned()]),
        "{status:?}"
    );
    assert_eq!(data.len(), 5);
    let same = [flight.scene(STATUS), title(&flight)].map(|seen| texts(&seen, AMBER).len());
    assert_eq!(same, [0, 0]);
    flight.lose(1);
    let after = flight.scene(STATUS);
    assert_eq!(words(&after, AMBER).len(), 3);
    assert_eq!(words(&after, MAGENTA), status[..status.len() - 3]);
    let after = title(&flight);
    assert_eq!(words(&after, AMBER).len(), data.len());
    assert!(words(&after, MAGENTA).is_empty());
    let places = |seen: &[Seen], colour| texts(seen, colour).into_iter().map(|(_, at)| at);
    flight.has_receiver = true;
    flight.go_on();
    let mut both = places(&after, AMBER).zip(places(&title(&flight), MAGENTA));
    assert!(both.all(|(a, b)| near(a, b)));
}

/// Beyond the scale the figures beside the course are amber too, and go with the bar. The sign says something of
/// the place and not of the source.
///
/// [2: PFD-267]
#[test]
fn the_sign_is_there_with_every_source_and_attitude() {
    let mut flight = Flight::new();
    flight.east = -0.2;
    flight.go_on();
    let of = |flight: &Flight, colour| words(&flight.scene(COMPASS), colour);
    let has = |flight: &Flight, colour, word: &str| of(flight, colour).iter().any(|it| it == word);
    assert!(has(&flight, MAGENTA, "XTK ") && !has(&flight, AMBER, "XTK "));
    flight.lose(1);
    assert!(has(&flight, AMBER, "XTK ") && !has(&flight, MAGENTA, "XTK "));
    // What the crew selects is no matter of the place.
    flight.press(&["OBS"]);
    flight.act(&[Act::SelectedCourse(1)]);
    assert!(has(&flight, WHITE, "CRS") && has(&flight, AMBER, "ENR"));
    let degrees = flight.left().course.map(|course| course.degrees);
    let degrees = degrees.transpose().unwrap();
    let Placed::Reckoned(degrees) = degrees else {
        panic!("{degrees:?}");
    };
    let figures = format!("{degrees:03}\u{b0}");
    assert!(has(&flight, MAGENTA, &figures) && !has(&flight, AMBER, &figures));
    flight.press(&["OBS"]);
    flight.lose(120);
    assert!(!has(&flight, AMBER, "XTK ") && has(&flight, AMBER, "ENR"));
    for name in ["VOR1", "VOR2"] {
        flight.press(&["CDI"]);
        assert!(has(&flight, GREEN, name));
        assert_eq!(
            (of(&flight, AMBER), signs(&flight).len()),
            (vec!["DR".to_owned()], 1)
        );
    }
    flight.press(&["CDI"]);
    flight.bank = 80.0;
    flight.go_on();
    assert!(flight.left().is_unusual);
    assert_eq!(signs(&flight).len(), 1);
}

/// The distance to the end of the active leg on both displays, and the way to a waypoint where the window for its
/// name has it. The other figures of the list are those of the plan and stay as they are.
///
/// [2: MAP-240]
#[test]
fn the_distances_in_the_windows_of_the_plan_turn_amber() {
    for on in Display::ALL {
        let mut flight = Flight::new();
        let window = |flight: &Flight, colour| {
            let seen = match on {
                Display::Flight => flight.scene(WINDOW),
                Display::MultiFunction => {
                    let mut scenes = right(&flight.right());
                    scenes.remove(TITLE);
                    scenes.concat()
                }
            };
            words(&seen, colour)
        };
        let engine = window(&flight, AMBER);
        flight.step(on, &[Act::FlightPlan]);
        assert_eq!(window(&flight, AMBER), engine);
        flight.lose(1);
        let seen = window(&flight, AMBER);
        // The pages have a map with the sign over the aircraft.
        let sign: &[&str] = if on == Display::Flight { &[] } else { &["DR"] };
        assert_eq!(seen[engine.len()..], [sign, &["11.7", "NM"]].concat());
        let all = window(&flight, MAGENTA);
        assert!(all.iter().any(|word| word.starts_with("360")), "{all:?}");
        if on == Display::Flight {
            // Its window for a name has no room for the way.
            continue;
        }
        flight.has_receiver = true;
        flight.step(on, &[Act::PushFms]);
        flight.step(on, &[Act::SmallFms(2)]);
        let way = ["179\u{b0}", "30.0", "NM"];
        let all = window(&flight, WHITE);
        assert!(all.windows(3).any(|its| its == way), "{all:?}");
        assert_eq!(window(&flight, AMBER), engine);
        flight.lose(1);
        let all = window(&flight, AMBER);
        assert!(
            all.windows(3).any(|its| its == ["179\u{b0}", "30.4", "NM"]),
            "{all:?}"
        );
    }
}
