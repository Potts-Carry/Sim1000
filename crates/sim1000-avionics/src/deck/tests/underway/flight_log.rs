// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck gives a host to write to a card.

use std::string::ToString;

use avionics_base::navdata::NavDb;

use self::told::{Told, day};
use super::altitude_without_pfd::{BOTH, DARK, NEITHER, OTHER_DARK};
use super::*;
use crate::flight_log::Head;
use crate::setup::{TimeFormat, TimeSetting};
use crate::waypoint::tests::few;

mod told;

/// How many steps a second has.
const SECOND: usize = 50;

/// The clock of the computer: 11:24:08 on the 19th of February 2021.
const CLOCK_S: f64 = 1_613_733_848.0;

/// The key of the flight display for the source of the course.
const SOURCE: Act = Act::Softkey(6);

/// A line, and the name of the file that begins with it.
type Written = (Option<String>, String);

/// A flight with a card, on the way to ONE.
struct Recorded {
    flight: Flight,
    told: Told,
    power: [f64; 2],
}

impl Recorded {
    fn new() -> Self {
        let mut flight = Flight::new(&[&two_points]);
        flight.has_card = true;
        flight.activate(1);
        Self {
            flight,
            told: Told::new(),
            power: BOTH,
        }
    }

    /// Takes so many steps, in the first of which this is done on the flight display. What there is to write.
    fn go(&mut self, steps: usize, acts: &[Act]) -> Vec<Written> {
        self.go_among(steps, acts, &few())
    }

    fn go_among(&mut self, steps: usize, acts: &[Act], database: &dyn NavDb) -> Vec<Written> {
        let on = Display::Flight;
        let mut hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let mut written = Vec::new();
        for _ in 0..steps {
            let flight = &mut self.flight;
            flight.now = flight.now.after(STEP);
            let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
            let lent = Lent {
                has_card: flight.has_card,
                ..Lent::default()
            };
            written.extend(self.told.hand(now, self.power, |readings| {
                let handed = HandedOver::new(last, readings);
                deck.step_with(now, handed, &hands, database, lent).unwrap();
                let logged = deck.log(readings, database, CLOCK_S)?;
                let begins = logged.begins.map(|name| name.as_str().to_owned());
                Some((begins, logged.line.to_string()))
            }));
            hands.clear();
        }
        written
    }

    /// The names of the files that begin in the next seconds.
    fn files(&mut self, seconds: usize) -> Vec<String> {
        let written = self.go(SECOND.saturating_mul(seconds).saturating_add(1), &[]);
        written.into_iter().filter_map(|(name, _)| name).collect()
    }

    /// The line at the end of the next second.
    fn line(&mut self, acts: &[Act]) -> Cells {
        let (_, line) = self.go(SECOND + 1, acts).pop().unwrap();
        Cells(line)
    }
}

/// A line with a value for each column.
struct Cells(String);

impl Cells {
    /// What stands in the column of this name, whatever its unit is.
    fn of(&self, name: &str) -> &str {
        let head = Head.to_string();
        let is_it = |column: &str| column.split(" (").next() == Some(name);
        let place = head.split(',').position(is_it).unwrap();
        self.0.split(',').nth(place).unwrap()
    }

    /// Whether these stand there.
    fn have(&self, wanted: &[(&str, &str)]) {
        for (name, value) in wanted {
            assert_eq!(self.of(name), *value, "{name}");
        }
    }
}

/// [2: ADD-229, ADD-318]
#[test]
fn a_line_a_second_is_written_while_the_multi_function_display_is_on() {
    let mut flight = Recorded::new();
    assert_eq!(flight.go(SECOND, &[]), []);
    assert_eq!(flight.go(SECOND * 5, &[]).len(), 5);
    for (power, lines) in [(OTHER_DARK, 0), (NEITHER, 0), (DARK, 4)] {
        flight.power = power;
        assert_eq!(flight.go(SECOND * 5, &[]).len(), lines, "{power:?}");
    }
    flight.flight.has_card = false;
    assert_eq!(flight.go(SECOND * 5, &[]), []);
}

