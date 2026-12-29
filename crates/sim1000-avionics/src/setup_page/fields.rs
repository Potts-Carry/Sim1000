// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields in which the crew sets something, and what the knob does in each.

use super::entry::{Entry, Shape};
use crate::setup::{North, PositionFormat, Setup, TemperatureUnit, TimeFormat, TimeSetting, Units};

/// Where the cursor can stand, in the order of the large ring: down each column of boxes, from the left.
/// Basis of the order: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Default)]
pub enum Field {
    /// The form of the time.
    #[default]
    TimeFormat,
    /// How far local time is from universal time.
    TimeOffset,
    /// The north from which directions are counted.
    Angle,
    /// The unit of the temperatures.
    Temperature,
    /// How a position is written.
    Position,
}

const FIELDS: [Field; 5] = [
    Field::TimeFormat,
    Field::TimeOffset,
    Field::Angle,
    Field::Temperature,
    Field::Position,
];

const TIMES: [TimeFormat; 3] = [
    TimeFormat::LocalTwelve,
    TimeFormat::LocalTwentyFour,
    TimeFormat::Utc,
];
const NORTHS: [North; 2] = [North::Magnetic, North::True];
const TEMPERATURES: [TemperatureUnit; 2] = [TemperatureUnit::Celsius, TemperatureUnit::Fahrenheit];
const POSITIONS: [PositionFormat; 2] = [PositionFormat::Minutes, PositionFormat::Seconds];

/// Hours and minutes with a sign.
const OFFSET: Shape = Shape {
    has_sign: true,
    largest: &[1, 9, 5, 9],
};

/// So many clicks on from `is` among `all`, and not beyond the first and the last. Basis of the ends: assumed,
/// as on the page with the timers.
fn moved<T: Copy + PartialEq>(all: &[T], is: T, clicks: i8) -> T {
    let place = all.iter().position(|one| *one == is).unwrap_or_default();
    let last = all.len().saturating_sub(1);
    let to = place.saturating_add_signed(isize::from(clicks)).min(last);
    all.get(to).copied().unwrap_or(is)
}

impl Field {
    /// Whether the cursor can go there while this is set.
    fn is_open(self, setup: &Setup) -> bool {
        match self {
            Self::TimeOffset => setup.time.format != TimeFormat::Utc,
            Self::TimeFormat | Self::Angle | Self::Temperature | Self::Position => true,
        }
    }

    /// The field so many clicks of the large ring further, and not beyond the first and the last.
    pub(super) fn after(self, clicks: i8, setup: &Setup) -> Self {
        let mut at = self;
        for _ in 0..clicks.unsigned_abs() {
            let mut open = FIELDS.into_iter().filter(|field| field.is_open(setup));
            let next = if clicks > 0 {
                open.find(|field| *field > at)
            } else {
                open.take_while(|field| *field < at).last()
            };
            at = next.unwrap_or(at);
        }
        at
    }

    /// This field, or the one before when the cursor cannot stay here.
    pub(super) fn or_before(self, setup: &Setup) -> Self {
        if self.is_open(setup) {
            self
        } else {
            self.after(-1, setup)
        }
    }

    /// Where the cursor goes when this field is confirmed. By itself it goes on from the form of the time to what
    /// that needs: 02177-03b#s1-4-configuring-the-system-time.
    pub(super) fn next(self, setup: &Setup) -> Self {
        match self {
            Self::TimeFormat if Self::TimeOffset.is_open(setup) => Self::TimeOffset,
            _ => self,
        }
    }

    /// Chooses in this field what lies so many clicks further. A number is entered instead.
    pub(super) fn turn(self, setup: &mut Setup, clicks: i8) {
        let Setup { units, time } = setup;
        match self {
            Self::TimeFormat => time.format = moved(&TIMES, time.format, clicks),
            Self::TimeOffset => {}
            Self::Angle => units.north = moved(&NORTHS, units.north, clicks),
            Self::Temperature => {
                units.temperature = moved(&TEMPERATURES, units.temperature, clicks)
            }
            Self::Position => units.position = moved(&POSITIONS, units.position, clicks),
        }
    }

    /// Sets what stands in this field of `chosen`, and nothing else.
    pub(super) const fn put(self, chosen: &Setup, to: &mut Setup) {
        let Setup {
            units:
                Units {
                    north,
                    temperature,
                    position,
                },
            time: TimeSetting { format, offset_min },
        } = *chosen;
        match self {
            Self::TimeFormat => to.time.format = format,
            Self::TimeOffset => to.time.offset_min = offset_min,
            Self::Angle => to.units.north = north,
            Self::Temperature => to.units.temperature = temperature,
            Self::Position => to.units.position = position,
        }
    }

    /// What is entered here begins with this. None: one chooses here.
    pub(super) fn entry(self, setup: &Setup) -> Option<Entry> {
        match self {
            Self::TimeOffset => {
                let minutes = i32::from(setup.time.offset_min);
                let figures = (minutes / 60).saturating_mul(100);
                let figures = figures.saturating_add(minutes % 60);
                Some(Entry::of(Some(figures), OFFSET))
            }
            Self::TimeFormat | Self::Angle | Self::Temperature | Self::Position => None,
        }
    }

    /// Sets the number that was entered here. False: it cannot be, and nothing has changed.
    pub(super) fn accept(self, number: i32, setup: &mut Setup) -> bool {
        match self {
            Self::TimeOffset => {
                let minutes = (number / 100).saturating_mul(60);
                let minutes = i16::try_from(minutes.saturating_add(number % 100));
                let minutes = minutes.ok().filter(|is| TimeSetting::is_offset(*is));
                setup.time.offset_min = minutes.unwrap_or(setup.time.offset_min);
                minutes.is_some()
            }
            Self::TimeFormat | Self::Angle | Self::Temperature | Self::Position => false,
        }
    }
}
