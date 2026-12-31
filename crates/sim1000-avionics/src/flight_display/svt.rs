// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Synthetic Vision Technology (SVT) preferences, availability gating, and perspective view data.
//!
//! Softkey labels come from `data/softkeys.tsv` (`PFD Opt -> SVS`): `Pathways`, `Terrain`,
//! `HDG LBL`, `APT Sign`, and `Wire`.

use avionics_base::earth::wrap_180;
use serde::{Deserialize, Serialize};

use crate::softkeys::levels::KeyState;

/// Softkey label for pathway boxes along the active course (`SVT-011`, `SVT-024..031`).
pub(crate) const PATHWAYS_KEY: &str = "Pathways";
/// Softkey label for synthetic terrain (`SVT-011`, `SVT-012`).
pub(crate) const TERRAIN_KEY: &str = "Terrain";
/// Softkey label for horizon heading labels (`SVT-011`, `SVT-022`).
pub(crate) const HDG_LBL_KEY: &str = "HDG LBL";
/// Softkey label for airport signs (`SVT-011`, `SVT-016..019`).
pub(crate) const APT_SIGN_KEY: &str = "APT Sign";
/// Softkey label for power-line obstacles (`SVT-011`, `SVT-061`).
pub(crate) const WIRE_KEY: &str = "Wire";

/// Maximum absolute latitude for synthetic terrain alerting (`SVT-009`).
const MAX_LAT_DEG: f64 = 89.0;
/// Feet per nautical mile divided by 60 minutes per hour (`6076.115 / 60`).
const FPM_PER_KT: f64 = 101.268_6;
/// Minimum ground speed for displaying the flight path marker (`SVT-020`).
pub const MIN_FPM_GS_KT: f64 = 30.0;
/// Minimum airport sign appearance range in nautical miles (`SVT-018`).
pub const APT_SIGN_HIDE_NM: f64 = 4.5;
/// Range at which airport signs begin showing their identifier (`SVT-017`).
pub const APT_SIGN_IDENT_NM: f64 = 8.0;
/// Maximum range at which airport signs appear (`SVT-016`).
pub const APT_SIGN_SHOW_NM: f64 = 15.0;

/// Crew-selected SVT feature flags kept across power cycles (`SVT-014`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SvtPrefs {
    /// Whether perspective pathway boxes are enabled.
    pub pathways: bool,
    /// Whether synthetic terrain is enabled (gates `pathways`, `heading_labels`, `airport_signs`).
    pub terrain: bool,
    /// Whether horizon heading ticks and labels are enabled.
    pub heading_labels: bool,
    /// Whether airport signs are enabled.
    pub airport_signs: bool,
    /// Whether power-line obstacles are enabled.
    pub wire: bool,
}

impl SvtPrefs {
    /// Handles an `SVS` softkey press. Returns `true` when the key belongs to SVT.
    ///
    /// Per `SVT-012`, `Pathways`, `HDG LBL`, and `APT Sign` ignore presses while `terrain` is off.
    pub fn press(&mut self, label: &str) -> bool {
        match label {
            TERRAIN_KEY => {
                self.terrain = !self.terrain;
                true
            }
            PATHWAYS_KEY => {
                if self.terrain {
                    self.pathways = !self.pathways;
                }
                true
            }
            HDG_LBL_KEY => {
                if self.terrain {
                    self.heading_labels = !self.heading_labels;
                }
                true
            }
            APT_SIGN_KEY => {
                if self.terrain {
                    self.airport_signs = !self.airport_signs;
                }
                true
            }
            WIRE_KEY => {
                self.wire = !self.wire;
                true
            }
            _ => false,
        }
    }

    /// State of an `SVS` softkey.
    ///
    /// Per `SVT-008`, softkeys remain usable during temporary GPS/attitude loss; per `SVT-012`,
    /// `Pathways`, `HDG LBL`, and `APT Sign` are subdued when `terrain` is off.
    #[must_use]
    pub fn state(self, label: &str) -> Option<KeyState> {
        let on_or_ready = |is_on: bool| {
            if is_on { KeyState::On } else { KeyState::Ready }
        };
        match label {
            TERRAIN_KEY => Some(on_or_ready(self.terrain)),
            WIRE_KEY => Some(on_or_ready(self.wire)),
            PATHWAYS_KEY if self.terrain => Some(on_or_ready(self.pathways)),
            HDG_LBL_KEY if self.terrain => Some(on_or_ready(self.heading_labels)),
            APT_SIGN_KEY if self.terrain => Some(on_or_ready(self.airport_signs)),
            PATHWAYS_KEY | HDG_LBL_KEY | APT_SIGN_KEY => Some(KeyState::Unavailable),
            _ => None,
        }
    }
}

