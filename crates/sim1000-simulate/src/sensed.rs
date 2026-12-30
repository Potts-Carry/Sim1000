// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the simulator tells a set, and the only file here that sees it.
//!
//! The simulator's readings also hold how the aircraft really moves, for standby instruments that bring
//! errors of their own, and the world around it. Neither is taken: the shared adapter makes messages of
//! what the sensors measure, and nothing else goes on from here.

use std::num::NonZeroU8;
use std::rc::Rc;

use avionics_base::readings::{self, Celsius, Kilohertz, Message, Quantity, Range, Unit, UnitKind};
use avionics_base::time::STEP;
use avionics_base::transponder::{Code, Mode};
use avionics_base::tuning::Tune;
use avionics_simulate::{
    EngineSensors, MarkerSensitivity, Powerplant, Ranges, Receivers, Sensed, Sensors, instant,
};
use sim_avionics_bay::{InstalledAvionics, LampLight, PanelKey, Readings, ServoDemand, Units};
use sim_core::{TICKS_PER_SECOND, TickSpan};
use sim1000_avionics::autopilot::AutopilotKey;
use sim1000_avionics::unit::Act;
use tracing::error;

#[cfg(test)]
use sim_geo::Geodetic;

use crate::Set;
use crate::set::Lasting;

/// The units that this deck reads. It asks for no standby instrument, for which the simulator would tell
/// how the aircraft really moves.
const UNITS: Units = Units {
    receivers: 1,
    attitudes: 1,
    air: 1,
    standby: 0,
};

/// What they can measure, the same as beside the other simulator. The ranges are wide enough for any
/// flight of such an aircraft, and keep out what no sensor can say. Basis: assumed.
const RANGES: Ranges = Ranges {
    side_force: range(-4.0, 4.0),
    load_factor: range(-10.0, 10.0),
    turn: range(-200.0, 200.0),
    airspeed: range(0.0, 400.0),
    mach: range(0.0, 1.0),
    pressure_altitude: range(-2_000.0, 50_000.0),
    vertical_speed: range(-20_000.0, 20_000.0),
    outside_temperature: range(-90.0, 70.0),
    height_above_sea: range(-1_500.0, 60_000.0),
    ground_speed: range(0.0, 1_000.0),
};

/// What an exhaust or oil can be measured at.
const HOT: Range<Celsius> = range(-60.0, 1_200.0);

/// The engine and the two tanks, with the sensors that the engine strip shows, and with the ranges that they
/// have beside the other simulator. The simulator has one temperature of the exhaust and does not say of
/// which cylinder; here it is that of the first. Basis: assumed.
const POWERPLANT: Powerplant = Powerplant {
    engines: 1,
    each: EngineSensors {
        speed: Some(range(0.0, 5_000.0)),
        oil_pressure: Some(range(0.0, 200.0)),
        oil_temperature: Some(HOT),
        fuel_flow: Some(range(0.0, 400.0)),
        cylinder: Some(NonZeroU8::MIN),
        exhaust: Some(HOT),
        ..EngineSensors::NONE
    },
    tanks: 2,
    fuel: Some(range(0.0, 400.0)),
};

/// The receivers to talk and navigate by, the same as beside the other simulator. That for the markers
/// hears them only from near by until the crew presses the key for more. Basis: assumed.
const RECEIVERS: Receivers = Receivers {
    coms: 2,
    navs: 2,
    dmes: 1,
    adfs: 0,
    markers: Some(MarkerSensitivity::Low),
};

/// What each of these radios is tuned to at first, active and standby: their first channel. A radio of which
/// the deck knows no frequency cannot be tuned from there. A real one comes on with the last that it had,
/// which the simulator does not keep. Basis: assumed.
const AT_FIRST_COM: Kilohertz = Kilohertz(118_000.0);
const AT_FIRST_NAV: Kilohertz = Kilohertz(108_000.0);

/// From one end to the other, in whatever order they come. Ends that are no numbers do not compile in a
/// constant, since turning them round never ends.
const fn range<Q: Quantity>(one: f64, other: f64) -> Range<Q> {
    match Range::new(one, other) {
        Some(found) => found,
        None => range(other, one),
    }
}

