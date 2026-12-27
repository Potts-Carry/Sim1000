// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Writes frames of both displays while the crew works on the flight plan.
use avionics_base::{earth::LatLon, memory::Ident, readings::{Heading, Message, Position, Quantity, Range, Reading, Readings, Track, UnitKind, Variation}, step::{EventNumber, HandedOver}, time::Time};
use sim1000_avionics::{deck::{Deck, Hand}, engine_strip::Pointer, softkeys::Display, unit::Act, user_points::{Comment, UserPoint, UserPoints}};
use std::time::Duration;

fn main() {
    let out = std::env::args().nth(1).unwrap();
    let mut points = Box::<UserPoints>::default();
    for (name, lat, lon, comment) in [("BARN", 38.25, -94.1, "OLD FARM"), ("CREEK", 38.6, -94.4, ""), ("HILL", 39.1, -94.2, "TOWER 300 FT"), ("LAKE", 39.4, -93.6, "")] {
        assert!(points.add(UserPoint { ident: Ident::new(name).unwrap(), at: LatLon::new(lat, lon), comment: Comment::new(comment).unwrap(), is_temporary: false }));
    }
    let new = || {
        let mut deck = Box::<Deck>::default();
        deck.take_user_points(&points);
        deck.set_variation(sim1000_avionics::flight_plan::Variation(|_| Some(2.0)));
        deck
    };
    let mut deck = new();
    let mut now = Time::START;
    let mut step = |on: Display, acts: &[Act]| {
        // Always in the light half of the flashing.
        now = now.after(Duration::from_secs(1));
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        deck.step(now, HandedOver::new(EventNumber::default(), &Readings::NONE), &hands).unwrap();
        (*deck.flight_display().unwrap().unit.shown(), *deck.multi_function_display().unwrap().unit.shown())
    };
    let (mut left, mut right) = (sim1000::FlightFace::new().unwrap(), sim1000::MultiFunctionFace::new().unwrap());
    let mut write = |name: &str, on: Display, (flight, mut other): (sim1000_avionics::flight_display::FlightDisplay, sim1000_avionics::multi_function_display::MultiFunctionDisplay)| {
        other.engine.speed = Pointer { at: Some(2_200.0), is_dark: false };
        let frame = match on { Display::Flight => left.frame(&flight).unwrap(), Display::MultiFunction => right.frame(&other).unwrap() };
        std::fs::write(format!("{out}/{name}.frame"), postcard::to_stdvec(&frame).unwrap()).unwrap();
    };
    let letters = |name: &str| -> Vec<Act> {
        let mut acts = vec![Act::SmallFms(1)];
        for (place, letter) in name.bytes().enumerate() {
            if place > 0 { acts.push(Act::LargeFms(1)); }
            acts.push(Act::SmallFms((letter - b'A' + 1) as i8));
        }
        acts
    };
    let (pfd, mfd) = (Display::Flight, Display::MultiFunction);
    write("edited-pfd-empty", pfd, step(pfd, &[Act::FlightPlan]));
    for name in ["BARN", "CREEK", "LAKE"] { step(pfd, &letters(name)); step(pfd, &[Act::Enter]); }
    write("edited-pfd-cursor", pfd, step(pfd, &[Act::LargeFms(-1)]));
    write("edited-pfd-entry", pfd, step(pfd, &letters("HILL")));
    write("edited-pfd-question", pfd, { step(pfd, &[Act::Clear]); step(pfd, &letters("NEW")); step(pfd, &[Act::Enter]) });
    step(pfd, &[Act::Clear]);
    write("edited-mfd-cursor", mfd, step(mfd, &[Act::FlightPlan, Act::PushFms, Act::LargeFms(1)]));
    write("edited-mfd-entry", mfd, step(mfd, &letters("HILL")));
    step(mfd, &[Act::Enter]);
    write("edited-mfd-remove", mfd, step(mfd, &[Act::Clear]));
    step(mfd, &[Act::ClearReleased, Act::Enter]);
    write("edited-mfd-fault", mfd, { step(mfd, &[Act::LargeFms(-9)]); step(mfd, &letters("HILL")); step(mfd, &[Act::Enter]) });
    step(mfd, &[Act::Clear]);
    step(mfd, &[Act::ClearReleased]);
    write("menu-mfd", mfd, step(mfd, &[Act::Menu]));
    write("menu-mfd-invert", mfd, step(mfd, &[Act::LargeFms(1)]));
    write("menu-mfd-question", mfd, step(mfd, &[Act::Enter]));
    step(mfd, &[Act::Clear]);
    step(mfd, &[Act::ClearReleased]);
    write("menu-pfd", pfd, step(pfd, &[Act::Menu]));
    write("menu-pfd-invert", pfd, step(pfd, &[Act::LargeFms(1)]));
    step(pfd, &[Act::Enter]);
    write("menu-pfd-inverted", pfd, step(pfd, &[Act::Enter]));
    step(pfd, &[Act::Menu]);
    write("menu-pfd-question", pfd, step(pfd, &[Act::Enter]));
    step(pfd, &[Act::Enter]);
    write("menu-pfd-empty", pfd, step(pfd, &[Act::Menu]));
    step(pfd, &[Act::Clear, Act::ClearReleased]);
    step(mfd, &[Act::PushFms]);
    write("told-mfd-before", mfd, step(mfd, &[Act::PushFms]));
    step(pfd, &letters("BARN"));
    step(pfd, &[Act::Enter]);
    write("told-mfd", mfd, step(mfd, &[]));
    write("told-mfd-closed", mfd, step(mfd, &[Act::Enter]));
    step(pfd, &letters("LAKE"));
    step(pfd, &[Act::Enter]);
    step(pfd, &letters("CREEK"));
    step(pfd, &[Act::Enter]);
    step(mfd, &[Act::Enter]);
    write("active-pfd-menu", pfd, step(pfd, &[Act::LargeFms(-2), Act::Menu]));
    write("active-pfd-question", pfd, step(pfd, &[Act::Enter]));
    write("active-pfd", pfd, step(pfd, &[Act::Enter]));
    write("active-mfd-menu", mfd, step(mfd, &[Act::LargeFms(9), Act::LargeFms(-1), Act::Menu]));
    write("active-mfd-question", mfd, step(mfd, &[Act::Enter]));
    write("active-mfd", mfd, step(mfd, &[Act::Clear, Act::ClearReleased, Act::PushFms]));
    let mut deck = new();
    let mut now = Time::START;
    let barn = LatLon::new(38.25, -94.1);
    let creek = LatLon::new(38.6, -94.4);
    let course = barn.course_deg(creek);
    // So far along the leg from BARN to CREEK and beside it, with the nose so far to the right of it.
    let mut fly = |acts: &[Act], along_nm: f64, right_nm: f64, nose_deg: f64, is_there: bool| {
        now = now.after(Duration::from_secs(1));
        let at = barn.moved(course, along_nm).moved(course + 90.0, right_nm);
        let position = Position { latitude: is(at.lat_deg, 90.0), longitude: is(at.lon_deg, 180.0), ..Position::default() };
        let track = Track { true_track: is(course, 360.0), ground_speed: is(120.0, 900.0) };
        let heading = Heading { magnetic: is((course - 2.0 + nose_deg).rem_euclid(360.0), 360.0), ..Heading::default() };
        let field = Variation { east: is(2.0, 180.0) };
        let receiver = UnitKind::SatelliteReceiver;
        let position = [Message::measured(now, receiver, 1, position)];
        let readings = Readings {
            position: if is_there { &position } else { &[] },
            track: &[Message::measured(now, receiver, 1, track)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
            variation: Some(Message::measured(now, receiver, 1, field)),
            ..Readings::NONE
        };
        let hands: Vec<_> = acts.iter().map(|act| Hand { on: pfd, act: *act }).collect();
        deck.step(now, HandedOver::new(EventNumber::default(), &readings), &hands).unwrap();
        (*deck.flight_display().unwrap().unit.shown(), *deck.multi_function_display().unwrap().unit.shown())
    };
    let mut there = |acts: &[Act]| fly(acts, 4.0, 1.0, 0.0, true);
    write("flown-without-plan", pfd, there(&[Act::FlightPlan]));
    for name in ["BARN", "CREEK", "LAKE"] { there(&letters(name)); there(&[Act::Enter]); }
    there(&[Act::LargeFms(-9), Act::LargeFms(1), Act::Menu]);
    there(&[Act::Enter]);
    there(&[Act::Enter]);
    there(&[]);
    write("flown-beside", pfd, there(&[]));
    write("flown-far", pfd, fly(&[], 10.0, -5.5, 25.0, true));
    write("flown-nowhere", pfd, fly(&[], 10.0, 0.0, 0.0, false));
    fly(&[], 24.0, 0.0, 0.0, true);
    fly(&[], 25.4, 0.0, 0.0, true);
    write("flown-next", pfd, fly(&[], 25.6, 0.0, 0.0, true));
    // Still on the leg to CREEK: a deck of its own, whose crew stops it there.
    let mut deck = new();
    let mut now = Time::START;
    let mut fly = |acts: &[Act], along_nm: f64, right_nm: f64, nose_deg: f64| {
        now = now.after(Duration::from_secs(1));
        let at = barn.moved(course, along_nm).moved(course + 90.0, right_nm);
        let position = Position { latitude: is(at.lat_deg, 90.0), longitude: is(at.lon_deg, 180.0), ..Position::default() };
        let track = Track { true_track: is(course, 360.0), ground_speed: is(120.0, 900.0) };
        let heading = Heading { magnetic: is((course - 2.0 + nose_deg).rem_euclid(360.0), 360.0), ..Heading::default() };
        let field = Variation { east: is(2.0, 180.0) };
        let receiver = UnitKind::SatelliteReceiver;
        let readings = Readings {
            position: &[Message::measured(now, receiver, 1, position)],
            track: &[Message::measured(now, receiver, 1, track)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
            variation: Some(Message::measured(now, receiver, 1, field)),
            ..Readings::NONE
        };
        let hands: Vec<_> = acts.iter().map(|act| Hand { on: pfd, act: *act }).collect();
        deck.step(now, HandedOver::new(EventNumber::default(), &readings), &hands).unwrap();
        (*deck.flight_display().unwrap().unit.shown(), *deck.multi_function_display().unwrap().unit.shown())
    };
    let mut there = |acts: &[Act]| fly(acts, 10.0, 0.3, 0.0);
    there(&[Act::FlightPlan]);
    for name in ["BARN", "CREEK", "LAKE"] { there(&letters(name)); there(&[Act::Enter]); }
    there(&[Act::LargeFms(-9), Act::LargeFms(1), Act::Menu]);
    there(&[Act::Enter]);
    there(&[Act::Enter]);
    let shown = there(&[Act::FlightPlan]);
    write("held-before", pfd, shown);
    let slot = shown.0.softkeys.iter().position(|key| key.is_some_and(|key| key.label == "OBS")).unwrap() as u8 + 1;
    write("held-pressed", pfd, there(&[Act::Softkey(slot)]));
    write("held-turned", pfd, there(&[Act::SelectedCourse(20)]));
    there(&[Act::PushCourse]);
    write("held-behind", pfd, fly(&[], 30.0, 0.3, 0.0));
    write("held-off", pfd, fly(&[Act::Softkey(slot)], 15.0, 0.3, 0.0));
    // Along the leg to CREEK again, whose turn to LAKE begins about 24.7 miles from BARN.
    fly(&[], 24.0, 0.0, 0.0);
    write("cues-before", pfd, fly(&[], 24.3, 0.0, 0.0));
    write("cues-counted", pfd, fly(&[], 24.55, 0.0, 0.0));
    write("cues-now", pfd, fly(&[], 24.85, 0.0, 0.0));
    // Only with navigation data does a crew come to a missed approach point, so this one is made up.
    let mut waits = fly(&[], 15.0, 0.0, 0.0);
    waits.0.course.held = Some(sim1000_avionics::flight_plan::Held::ByPlan);
    waits.0.course.leads = Some(sim1000_avionics::navigation_source::Leads::From);
    for key in waits.0.softkeys.iter_mut().flatten().filter(|key| key.label == "OBS") { key.label = "SUSP"; key.bar = Some(true); }
    write("held-waits", pfd, waits);
    // The navigation map: what is told of the place and of the nose, and how far it reaches.
    let mut deck = new();
    let mut now = Time::START;
    let mut map = |on: Display, acts: &[Act], along_nm: f64, is_there: bool, nose_deg: Option<f64>| {
        now = now.after(Duration::from_secs(1));
        let at = barn.moved(course, along_nm);
        let position = [Message::measured(now, UnitKind::SatelliteReceiver, 1, Position { latitude: is(at.lat_deg, 90.0), longitude: is(at.lon_deg, 180.0), ..Position::default() })];
        let heading = nose_deg.map(|deg| Message::measured(now, UnitKind::Attitude, 1, Heading { magnetic: is(deg, 360.0), ..Heading::default() }));
        let track = Track { true_track: is(course, 360.0), ground_speed: is(120.0, 900.0) };
        let readings = Readings {
            position: if is_there { &position } else { &[] },
            track: &[Message::measured(now, UnitKind::SatelliteReceiver, 1, track)],
            heading: heading.as_slice(),
            variation: Some(Message::measured(now, UnitKind::SatelliteReceiver, 1, Variation { east: is(2.0, 180.0) })),
            ..Readings::NONE
        };
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        deck.step(now, HandedOver::new(EventNumber::default(), &readings), &hands).unwrap();
        (*deck.flight_display().unwrap().unit.shown(), *deck.multi_function_display().unwrap().unit.shown())
    };
    let nose = Some(course - 2.0);
    write("map-without-plan", mfd, map(mfd, &[], 10.0, true, nose));
    map(pfd, &[Act::FlightPlan], 10.0, true, nose);
    for name in ["BARN", "CREEK", "LAKE"] { map(pfd, &letters(name), 10.0, true, nose); map(pfd, &[Act::Enter], 10.0, true, nose); }
    write("map-inactive", mfd, map(mfd, &[], 10.0, true, nose));
    map(pfd, &[Act::LargeFms(-9), Act::LargeFms(1), Act::Menu], 10.0, true, nose);
    map(pfd, &[Act::Enter], 10.0, true, nose);
    map(pfd, &[Act::Enter], 10.0, true, nose);
    write("map-usual", mfd, map(mfd, &[], 10.0, true, nose));
    write("map-without-nose", mfd, map(mfd, &[], 10.0, true, None));
    write("map-nowhere", mfd, map(mfd, &[], 10.0, false, nose));
    write("map-near", mfd, map(mfd, &[Act::Range(-5)], 22.0, true, nose));
    write("map-feet", mfd, map(mfd, &[Act::Range(-100)], 22.0, true, nose));
    write("map-far", mfd, map(mfd, &[Act::Range(23)], 10.0, true, nose));
    write("map-world", mfd, map(mfd, &[Act::Range(100)], 10.0, true, nose));
}

fn is<Q: Quantity>(value: f64, most: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(-most, most).unwrap())
}
