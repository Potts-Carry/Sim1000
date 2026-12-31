// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for optional traffic, weather, standby, card, profile-card, and ADF wiring in `Set`.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{Kilohertz, Message, UnitKind};
use avionics_base::tuning::Tune;
use avionics_weather::{Observed, Weather};
use sim_avionics_bay::{AvionicsMaker, Ground, PowerOn, Tail};
use sim_geo::Geodetic;
use sim1000_avionics::flight_display::standby::StandbyInput;
use sim1000_avionics::flight_display::standby::battery::PowerState;
use sim1000_avionics::setup::profiles::{ProfileCard, ProfileIoError, ProfileName};
use sim1000_avionics::setup::{Setup, TemperatureUnit};
use sim1000_avionics::traffic::{ReceiverState, Traffic, TrafficService};
use sim1000_cockpit::TrafficInput;

use super::*;
use crate::Maker;
use crate::sensed::tests::senses;

#[derive(Debug, Default)]
struct MemoryCard {
    files: BTreeMap<String, Setup>,
}

impl ProfileCard for MemoryCard {
    fn count(&self) -> usize {
        self.files.len()
    }

    fn name(&self, place: usize) -> Option<ProfileName> {
        self.files
            .keys()
            .nth(place)
            .and_then(|name| ProfileName::new(name).ok())
    }

    fn has(&self, name: &ProfileName) -> bool {
        self.files.contains_key(name.as_str())
    }

    fn read(&self, name: &ProfileName) -> Result<Setup, ProfileIoError> {
        self.files
            .get(name.as_str())
            .copied()
            .ok_or(ProfileIoError::NotFound)
    }

    fn write(
        &mut self,
        name: &ProfileName,
        setup: &Setup,
        overwrite: bool,
    ) -> Result<(), ProfileIoError> {
        if !overwrite && self.files.contains_key(name.as_str()) {
            return Err(ProfileIoError::Exists);
        }
        self.files.insert(name.as_str().to_owned(), *setup);
        Ok(())
    }
}

fn switch_on(maker: &Maker) -> Set {
    let tail = Tail {
        aircraft: sim1000_aircraft::ID,
        livery: "plain",
        registration: "",
    };
    let power = PowerOn {
        on_for_s: 0.0,
        ground: Ground::new(|_| None),
        signals: Arc::default(),
        takes: Arc::default(),
    };
    let boxed = maker.switch_on(&tail, power);
    let any_box: Box<dyn Any> = boxed;
    *any_box.downcast::<Set>().unwrap()
}

#[test]
fn adf_receiver_is_fitted_at_190_khz_and_tunes() {
    let mut set = Set::switched_on(Rc::default());
    let place = Geodetic::from_degrees(39.0, -75.0, 1_000.0);
    let initial = senses(&set, 1_000, place);
    let [adf] = initial.readings().adfs else {
        panic!("one ADF receiver should be fitted");
    };
    let read = adf.read_at(Message::at(adf));
    assert_eq!(read.is_on.known(), Some(true));
    assert_eq!(read.khz.valid(), Some(Kilohertz(190.0)));

    crate::sensed::tune(
        set.sensors_mut(),
        &Tune {
            radio: avionics_base::readings::Unit {
                kind: UnitKind::Adf,
                number: 1,
            },
            active: Some(Kilohertz(350.0)),
            standby: None,
        },
    );
    let retuned = senses(&set, 1_020, place);
    let [adf] = retuned.readings().adfs else {
        panic!("one ADF receiver should be fitted");
    };
    assert_eq!(
        adf.read_at(Message::at(adf)).khz.valid(),
        Some(Kilohertz(350.0))
    );
}

