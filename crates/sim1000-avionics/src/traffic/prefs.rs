// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Operating mode, display filters, persistent preferences, and compact status badges for traffic.

use avionics_traffic::{AltitudeMode, ReceiverState, Threat, TrafficService};
use serde::{Deserialize, Serialize};

/// Operating mode selected by the crew on the traffic page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TrafficMode {
    /// Actively tracks and evaluates targets.
    #[default]
    Operating,
    /// Standby: no advisories or targets displayed.
    Standby,
    /// Self-test in progress.
    Test,
}

impl TrafficMode {
    /// Status banner label for the traffic display.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Operating => "OPERATING",
            Self::Standby => "STANDBY",
            Self::Test => "TEST",
        }
    }
}

/// Motion vector mode shown from traffic symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VectorMode {
    /// Motion vectors hidden.
    #[default]
    Off,
    /// Ground-referenced velocity vectors.
    Absolute,
    /// Velocity vectors relative to ownship.
    Relative,
}

impl VectorMode {
    /// All motion vector modes in menu order.
    pub const ALL: [Self; 3] = [Self::Off, Self::Absolute, Self::Relative];

    /// Next mode when cycling with the softkey.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Absolute,
            Self::Absolute => Self::Relative,
            Self::Relative => Self::Off,
        }
    }

    /// Short label for the softkey and status box.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Absolute => "ABS",
            Self::Relative => "REL",
        }
    }
}

/// Threat filter applied to map overlays (`TFC-134` through `TFC-136`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TrafficFilter {
    /// Show all eligible traffic.
    #[default]
    All,
    /// Show only traffic advisories and proximate traffic.
    TaPa,
    /// Show only traffic advisories.
    TaOnly,
}

impl TrafficFilter {
    /// All traffic filter modes in menu order (`TFC-134..136`).
    pub const ALL: [Self; 3] = [Self::All, Self::TaPa, Self::TaOnly];

    /// Whether a track with `threat` passes this filter.
    #[must_use]
    pub const fn allows(self, threat: Threat) -> bool {
        match self {
            Self::All => true,
            Self::TaPa => matches!(threat, Threat::Alert | Threat::Near),
            Self::TaOnly => matches!(threat, Threat::Alert),
        }
    }

    /// Next filter mode when cycling.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::All => Self::TaPa,
            Self::TaPa => Self::TaOnly,
            Self::TaOnly => Self::All,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All Traffic",
            Self::TaPa => "TA/PA",
            Self::TaOnly => "TA Only",
        }
    }
}

/// Persistent crew settings for traffic display and overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrafficPrefs {
    /// Whether traffic overlay is enabled on navigation maps.
    pub overlay_on: bool,
    /// Altitude band for non-threatening traffic.
    pub altitude: AltitudeMode,
    /// Motion vector mode.
    pub vectors: VectorMode,
    /// Threat filter for map overlays.
    pub filter: TrafficFilter,
}

impl Default for TrafficPrefs {
    fn default() -> Self {
        Self {
            overlay_on: false,
            altitude: AltitudeMode::Normal,
            vectors: VectorMode::Off,
            filter: TrafficFilter::All,
        }
    }
}

/// All altitude display bands in menu order.
pub const ALTITUDE_MODES: [AltitudeMode; 4] = [
    AltitudeMode::Normal,
    AltitudeMode::Above,
    AltitudeMode::Below,
    AltitudeMode::Unrestricted,
];

/// Short label for an [`AltitudeMode`] shown under the map traffic icon (`TFC-132`).
#[must_use]
pub const fn altitude_label(mode: AltitudeMode) -> &'static str {
    match mode {
        AltitudeMode::Normal => "NORMAL",
        AltitudeMode::Above => "ABOVE",
        AltitudeMode::Below => "BELOW",
        AltitudeMode::Unrestricted => "UNRES",
    }
}

/// Compact softkey label for an [`AltitudeMode`].
#[must_use]
pub const fn altitude_short(mode: AltitudeMode) -> &'static str {
    match mode {
        AltitudeMode::Normal => "NRM",
        AltitudeMode::Above => "ABV",
        AltitudeMode::Below => "BLW",
        AltitudeMode::Unrestricted => "UNR",
    }
}

/// Next [`AltitudeMode`] when cycling with the `ALT Mode` softkey.
#[must_use]
pub const fn next_altitude_mode(mode: AltitudeMode) -> AltitudeMode {
    match mode {
        AltitudeMode::Normal => AltitudeMode::Above,
        AltitudeMode::Above => AltitudeMode::Below,
        AltitudeMode::Below => AltitudeMode::Unrestricted,
        AltitudeMode::Unrestricted => AltitudeMode::Normal,
    }
}

/// Compact, `Copy` status badge carried on each [`Map`](crate::map::Map) showing traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrafficBadge {
    /// Selected operating mode.
    pub mode: TrafficMode,
    /// Receiver health.
    pub receiver: ReceiverState,
    /// Current traffic service level.
    pub service: TrafficService,
    /// Selected altitude band.
    pub altitude: AltitudeMode,
    /// Selected motion vector mode.
    pub vectors: VectorMode,
    /// Active overlay filter.
    pub filter: TrafficFilter,
    /// Whether at least one active traffic advisory exists.
    pub has_alert: bool,
    /// Whether the active advisory is muted.
    pub is_silenced: bool,
    /// Whether ownship is on the ground.
    pub is_own_ground: bool,
}

impl TrafficBadge {
    /// Whether the map should announce an unmuted `TRAFFIC` alert banner.
    #[must_use]
    pub const fn shows_alert(self) -> bool {
        self.has_alert && !self.is_silenced
    }

    /// Status headline shown inside the traffic page status box.
    #[must_use]
    pub const fn status_label(self) -> &'static str {
        match self.mode {
            TrafficMode::Test => return TrafficMode::Test.label(),
            TrafficMode::Standby => return TrafficMode::Standby.label(),
            TrafficMode::Operating => {}
        }
        match self.receiver {
            ReceiverState::Failed => "TRAFFIC FAIL",
            ReceiverState::Standby => "STANDBY",
            ReceiverState::Unavailable => "NO DATA",
            ReceiverState::Operating => "OPERATING",
        }
    }

    /// Short service label shown on the traffic page.
    #[must_use]
    pub const fn service_label(self) -> &'static str {
        match self.service {
            TrafficService::None => "NONE",
            TrafficService::AirToAir => "AIR-TO-AIR",
            TrafficService::Full => "ADS-B",
        }
    }
}