/// Optional zero-allocation airport sign cue projected on the synthetic horizon (`SVT-016..019`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AirportCue {
    /// Four-byte ASCII identifier (space-padded or NUL-terminated).
    pub ident: [u8; 4],
    /// True or magnetic bearing from ownship matching `SvtView::heading_deg`, degrees.
    pub bearing_deg: f64,
    /// Slant/horizontal distance from ownship, nautical miles.
    pub distance_nm: f64,
    /// Field elevation above sea level, feet.
    pub elevation_ft: f64,
}

impl AirportCue {
    /// Whether this airport sign is within the `4.5..=15.0 NM` visibility band (`SVT-016`/`018`).
    #[must_use]
    pub fn is_visible(self) -> bool {
        (APT_SIGN_HIDE_NM..=APT_SIGN_SHOW_NM).contains(&self.distance_nm)
    }

    /// Whether the sign carries its identifier (`4.5..=8.0 NM`, `SVT-017`).
    #[must_use]
    pub fn shows_ident(self) -> bool {
        (APT_SIGN_HIDE_NM..=APT_SIGN_IDENT_NM).contains(&self.distance_nm)
    }
}

/// Inputs used to compute [`SvtView`] from live avionics readings.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SvtInputs {
    /// Crew-selected SVT preferences.
    pub prefs: SvtPrefs,
    /// Valid pitch angle present.
    pub has_pitch: bool,
    /// Valid bank angle present.
    pub has_bank: bool,
    /// Valid heading in degrees, if available.
    pub heading_deg: Option<f64>,
    /// Valid GPS latitude in degrees, if available.
    pub lat_deg: Option<f64>,
    /// Valid GPS longitude in degrees, if available.
    pub lon_deg: Option<f64>,
    /// Valid true heading in degrees, if available.
    pub heading_true_deg: Option<f64>,
    /// Valid track angle in degrees matching `heading_deg`, if available.
    pub track_deg: Option<f64>,
    /// Ground speed in knots, if available.
    pub ground_speed_kt: Option<f64>,
    /// Vertical speed in feet per minute, if available.
    pub vertical_speed_fpm: Option<f64>,
    /// Ownship altitude in feet, if available.
    pub alt_ft: Option<f64>,
    /// Valid GPS geometric MSL altitude in feet, if available (preferred for conformal terrain).
    pub geo_alt_ft: Option<f64>,
    /// Whether the flight display is in reversionary mode (`SVT-003`).
    pub is_reversion: bool,
    /// Whether the active course comes from GPS (magenta) rather than a localizer (green).
    pub active_leg_magenta: bool,
    /// Whether the selected navigation source provides lateral course guidance (`SVT-031`).
    pub has_active_course: bool,
    /// Target altitude for pathway boxes (higher of selected and leg altitude per `SVT-027`).
    pub pathway_target_alt_ft: Option<f64>,
    /// Cross-track error in nautical miles, positive right of course.
    pub cross_track_nm: Option<f64>,
    /// Optional nearest airport sign cue.
    pub airport_cue: Option<AirportCue>,
}

