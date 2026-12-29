// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The words for what there is to know of an airport, alike on both displays. Where the database does not say it
//! there is a line.

use avionics_base::navdata::FuelKind;
use sim1000_avionics::waypoint_page::{AirportFacts, Kind};

/// Who may land there.
pub(crate) const fn kind(facts: &AirportFacts) -> &'static str {
    match facts.kind {
        Some(Kind::Public) => "Public",
        Some(Kind::Military) => "Military",
        Some(Kind::Private) => "Private",
        Some(Kind::Heliport) => "Heliport",
        None => "_______",
    }
}

/// The kinds of fuel. Of one that is sold without saying which there is the word alone, which is assumed, as is
/// what stands where there is none.
pub(crate) fn fuels(facts: &AirportFacts) -> [&'static str; 3] {
    if facts.fuels.iter().all(Option::is_none) {
        let word = match facts.has_fuel {
            Some(true) => "FUEL",
            Some(false) => "NO FUEL",
            None => "_____",
        };
        return [word, "", ""];
    }
    facts.fuels.map(|kind| match kind {
        Some(FuelKind::Avgas) => "AVGAS",
        Some(FuelKind::Jet) => "JET",
        Some(FuelKind::Mogas) => "MOGAS",
        None => "",
    })
}

/// A frequency in megahertz with all its figures.
pub(crate) fn megahertz(khz: u32) -> String {
    format!("{}.{:03}", khz / 1_000, khz % 1_000)
}
