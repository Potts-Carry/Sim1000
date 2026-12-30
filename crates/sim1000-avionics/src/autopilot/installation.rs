// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the shared autopilot has to know of this aircraft.
//!
//! Its numbers belong to the aircraft and stand in a table. Which keys and modes there are, and what the
//! modes do by themselves, belongs to this deck and stands here.

use core::time::Duration;

use avionics_afcs::installation::{
    AirspeedOnGround, AlertTimes, ArcRules, BankLimits, CourseCapture, DescentMet, DescentRules,
    Effort, FastLimit, Fitted, GoAround, InFlight, Installation, LevelRule, PushLimit, Range,
    Ranges, RollHold, Rules, SlowEnd, SlowLimit, SlowPush, SlowRule, SlowSign, SpeedLimits,
    Stability, SteepestAttitude, TestTimes, TrimPoint, TrimRate, TurnBank,
};
use avionics_afcs::modes::{Vertical, VerticalModes};
use avionics_afcs::shown::SetBack;
use avionics_scales::table::{Entry, TableError, entries};

/// The table of the 172S.
pub const OF_172S: &str = include_str!("../../data/autopilot-172s.tsv");

/// The columns of a table.
pub const COLUMNS: [&str; 4] = ["row", "value", "unit", "is"];

/// Why a table of the autopilot cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InstallationError {
    /// It is no table of values.
    #[error(transparent)]
    Table(#[from] TableError),
    /// Another value than the one that comes here, or in another unit.
    #[error("line {line}: here comes `{wanted}` in {unit}")]
    OtherValue {
        /// Where.
        line: usize,
        /// What comes here.
        wanted: &'static str,
        /// In which unit.
        unit: &'static str,
    },
    /// No finite number, or one that nothing can have in this unit.
    #[error("line {line}: this is no number for `{value}`")]
    NoNumber {
        /// Where.
        line: usize,
        /// What it should be the number of.
        value: &'static str,
    },
    /// The table ends too soon.
    #[error("the table ends before `{wanted}`")]
    Missing {
        /// What comes next.
        wanted: &'static str,
    },
    /// The table goes on behind its last value.
    #[error("line {line}: no value comes here")]
    TooMuch {
        /// Where.
        line: usize,
    },
}

/// What a table says of an aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Described {
    /// What the shared autopilot keeps to. What contradicts itself in it is for [`Installation::checked`] to find.
    pub installation: Installation,
    /// The part of what the servos can do that the strongest push of the protection has: ESP-038. It is for whatever
    /// moves the servos, and the autopilot does not know it.
    pub greatest_push: f64,
}

/// What a table describes.
pub fn read(text: &str) -> Result<Described, InstallationError> {
    let mut values = Values(entries(text, COLUMNS)?);
    let all = Described {
        installation: installation(&mut values)?,
        greatest_push: values.next("greatest push of the servos", "1")?,
    };
    match values.0.next() {
        None => Ok(all),
        Some(entry) => Err(InstallationError::TooMuch { line: entry?.line }),
    }
}

/// The values of a table that have not been read yet.
struct Values<I>(I);

impl<'a, I: Iterator<Item = Result<Entry<'a, 4>, TableError>>> Values<I> {
    /// The next value, which has to be `wanted` in this unit.
    fn next(&mut self, wanted: &'static str, unit: &'static str) -> Result<f64, InstallationError> {
        let (_, number) = self.with_line(wanted, unit)?;
        Ok(number)
    }

    fn with_line(
        &mut self,
        wanted: &'static str,
        unit: &'static str,
    ) -> Result<(usize, f64), InstallationError> {
        let Some(entry) = self.0.next() else {
            return Err(InstallationError::Missing { wanted });
        };
        let Entry { line, cells } = entry?;
        let [_, value, its_unit, number] = cells;
        if (value, its_unit) != (wanted, unit) {
            return Err(InstallationError::OtherValue { line, wanted, unit });
        }
        let number = number.parse().ok().filter(|number| can_be(*number, unit));
        let number = number.ok_or(InstallationError::NoNumber {
            line,
            value: wanted,
        })?;
        Ok((line, number))
    }

    fn time(&mut self, wanted: &'static str) -> Result<Duration, InstallationError> {
        let (line, seconds) = self.with_line(wanted, "s")?;
        Duration::try_from_secs_f64(seconds).map_err(|_| InstallationError::NoNumber {
            line,
            value: wanted,
        })
    }