/// What the deck reads: what the units said, and what the crew holds on the yoke.
pub(crate) fn with_yoke<'a>(
    sensed: &'a Sensed,
    yokes: &'a [Message<readings::Yoke>],
) -> readings::Readings<'a> {
    readings::Readings {
        yokes,
        ..sensed.readings()
    }
}

impl Set {
    /// A set that has just got its power, which goes on with what was `kept` and writes there what is next.
    ///
    /// Its transponder has the code for visual rules and answers with the altitude: the simulator tells
    /// nothing of either. Basis: assumed. Its radios start on their first channel.
    pub(crate) fn switched_on(kept: Rc<Lasting>) -> Self {
        let sensors = Sensors::new(UNITS, RANGES)
            .with_powerplant(POWERPLANT)
            .with_transponder(Code::VISUAL, Mode::Altitude)
            .with_receivers(RECEIVERS);
        let mut set = Self::with(sensors, kept);
        for (kind, count, first) in [
            (UnitKind::Com, RECEIVERS.coms, AT_FIRST_COM),
            (UnitKind::Nav, RECEIVERS.navs, AT_FIRST_NAV),
        ] {
            for number in 1..=count {
                tune(
                    set.sensors_mut(),
                    &Tune {
                        radio: Unit { kind, number },
                        active: Some(first),
                        standby: Some(first),
                    },
                );
            }
        }
        set
    }
}

/// Tunes a radio as the deck asks. The unit for distances has a frequency of its own and goes by the first
/// radio, as beside the other simulator: the deck cannot choose another yet. Basis: assumed.
pub(crate) fn tune(sensors: &mut Sensors, tune: &Tune) {
    let first = Unit {
        kind: UnitKind::Nav,
        number: 1,
    };
    let distances = Tune {
        radio: Unit {
            kind: UnitKind::Dme,
            number: 1,
        },
        active: tune.active,
        standby: None,
    };
    let follows = (tune.radio == first && tune.active.is_some()).then_some(distances);
    for tune in [Some(*tune), follows].into_iter().flatten() {
        if let Err(why) = sensors.tune(&tune) {
            error!(?tune, %why, "a receiver is not tuned");
        }
    }
}

/// There is no route yet, and a set says so.
impl InstalledAvionics for Set {
    fn period(&self) -> TickSpan {
        let millis = u64::try_from(STEP.as_millis()).unwrap_or(u64::MAX);
        TickSpan::from_ticks((TICKS_PER_SECOND / 1_000).saturating_mul(millis))
    }

    fn units(&self) -> Units {
        UNITS
    }

    fn step(&mut self, readings: &Readings<'_>) -> ServoDemand {
        self.take_hands(readings.signals);
        let sensed = self.sensors_mut().sense(readings).clone();
        self.go_on(instant(readings.now), sensed)
    }

    fn copy(&self) -> Box<dyn InstalledAvionics> {
        Box::new(self.clone())
    }

    fn take_autopilot(&mut self) -> bool {
        self.fly_on()
    }

    fn hold_talk_key(&mut self, held: bool) {
        self.talk(held);
    }

    fn lamps(&self) -> &[LampLight] {
        self.lights()
    }

    /// The pressure of the field below is not looked up: the crew hears it by radio.
    fn press(&mut self, key: PanelKey) {
        let act = match key {
            PanelKey::HeadingLeft => Act::SelectedHeading(-1),
            PanelKey::HeadingRight => Act::SelectedHeading(1),
            PanelKey::HeadingSync => Act::PushHeading,
            PanelKey::BaroDown => Act::AltimeterSetting(-1),
            PanelKey::BaroUp => Act::AltimeterSetting(1),
            PanelKey::Autopilot => Act::Autopilot(AutopilotKey::Autopilot),
            PanelKey::BaroLocal => return,
        };
        self.work(act);
    }
}

