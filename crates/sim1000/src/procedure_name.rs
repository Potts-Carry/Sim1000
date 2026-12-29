// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The names of procedures, as 02177-03b#fig-5-72 to #fig-5-75 write them.

use avionics_base::navdata::{ApproachGuidance, ProcedureKind};
use sim_glass::{Align, Canvas, Point, Text};
use sim1000_avionics::procedures::LoadedProcedure;

/// A name in letters of two sizes: those before the small ones, these, and those behind them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name([String; 3]);

/// A procedure with its airport. A departure and an arrival have their parts in the order in which they are
/// flown. That a departure for every runway says so as an arrival does is assumed.
pub(crate) fn whole(procedure: &LoadedProcedure) -> Name {
    let airport = procedure.airport.as_str();
    let title = procedure.title.as_str();
    let transition = procedure.transition.as_ref().map(|name| name.as_str());
    let runway = runway(procedure.runway.as_ref().map(|runway| runway.as_str()));
    let parts = match procedure.kind {
        ProcedureKind::Departure => [Some(runway.as_str()), Some(title), transition],
        ProcedureKind::Arrival => [transition, Some(title), Some(runway.as_str())],
        ProcedureKind::Approach => {
            return approach(&format!("{airport}-"), title, procedure.guidance);
        }
    };
    let parts: Vec<&str> = parts.into_iter().flatten().collect();
    Name([
        format!("{airport}-{}", parts.join(".")),
        String::new(),
        String::new(),
    ])
}

/// A procedure as the line above its points names it: 02177-03b#fig-5-69, #fig-5-71 and #fig-5-75. An arrival for every
/// runway does not say so there. The original has a longer dash, which the letters here do not have.
pub(crate) fn heading(procedure: &LoadedProcedure) -> Name {
    let Name([mut before, middle, behind]) = whole(procedure);
    match procedure.kind {
        ProcedureKind::Departure => before.insert_str(0, "Departure - "),
        ProcedureKind::Arrival => {
            before.insert_str(0, "Arrival - ");
            if procedure.runway.is_none() {
                let long = before.strip_suffix(".ALL").map_or(before.len(), str::len);
                before.truncate(long);
            }
        }
        ProcedureKind::Approach => {}
    }
    Name([before, middle, behind])
}

/// A name of which all letters have one size.
pub(crate) fn plain(name: &str) -> Name {
    Name([name.to_owned(), String::new(), String::new()])
}

/// A name in its three parts, of which the second one has small letters.
pub(crate) const fn in_parts(parts: [String; 3]) -> Name {
    Name(parts)
}

/// The runway of a departure or of an arrival. None: it is for every one.
pub(crate) fn runway(ident: Option<&str>) -> String {
    ident.map_or_else(
        || "ALL".to_owned(),
        |ident| format!("RW{}", ident.trim_start_matches("RW")),
    )
}

/// An approach behind the words `before` it. One by satellites has small letters behind the aid after which it is
/// called, and at its end how it guides.
pub(crate) fn approach(before: &str, title: &str, guidance: ApproachGuidance) -> Name {
    let Some(level) = level(guidance) else {
        return Name([format!("{before}{title}"), String::new(), String::new()]);
    };
    let (aid, behind) = title.split_at(title.find(' ').unwrap_or(title.len()));
    let behind = behind.trim_start_matches(" (GPS)");
    Name([
        format!("{before}{aid}"),
        "GPS".to_owned(),
        format!("{behind} {level}"),
    ])
}

/// How satellites guide on it, as 02177-03b#fig-5-72 writes it.
const fn level(guidance: ApproachGuidance) -> Option<&'static str> {
    Some(match guidance {
        ApproachGuidance::Lnav => "LNAV",
        ApproachGuidance::LnavPlusV => "LNAV+V",
        ApproachGuidance::LnavVnav => "LNAV/VNAV",
        ApproachGuidance::Lp => "LP",
        ApproachGuidance::LpPlusV => "LP+V",
        ApproachGuidance::Lpv => "LPV",
        ApproachGuidance::Ils
        | ApproachGuidance::Localizer
        | ApproachGuidance::Vor
        | ApproachGuidance::Ndb
        | ApproachGuidance::Visual => return None,
    })
}

impl Name {
    /// In letters of one size.
    pub(crate) fn in_one_size(&self) -> String {
        let [before, middle, behind] = &self.0;
        let space = if middle.is_empty() { "" } else { " " };
        format!("{before}{space}{middle}{behind}")
    }

    /// Without the sizes of its letters.
    #[cfg(test)]
    pub(crate) fn words(&self) -> String {
        self.0.concat()
    }

    /// How wide it is in these `letters` and the `small` ones.
    pub(crate) fn width(&self, canvas: &mut Canvas<'_>, letters: Text, small: Text) -> f32 {
        let runs = self.runs(letters, small);
        runs.iter()
            .map(|(style, word)| canvas.width(*style, word))
            .sum()
    }

    /// Draws it from `at` to the right, and smaller where it is wider than its `room`.
    pub(crate) fn draw(
        &self,
        canvas: &mut Canvas<'_>,
        at: Point,
        (letters, small): (Text, Text),
        room: f32,
    ) {
        let natural = self.width(canvas, letters, small);
        let part = if natural > room { room / natural } else { 1.0 };
        let [letters, small] = [letters, small].map(|text| text.sized(text.size * part));
        canvas.runs(at, Align::Left, &self.runs(letters, small));
    }

    fn runs(&self, letters: Text, small: Text) -> [(Text, &str); 3] {
        let [before, middle, behind] = &self.0;
        [(letters, before), (small, middle), (letters, behind)]
    }
}

#[cfg(test)]
mod tests;
