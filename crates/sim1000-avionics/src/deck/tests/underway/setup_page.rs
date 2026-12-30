// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up, worked by hand.

use super::*;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::setup::{Backlight, Intensity, Lit, PositionFormat, Setup, Storage, TemperatureUnit};
use crate::setup_page::{AudioField, Field, Part, SetupPage};
use crate::softkeys::levels::Look;

mod airspaces;
mod near_airports;
mod north;
mod profiles;
mod second;
mod time;
mod transfer;
mod transition;

/// The softkeys of the pages, by their slots.
const FIRST_PAGE: u8 = 6;
const SECOND_PAGE: u8 = 7;
const DEFAULTS: u8 = 10;

/// The setup as it is at first, but for the unit of the temperatures.
pub(super) fn fahrenheit() -> Setup {
    let mut setup = Setup::default();
    setup.units.temperature = TemperatureUnit::Fahrenheit;
    setup
}

impl Flight {
    /// Does this on the multi-function display.
    pub(super) fn set_up(&mut self, acts: &[Act]) {
        self.work_on(Display::MultiFunction, acts);
    }

    pub(super) fn right(&self) -> &MultiFunctionDisplay {
        self.deck.multi_function_display().unwrap().unit.shown()
    }

    /// Opens the page: the group `Aux` is the third, and the page its fourth.
    pub(super) fn open_setup(&mut self) {
        self.set_up(&[Act::LargeFms(3), Act::SmallFms(3)]);
        assert_eq!(self.right().title, "System Setup 1");
    }

    pub(super) fn setup_page(&self) -> SetupPage {
        self.right().setup.unwrap()
    }

    pub(super) fn field(&self) -> Option<Field> {
        self.setup_page().cursor.map(|cursor| cursor.field)
    }

    /// Turns the large ring until the cursor is on this field.
    pub(super) fn go_to(&mut self, field: Field) {
        if self.field().is_none() {
            self.set_up(&[Act::PushFms]);
        }
        self.set_up(&[Act::LargeFms(-60)]);
        for _ in 0..60 {
            if self.field() == Some(field) {
                return;
            }
            self.set_up(&[Act::LargeFms(1)]);
        }
        panic!("no {field:?}");
    }
}

/// A deck with the page open.
pub(super) fn opened() -> Flight {
    let mut flight = Flight::new(&[]);
    flight.open_setup();
    flight
}

/// [2: SYS-311] [2: SYS-471] [2: SYS-283]
#[test]
fn two_softkeys_choose_the_page() {
    let mut flight = opened();
    let key = |flight: &Flight, slot: u8| flight.right().softkeys[usize::from(slot) - 1].unwrap();
    let bars = |flight: &Flight| [FIRST_PAGE, SECOND_PAGE].map(|slot| key(flight, slot).bar);
    assert_eq!(key(&flight, FIRST_PAGE).label, "Setup 1");
    assert_eq!(key(&flight, SECOND_PAGE).label, "Setup 2");
    assert_eq!(bars(&flight), [Some(true), Some(false)]);
    // The cursor stays on its page, and the other one begins without.
    flight.set_up(&[Act::PushFms, Act::Softkey(SECOND_PAGE)]);
    assert_eq!(flight.right().title, "System Setup 2");
    assert_eq!(flight.setup_page().part, Part::Second);
    assert_eq!(
        (bars(&flight), flight.field()),
        ([Some(false), Some(true)], None)
    );
    // It has fields of its own, and without the cursor the page groups are to be reached.
    flight.set_up(&[Act::PushFms, Act::LargeFms(60)]);
    assert_eq!(flight.field(), Some(Field::Audio(AudioField::CopilotSwap)));
    flight.set_up(&[Act::PushFms, Act::SmallFms(-2)]);
    assert_eq!(flight.right().title, "GPS Status");
    assert_eq!(flight.right().setup, None);
    flight.set_up(&[Act::SmallFms(1), Act::Softkey(SECOND_PAGE)]);
    flight.set_up(&[Act::Softkey(FIRST_PAGE)]);
    assert_eq!(flight.right().title, "System Setup 1");
    // What is not built is there and subdued.
    for (slot, label) in [(8, "Import"), (9, "Export")] {
        let key = key(&flight, slot);
        assert_eq!((key.label, key.look), (label, Look::Subdued));
    }
}

