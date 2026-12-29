// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Transponder;
use avionics_base::transponder::{Code, Mode};

use super::*;
use crate::flight_plan::tests::two_points;
use crate::navigation_source::Source;
use crate::radios::Which;
use crate::setup::{North, PositionFormat, Setup, TemperatureUnit, TimeFormat, TimeSetting, Units};

/// Another setup than that of a new deck.
const SECONDS: Setup = Setup {
    units: Units {
        north: North::Magnetic,
        temperature: TemperatureUnit::Celsius,
        position: PositionFormat::Seconds,
    },
    time: TimeSetting {
        format: TimeFormat::Utc,
        offset_min: 0,
    },
};

/// Every part of the deck differs from that of a new one, so none can be left out.
#[test]
fn a_copy_has_every_part_of_the_deck() {
    let mut deck = Box::<Deck>::default();
    let mut events = Events::new();
    deck.hear(&events.happen(Time::START, Of::Deck, Happening::Rewind))
        .unwrap();
    let now = Time::START.after(STEP);
    let has = Transponder {
        code: Reading::told(Code::VISUAL),
        mode: Reading::told(Mode::Altitude),
        ..Transponder::default()
    };
    let transponders = [Message::measured(now, UnitKind::Transponder, 1, has)];
    let readings = Readings {
        transponders: &transponders,
        ..Readings::NONE
    };
    let turn = Hand {
        on: Display::Flight,
        act: Act::AltimeterSetting(1),
    };
    let handed = HandedOver::new(events.last(), &readings);
    deck.step(now, handed, &[turn], &EmptyNavDb).unwrap();
    deck.set_engine_in_service(Duration::from_secs(60));
    deck.set_variation(Variation(|_| Some(2.0)));
    let mut points = Box::<UserPoints>::default();
    assert!(points.make(Ident::new("A").unwrap(), LatLon::new(1.0, 2.0)));
    deck.take_user_points(&points);
    deck.take_setup(SECONDS);
    deck.counted.plan.change(&two_points).unwrap();
    deck.counted.fuel.flow(10.0, Duration::from_secs(360));
    let crew = &mut deck.counted.crew;
    crew.follow([Time::START, now], &Readings::NONE, true)
        .unwrap();
    deck.tuning.go_by(Source::Radio(Which::First));
    deck.pause();

    let new = Deck::default();
    let same = [
        deck.clock == new.clock,
        deck.gate == new.gate,
        deck.flight == new.flight,
        deck.multi_function == new.multi_function,
        deck.tuning == new.tuning,
        deck.transponder == new.transponder,
        deck.altimeter == new.altimeter,
        deck.paused == new.paused,
        deck.last == new.last,
        deck.counted.in_service == new.counted.in_service,
        deck.counted.fuel == new.counted.fuel,
        deck.counted.utility == new.counted.utility,
        deck.counted.points == new.counted.points,
        deck.counted.setup == new.counted.setup,
        deck.counted.plan == new.counted.plan,
        deck.counted.crew == new.counted.crew,
    ];
    assert_eq!(same, [false; 16]);
    assert!(*copy_of(&deck) == *deck);
    // What the copy had before goes.
    let mut other = copy_of(&deck);
    other.copy_from(&new);
    assert!(*other == new);
}
