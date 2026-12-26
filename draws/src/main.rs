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
    write("page-plan", &plan_page(true));
    write("page-empty", &plan_page(false));
    for (name, shown) in ["user-empty", "user-entry", "user-question", "user-list"].into_iter().zip(user_pages()) { write(name, &shown); }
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
        for (name, shown) in courses().into_iter().chain(signs()) {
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
    use sim1000_avionics::{alerts_window::AlertsWindow, flight_display::FlightDisplay, messages::Came, utility::Words};
    let attitude = avionics_base::readings::Attitude { pitch: is(3.0), bank: is(8.0), side_force: is(0.0), turn: is(1.5), ..Default::default() };
    let came = |number, words| Some(Came::Scheduled { number, words: Words::new(words).unwrap() });
    let window = AlertsWindow { messages: [came(1, "CALL HOME"), came(3, "SWITCH FUEL TANKS"), Some(Came::TimerExpired), None, None], selected: 1 };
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
    #[cfg(feature = "bearing")]
    let bearings = || {
        use sim1000_avionics::bearings::{Name, Pointer};
        let letters = |name| Some(Name::Letters(avionics_base::memory::Ident::new(name).unwrap()));
        let to = |source, name, to| Some(Pointer { source, name, to });
        // The first is the figure of the guide.
        [[to(first, letters("TOP"), Some(254.0)), to(second, letters("EMP"), Some(222.0))],
         [to(second, Some(Name::Frequency(117_800)), Some(20.0)), to(Source::Satellites, None, None)]]
    };
    vec![
        #[cfg(feature = "bearing")]
        ("bearing-figure", FlightDisplay { bearings: bearings()[0], ..with(103.0, 103, Course { degrees: 97, ..Course::default() }) }),
        #[cfg(feature = "bearing")]
        ("bearing-frequency", FlightDisplay { bearings: bearings()[1], ..with(103.0, 103, course(first, false, 97, Some(0.4), Some(Leads::To))) }),
        #[cfg(feature = "other")]
        ("other-unit", FlightDisplay { has_other_unit: true, altitude: is(5_000.0),
            selected_altitude: sim1000_avionics::selected_altitude::SelectedAltitude { feet: Some(5_000), ..flying.selected_altitude }, ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "unusual")]
        ("unusual", {
            let mut one = with(4.0, 4, Course::default());
            one.attitude.pitch = is(-38.0);
            for key in one.softkeys.iter_mut().flatten() {
                if ["Map/HSI", "TFC Map", "PFD Opt", "XPDR", "TMR/REF", "Nearest"].contains(&key.label) {
                    key.look = sim1000_avionics::softkeys::levels::Look::Subdued;
                }
            }
            FlightDisplay { is_unusual: true, ..one }
        }),
        #[cfg(feature = "refs")]
        ("refs-window", refs(70.0, Some(sim1000_avionics::speed_references::Field::Switch(2)), with(4.0, 4, Course::default()))),
        #[cfg(feature = "refs")]
        ("refs-speed", refs(80.0, Some(sim1000_avionics::speed_references::Field::Knots(1)), with(4.0, 4, Course::default()))),
        #[cfg(feature = "refs")]
        ("refs-list", refs(0.0, None, with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-window", timer(3_723, Some((RF::Knots(0), None)), with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-time", timer(0, Some((RF::Time, None)), with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-entry", timer(0, Some((RF::Time, Some(RE::Time([0, 0, 1, 5, 0, 0], 3)))), with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-button", timer(75, Some((RF::Button, None)), with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-foot", timer(75, None, with(4.0, 4, Course::default()))),
        #[cfg(feature = "timer")]
        ("timer-foot-ten", timer(36_000, None, with(4.0, 4, Course::default()))),
        #[cfg(feature = "menu")]
        ("menu-references", menu(with(4.0, 4, Course::default()))),
        ("plan-window", plan(true, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        ("plan-empty", plan(false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "id")]
        ("id-none", flight_id(&[ID::Softkey(10)], with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "id")]
        ("id-there", flight_id(&[ID::Softkey(10), ID::LargeFms(9)], with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "id")]
        ("id-entry", flight_id(&[ID::Softkey(10), ID::LargeFms(9), ID::SmallFms(23), ID::LargeFms(1), ID::SmallFms(13), ID::LargeFms(1), ID::SmallFms(28)], with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "id")]
        ("id-set", flight_id(&[ID::Softkey(10), ID::LargeFms(9), ID::SmallFms(14), ID::LargeFms(1), ID::SmallFms(28), ID::LargeFms(1), ID::SmallFms(30), ID::LargeFms(1), ID::SmallFms(31), ID::LargeFms(1), ID::SmallFms(16), ID::LargeFms(1), ID::SmallFms(3), ID::Enter, ID::LargeFms(-1)], with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "wind")]
        ("wind-parts", wind(WF::Parts, Some([345.5, 28.0]), utc(Some(71_274), foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))))),
        #[cfg(feature = "wind")]
        ("wind-speed", wind(WF::Speed, Some([345.5, 28.0]), utc(Some(71_274), foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))))),
        #[cfg(feature = "wind")]
        ("wind-whole", wind(WF::Whole, Some([345.5, 128.0]), utc(Some(71_274), foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))))),
        #[cfg(feature = "wind")]
        ("wind-none", wind(WF::Speed, None, utc(Some(71_274), foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))))),
        #[cfg(feature = "utc")]
        ("utc-told", utc(Some(71_274), foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None))))),
        #[cfg(feature = "utc")]
        ("utc-lost", utc(None, foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None))))),
        #[cfg(feature = "foot")]
        ("foot-warm", foot(is(5.0), is(3.0), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "foot")]
        ("foot-cold", foot(is(-21.6), is(-12.4), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "foot")]
        ("foot-lost", foot(is(5.0), avionics_base::readings::Reading::no_data(), false, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "foot")]
        ("foot-unusual", foot(is(5.0), is(3.0), true, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "mins")]
        ("mins-set", mins(1_300.0, MS::Set, None, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "mins")]
        ("mins-near", mins(1_260.0, MS::Near, None, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "mins")]
        ("mins-reached", mins(1_180.0, MS::Reached, None, with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "mins")]
        ("mins-choice", mins(1_300.0, MS::Set, Some(RF::Minimum), with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "mins")]
        ("mins-window", mins(1_300.0, MS::Set, Some(RF::MinimumFeet), with(4.0, 4, course(first, true, 275, Some(0.0), None)))),
        #[cfg(feature = "ranges")]
        ("ranges-slow", FlightDisplay { airspeed: is(35.0), airspeed_trend: Some(avionics_base::readings::Knots(-3.0)), ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "ranges")]
        ("ranges-70", FlightDisplay { airspeed: is(70.0), airspeed_trend: Some(avionics_base::readings::Knots(19.0)), ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "ranges")]
        ("ranges-caution", FlightDisplay { airspeed: is(140.0), airspeed_trend: None, ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "ranges")]
        ("ranges-soon", FlightDisplay { airspeed: is(152.0), airspeed_trend: Some(avionics_base::readings::Knots(14.0)), ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "ranges")]
        ("ranges-never", FlightDisplay { airspeed: is(163.0), airspeed_trend: None, ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "ranges")]
        ("ranges-beyond", FlightDisplay { airspeed: is(185.0), airspeed_trend: Some(avionics_base::readings::Knots(4.0)), ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "trend")]
        ("trend-up", FlightDisplay { airspeed_trend: Some(avionics_base::readings::Knots(19.5)), ..with(4.0, 4, Course::default()) }),
        #[cfg(feature = "trend")]
        ("trend-down", FlightDisplay { airspeed_trend: Some(avionics_base::readings::Knots(-8.0)), ..with(4.0, 4, Course::default()) }),
        ("course-vor2-from", with(4.0, 4, course(second, false, 360, Some(0.0), Some(Leads::From)))),
        ("course-vor2-off", with(276.0, 276, course(second, false, 300, Some(-0.6), Some(Leads::To)))),
        ("course-loc1", with(275.0, 275, course(first, true, 275, Some(0.0), None))),
        ("course-vor1", with(279.0, 255, course(first, false, 306, Some(-1.27), Some(Leads::From)))),
        ("course-gps", with(0.0, 360, Course::default())),
        ("course-lost", FlightDisplay { course: course(second, true, 110, None, None), ..FlightDisplay::default() }),
    ]
}
/// The glideslope: on it, above the aircraft, beyond the scale, and none.
#[cfg(feature = "slope")]
fn slopes() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use sim1000_avionics::{flight_display::FlightDisplay, glideslope::Glideslope};
    let all = courses();
    let (_, localizer) = *all.iter().find(|(name, _)| *name == "course-loc1").unwrap();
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