/// [2: SYS-347]
#[test]
fn the_large_ring_goes_to_a_field_and_the_small_one_chooses_until_it_is_confirmed() {
    let mut flight = opened();
    assert_eq!(flight.field(), None);
    flight.go_to(Field::Temperature);
    let units = |flight: &Flight| {
        let left = flight.deck.flight_display().unwrap().unit.shown().units;
        assert_eq!(left, flight.right().units);
        (
            left.temperature,
            flight.setup_page().setup.units.temperature,
        )
    };
    let [celsius, fahrenheit] = [TemperatureUnit::Celsius, TemperatureUnit::Fahrenheit];
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(units(&flight), (celsius, fahrenheit));
    // It takes back, and the cursor stays.
    flight.set_up(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(units(&flight), (celsius, celsius));
    assert_eq!(flight.field(), Some(Field::Temperature));
    // What was not confirmed is lost on the way to another field, and when the cursor goes.
    flight.set_up(&[Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(units(&flight), (celsius, celsius));
    flight.set_up(&[Act::LargeFms(-1), Act::SmallFms(1), Act::PushFms]);
    assert_eq!((units(&flight), flight.field()), ((celsius, celsius), None));
    flight.go_to(Field::Temperature);
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(units(&flight), (fahrenheit, fahrenheit));
    // Beyond the last choice there is none, and nothing is chosen without a click.
    flight.set_up(&[Act::SmallFms(1), Act::Enter, Act::SmallFms(0), Act::Enter]);
    assert_eq!(units(&flight), (fahrenheit, fahrenheit));
    flight.go_to(Field::Position);
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(flight.right().units.position, PositionFormat::Seconds);
    assert_eq!(units(&flight), (fahrenheit, fahrenheit));
}

/// [2: SYS-310]
#[test]
fn the_page_goes_back_to_what_was_set_at_first_when_the_crew_says_so() {
    let by_softkey = [Act::Softkey(DEFAULTS)];
    let by_menu = [Act::Menu, Act::Enter];
    for ask in [&by_softkey[..], &by_menu] {
        let mut flight = opened();
        flight.deck.take_setup(fahrenheit());
        flight.set_up(ask);
        // `OK` is highlighted, and nothing has changed yet.
        assert_eq!(flight.setup_page().restores, Some(true));
        assert_eq!(*flight.deck.setup(), fahrenheit());
        for no in [
            &[Act::SmallFms(1), Act::Enter][..],
            &[Act::Clear],
            &[Act::PushFms],
        ] {
            flight.set_up(no);
            assert_eq!(flight.setup_page().restores, None, "{no:?}");
            assert_eq!(*flight.deck.setup(), fahrenheit(), "{no:?}");
            flight.set_up(ask);
        }
        flight.set_up(&[Act::LargeFms(1), Act::LargeFms(-1), Act::Enter]);
        assert_eq!(*flight.deck.setup(), Setup::default());
        assert_eq!(flight.setup_page().restores, None);
        // The other page asks too, and sets nothing of this one back.
        flight.deck.take_setup(fahrenheit());
        flight.set_up(&[Act::Softkey(SECOND_PAGE)]);
        flight.set_up(ask);
        assert_eq!(flight.setup_page().restores, Some(true));
        flight.set_up(&[Act::Enter]);
        assert_eq!(*flight.deck.setup(), fahrenheit());
        // The question goes with its page.
        flight.set_up(ask);
        flight.set_up(&[Act::Softkey(FIRST_PAGE)]);
        assert_eq!(flight.setup_page().restores, None);
    }
}

/// [2: SYS-310] [2: WPT-136]
#[test]
fn the_defaults_of_the_page_leave_what_is_set_on_another_one() {
    let mut flight = opened();
    let storage = Storage::Temporary;
    flight.deck.take_setup(Setup {
        storage,
        ..fahrenheit()
    });
    // The light of the displays is set in the menu of the other one.
    let dimmed = Backlight::Manual(Intensity::LEAST);
    let backlights = &mut flight.deck.counted.setup.backlights;
    backlights.set(Display::Flight, Lit::Screen, dimmed);
    let backlights = *backlights;
    flight.set_up(&[Act::Softkey(DEFAULTS), Act::Enter]);
    let expected = Setup {
        storage,
        backlights,
        ..Setup::default()
    };
    assert_eq!(*flight.deck.setup(), expected);
}

#[test]
fn what_is_not_confirmed_goes_when_a_window_opens_over_the_page() {
    for over in [Act::Menu, Act::DirectTo] {
        let mut flight = opened();
        flight.go_to(Field::Temperature);
        flight.set_up(&[Act::SmallFms(1), over]);
        let set = flight.setup_page().setup;
        assert_eq!(set, Setup::default(), "{over:?}");
        flight.set_up(&[Act::Softkey(DEFAULTS), over, over]);
    }
}

/// What was chosen at the cursor replaces that alone, whatever has been set since.
#[test]
fn a_field_that_is_confirmed_leaves_the_others_as_they_are() {
    let mut flight = opened();
    flight.go_to(Field::Temperature);
    flight.set_up(&[Act::SmallFms(1)]);
    let mut other = Setup::default();
    other.units.position = PositionFormat::Seconds;
    flight.deck.take_setup(other);
    flight.set_up(&[Act::Enter]);
    other.units.temperature = TemperatureUnit::Fahrenheit;
    assert_eq!(*flight.deck.setup(), other);
}

#[test]
fn the_variation_is_that_of_the_place_or_not_known() {
    let mut flight = opened();
    assert_eq!(flight.setup_page().moment.variation, None);
    flight.says.east_deg = Some(-4.6);
    flight.step();
    assert_eq!(flight.setup_page().moment.variation, Some(-4.6));
}