/// [2: ADD-318 limit] [2: ADD-231]
#[test]
fn each_time_the_power_comes_a_new_file_begins() {
    let mut flight = Recorded::new();
    assert_eq!(flight.files(4).len(), 1);
    assert_eq!(flight.files(4), [""; 0]);
    flight.power = NEITHER;
    assert_eq!(flight.files(2), [""; 0]);
    flight.power = BOTH;
    assert_eq!(flight.files(4).len(), 1);
    // A card that is put in while the display is on begins one too.
    flight.flight.has_card = false;
    assert_eq!(flight.files(2), [""; 0]);
    flight.flight.has_card = true;
    assert_eq!(flight.files(4).len(), 1);
}

/// [2: ADD-232]
#[test]
fn a_file_is_named_after_the_local_time_and_the_nearest_airport() {
    let mut flight = Recorded::new();
    assert_eq!(flight.files(2), ["log_210630_010203_KAAO.csv"]);
    // Five hours behind it is still the day before there, whatever form the displays have.
    for format in [TimeFormat::Utc, TimeFormat::LocalTwelve] {
        let mut flight = Recorded::new();
        flight.flight.deck.counted.setup.time = TimeSetting {
            format,
            offset_min: -300,
        };
        assert_eq!(flight.files(2), ["log_210629_200203_KAAO.csv"]);
    }
}

/// [2: ADD-232 invalid]
#[test]
fn without_an_airport_there_is_a_blank_in_the_name() {
    let blank = "log_210630_010203_.csv";
    let mut lost = Recorded::new();
    lost.told.at = None;
    assert_eq!(lost.files(2), [blank]);
    let written = Recorded::new().go_among(SECOND + 1, &[], &EmptyNavDb);
    assert_eq!(written[0].0.as_deref(), Some(blank));
}

/// A receiver that does not tell the day has no part in the name, for it would be the time of another day.
///
/// [2: ADD-319]
#[test]
fn without_a_day_the_clock_of_the_computer_names_the_file() {
    let mut flight = Recorded::new();
    flight.told.utc.date = Reading::no_data();
    assert_eq!(flight.files(2), ["log_210219_112408_KAAO.csv"]);
    let line = flight.line(&[]);
    line.have(&[("Local Date", ""), ("Local Time", "01:02:03")]);
    // It is also as far ahead as the crew has set.
    let mut flight = Recorded::new();
    flight.told.utc.date = Reading::no_data();
    flight.flight.deck.counted.setup.time.offset_min = 90;
    assert_eq!(flight.files(2), ["log_210219_125408_KAAO.csv"]);
}

/// [2: ADD-241, ADD-242 invalid]
#[test]
fn a_place_that_is_only_reckoned_is_no_record() {
    let mut flight = Recorded::new();
    // Between the ends of the flight.
    flight.told.at = Some(LatLon::new(0.75, 0.0));
    let is_there = |line: &Cells| {
        let columns = ["Latitude", "Longitude", "Ground Speed", "Ground Track"];
        columns.map(|name| !line.of(name).is_empty())
    };
    assert_eq!(is_there(&flight.line(&[])), [true; 4]);
    flight.told.at = None;
    let line = flight.line(&[]);
    assert!(flight.flight.deck.counted.plan.is_reckoning());
    assert_eq!(is_there(&line), [false; 4]);
}