/// Snapshot of synthetic vision state handed to `FlightFace` on [`FlightDisplay`](super::FlightDisplay).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SvtView {
    /// Crew-selected SVT preferences.
    pub prefs: SvtPrefs,
    /// Whether synthetic terrain rendering is active right now (`SVT-008`, `SVT-063`, `SVT-064`).
    pub active: bool,
    /// Valid heading in degrees for horizon heading labels (`SVT-022`).
    pub heading_deg: Option<f64>,
    /// Valid GPS latitude in degrees for conformal host terrain.
    pub lat_deg: Option<f64>,
    /// Valid GPS longitude in degrees for conformal host terrain.
    pub lon_deg: Option<f64>,
    /// Valid true heading in degrees for conformal host terrain.
    pub heading_true_deg: Option<f64>,
    /// Ground speed in knots for flight path marker gating (`SVT-020`).
    pub ground_speed_kt: Option<f64>,
    /// Flight path climb/descent angle, degrees positive up.
    pub flight_path_pitch_deg: f64,
    /// Drift angle relative to heading, degrees positive right.
    pub flight_path_drift_deg: f64,
    /// Whether the display is in reversionary mode (`SVT-003`).
    pub is_reversion: bool,
    /// Whether active pathway boxes are magenta (GPS) vs green (localizer).
    pub active_leg_magenta: bool,
    /// Whether the active navigation source provides course guidance (`SVT-031`).
    pub has_active_course: bool,
    /// Target pathway altitude in feet (`SVT-027`).
    pub pathway_target_alt_ft: Option<f64>,
    /// Cross-track error in nautical miles, positive right of course.
    pub cross_track_nm: Option<f64>,
    /// Ownship altitude in feet.
    pub alt_ft: Option<f64>,
    /// Valid GPS geometric MSL altitude in feet, if available (preferred for conformal terrain).
    pub geo_alt_ft: Option<f64>,
    /// Optional nearest airport sign cue.
    pub airport_cue: Option<AirportCue>,
}

impl SvtView {
    /// Evaluates synthetic vision availability and flight-path geometry from live inputs.
    #[must_use]
    pub fn from_inputs(input: SvtInputs) -> Self {
        let within_lat = input
            .lat_deg
            .is_some_and(|lat| lat.is_finite() && lat.abs() <= MAX_LAT_DEG);
        let active = input.prefs.terrain
            && input.has_pitch
            && input.has_bank
            && input.heading_deg.is_some()
            && within_lat;
        let flight_path_pitch_deg = match (input.ground_speed_kt, input.vertical_speed_fpm) {
            (Some(gs), Some(vs)) if gs > MIN_FPM_GS_KT && gs.is_finite() && vs.is_finite() => {
                libm::atan(vs / (gs * FPM_PER_KT)).to_degrees()
            }
            _ => 0.0,
        };
        let flight_path_drift_deg = match (input.track_deg, input.heading_deg) {
            (Some(trk), Some(hdg)) if trk.is_finite() && hdg.is_finite() => wrap_180(trk - hdg),
            _ => 0.0,
        };
        Self {
            prefs: input.prefs,
            active,
            heading_deg: input.heading_deg,
            lat_deg: input.lat_deg,
            lon_deg: input.lon_deg,
            heading_true_deg: input.heading_true_deg,
            ground_speed_kt: input.ground_speed_kt,
            flight_path_pitch_deg,
            flight_path_drift_deg,
            is_reversion: input.is_reversion,
            active_leg_magenta: input.active_leg_magenta,
            has_active_course: input.has_active_course,
            pathway_target_alt_ft: input.pathway_target_alt_ft,
            cross_track_nm: input.cross_track_nm,
            alt_ft: input.alt_ft,
            geo_alt_ft: input.geo_alt_ft,
            airport_cue: input.airport_cue,
        }
    }

    /// Whether the green flight path marker should be drawn (`SVT-020`, `SVT-021`).
    #[must_use]
    pub fn shows_flight_path_marker(self) -> bool {
        self.active
            && self
                .ground_speed_kt
                .is_some_and(|gs| gs.is_finite() && gs > MIN_FPM_GS_KT)
    }

    /// Whether pathway boxes should be drawn (`SVT-012`, `SVT-031`).
    #[must_use]
    pub const fn shows_pathways(self) -> bool {
        self.active && self.prefs.pathways && self.has_active_course
    }

    /// Whether horizon heading ticks and labels should be drawn (`SVT-012`, `SVT-022`).
    #[must_use]
    pub const fn shows_heading_labels(self) -> bool {
        self.active && self.prefs.heading_labels && self.heading_deg.is_some()
    }

    /// Whether the airport sign cue should be drawn (`SVT-012`, `SVT-016..018`).
    #[must_use]
    pub fn shows_airport_sign(self) -> bool {
        self.active
            && self.prefs.airport_signs
            && self.airport_cue.is_some_and(AirportCue::is_visible)
    }
}

#[cfg(test)]
mod tests;
