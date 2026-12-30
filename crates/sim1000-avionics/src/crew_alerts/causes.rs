// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of the aircraft say that causes a crew alert.

use core::time::Duration;

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use super::{Cause, CrewAlerts, Holds, Level, in_places};
use crate::autopilot::Protections;
use crate::engine_strip::{amperes, fuel, hears_sensors, oil_pressure, volts};
use crate::gauges::{Gauge, GaugesError, Part, band};

/// The limits of the main bus: below the first the voltage is low, and from the second on it is high.
/// Basis: assumed, requirement ANN-333.
const LOW_V: f32 = 24.5;
const HIGH_V: f32 = 31.5;
/// The standby battery gives more than so many amperes. Basis: assumed, requirement ANN-335.
const GIVES_A: f32 = 0.5;
/// Fuel moves in its tank, so a tank is low, or no longer low, once it was so for this long. Basis:
/// assumed, requirement ANN-334.
const SETTLED_FUEL: Duration = Duration::from_secs(60);
/// A value that stands at its limit does not make an alert come and go with every step: it ends once the
/// value was within its limits for this long. Basis: assumed, requirement ANN-336.
const SETTLED: Duration = Duration::from_secs(5);
/// What the units say for the first time within this long after power has come, or a new flight has begun, was
/// so before. Basis: assumed, requirement ANN-337.
const FIRST: Duration = Duration::from_secs(10);

/// What a cause goes by.
#[derive(Debug, Clone, Copy)]
struct Rule {
    cause: Cause,
    level: Level,
    /// For so long it has to hold before the alert comes, and to be away before it ends.
    comes: Duration,
    ends: Duration,
}

impl Rule {
    /// Whether the autopilot tells it.
    const fn is_told(&self) -> bool {
        matches!(
            self.cause,
            Cause::UnderspeedProtection | Cause::ProtectionFailed | Cause::ProtectionOff
        )
    }
}

const fn at_once(cause: Cause, level: Level) -> Rule {
    let (comes, ends) = (Duration::ZERO, SETTLED);
    Rule {
        cause,
        level,
        comes,
        ends,
    }
}

const fn low_fuel(cause: Cause) -> Rule {
    Rule {
        cause,
        level: Level::Caution,
        comes: SETTLED_FUEL,
        ends: SETTLED_FUEL,
    }
}

/// The autopilot tells it itself, and not a sensor whose value could stand at a limit.
const fn told(cause: Cause, level: Level) -> Rule {
    let ends = Duration::ZERO;
    Rule {
        ends,
        ..at_once(cause, level)
    }
}

const RULES: [Rule; 9] = [
    at_once(Cause::HighVolts, Level::Warning),
    at_once(Cause::LowVolts, Level::Warning),
    at_once(Cause::OilPressure, Level::Warning),
    low_fuel(Cause::LowFuelLeft),
    low_fuel(Cause::LowFuelRight),
    at_once(Cause::StandbyBattery, Level::Caution),
    told(Cause::UnderspeedProtection, Level::Warning),
    told(Cause::ProtectionFailed, Level::Advisory),
    told(Cause::ProtectionOff, Level::Advisory),
];

/// What the sensors say, as the engine strip shows it, and the autopilot. What is not known has no value.
struct Sensed {
    oil: Option<f32>,
    fuel: [Option<f32>; 2],
    volts: [Option<f32>; 2],
    amperes: [Option<f32>; 2],
    protections: Protections,
}

impl Sensed {
    fn read(now: Time, readings: &Readings<'_>, protections: &Protections) -> Self {
        Self {
            oil: oil_pressure(readings, now),
            fuel: fuel(readings, now),
            volts: volts(readings, now),
            amperes: amperes(readings, now),
            protections: *protections,
        }
    }

    /// Whether this cause holds. None when its sensor does not tell, or none is watched for it.
    fn holds(&self, cause: Cause) -> Result<Option<bool>, GaugesError> {
        let [left, right] = self.fuel;
        let [main, _] = self.volts;
        let [_, standby] = self.amperes;
        let is_in = |gauge, at: Option<f32>, bands: &[Part]| {
            let part = at.map(|at| band(gauge, at)).transpose()?;
            Ok(part.map(|part| part.is_some_and(|part| bands.contains(&part))))
        };
        match cause {
            Cause::HighVolts => Ok(main.map(|volts| volts >= HIGH_V)),
            Cause::LowVolts => Ok(main.map(|volts| volts < LOW_V)),
            Cause::OilPressure => is_in(Gauge::OilPressure, self.oil, &[Part::Red]),
            Cause::LowFuelLeft => is_in(Gauge::FuelQuantity, left, &[Part::Amber, Part::Red]),
            Cause::LowFuelRight => is_in(Gauge::FuelQuantity, right, &[Part::Amber, Part::Red]),
            Cause::StandbyBattery => Ok(standby.map(|amperes| amperes < -GIVES_A)),
            Cause::UnderspeedProtection => Ok(Some(self.protections.keeps_speed)),
            Cause::ProtectionFailed => Ok(Some(self.protections.has_failed)),
            Cause::ProtectionOff => Ok(Some(self.protections.stability == Some(false))),
            _ => Ok(None),
        }
    }

