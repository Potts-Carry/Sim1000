// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for optional traffic, weather, and standby display host wiring.

use std::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{Attitude, Range, Reading};
use avionics_weather::{Observed, Weather};
use sim1000_avionics::flight_display::standby::StandbyInput;
use sim1000_avionics::flight_display::standby::battery::{BatteryStatus, PowerState};
use sim1000_avionics::flight_display::standby::controls::StandbyAct;
use sim1000_avionics::traffic::{ReceiverState, Traffic, TrafficService};

use super::*;
use crate::StandbyDisplay;
use crate::traffic::TrafficInput;

fn sample_traffic(ident: &str) -> Traffic {
    Traffic {
        ident: Ident::new(ident).unwrap(),
        at: LatLon::new(1.0, 2.0),
        altitude_ft: Some(3_000.0),
        geometric_ft: None,
        vs_fpm: 0.0,
        track_deg: Some(90.0),
        ground_speed_kt: 110.0,
        on_ground: false,
        vehicle: false,
        age_s: 0.0,
    }
}

#[test]
fn traffic_input_is_forwarded_to_deck_layers() {
    let input = TrafficInput {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: vec![sample_traffic("N42")],
    };
    let (mut beside, mut micros) = flying();
    beside.set_traffic(Some(input.clone()));
    assert_eq!(beside.traffic(), Some(&input));
    // Advance by 25 ms (> one 20 ms deck step) so the step actually runs.
    micros += 25_000;
    hear(&mut beside, micros, 25_000);
    assert_eq!(
        beside.layers().traffic.badge.receiver,
        ReceiverState::Operating
    );
    assert_eq!(beside.layers().traffic.badge.service, TrafficService::Full);
    // Removing the feed returns the receiver state to failed.
    beside.set_traffic(None);
    assert_eq!(beside.traffic(), None);
    micros += 25_000;
    hear(&mut beside, micros, 25_000);
    assert_eq!(
        beside.layers().traffic.badge.receiver,
        ReceiverState::Failed
    );
}

#[test]
fn weather_payload_is_stored_and_cleared_on_beside() {
    let wx = Weather {
        lightning: Observed {
            of: vec![LatLon::new(40.0, -75.0)],
            age_min: 1.0,
        },
        ..Weather::default()
    };
    let beside = Beside::<Seen>::new().with_weather(Some(wx.clone()));
    assert_eq!(beside.weather(), Some(&wx));
    let mut beside = beside;
    beside.set_weather(None);
    assert_eq!(beside.weather(), None);
}

struct SeenPos([Message<avionics_base::readings::Position>; 1]);

impl Observation for SeenPos {
    fn readings(&self) -> Readings<'_> {
        Readings {
            position: &self.0,
            ..Readings::NONE
        }
    }
}

fn send_pos(beside: &mut Beside<SeenPos>, micros: u64, set_clock: bool, passed: u64) {
    use avionics_base::readings::Position;
    let turn = |pacer: &mut Pacer, events: &mut Events| {
        let clock_set = set_clock.then(|| pacer.set_clock(micros, events));
        let steps = pacer.frame(Duration::from_micros(passed));
        let seen = pacer.time_of(micros).map(|at| {
            let lat_range = Range::new(-90.0, 90.0).unwrap();
            let lon_range = Range::new(-180.0, 180.0).unwrap();
            let pos = Position {
                latitude: Reading::measured(39.0, lat_range),
                longitude: Reading::measured(-75.0, lon_range),
                ..Position::default()
            };
            SeenPos([Message::measured(at, UnitKind::SatelliteReceiver, 1, pos)])
        });
        Turn {
            clock_set,
            is_new_flight: false,
            steps,
            seen,
            changes: Vec::new(),
        }
    };
    beside.go_on(turn).unwrap();
}

#[test]
fn frames_offer_with_weather_renders_both_displays() {
    use avionics_weather::WeatherGrid;

    let mut beside = Beside::<SeenPos>::new();
    let mut setup = *beside.setup();
    setup.map.weather.nexrad = true;
    setup.map.weather.wx_legend = true;
    beside = beside.with_setup(setup);
    let mut micros = 40_000_000;
    send_pos(&mut beside, micros, true, 0);
    for _ in 0..3 {
        micros += 25_000;
        send_pos(&mut beside, micros, false, 25_000);
    }
    for slot in [2, 1, 2] {
        beside.take(Hand {
            on: Display::Flight,
            act: Act::Softkey(slot),
        });
    }
    micros += 25_000;
    send_pos(&mut beside, micros, false, 25_000);
    let mut wx = Weather::default();
    wx.regional.newest = Some(WeatherGrid {
        south_west: LatLon::new(38.0, -76.0),
        cell_lon_deg: 2.0,
        cell_lat_deg: 2.0,
        columns: 1,
        levels: vec![5],
        age_min: 1.0,
    });
    for which in Display::ALL {
        let mut frames = crate::Frames::new(which).unwrap();
        let with_wx = frames
            .offer_with_weather(beside.screen(which), beside.layers(), Some(&wx))
            .unwrap();
        let without_wx = frames
            .offer_with_weather(beside.screen(which), beside.layers(), None)
            .unwrap();
        assert!(!with_wx.frame.sheets.is_empty());
        assert!(with_wx.steps > 0);
        if which == Display::Flight {
            assert_ne!(
                with_wx.frame, without_wx.frame,
                "expected weather overlay to affect offered flight display frame"
            );
        }
    }
}

#[test]
fn standby_display_steps_acts_and_reports_flyable_offer() {
    let mut standby = StandbyDisplay::new().unwrap();
    let off = standby.offer().unwrap();
    assert_eq!(off.steps, 0);
    assert!(!off.is_flown_by);

    let pitch_range = Range::new(-90.0, 90.0).unwrap();
    let bank_range = Range::new(-180.0, 180.0).unwrap();
    standby.step(StandbyInput {
        dt: Duration::from_millis(20),
        attitude: Attitude {
            pitch: Reading::measured(2.0, pitch_range),
            bank: Reading::measured(-5.0, bank_range),
            ..Attitude::default()
        },
        ias_kt: Some(105.0),
        altitude_ft: Some(4_500.0),
        has_external_power: true,
        battery: BatteryStatus::default(),
        ..StandbyInput::default()
    });
    assert_eq!(standby.unit().shown().power, PowerState::On);
    let offer = standby.offer().unwrap();
    assert_eq!(offer.steps, 1);
    assert!(offer.is_flown_by);
    assert!(!offer.frame.sheets.is_empty());

    let before_hdg = standby.unit().shown().selected_heading_deg;
    standby.act(StandbyAct::SelectHeading);
    standby.act(StandbyAct::InnerKnob(5));
    let after_first = standby.unit().shown().selected_heading_deg;
    assert_ne!(after_first, before_hdg);
    standby.unit_mut().act(StandbyAct::InnerKnob(-5));
    assert_eq!(standby.unit().shown().selected_heading_deg, before_hdg);
}