/// [2: ADD-234, ADD-236, ADD-237, ADD-238, ADD-239, ADD-240, ADD-241, ADD-242]
#[test]
fn a_line_says_how_the_aircraft_lies_and_moves() {
    Recorded::new().line(&[]).have(&[
        ("Local Date", "2021-06-30"),
        ("Local Time", "01:02:03"),
        ("GPS Altitude MSL", "4512.3"),
        ("Baro Altitude", "4400.0"),
        ("Baro Correction", "29.92"),
        ("Indicated Airspeed", "104.2"),
        ("Vertical Speed", "-305"),
        ("GPS Vertical Speed", "-312"),
        ("OAT", "12.5"),
        // The speed of sound is 658.6 knots at that temperature.
        ("True Airspeed", "112.0"),
        ("Pitch", "2.25"),
        ("Roll", "-3.50"),
        ("Lateral G", "0.02"),
        ("Vertical G", "1.01"),
        ("Ground Speed", "110.0"),
        ("Ground Track", "275.5"),
        ("Latitude", "0.250000"),
        ("Longitude", "-0.012345"),
        ("Heading", "271.4"),
    ]);
}

/// [2: ADD-236 normal]
#[test]
fn the_altitude_goes_by_the_setting_that_stands_beside_it() {
    let mut flight = Recorded::new();
    let set = AltimeterSetting::InchesOfMercury { hundredths: 3_012 };
    let line = flight.line(&[Act::SelectAltimeter(set)]);
    assert_eq!(line.of("Baro Correction"), "30.12");
    let feet: f64 = line.of("Baro Altitude").parse().unwrap();
    assert!((4_575.0..4_595.0).contains(&feet), "{feet}");
    // It is told in inches also when the crew sets hectopascals.
    let set = AltimeterSetting::Hectopascals { whole: 1_020 };
    let line = flight.line(&[Act::SelectAltimeter(set)]);
    assert_eq!(line.of("Baro Correction"), "30.12");
}

/// [2: ADD-243, ADD-244, ADD-245, ADD-320]
#[test]
fn a_line_says_what_the_navigation_goes_by() {
    let mut flight = Recorded::new();
    flight.line(&[]).have(&[
        ("HSI Source", "GPS"),
        ("COM1", "121.500"),
        ("COM2", "133.305"),
        ("NAV1", "110.300"),
        ("NAV2", "113.950"),
        ("VDI/GP/GS Deflection", ""),
    ]);
    let course = Act::SelectCourse {
        nav: 1,
        degrees: 268,
    };
    flight.line(&[SOURCE, course]).have(&[
        ("HSI Source", "NAV1"),
        ("Selected Course", "268"),
        ("CDI Deflection", "0.250"),
        ("VDI/GP/GS Deflection", "-0.500"),
    ]);
    flight.told.beams = ([-0.9, 0.9], true);
    flight.line(&[]).have(&[
        ("CDI Deflection", "-1.000"),
        ("VDI/GP/GS Deflection", "1.000"),
    ]);
    assert_eq!(flight.line(&[SOURCE]).of("HSI Source"), "NAV2");
}

/// A zero would say that the aircraft is on a glideslope that nobody hears. At the stop of its scale one that is
/// neither above nor below is none either.
///
/// [2: ADD-245 invalid]
#[test]
fn a_localizer_without_a_glideslope_leaves_its_cell_empty() {
    let mut flight = Recorded::new();
    flight.told.hears_slope = false;
    let without = [("CDI Deflection", "0.250"), ("VDI/GP/GS Deflection", "")];
    flight.line(&[SOURCE]).have(&without);
    flight.told.hears_slope = true;
    let line = flight.line(&[]);
    assert_eq!(line.of("VDI/GP/GS Deflection"), "-0.500");
    flight.told.beams = ([0.25, 0.0], true);
    assert_eq!(flight.line(&[]).of("VDI/GP/GS Deflection"), "");
}