    fn range(
        &mut self,
        [least, greatest, step]: [&'static str; 3],
        unit: &'static str,
    ) -> Result<Range, InstallationError> {
        Ok(Range {
            least: self.next(least, unit)?,
            greatest: self.next(greatest, unit)?,
            step: self.next(step, unit)?,
        })
    }

    fn push(
        &mut self,
        [from, full, until]: [&'static str; 3],
        unit: &'static str,
    ) -> Result<PushLimit, InstallationError> {
        Ok(PushLimit {
            from: self.next(from, unit)?,
            full: self.next(full, unit)?,
            until: self.next(until, unit)?,
        })
    }

    fn trim(&mut self, [at, rate]: [&'static str; 2]) -> Result<TrimPoint, InstallationError> {
        Ok(TrimPoint {
            airspeed_kt: self.next(at, "kt")?,
            rate: self.next(rate, "1")?,
        })
    }
}

/// Whether anything can have this number in this unit. An angle and a vertical speed go both ways, and all else
/// that stands in a table is more than nothing.
fn can_be(number: f64, unit: &str) -> bool {
    match unit {
        "deg" => number.abs() <= 180.0,
        "ft/min" => number.is_finite(),
        _ => number.is_finite() && number > 0.0,
    }
}

/// What this deck has and what it has not: AFC-002, AFC-026, AFC-029, AFC-031, AFC-142 and AFC-148.
const FITTED: Fitted = Fitted {
    level_key: false,
    track_mode: false,
    yaw_damper: false,
    bank_knob: false,
    back_course_key: true,
    vor_approach: true,
    takeoff_mode: false,
    glide: false,
    steering_by_hand: true,
};

/// The modes in which the nose goes up when the aircraft is too fast: AFC-218, AFC-219 and AFC-374.
const HELD_BACK: VerticalModes = VerticalModes::NONE
    .and(Vertical::Pitch)
    .and(Vertical::VerticalSpeed)
    .and(Vertical::Airspeed)
    .and(Vertical::Descent)
    .and(Vertical::SelectedCapture)
    .and(Vertical::DescentCapture);

fn installation<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<Installation, InstallationError> {
    Ok(Installation {
        fitted: FITTED,
        ranges: ranges(table)?,
        // ESP-005 for the protection, and AFC-396 for the autopilot.
        steepest: SteepestAttitude {
            pitch_deg: table.next("steepest pitch for the servos", "deg")?,
            bank_deg: table.next("steepest bank for the servos", "deg")?,
        },
        banks: banks(table)?,
        rules: rules(table)?,
        alerts: AlertTimes {
            flash: table.time("flash of a disconnection")?,
            tone: Some(table.time("tone of a disconnection")?),
            test: TestTimes {
                runs: table.time("test of the servos")?,
                fails_after: Some(table.time("test of the servos fails after")?),
                // AFC-014
                fails_by_button: true,
            },
            switch_stuck_after: Some(table.time("trim switch is stuck after")?),
        },
        speeds: speeds(table)?,
        stability: Some(stability(table)?),
        effort: Some(Effort {
            share: table.next("share of what a servo can do", "1")?,
            after: table.time("that share is held for")?,
        }),
        trim_rate: TrimRate::ByAirspeed([
            table.trim(["fastest trim until", "rate of the trim until there"])?,
            table.trim(["middle trim at", "rate of the trim there"])?,
            table.trim(["slowest trim from", "rate of the trim from there"])?,
        ]),
    })
}

fn ranges<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<Ranges, InstallationError> {
    Ok(Ranges {
        pitch_deg: table.range(["least pitch", "greatest pitch", "step of pitch"], "deg")?,
        vertical_speed_fpm: table.range(
            [
                "least vertical speed",
                "greatest vertical speed",
                "step of vertical speed",
            ],
            "ft/min",
        )?,
        airspeed_kt: table.range(
            ["least airspeed", "greatest airspeed", "step of airspeed"],
            "kt",
        )?,
        // The altitude that is kept is changed by hand alone: AFC-107.
        altitude_by_wheel: None,
        // AFC-114
        airspeed_on_ground: AirspeedOnGround::Present,
    })
}

fn banks<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<BankLimits, InstallationError> {
    Ok(BankLimits {
        greatest_deg: table.next("greatest bank", "deg")?,
        roll_hold: RollHold {
            from_deg: table.next("least bank that is kept", "deg")?,
            to_deg: table.next("greatest bank that is kept", "deg")?,
        },
        to_heading: TurnBank::Most(table.next("bank to a heading", "deg")?),
        onto_course: TurnBank::Most(table.next("bank onto a course", "deg")?),
        along_course: TurnBank::Most(table.next("bank along a course", "deg")?),
        // A plan has the two limits of any other course: AFC-122 and AFC-395.
        by_navigator_deg: None,
    })
}

fn rules<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<Rules, InstallationError> {
    Ok(Rules {
        // AFC-333
        course_capture: CourseCapture::Near,
        // AFC-368
        radial_ends_with_signal: true,
        // AFC-367
        approach_ends_with_vectors: true,
        // AFC-192 and AFC-193
        arc: ArcRules {
            is_flown_out: true,
            ends_when_left: true,
        },
        descent: DescentRules {
            met_again: DescentMet {
                after: Some(table.time("path met again after")?),
                beyond_ft: table.next("path met again beyond", "ft")?,
                within_ft: table.next("path met again within", "ft")?,
            },
            jump_ft: Some(table.next("path lost by a jump", "ft")?),
            lost_when_fast_ft: Some(table.next("path lost by an overspeed", "ft")?),
            // AFC-317
            ends_with_display: true,
            // AFC-173
            arms_next: true,
            // AFC-312
            ends_when_changed: true,
            // AFC-158
            is_armed_while_barred: true,
        },
        // AFC-116
        airspeed_never_leads_away: true,
        go_around: GoAround {
            pitch_deg: table.next("pitch to go around", "deg")?,
            // AFC-009, and AFC-397: this aircraft has the enhanced autopilot.
            stays_engaged: true,
            // AFC-275 and AFC-328
            is_one_mode: true,
        },
        // AFC-238
        disconnects_with_flight_display: true,
    })
}

fn speeds<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<SpeedLimits, InstallationError> {
    Ok(SpeedLimits {
        slow: Some(SlowLimit {
            rule: SlowRule {
                told_at_kt: table.next("airspeed of the alert", "kt")?,
                told_ahead: Some(table.time("alert ahead of that airspeed")?),
                begins: SlowSign::Airspeed(table.next("too slow from", "kt")?),
                ends: SlowEnd::Airspeed(table.next("too slow until", "kt")?),
                // AFC-237
                sets_back: Some(SetBack::Both),
            },
            // This aircraft does the same in all modes: AFC-237.
            critical: None,
        }),
        fast: FastLimit {
            from_kt: table.next("too fast from", "kt")?,
            until_kt: table.next("too fast until", "kt")?,
            modes: HELD_BACK,
            // It is the command that is limited, whoever flies: AFC-218.
            by_hand: true,
        },
    })
}

fn stability<'a>(
    table: &mut Values<impl Iterator<Item = Result<Entry<'a, 4>, TableError>>>,
) -> Result<Stability, InstallationError> {
    Ok(Stability {
        watches_above_ft: table.next("protection above", "ft")?,
        ends_below_ft: table.next("protection until", "ft")?,
        in_flight: Some(InFlight {
            ground_speed_kt: table.next("speed over the ground", "kt")?,
            true_airspeed_kt: table.next("speed through the air", "kt")?,
        }),
        // The guide draws the push falling with the angle all the way. For the airspeed that is assumed.
        keeps_greatest: false,
        bank_deg: table.push(
            [
                "push at a bank from",
                "push at a bank greatest",
                "push at a bank until",
            ],
            "deg",
        )?,
        nose_up_deg: table.push(
            [
                "push at a high nose from",
                "push at a high nose greatest",
                "push at a high nose until",
            ],
            "deg",
        )?,
        nose_down_deg: table.push(
            [
                "push at a low nose from",
                "push at a low nose greatest",
                "push at a low nose until",
            ],
            "deg",
        )?,
        slow: SlowPush::Airspeed {
            limit_kt: table.push(
                [
                    "push when slow from",
                    "push when slow greatest",
                    "push when slow until",
                ],
                "kt",
            )?,
            after: table.time("push when slow after")?,
        },
        fast_kt: table.push(
            [
                "push when fast from",
                "push when fast greatest",
                "push when fast until",
            ],
            "kt",
        )?,
        level: LevelRule {
            after: table.time("level after pushes of")?,
            within: table.time("level counts them within")?,
            // ESP-012 and ESP-013
            counts_slow: false,
            heights: None,
        },
        // ESP-015
        off_after: None,
    })
}

#[cfg(test)]
mod tests;
