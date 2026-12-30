// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What keeps the aircraft away from its limits: the switch of the crew for it, and the alerts that tell of it.

use avionics_afcs::shown::Protection;

use super::*;
use crate::crew_alerts::Cause::{self, ProtectionFailed, ProtectionOff, UnderspeedProtection};
use crate::crew_alerts::Level;
use crate::setup_page::Field;
use AutopilotKey::{Altitude, Autopilot, Navigation};

const SECOND_PAGE: Act = Act::Softkey(7);
const DEFAULTS: Act = Act::Softkey(10);

impl Aboard {
    /// Does this on the multi-function display.
    fn sets(&mut self, act: Act) {
        self.works_on(Display::MultiFunction, &[act]);
    }

    /// Opens the second page of the setup, with the cursor at its first field.
    fn opens_the_page(&mut self) {
        for act in [Act::LargeFms(3), Act::SmallFms(3), SECOND_PAGE] {
            self.sets(act);
        }
        assert_eq!(self.crew.flight.right().title, "System Setup 2");
        self.sets(Act::PushFms);
    }

    /// All fields to which the large ring leads, from the first.
    fn fields(&mut self) -> Vec<Field> {
        self.sets(Act::LargeFms(-60));
        let mut all = std::vec![self.crew.flight.field().unwrap()];
        loop {
            self.sets(Act::LargeFms(1));
            let field = self.crew.flight.field().unwrap();
            if all.last() == Some(&field) {
                return all;
            }
            all.push(field);
        }
    }

    fn goes_to_the_switch(&mut self) {
        let place = self.fields().into_iter().rev();
        let clicks = place.take_while(|field| *field != Field::Protection);
        let clicks = i8::try_from(clicks.count()).unwrap();
        self.sets(Act::LargeFms(clicks.saturating_neg()));
        assert_eq!(self.crew.flight.field(), Some(Field::Protection));
    }

    /// What the page says of it.
    fn is_said_to_push(&self) -> Option<bool> {
        self.crew.flight.setup_page().protection
    }

    /// The level of the alert with this cause, while it is there.
    fn alert(&self, cause: Cause) -> Option<Level> {
        let mut all = self.crew.flight.deck.crew_alerts().all();
        all.find(|alert| alert.cause == cause)
            .map(|alert| alert.level)
    }

    /// Whether the servos push against the bank within some seconds.
    fn pushes(&mut self) -> bool {
        self.goes_on(SOON);
        self.autopilot().protection.push != Protection::default().push
    }
}

const SOON: Duration = Duration::from_secs(2);

/// The small ring does it at once, and nobody has to confirm it.
///
/// [2: ESP-017] [2: ESP-036] [2: ANN-043]
#[test]
fn the_crew_turns_the_force_off_and_on() {
    let mut aboard = Aboard::new();
    aboard.opens_the_page();
    aboard.goes_to_the_switch();
    aboard.bank_deg = 50.0;
    assert!(aboard.pushes());
    for is_on in [false, true] {
        let alert = (!is_on).then_some(Level::Advisory);
        for _ in 0..2 {
            aboard.sets(Act::SmallFms(if is_on { 1 } else { -1 }));
            assert_eq!(aboard.is_said_to_push(), Some(is_on));
            assert_eq!(aboard.autopilot().protection.is_on, is_on);
            // The alert changes on the very same step as the switch.
            assert_eq!(aboard.alert(ProtectionOff), alert);
            assert_eq!(aboard.crew.flight.deck.sounds().chime, None);
            assert_eq!(aboard.crew.flight.deck.sounds().says, None);
        }
        assert_eq!(aboard.pushes(), is_on);
        assert_eq!(aboard.alert(ProtectionOff), alert);
    }
}

/// [2: ESP-018]
#[test]
fn the_force_is_on_again_with_each_start() {
    let mut aboard = Aboard::new();
    aboard.opens_the_page();
    aboard.goes_to_the_switch();
    aboard.sets(Act::SmallFms(-1));
    let deck = &mut aboard.crew.flight.deck;
    let setup = *deck.setup();
    deck.new_flight();
    aboard.works(&[]);
    assert!(aboard.autopilot().protection.is_on);
    assert_eq!(aboard.alert(ProtectionOff), None);
    // What is set is kept over a start, and it is no part of that.
    let mut next = Aboard::new();
    next.crew.flight.deck.take_setup(setup);
    next.works(&[]);
    assert!(next.autopilot().protection.is_on);
}

/// [2: ESP-039]
#[test]
fn the_defaults_of_the_page_turn_the_force_on() {
    let mut aboard = Aboard::new();
    aboard.opens_the_page();
    aboard.goes_to_the_switch();
    aboard.sets(Act::SmallFms(-1));
    aboard.sets(DEFAULTS);
    assert_eq!(aboard.is_said_to_push(), Some(false));
    aboard.sets(Act::Enter);
    assert_eq!(aboard.is_said_to_push(), Some(true));
    // Those of the first page leave it as it is.
    aboard.goes_to_the_switch();
    aboard.sets(Act::SmallFms(-1));
    for act in [Act::Softkey(6), DEFAULTS, Act::Enter, SECOND_PAGE] {
        aboard.sets(act);
    }
    assert_eq!(aboard.is_said_to_push(), Some(false));
}

/// [2: ESP-039 invalid]
#[test]
fn an_aircraft_without_that_has_no_switch_for_it() {
    let mut aboard = Aboard::new();
    let mut without = read(OF_172S).unwrap().installation;
    without.stability = None;
    let deck = &mut aboard.crew.flight.deck;
    deck.install_autopilot(without.checked().unwrap());
    aboard.opens_the_page();
    assert!(!aboard.fields().contains(&Field::Protection));
    assert_eq!(aboard.is_said_to_push(), None);
    aboard.sets(DEFAULTS);
    aboard.sets(Act::Enter);
    aboard.works(&[]);
    assert_eq!(aboard.alert(ProtectionOff), None);
    assert_eq!(aboard.alert(ProtectionFailed), None);
}

/// The alert comes as the nose goes down for the airspeed, and goes with the airspeed that is right again.
///
/// [2: ANN-032] [2: AFC-228]
#[test]
fn the_crew_is_warned_while_the_airspeed_is_kept_up() {
    let mut aboard = Aboard::new();
    for key in [Navigation, Altitude, Autopilot] {
        aboard.presses(key);
    }
    aboard.airspeed_kt = 61.0;
    aboard.goes_on(SOON);
    assert_eq!(aboard.alert(UnderspeedProtection), None);
    aboard.airspeed_kt = 57.0;
    aboard.goes_on(SOON);
    assert_eq!(aboard.alert(UnderspeedProtection), Some(Level::Warning));
    aboard.airspeed_kt = 70.0;
    aboard.goes_on(SOON);
    assert_eq!(aboard.alert(UnderspeedProtection), None);
}

/// Servos that have failed their test push against nothing.
///
/// [2: ANN-042]
#[test]
fn the_crew_is_told_when_the_servos_cannot_push() {
    let mut aboard = Aboard::of(Crew::with(Display::Flight, &[&two_points]));
    aboard.are_ready = Some(false);
    aboard.goes_on(SOON);
    assert_eq!(aboard.alert(ProtectionFailed), None);
    aboard.goes_on(Duration::from_secs(70));
    assert_eq!(aboard.autopilot().servos.test, ServoTest::Failed);
    assert_eq!(aboard.alert(ProtectionFailed), Some(Level::Advisory));
}