/// Where the needle goes: what the deck itself makes of what the first radio hears, and not a course by hand.
/// The heading, the course selected, the signal: a radial, or a localizer's course inbound with its beam.
#[cfg(feature = "course")]
fn signs() -> Vec<(&'static str, sim1000_avionics::flight_display::FlightDisplay)> {
    use avionics_base::readings::{Deflection, Heard, Message, NavSignal, Quantity, Radio, Range, Reading, UnitKind};
    fn is<Q: Quantity>(value: f64) -> Reading<Q> { Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap()) }
    let vor = |radial| NavSignal { khz: is(113_900.0), heard: Reading::told(Heard::Vor), radial: is(radial), ..NavSignal::default() };
    let localizer = |inbound, beam| NavSignal { khz: is(110_300.0), heard: Reading::told(Heard::Localizer), inbound: is(inbound),
        beam: Deflection { by: is(beam), is_least: false }, ..NavSignal::default() };
    let [(_, flying), ..] = &flights()[..] else { panic!() };
    [
        ("sign-1-vor-from-north-west", 0.0, 0_i8, vor(355.0)),
        ("sign-2-vor-from-north-east", 0.0, 0, vor(5.0)),
        ("sign-3-vor-to-south-west", 0.0, 0, vor(185.0)),
        ("sign-4-vor-to-south-east", 0.0, 0, vor(175.0)),
        ("sign-5-loc-with-it", 270.0, -90, localizer(270.0, 0.5)),
        ("sign-6-loc-against-it", 90.0, 90, localizer(270.0, 0.5)),
        ("sign-7-loc-back-course-front-set", 90.0, -90, localizer(270.0, 0.5)),
    ].map(|(name, heading, clicks, signal)| {
        let (mut deck, mut now) = (Deck::default(), Time::START);
        for act in [None, Some(Act::Softkey(6)), Some(Act::SelectedCourse(clicks)), None] {
            now = now.after(Duration::from_millis(20));
            let radio = Radio { active: signal.khz, standby: is(108_000.0) };
            let radios = [Message::measured(now, UnitKind::Nav, 1, radio)];
            let signals = [Message::measured(now, UnitKind::Nav, 1, signal)];
            let readings = Readings { radios: &radios, signals: &signals, ..Readings::NONE };
            let hands: Vec<_> = act.map(|act| Hand { on: Display::Flight, act }).into_iter().collect();
            deck.step(now, HandedOver::new(EventNumber::default(), &readings), &hands).unwrap();
        }
        let course = deck.flight_display().unwrap().unit.shown().course;
        println!("{name}: {course:?}");
        (name, sim1000_avionics::flight_display::FlightDisplay { heading: is(heading), track: is(heading), course, ..*flying })
    }).into_iter().collect()
}

