// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the voice says. The table has all its sayings; [`Saying`] has those that the deck gives.

use avionics_scales::table::{TableError, entries};

/// One saying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voice<'a> {
    /// The requirement that states it.
    pub row: &'a str,
    /// The words.
    pub words: &'a str,
    /// The option without which it is never said.
    pub needs: Option<&'a str>,
}

/// A saying that the deck gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Saying {
    /// The aircraft has come down to the minimum altitude.
    Minimums,
    /// The descent along the flight plan begins within a minute.
    VerticalTrack,
    /// The aircraft is too slow for the autopilot, or is about to be.
    Airspeed,
    /// The autopilot levels the aircraft of its own accord.
    EngagingAutopilot,
    /// Traffic advisory or full traffic service became available.
    Traffic,
    /// Traffic service was lost.
    TrafficNotAvailable,
    /// Caution alert for terrain ahead.
    CautionTerrain,
    /// Warning alert for terrain ahead.
    TerrainPullUp,
    /// Caution alert for an obstacle ahead.
    CautionObstacle,
    /// Warning alert for an obstacle ahead.
    ObstaclePullUp,
    /// Caution alert for excessive descent rate.
    CautionSinkRate,
    /// Urgent pull-up warning.
    PullUp,
}

impl Saying {
    /// The words, as the table has them.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Minimums => "Minimums, minimums",
            Self::VerticalTrack => "Vertical track",
            Self::Airspeed => "Airspeed",
            Self::EngagingAutopilot => "Engaging Autopilot",
            Self::Traffic => "Traffic",
            Self::TrafficNotAvailable => "Traffic Not Available",
            Self::CautionTerrain => "Caution, Terrain",
            Self::TerrainPullUp => "Terrain, Pull Up",
            Self::CautionObstacle => "Caution, Obstacle",
            Self::ObstaclePullUp => "Obstacle, Pull Up",
            Self::CautionSinkRate => "Caution, Sink Rate",
            Self::PullUp => "Pull Up",
        }
    }
}

/// Every saying of the table, in its order.
pub fn voices() -> Result<impl Iterator<Item = Result<Voice<'static>, TableError>>, TableError> {
    let lines = entries(
        include_str!("../data/voices.tsv"),
        ["row", "words", "needs"],
    )?;
    Ok(lines.map(|entry| {
        let [row, words, needs] = entry?.cells;
        let needs = (needs != "-").then_some(needs);
        Ok(Voice { row, words, needs })
    }))
}
