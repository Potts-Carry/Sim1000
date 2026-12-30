// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Terrain overlay modes, alert settings, and compact status badges.

use avionics_terrain::{
    AlertLevel, CautionElevation, HazardAlert, LookAhead, Sensitivity, TerrainSetup,
};
use serde::{Deserialize, Serialize};

/// Map terrain shading mode selected by the `TER` softkey (`TER-038`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TerrainOverlayMode {
    /// No terrain shading overlay.
    #[default]
    Off,
    /// Topographic colour scale.
    Topo,
    /// Relative terrain clearance shading (`REL`).
    Relative,
}

impl TerrainOverlayMode {
    /// Next mode when cycling with the `TER` softkey.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Topo,
            Self::Topo => Self::Relative,
            Self::Relative => Self::Off,
        }
    }

    /// Short label displayed in cyan on the `TER` softkey.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Topo => "Topo",
            Self::Relative => "REL",
        }
    }
}

/// Persistent crew settings for terrain overlay and alerting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TerrainPrefs {
    /// Selected overlay mode on navigation maps.
    pub overlay: TerrainOverlayMode,
    /// Whether forward-looking alerting is inhibited by the crew.
    pub inhibited: bool,
    /// Vertical clearance threshold for cautions.
    pub caution: CautionElevation,
    /// Look-ahead time horizon.
    pub look_ahead: LookAhead,
    /// Forward-looking terrain sensitivity.
    pub ground: Sensitivity,
    /// Forward-looking obstacle sensitivity.
    pub obstacles: Sensitivity,
    /// Excessive descent-rate sensitivity.
    pub descent_rate: Sensitivity,
}

impl Default for TerrainPrefs {
    fn default() -> Self {
        Self {
            overlay: TerrainOverlayMode::Off,
            inhibited: false,
            caution: CautionElevation::default(),
            look_ahead: LookAhead::default(),
            ground: Sensitivity::High,
            obstacles: Sensitivity::High,
            descent_rate: Sensitivity::High,
        }
    }
}

impl TerrainPrefs {
    /// Converts these preferences into an [`avionics_terrain::TerrainSetup`].
    #[must_use]
    pub const fn setup(self) -> TerrainSetup {
        TerrainSetup {
            alerts: !self.inhibited,
            caution: self.caution,
            look_ahead: self.look_ahead,
            ground: self.ground,
            obstacles: self.obstacles,
            descent_rate: self.descent_rate,
            profile: true,
        }
    }
}

/// Compact `Copy` status snapshot carried on each [`Map`](crate::map::Map) showing terrain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainBadge {
    /// Selected overlay mode.
    pub overlay: TerrainOverlayMode,
    /// Standing hazard alert, if any.
    pub alert: Option<HazardAlert>,
    /// Whether the standing alert is silenced.
    pub is_silenced: bool,
    /// Whether terrain alerting is inhibited by the crew.
    pub is_inhibited: bool,
    /// Whether the last scan crossed uncharted terrain.
    pub uncharted: bool,
    /// Whether the terrain self-test is running.
    pub testing: bool,
    /// Whether ownship is on the ground (controls legend bands per `TER-014`/`TER-015`).
    pub on_ground: bool,
    /// Resident ground elevation directly beneath ownship in feet, when known.
    pub ground_ft: Option<i32>,
    /// Clearance above resident ground elevation in feet (`GPS alt - ground`), when known.
    pub clearance_ft: Option<i32>,
    /// Whether the terrain database provided elevation data at ownship position.
    pub has_data: bool,
}

impl TerrainBadge {
    /// Whether an unmuted warning or caution plate should be announced.
    #[must_use]
    pub fn shows_alert(self) -> bool {
        self.alert.is_some() && !self.is_silenced
    }

    /// Annunciation headline (`PULL UP`, `TERRAIN`, or `OBSTACLE`).
    #[must_use]
    pub fn alert_label(self) -> Option<&'static str> {
        let alert = self.alert?;
        if alert.level == AlertLevel::Warning {
            return Some("PULL UP");
        }
        Some(alert.word())
    }

    /// Status plate text (`TER TEST` or `TER INH`, `TER-158`).
    #[must_use]
    pub const fn status_plate(self) -> Option<&'static str> {
        if self.testing {
            Some("TER TEST")
        } else if self.is_inhibited {
            Some("TER INH")
        } else {
            None
        }
    }
}
