// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a crew that has to land soon wants to know first of an airport.

use core::ops::ControlFlow;

use avionics_base::navdata::{
    Airport, AirportFrequency, ApproachGuidance, FrequencyUse, NavDb, ProcedureKind,
};

use crate::tuning::Kind;
use crate::waypoint_page::{Service, service_name};

/// The services on which a crew talks to an airport, the first of them first. Basis: derived from
/// 02177-03b#fig-4-4 and #fig-5-27, where an airport with a tower has that and the others one of the rest; the
/// order of the rest is assumed.
const SERVICES: [&str; 4] = ["Tower", "CTAF", "Multicom", "Unicom"];

/// How an airport can be approached, the best way first. Basis of the order: assumed, by how low a crew comes
/// down with each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Approach {
    /// With a localizer and a glideslope.
    Instrument,
    /// With satellites.
    Satellites,
    /// With a localizer.
    Localizer,
    /// With a VOR.
    Range,
    /// With a beacon.
    Beacon,
    /// By sight alone.
    Sight,
}

impl Approach {
    /// Its short name. Basis: 02177-03b#s5-3-airports has the first two and the last; the others are derived
    /// from the names of the approaches.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Instrument => "ILS",
            Self::Satellites => "RNA",
            Self::Localizer => "LOC",
            Self::Range => "VOR",
            Self::Beacon => "NDB",
            Self::Sight => "VFR",
        }
    }

    const fn with(guidance: ApproachGuidance) -> Self {
        match guidance {
            ApproachGuidance::Ils => Self::Instrument,
            ApproachGuidance::Lnav
            | ApproachGuidance::LnavPlusV
            | ApproachGuidance::LnavVnav
            | ApproachGuidance::Lp
            | ApproachGuidance::LpPlusV
            | ApproachGuidance::Lpv => Self::Satellites,
            ApproachGuidance::Localizer => Self::Localizer,
            ApproachGuidance::Vor => Self::Range,
            ApproachGuidance::Ndb => Self::Beacon,
            ApproachGuidance::Visual => Self::Sight,
        }
    }

    /// The best one to the airport `ident`. None: the database does not say.
    fn best(ident: &str, database: &dyn NavDb) -> Option<Self> {
        let mut best = Self::Sight;
        let searched = database.procedures(ident, usize::MAX, &mut |procedure| {
            if procedure.kind == ProcedureKind::Approach {
                best = best.min(Self::with(procedure.guidance));
            }
            ControlFlow::Continue(())
        });
        // One that cannot be read, or that the database does not have, may be an approach with instruments.
        let is_whole = searched.is_ok_and(|found| found.left_out == 0 && found.covered);
        (is_whole || best != Self::Sight).then_some(best)
    }
}

/// A frequency on which a crew talks to an airport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Talk {
    /// Who is there.
    pub service: Service,
    /// The frequency, kilohertz.
    pub khz: u32,
}

/// What a list has of an airport beside the way to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    /// Where a crew talks to it.
    pub talk: Option<Talk>,
    /// Its longest runway, in feet.
    pub longest_ft: Option<f64>,
    /// The best way to approach it. None: the database does not say.
    pub approach: Option<Approach>,
}

impl Landing {
    pub(super) fn at(airport: &Airport<'_>, database: &dyn NavDb) -> Self {
        let longest = airport.runways.first().map(|runway| runway.length_ft);
        Self {
            talk: talk(airport.frequencies),
            longest_ft: longest.or(airport.point.longest_runway_ft),
            approach: Approach::best(&airport.point.ident, database),
        }
    }
}

fn talk(frequencies: &[AirportFrequency<'_>]) -> Option<Talk> {
    let is_called = |frequency: &AirportFrequency<'_>, name: &str| {
        let begins = frequency.service.get(..name.len());
        begins.is_some_and(|begins| begins.eq_ignore_ascii_case(name))
    };
    // The radios of the panel cannot be tuned to every frequency, as to those that the armed forces have besides.
    let mut can_talk = frequencies.iter().filter(|frequency| {
        frequency.usable == FrequencyUse::TalkAndListen
            && Kind::of(frequency.khz) == Some(Kind::Com)
    });
    let known = SERVICES.iter().find_map(|name| {
        can_talk
            .clone()
            .find(|frequency| is_called(frequency, name))
    });
    let one = known.or_else(|| can_talk.next())?;
    Some(Talk {
        service: service_name(one.service),
        khz: one.khz,
    })
}
