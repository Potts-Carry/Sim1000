// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Writes frames of both displays while the crew works on the flight plan.
use avionics_base::{earth::LatLon, memory::Ident, readings::Readings, step::{EventNumber, HandedOver}, time::Time};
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
}
