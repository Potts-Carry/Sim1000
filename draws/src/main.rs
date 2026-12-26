// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Writes frames of the display on the right, whose pages were opened by its own softkeys.
use avionics_base::{readings::Readings, step::{EventNumber, HandedOver}, time::Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::engine_strip::{Hottest, Pointer};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::{softkeys::Display, unit::Act};
use std::{num::NonZeroU8, time::Duration};

struct Tried { deck: Deck, now: Time }
impl Tried {
    fn new() -> Self { let mut one = Self { deck: Deck::default(), now: Time::START }; one.act(None); one }
    fn act(&mut self, act: Option<Act>) {
        self.now = self.now.after(Duration::from_millis(20));
        let hands: Vec<_> = act.map(|act| Hand { on: Display::MultiFunction, act }).into_iter().collect();
        self.deck.step(self.now, HandedOver::new(EventNumber::default(), &Readings::NONE), &hands).unwrap();
    }
    fn shown(&self) -> MultiFunctionDisplay { self.deck.multi_function_display().unwrap().unit.shown().clone() }
    fn press(&mut self, label: &str) {
        let keys = self.shown().softkeys;
        let slot = keys.iter().position(|key| key.is_some_and(|key| key.label == label)).unwrap_or_else(|| panic!("no key {label}"));
        self.act(Some(Act::Softkey(slot as u8 + 1)));
    }
}
fn at(value: f32) -> Pointer { Pointer { at: Some(value), is_dark: false } }
/// The values of the figures.
fn known(mut shown: MultiFunctionDisplay) -> MultiFunctionDisplay {
    let e = &mut shown.engine;
    (e.speed, e.fuel_flow, e.oil_pressure, e.oil_temperature) = (at(2_200.0), at(10.5), at(73.0), at(171.0));
    e.exhaust = NonZeroU8::new(1).map(|cylinder| Hottest { cylinder, fahrenheit: 1_350.0 });
    (e.fuel, e.totalizer, e.in_service) = ([at(14.75); 2], Some([11.0, 17.0]), Duration::from_secs(3_600));
    (e.volts, e.amperes) = ([Some(28.0); 2], [Some(11.0), Some(3.0)]);
    shown
}
#[cfg(feature = "lean")]
fn lean(mut shown: MultiFunctionDisplay) -> MultiFunctionDisplay {
    use sim1000_avionics::engine_strip::CylinderHeat;
    let heat = |exhaust, head| CylinderHeat { exhaust: Some(exhaust), head: Some(head) };
    shown = known(shown);
    shown.engine.cylinders = [heat(1_350.0, 350.0), heat(1_335.0, 342.0), heat(1_274.0, 349.0), heat(1_100.0, 330.0)];
    shown.engine.selected = shown.engine.selected.or(NonZeroU8::new(1));
    shown
}
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let mut face = sim1000::MultiFunctionFace::new().unwrap();
    let mut write = |name: &str, shown: &MultiFunctionDisplay| {
        std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&face.frame(shown).unwrap()).unwrap()).unwrap();
    };
    #[cfg(feature = "flight")]
    {
        let mut face = sim1000::FlightFace::new().unwrap();
        #[cfg(feature = "altitude")]
        for (name, shown) in altitudes() {
            std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&face.frame(&shown).unwrap()).unwrap()).unwrap();
        }
        #[cfg(feature = "slope")]
        for (name, shown) in slopes() {
            std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&face.frame(&shown).unwrap()).unwrap()).unwrap();
        }
        #[cfg(feature = "course")]
        for (name, shown) in courses() {
            std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&face.frame(&shown).unwrap()).unwrap()).unwrap();
        }
        for (name, shown) in flights() {
            std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&face.frame(&shown).unwrap()).unwrap()).unwrap();
        }
    }
    let mut tried = Tried::new();
    write("engine", &known(tried.shown()));
    tried.press("Engine");
    tried.press("System");
    write("system", &known(tried.shown()));
    write("system-lost", &tried.shown());
    tried.press("GAL REM");
    write("system-remaining", &known(tried.shown()));
    #[cfg(feature = "lean")]
    {
        let mut tried = Tried::new();
        tried.press("Engine");
        tried.press("Lean");
        write("lean", &lean(tried.shown()));
        write("lean-lost", &tried.shown());
        tried.press("Assist");
        let mut shown = lean(tried.shown());
        shown.engine.peaks = Some([Some(1_410.0), Some(1_335.0), None, None]);
        write("lean-assist", &shown);
    }
    #[cfg(feature = "keys")]
    {
        let mut tried = Tried::new();
        tried.act(Some(Act::Menu));
        write("menu", &known(tried.shown()));
        write("menu-chosen", &menu_chosen(known(tried.shown())));
        let mut tried = Tried::new();
        tried.act(Some(Act::LargeFms(2)));
        tried.act(Some(Act::Menu));
        write("menu-empty", &known(tried.shown()));
    }
    #[cfg(feature = "utility")]
    {
        let mut tried = Tried::new();
        for ring in [Act::LargeFms(1), Act::SmallFms(1)] {
            for _ in 0..12 {
                let there = match ring { Act::LargeFms(_) => tried.shown().group.name() == "Aux", _ => tried.shown().page.starts_with("Utility") };
                if there { break; }
                tried.act(Some(ring));
            }
        }
        assert!(tried.shown().utility.is_some(), "{:?} {}", tried.shown().group, tried.shown().page);
        for _ in 0..200 { tried.act(None); }
        write("utility", &trip(tried.shown()));
        tried.act(Some(Act::PushFms));
        write("utility-cursor", &trip(tried.shown()));
        tried.act(Some(Act::LargeFms(1)));
        tried.act(Some(Act::SmallFms(1)));
        write("utility-entry", &trip(tried.shown()));
        #[cfg(feature = "scheduler")]
        {
            write("scheduler", &plans(trip(tried.shown())));
            let mut shown = plans(trip(tried.shown()));
            let page = shown.utility.as_mut().unwrap();
            page.cursor = Some(Cursor { field: Field::Scheduled(2, Part::Words), entry: Some(Entry::Words(*b"SWITCH FUEL TANKS   ", 7)), is_dark: false });
            write("scheduler-entry", &shown);
        }
    }
}
#[cfg(feature = "keys")]
/// The first option can be chosen, which none of them can yet.
fn menu_chosen(mut shown: MultiFunctionDisplay) -> MultiFunctionDisplay {
    if let Some(menu) = &mut shown.menu {
        for option in menu.options.iter_mut().flatten().take(2) { option.is_available = true; }
        menu.highlighted = Some(0);
    }
    shown
}
#[cfg(feature = "utility")]
fn trip(mut shown: MultiFunctionDisplay) -> MultiFunctionDisplay {
    shown = known(shown);
    let page = shown.utility.as_mut().unwrap();
    (page.flight.1, page.departure.1) = (Duration::from_secs(4_271), Some(66_312.0));
    (page.odometer, page.trip, page.average, page.maximum) = (1_204.6, 131.4, Some(110.8), 124.3);
    shown
}
#[cfg(feature = "scheduler")]
use sim1000_avionics::utility::*;
#[cfg(feature = "scheduler")]
fn plans(mut shown: MultiFunctionDisplay) -> MultiFunctionDisplay {
    let page = shown.utility.as_mut().unwrap();
    page.cursor = None;
    let [first, second, ..] = &mut page.scheduled;
    (first.words, first.kind) = (Words::new("CALL HOME").unwrap(), Kind::Periodic);
    (first.timer, first.remaining) = (Some(Duration::from_secs(1_800)), Some(Duration::from_secs(1_234)));
    (second.words, second.kind) = (Words::new("REQUEST CLEARANCE").unwrap(), Kind::Event);
    second.day = Some(avionics_base::calendar::Date { year: 2026, month: 12, day: 26 });
    (second.clock, second.remaining) = (Some([18, 30]), Some(Duration::from_secs(4_000)));
    shown
}
#[cfg(feature = "flight")]
fn is<Q: avionics_base::readings::Quantity>(value: f64) -> avionics_base::readings::Reading<Q> {
    avionics_base::readings::Reading::measured(value, avionics_base::readings::Range::new(value, value).unwrap())
}
/// The flight display with the window, with the selected heading beside and far from the heading, and without values.
#[cfg(feature = "flight")]
fn flights() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use sim1000_avionics::{alerts_window::AlertsWindow, flight_display::FlightDisplay, utility::{Came, Words}};
    let attitude = avionics_base::readings::Attitude { pitch: is(3.0), bank: is(8.0), side_force: is(0.0), turn: is(1.5), ..Default::default() };
    let came = |number, words| Some(Came { number, words: Words::new(words).unwrap() });
    let window = AlertsWindow { messages: [came(1, "CALL HOME"), came(3, "SWITCH FUEL TANKS"), None, None], selected: 1 };
    let flying = FlightDisplay {
        attitude, airspeed: is(112.0), altitude: is(4_480.0), vertical_speed: is(350.0),
        heading: is(78.0), track: is(82.0), ground_speed: is(121.0), true_airspeed: is(119.0),
        selected_heading: 95, softkeys: Tried::new().deck.flight_display().unwrap().unit.shown().softkeys, ..FlightDisplay::default()
    };
    vec![
        ("flight", flying),
        ("flight-alerts", FlightDisplay { alerts: Some(window), ..flying }),
        ("flight-bug-behind", FlightDisplay { selected_heading: 270, ground_speed: is(8.0), ..flying }),
        ("flight-lost", FlightDisplay { selected_heading: 360, ..FlightDisplay::default() }),
    ]
}
/// The selected altitude: near, coming near, left, far above, and none.
#[cfg(feature = "altitude")]
fn altitudes() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use sim1000_avionics::{flight_display::FlightDisplay, selected_altitude::{SelectedAltitude, Stage}};
    let [(_, flying), ..] = &flights()[..] else { panic!() };
    let with = |feet, stage| FlightDisplay { selected_altitude: SelectedAltitude { feet, stage, is_dark: false }, ..*flying };
    vec![
        ("altitude-reached", with(Some(4_500), Stage::Reached)),
        ("altitude-approaching", with(Some(4_700), Stage::Approaching)),
        ("altitude-left", with(Some(4_200), Stage::Left)),
        ("altitude-far", with(Some(10_000), Stage::Far)),
        ("altitude-none", with(None, Stage::Far)),
    ]
}
/// The course by each source, with the headings and courses of the figures of the guide.
#[cfg(feature = "course")]
fn courses() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use sim1000_avionics::{flight_display::FlightDisplay, navigation_source::{Course, Leads, Source}, radios::Which};
    let [(_, flying), ..] = &flights()[..] else { panic!() };
    let with = |heading, selected_heading, course| FlightDisplay { heading: is(heading), track: is(heading), selected_heading, course, ..*flying };
    let (first, second) = (Source::Radio(Which::First), Source::Radio(Which::Second));
    let course = |source, is_localizer, degrees, deviation, leads| Course { source, is_localizer, degrees, deviation, leads };
    vec![
        ("course-vor2-from", with(4.0, 4, course(second, false, 360, Some(0.0), Some(Leads::From)))),
        ("course-vor2-off", with(276.0, 276, course(second, false, 300, Some(-0.6), Some(Leads::To)))),
        ("course-loc1", with(275.0, 275, course(first, true, 275, Some(0.0), None))),
        ("course-vor1", with(279.0, 255, course(first, false, 306, Some(-1.27), Some(Leads::From)))),
        ("course-gps", with(360.0, 360, Course::default())),
        ("course-lost", FlightDisplay { course: course(second, true, 110, None, None), ..FlightDisplay::default() }),
    ]
}
/// The glideslope: on it, above the aircraft, beyond the scale, and none.
#[cfg(feature = "slope")]
fn slopes() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use sim1000_avionics::{flight_display::FlightDisplay, glideslope::Glideslope};
    let all = courses();
    let (_, localizer) = all[2];
    let with = |glideslope| FlightDisplay { glideslope: Some(glideslope), ..localizer };
    vec![
        ("slope-on", with(Glideslope::Above(0.0))),
        ("slope-above", with(Glideslope::Above(0.8))),
        ("slope-far", with(Glideslope::Above(-5.0))),
        ("slope-none", with(Glideslope::Missing)),
        #[cfg(feature = "marker")]
        ("marker", FlightDisplay { marker: Some(sim1000_avionics::flight_display::Marker::Middle), ..with(Glideslope::Above(0.2)) }),
    ]
}