/// Steps `set` at `now` in an aircraft whose units have `attitude` and `air`, and whose receiver has
/// `fix`. Its engine and the rest of the airframe are as in `airframe`.
#[cfg(test)]
pub(crate) fn step_with(
    set: &mut dyn InstalledAvionics,
    now: sim_core::SimInstant,
    attitude: Option<sim_core::StampedReading<sim_avionics_bay::Attitude>>,
    air: Option<sim_core::StampedReading<sim_avionics_bay::AirData>>,
    fix: Option<sim_avionics_bay::SatelliteFix>,
    airframe: &sim_core::AirframeArticulation,
) {
    let place = Geodetic::from_degrees(60.0, -30.0, 1_000.0);
    let units = (attitude, air, fix);
    let _: ServoDemand = read_with((now, place), units, airframe, |seen| set.step(seen));
}

/// Steps `set` at `millis` in an aircraft whose units are silent, and whose signals have these `values`.
#[cfg(test)]
pub(crate) fn step_with_signals(
    set: &mut dyn InstalledAvionics,
    millis: u64,
    values: &[Option<f64>],
) {
    let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis);
    let now = sim_core::SimInstant::from_ticks_u128(ticks);
    let place = Geodetic::from_degrees(60.0, -30.0, 1_000.0);
    let airframe = sim_core::AirframeArticulation::default();
    let _: ServoDemand = read_with((now, place), (None, None, None), &airframe, |seen| {
        set.step(&Readings {
            signals: values,
            ..*seen
        })
    });
}

/// What the servos are asked for by a step of `set` at `now` in an aircraft that has these, whose units have the attitude
/// and the air, and whose signals have these `values`.
#[cfg(test)]
pub(crate) fn step_with_servos(
    set: &mut Set,
    now: sim_core::SimInstant,
    (attitude, air): (
        Option<sim_core::StampedReading<sim_avionics_bay::Attitude>>,
        Option<sim_core::StampedReading<sim_avionics_bay::AirData>>,
    ),
    servos: sim_avionics_bay::ServoReport,
    values: &[Option<f64>],
) -> ServoDemand {
    let place = Geodetic::from_degrees(60.0, -30.0, 1_000.0);
    let airframe = sim_core::AirframeArticulation::default();
    read_with((now, place), (attitude, air, None), &airframe, |seen| {
        set.step(&Readings {
            servos,
            signals: values,
            ..*seen
        })
    })
}

/// What `reads` makes of the readings at `now` of such an aircraft, whose antenna is at `place`.
#[cfg(test)]
pub(crate) fn read_with<T>(
    (now, place): (sim_core::SimInstant, Geodetic),
    (attitude, air, fix): (
        Option<sim_core::StampedReading<sim_avionics_bay::Attitude>>,
        Option<sim_core::StampedReading<sim_avionics_bay::AirData>>,
        Option<sim_avionics_bay::SatelliteFix>,
    ),
    airframe: &sim_core::AirframeArticulation,
    reads: impl FnOnce(&Readings<'_>) -> T,
) -> T {
    let calm = sim_atmosphere::StandardAtmosphere;
    reads(&Readings {
        now,
        receivers: &[sim_avionics_bay::SatelliteReceiver {
            fix,
            satellites: &[],
        }],
        attitudes: &[attitude],
        air: &[air],
        standby: &[],
        airframe,
        airframe_at: now,
        antenna: sim_navaids::Listener {
            at: now,
            position: place,
            velocity_ecef_m_s: glam::DVec3::ZERO,
            geoid_m: 60.0,
            heading_rad: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            runway: None,
        },
        around: sim_rf::RfScene {
            air: &calm,
            surface: &sim_rf::OpenSea,
            emitters: &[],
            utc: sim_geo::UtcTime::from_unix_seconds(0.0),
        },
        traffic: &[],
        weather: &calm,
        sky: sim_geo::UtcTime::from_unix_seconds(0.0),
        servos: sim_avionics_bay::ServoReport::default(),
        signals: &[],
        signals_at: None,
    })
}

#[cfg(test)]
pub(crate) mod tests;
