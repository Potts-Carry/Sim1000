// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How far the scales of the engine gauges run, and their coloured bands.
//!
//! The values belong to an aircraft and not to this deck, so they stand in a table. A part of a scale
//! may be without a band. [`read`] refuses bands that leave their scale or cover each other.

use avionics_scales::table::{TableError, entries};

/// The table of the 172S.
pub const OF_172S: &str = include_str!("../data/gauges-172s.tsv");

/// What is measured, in the unit in which it is shown. A table has the gauges in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Gauge {
    /// Turns of the propeller in a minute.
    Rpm,
    /// Gallons in an hour.
    FuelFlow,
    /// Pounds on a square inch.
    OilPressure,
    /// Degrees Fahrenheit.
    OilTemperature,
    /// Degrees Fahrenheit of the hottest cylinder.
    Exhaust,
    /// Gallons in one tank.
    FuelQuantity,
    /// Inches of mercury.
    Vacuum,
}

impl Gauge {
    fn read(name: &str, unit: &str) -> Option<Self> {
        match (name, unit) {
            ("rpm", "rpm") => Some(Self::Rpm),
            ("fuel flow", "gal/h") => Some(Self::FuelFlow),
            ("oil pressure", "psi") => Some(Self::OilPressure),
            ("oil temperature", "degF") => Some(Self::OilTemperature),
            ("exhaust temperature", "degF") => Some(Self::Exhaust),
            ("fuel quantity", "gal") => Some(Self::FuelQuantity),
            ("vacuum", "inHg") => Some(Self::Vacuum),
            _ => None,
        }
    }
}

/// What a line describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The whole scale. It comes first.
    Scale,
    /// Drawn white: neither normal nor yet a caution.
    White,
    /// Normal.
    Green,
    /// Caution.
    Amber,
    /// Warning.
    Red,
}

impl Part {
    fn read(word: &str) -> Option<Self> {
        match word {
            "scale" => Some(Self::Scale),
            "white" => Some(Self::White),
            "green" => Some(Self::Green),
            "amber" => Some(Self::Amber),
            "red" => Some(Self::Red),
            _ => None,
        }
    }
}

/// A scale or one of its bands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span<'a> {
    /// The requirement that states it.
    pub row: &'a str,
    /// Whose it is.
    pub gauge: Gauge,
    /// What it is.
    pub part: Part,
    /// Its low end.
    pub from: f32,
    /// Its high end, above the low one.
    pub to: f32,
}

/// Why a table of gauges cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GaugesError {
    /// It is no table of gauges.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A gauge that does not exist, or one in another unit than ours.
    #[error("line {line}: there is no such gauge in this unit")]
    NoGauge {
        /// Where.
        line: usize,
    },
    /// Neither the scale nor a colour.
    #[error("line {line}: there is no such part of a gauge")]
    NoPart {
        /// Where.
        line: usize,
    },
    /// Not two finite numbers of which the second is larger.
    #[error("line {line}: these are not the ends of a span")]
    NoSpan {
        /// Where.
        line: usize,
    },
    /// A band before the scale of its gauge, a second scale, or a gauge behind a later one.
    #[error("line {line}: a gauge begins with its scale, once, in the order of the gauges")]
    OutOfOrder {
        /// Where.
        line: usize,
    },
    /// A band that leaves the scale or covers a part of the one below it.
    #[error("line {line}: the band leaves its scale or covers another band")]
    OutOfScale {
        /// Where.
        line: usize,
    },
}

/// The spans of a table, gauge after gauge. Each is checked against those before it when it is
/// reached.
pub fn read(
    text: &str,
) -> Result<impl Iterator<Item = Result<Span<'_>, GaugesError>>, GaugesError> {
    let columns = ["row", "gauge", "unit", "part", "from", "to"];
    let mut free: Option<(Gauge, f32, f32)> = None;
    Ok(entries(text, columns)?.map(move |entry| {
        let entry = entry?;
        let line = entry.line;
        let [row, gauge, unit, part, from, to] = entry.cells;
        let gauge = Gauge::read(gauge, unit).ok_or(GaugesError::NoGauge { line })?;
        let part = Part::read(part).ok_or(GaugesError::NoPart { line })?;
        let number = |cell: &str| cell.parse::<f32>().ok().filter(|value| value.is_finite());
        let (from, to) = number(from)
            .zip(number(to))
            .filter(|(from, to)| from < to)
            .ok_or(GaugesError::NoSpan { line })?;
        let left = match (part, free) {
            (Part::Scale, None) => (gauge, from, to),
            (Part::Scale, Some((last, _, _))) if last < gauge => (gauge, from, to),
            (Part::Scale, Some(_)) | (_, None) => return Err(GaugesError::OutOfOrder { line }),
            (_, Some((of, _, _))) if of != gauge => return Err(GaugesError::OutOfOrder { line }),
            (_, Some((_, low, high))) if low <= from && to <= high => (gauge, to, high),
            _ => return Err(GaugesError::OutOfScale { line }),
        };
        free = Some(left);
        Ok(Span {
            row,
            gauge,
            part,
            from,
            to,
        })
    }))
}

/// The band of caution or warning in which a value lies, both ends of the band among it. Beyond the
/// scale it is what it is at its end, where the pointer stands.
pub(crate) fn band(gauge: Gauge, at: f32) -> Result<Option<Part>, GaugesError> {
    let mut at = at;
    for span in read(OF_172S)? {
        let span = span?;
        if span.gauge != gauge {
            continue;
        }
        match span.part {
            Part::Scale => at = at.clamp(span.from, span.to),
            part @ (Part::Amber | Part::Red) if (span.from..=span.to).contains(&at) => {
                return Ok(Some(part));
            }
            _ => {}
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