/// The plan leads to the north at the meridian, 0.012 degrees or 0.74 miles to the right.
///
/// [2: ADD-243, ADD-245 normal] [2: ADD-247, ADD-248]
#[test]
fn a_line_says_where_the_plan_leads() {
    let mut flight = Recorded::new();
    let line = flight.line(&[]);
    line.have(&[
        ("Active Waypoint", "ONE"),
        ("Magnetic Variation", "4.5"),
        // Magnetic north is 4.5 degrees to the east of true north.
        ("Selected Course", "356"),
        ("Waypoint Bearing", "356.4"),
    ]);
    let number = |name: &str| line.of(name).parse::<f64>().unwrap();
    let (nm, across) = (number("Waypoint Distance"), number("CDI Deflection"));
    assert!((44.9..45.1).contains(&nm), "{nm}");
    // In the terminal area the second dot is one mile away.
    assert!((0.70..0.78).contains(&across), "{across}");
}

/// The wind is what is left of the way over the ground without that through the air: 8.2 knots to 17 degrees.
///
/// [2: ADD-246, ADD-251, ADD-253]
#[test]
fn a_line_has_the_wind_the_fix_and_the_engine() {
    let mut flight = Recorded::new();
    flight.line(&[]).have(&[
        ("Wind Direction", "197"),
        ("Wind Speed", "8.2"),
        ("GPS Fix", "3D DIFF NAV"),
        ("Fuel Right", "18.1"),
        ("Fuel Left", "20.5"),
        ("Fuel Flow", "9.5"),
        ("Oil Pressure", "61.2"),
        ("Oil Temperature", "194.0"),
    ]);
    flight.told.is_corrected = false;
    assert_eq!(flight.line(&[]).of("GPS Fix"), "3D NAV");
    flight.told.at = None;
    flight
        .line(&[])
        .have(&[("GPS Fix", "ACQUIRING"), ("Latitude", "")]);
}

/// About 1,000 hours of lines go into a gigabyte: 298 bytes for each, the end of the line among them.
///
/// [2: ADD-230]
#[test]
fn a_full_line_leaves_room_for_a_thousand_hours() {
    let Cells(line) = Recorded::new().line(&[SOURCE]);
    assert!(line.len() < 298, "{}: {line}", line.len());
}

/// What the units do not say is an empty cell, and not what they said before.
///
/// [2: ADD-317 invalid]
#[test]
fn what_nobody_knows_is_an_empty_cell() {
    let mut flight = Flight::new(&[]);
    flight.has_card = true;
    let mut written = None;
    for step in 0..=SECOND * 2 {
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let lent = Lent {
            has_card: true,
            ..Lent::default()
        };
        let none = Readings::NONE;
        let work = |readings: &Readings<'_>| {
            let handed = HandedOver::new(last, readings);
            deck.step_with(now, handed, &[], &EmptyNavDb, lent).unwrap();
            let logged = deck.log(readings, &EmptyNavDb, CLOCK_S);
            if let Some(logged) = logged {
                written = Some(Cells(logged.line.to_string()));
            }
        };
        if step < SECOND {
            Told::new().hand(now, BOTH, work);
        } else {
            work(&none);
        }
    }
    let line = written.unwrap();
    let known = [
        ("Baro Correction", "29.92"),
        ("HSI Source", "GPS"),
        ("GPS Fix", "ACQUIRING"),
    ];
    line.have(&known);
    let told = line.0.split(',').filter(|cell| !cell.is_empty());
    assert_eq!(told.count(), known.len(), "{}", line.0);
}

/// The time of the lines goes on with the receiver, over midnight too.
///
/// [2: ADD-234 limit]
#[test]
fn the_day_ends_at_midnight_where_the_aircraft_is() {
    let mut flight = Recorded::new();
    let begins_s = day().unix_s().unwrap() - 3_723.0;
    for (offset_min, time_s, date, time) in [
        (0, 86_399.0, "2021-06-30", "23:59:59"),
        (60, 86_399.0, "2021-07-01", "00:59:59"),
        (-60, 3_599.0, "2021-06-29", "23:59:59"),
    ] {
        flight.flight.deck.counted.setup.time.offset_min = offset_min;
        flight.told.utc = Utc::of(begins_s + time_s);
        let line = flight.line(&[]);
        line.have(&[("Local Date", date), ("Local Time", time)]);
    }
}