    /// The value stands at the other end than the one that causes this, so that nothing is left of it.
    fn is_past(&self, cause: Cause) -> bool {
        let opposite = match cause {
            Cause::HighVolts => Cause::LowVolts,
            Cause::LowVolts => Cause::HighVolts,
            _ => return false,
        };
        matches!(self.holds(opposite), Ok(Some(true)))
    }
}

/// How a cause stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Watch {
    /// Its sensor has not told anything since the power has come.
    #[default]
    Unknown,
    /// There is no alert. The cause has held for this long, if it does.
    Away(Option<Duration>),
    /// There is one.
    There {
        /// The cause has been away for this long, if it is.
        away: Option<Duration>,
        /// It held when the power came.
        was_there: bool,
    },
}

impl Watch {
    /// How it stands after `passed`. A value that is lost is neither good nor bad: what is there stays, and
    /// what was about to change begins to wait anew.
    fn next(self, holds: Option<bool>, passed: Duration, rule: &Rule) -> Self {
        let longer = |so_far: Option<Duration>| {
            so_far.map_or(Duration::ZERO, |so_far| so_far.saturating_add(passed))
        };
        match (self, holds) {
            (Self::Unknown, None) => Self::Unknown,
            (Self::Unknown, Some(true)) => Self::There {
                away: None,
                was_there: true,
            },
            (Self::Unknown | Self::Away(_), Some(false)) | (Self::Away(_), None) => {
                Self::Away(None)
            }
            (Self::Away(held), Some(true)) => {
                let held = longer(held);
                if held < rule.comes {
                    return Self::Away(Some(held));
                }
                Self::There {
                    away: None,
                    was_there: false,
                }
            }
            (Self::There { was_there, .. }, None | Some(true)) => Self::There {
                away: None,
                was_there,
            },
            (Self::There { away, was_there }, Some(false)) => {
                let away = longer(away);
                if away < rule.ends {
                    let away = Some(away);
                    return Self::There { away, was_there };
                }
                Self::Away(None)
            }
        }
    }
}

/// The crew alerts, and what is watched for them. The default has just got its power.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Watched {
    pub(crate) alerts: CrewAlerts,
    watches: [Watch; RULES.len()],
    /// For how long there has been power.
    powered: Duration,
}

impl Watched {
    /// Goes on from the instant `last` to `now`, while a display `has_power`. Without power there are no
    /// alerts, and what comes with it counts as new power. There is an error only when the table of the
    /// gauges cannot be used. Then nothing is known of what goes by it.
    pub(crate) fn follow(
        &mut self,
        [last, now]: [Time; 2],
        readings: &Readings<'_>,
        (has_power, protections): (bool, &Protections),
    ) -> Result<(), GaugesError> {
        if !has_power {
            *self = Self::default();
            return Ok(());
        }
        let passed = now.since(last).unwrap_or_default();
        self.powered = self.powered.saturating_add(passed);
        let sensed = Sensed::read(now, readings, protections);
        let works = hears_sensors(readings, now);
        let mut went = Ok(());
        for (watch, rule) in self.watches.iter_mut().zip(&RULES) {
            if *watch == Watch::Unknown && self.powered > FIRST {
                *watch = Watch::Away(None);
            }
            let holds = sensed.holds(rule.cause).unwrap_or_else(|error| {
                went = Err(error);
                None
            });
            // Without the unit that hears the sensors none of their alerts is there: requirement ANN-046.
            let is_deaf = !works && !rule.is_told();
            *watch = match *watch {
                Watch::Unknown if is_deaf => Watch::Unknown,
                _ if is_deaf || sensed.is_past(rule.cause) => Watch::Away(None),
                watch => watch.next(holds, passed, rule),
            };
        }
        let holds = self.watches.iter().zip(&RULES).filter_map(|(watch, rule)| {
            let Watch::There { was_there, .. } = *watch else {
                return None;
            };
            Some(Holds {
                cause: rule.cause,
                level: rule.level,
                was_there,
            })
        });
        let holds: [_; RULES.len()] = in_places(holds);
        self.alerts.follow(now, &holds);
        went
    }
}