/// The speeds that the crew refers to, the second one changed and with a window the third one off.
#[cfg(feature = "refs")]
fn refs(speed: f64, references: Option<sim1000_avionics::speed_references::Field>, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use sim1000_avionics::speed_references::Reference;
    let set = |knots, is_on| Reference { knots, is_on };
    let reference_speeds = [set(68, true), set(57, true), set(62, references.is_none()), set(74, true)];
    sim1000_avionics::flight_display::FlightDisplay { airspeed: is(speed), settings: sim1000_avionics::flight_display::Settings { speeds: reference_speeds, ..Default::default() }, references, ..base }
}
#[cfg(feature = "timer")]
use sim1000_avionics::{speed_references::Field as RF, utility::Entry as RE};
#[cfg(feature = "timer")]
fn timer(seconds: u64, window: Option<(RF, Option<RE>)>, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use sim1000_avionics::{speed_references::{Reference, ReferencesWindow}, utility::{Button, Counts, GenericTimer}};
    let set = |knots, is_on| Reference { knots, is_on };
    let button = if seconds > 0 { Button::Stop } else { Button::Start };
    sim1000_avionics::flight_display::FlightDisplay {
        settings: sim1000_avionics::flight_display::Settings { speeds: [set(68, true), set(55, true), set(62, true), set(74, true)], ..Default::default() },
        clocks: sim1000_avionics::flight_display::Clocks { timer: GenericTimer { time: core::time::Duration::from_secs(seconds), counts: Counts::Up, button }, time_of_day: None },
        references: window.map(|(field, entry)| ReferencesWindow { field, entry, #[cfg(feature = "menu")] menu: None }),
        ..base
    }
}
#[cfg(feature = "menu")]
fn menu(base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use sim1000_avionics::{menu::{Menu, MenuOption}, speed_references::ReferencesWindow};
    let mut menu = Menu { highlighted: Some(0), ..Menu::default() };
    for (place, label) in menu.options.iter_mut().zip(["All References On", "All References Off", "Restore Defaults"]) {
        *place = Some(MenuOption { label, is_available: true });
    }
    sim1000_avionics::flight_display::FlightDisplay { references: Some(ReferencesWindow { field: RF::Knots(0), entry: None, menu: Some(menu) }), ..base }
}
#[cfg(feature = "mins")]
use sim1000_avionics::minimum_altitude::Stage as MS;
#[cfg(feature = "mins")]
fn mins(altitude: f64, stage: MS, field: Option<RF>, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use sim1000_avionics::{minimum_altitude::MinimumAltitude, speed_references::{Reference, ReferencesWindow}};
    let set = |knots| Reference { knots, is_on: true };
    sim1000_avionics::flight_display::FlightDisplay {
        altitude: is(altitude),
        altimeter: avionics_base::readings::AltimeterSetting::InchesOfMercury { hundredths: 2_992 },
        settings: sim1000_avionics::flight_display::Settings { speeds: [set(68), set(55), set(62), set(74)], minimum: Some(MinimumAltitude { feet: 1_180, stage }), ..Default::default() },
        references: field.map(|field| ReferencesWindow { field, entry: None, menu: None }),
        ..base
    }
}
#[cfg(feature = "foot")]
type Air = avionics_base::readings::Reading<avionics_base::readings::Celsius>;
#[cfg(feature = "foot")]
fn foot(outside: Air, above_standard: Air, is_unusual: bool, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    sim1000_avionics::flight_display::FlightDisplay {
        outside: sim1000_avionics::flight_display::Outside { temperatures: sim1000_avionics::temperatures::Temperatures { outside, above_standard }, wind: None },
        is_unusual,
        ..base
    }
}
#[cfg(feature = "utc")]
fn utc(seconds: Option<u64>, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    sim1000_avionics::flight_display::FlightDisplay { clocks: sim1000_avionics::flight_display::Clocks { time_of_day: seconds.map(core::time::Duration::from_secs), ..base.clocks }, ..base }
}
#[cfg(feature = "wind")]
use sim1000_avionics::wind_box::Form as WF;
/// A wind that comes from so many degrees right of the nose, which points to 88.5 degrees.
#[cfg(feature = "wind")]
fn wind(form: WF, blows: Option<[f64; 2]>, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use avionics_base::readings::{Bearing, Knots};
    let wind = blows.map(|[off, speed]| {
        let to = (off + 180.0).to_radians();
        sim1000_avionics::wind_box::Wind { from: Bearing((off + 4.0) % 360.0), speed: Knots(speed), ahead: Knots(speed * to.cos()), right: Knots(speed * to.sin()) }
    });
    sim1000_avionics::flight_display::FlightDisplay { outside: sim1000_avionics::flight_display::Outside { wind: Some(sim1000_avionics::wind_box::WindBox { form, wind }), ..base.outside }, ..base }
}
#[cfg(feature = "id")]
use sim1000_avionics::unit::Act as ID;
/// What the window of the references shows after these acts.
#[cfg(feature = "id")]
fn flight_id(acts: &[ID], base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use avionics_base::time::Time;
    let mut unit = sim1000_avionics::unit::FlightUnit::new(Time::START);
    let mut utility = sim1000_avionics::utility::Utility::default();
    for act in std::iter::once(None).chain(acts.iter().copied().map(Some)) {
        unit.step(Time::START, &avionics_base::readings::Readings::NONE, &mut utility, act).unwrap();
    }
    let shown = unit.shown();
    sim1000_avionics::flight_display::FlightDisplay { settings: shown.settings, references: shown.references, clocks: shown.clocks, ..base }
}

/// The window of the flight plan as in the figure, or with an empty plan.
fn plan(full: bool, base: sim1000_avionics::flight_display::FlightDisplay) -> sim1000_avionics::flight_display::FlightDisplay {
    use sim1000_avionics::plan_list::{ActiveLines, Line, PlanList, Point, Stands};
    let ident = |name| Some(avionics_base::memory::Ident::new(name).unwrap());
    let head = |name| Some(Line::Heading { name, airport: None, runway: None });
    let point = |name, stands, course, distance_nm| Some(Line::Point(Point { ident: ident(name), stands, course, distance_nm }));
    let plan = if full {
        PlanList {
            ends: [ident("KMKC"), ident("KCOS")],
            lines: [point("TIFTO", Stands::Behind, None, None), head("Enroute"), point("TOP", Stands::Active, Some(261), Some(2.9)),
                point("ULNAZ", Stands::Ahead, None, Some(12.4)), Some(Line::Heading { name: "Destination", airport: ident("KCOS"), runway: ident("RW35R") })],
            above: 3, all: 20, active: Some(ActiveLines { from: Some(3), to: 5 }),
        }
    } else {
        PlanList { ends: [None; 2], lines: [head("Origin"), Some(Line::Room), head("Enroute"), Some(Line::Room), head("Destination")], above: 0, all: 6, active: None }
    };
    sim1000_avionics::flight_display::FlightDisplay { plan: Some(plan), ..base }
}

/// The page of the flight plan as in the figure, or with an empty plan.
fn plan_page(full: bool) -> MultiFunctionDisplay {
    use sim1000_avionics::plan_list::{ActiveLines, Line, PlanList, Point, Stands};
    let mut tried = Tried::new();
    tried.act(Some(Act::FlightPlan));
    let mut shown = known(tried.shown());
    if full {
        let ident = |name| Some(avionics_base::memory::Ident::new(name).unwrap());
        let head = |name| Some(Line::Heading { name, airport: None, runway: None });
        let point = |name, stands, course, distance_nm| Some(Line::Point(Point { ident: ident(name), stands, course, distance_nm }));
        let ahead = |name, nm| point(name, Stands::Ahead, None, Some(nm));
        shown.plan = Some(PlanList {
            ends: [ident("KMKC"), ident("KCOS")],
            lines: [point("MCI", Stands::First, None, None), point("DIGGY", Stands::Behind, None, None), point("TIFTO", Stands::Behind, None, None),
                head("Enroute"), point("TOP", Stands::Active, Some(148), Some(7.6)), ahead("ULNAZ", 13.4), ahead("MOPPS", 5.9), ahead("WEVAL", 20.8), ahead("ALMAS", 7.6),
                Some(Line::Heading { name: "Destination", airport: ident("KCOS"), runway: ident("RW35R") })],
            above: 3, all: 45, active: Some(ActiveLines { from: Some(5), to: 7 }),
        });
    }
    shown
}

/// The page of the crew's waypoints at four moments.
fn user_pages() -> [MultiFunctionDisplay; 4] {
    use avionics_base::{earth::LatLon, memory::Ident};
    use sim1000_avionics::{user_page::{Cursor, Entry, Field, Question, UserPage}, user_points::{Comment, UserPoint}};
    let mut tried = Tried::new();
    tried.act(Some(Act::LargeFms(2)));
    while tried.shown().user.is_none() { tried.act(Some(Act::SmallFms(1))); }
    let shown = |page| MultiFunctionDisplay { user: Some(page), window: None, ..known(tried.shown()) };
    let ident = |name| Ident::new(name).unwrap();
    let point = |name, lat, lon, comment, is_temporary| UserPoint { ident: ident(name), at: LatLon::new(lat, lon), comment: Comment::new(comment).unwrap(), is_temporary };
    let names = ["BARN", "CREEK", "FARM", "HILL", "LAKE", "MWMWMW", "RIDGE", "TOWER"];
    let lines = std::array::from_fn(|n| Some(point(names[n], 38.0 + n as f64 / 7.0, -94.0 - n as f64, if n == 1 { "MCI183 / 26" } else { "" }, n == 1)));
    let cursor = |field, entry| Some(Cursor { field, entry, is_dark: false });
    let full = UserPage { point: lines[1], lines, above: 1, all: 12, cursor: cursor(Field::Listed(2), None), question: None };
    [
        shown(UserPage::default()),
        shown(UserPage { cursor: cursor(Field::Name, Some(Entry { letters: *b"HOMW  ", place: 3 })), ..UserPage::default() }),
        shown(UserPage { cursor: cursor(Field::Name, None), question: Some((Question::Make(ident("HOME")), true)), ..full }),
        shown(full),
    ]
}
