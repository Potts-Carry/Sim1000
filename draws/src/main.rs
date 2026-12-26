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
}