#[test]
fn traffic_feed_and_weather_flow_through_set_and_panel() {
    let mut set = Set::switched_on(Rc::default());
    let input = TrafficInput {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: vec![Traffic {
            ident: Ident::new("N7").unwrap(),
            at: LatLon::new(39.0, -75.0),
            altitude_ft: Some(3_500.0),
            geometric_ft: None,
            vs_fpm: 0.0,
            track_deg: Some(180.0),
            ground_speed_kt: 120.0,
            on_ground: false,
            vehicle: false,
            age_s: 0.0,
        }],
    };
    set.set_traffic(Some(input.clone()));
    assert_eq!(set.traffic(), Some(&input));
    fly(&mut set, 1);
    assert_eq!(
        set.layers().traffic.badge.receiver,
        ReceiverState::Operating
    );
    assert_eq!(set.layers().traffic.badge.service, TrafficService::Full);

    let wx = Weather {
        lightning: Observed {
            of: vec![LatLon::new(39.1, -75.1)],
            age_min: 1.0,
        },
        ..Weather::default()
    };
    set.set_weather(Some(wx.clone()));
    assert_eq!(set.weather(), Some(&wx));
    set.set_weather(None);
    assert_eq!(set.weather(), None);

    // Dropping traffic reverts the receiver badge to failed.
    set.set_traffic(None);
    fly(&mut set, 1);
    assert_eq!(set.layers().traffic.badge.receiver, ReceiverState::Failed);
}

#[test]
fn card_and_profile_card_wire_through_maker_and_set() {
    let mut card = MemoryCard::default();
    let mut custom = Setup::default();
    custom.units.temperature = TemperatureUnit::Fahrenheit;
    card.files.insert("TEST".to_owned(), custom);

    let maker = Maker::default()
        .with_card(true)
        .with_profile_card(Some(Box::new(card)));
    let mut set = switch_on(&maker);
    assert!(set.has_card());
    // Log writes once per second (50 steps at 20 ms).
    fly(&mut set, 55);
    assert!(
        !set.logged().is_empty(),
        "expected flight-log lines while card is inserted"
    );
    // Navigate the multi-function display to System Setup 1 (acknowledging the start page first)
    // and verify the Import softkey (slot 8) reflects the attached profile card.
    set.hands.push(Hand {
        on: Display::MultiFunction,
        act: Act::Enter,
    });
    fly(&mut set, 1);
    set.hands.push(Hand {
        on: Display::MultiFunction,
        act: Act::LargeFms(3),
    });
    set.hands.push(Hand {
        on: Display::MultiFunction,
        act: Act::SmallFms(3),
    });
    fly(&mut set, 1);
    let mfd = set.deck().multi_function_display().unwrap().unit.shown();
    assert_eq!(mfd.title, "System Setup 1");
    assert_eq!(
        mfd.softkeys[7].map(|key| key.look),
        Some(sim1000_avionics::softkeys::levels::Look::Plain)
    );
    // Clones share the card state and drained buffer.
    let copy = set.clone();
    assert!(copy.has_card());
    set.put_card(false);
    assert!(!copy.has_card());
    assert!(!set.has_card());
}

#[test]
fn standby_unit_is_opt_in_and_cloned_with_set() {
    let mut set = Set::switched_on(Rc::default());
    assert!(set.standby().is_none());
    let mut unit = sim1000_avionics::flight_display::standby::StandbyUnit::new();
    unit.step(StandbyInput {
        dt: Duration::from_millis(20),
        has_external_power: true,
        ..StandbyInput::default()
    });
    set.set_standby(Some(unit));
    assert_eq!(set.standby().unwrap().shown().power, PowerState::On);
    let mut copy = set.clone();
    assert_eq!(copy.standby_mut().unwrap().shown().power, PowerState::On);
    set.set_standby(None);
    assert!(set.standby().is_none());
    assert!(copy.standby().is_some());
}

#[test]
fn grounded_db_converts_simulator_ground_metres_to_feet() {
    use avionics_base::navdata::{Database, EmptyNavDb, NavDb};
    use sim_avionics_bay::Ground;

    let ground = Ground::new(|place| {
        if (place.lat_rad.to_degrees() - 39.0).abs() < 0.01 {
            Some(100.0)
        } else {
            None
        }
    });
    let empty = EmptyNavDb;
    let wrapped = crate::grounded_db::GroundedDb::new(&empty, Some(&ground));
    assert!(wrapped.has(Database::Terrain));
    let ft = wrapped
        .terrain_ft(LatLon::new(39.0, -75.0))
        .unwrap()
        .unwrap();
    assert!((ft - 328.083_989_501_312_3).abs() < 1e-6);
    assert!(wrapped.terrain_ft(LatLon::new(10.0, 10.0)).is_err());

    let bare = crate::grounded_db::GroundedDb::new(&empty, None);
    assert!(!bare.has(Database::Terrain));
}
