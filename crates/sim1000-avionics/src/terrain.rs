// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Terrain, obstacle, and excessive descent-rate alerting built on [`avionics_terrain`].
//!
//! Runs with zero allocation, enforces GPS altitude clearance per `TER-008`, gates broken ADC/GPS
//! sensors, and exposes softkey controls for `Map - Terrain-SVS` and the `TER` overlay toggle.

mod grid;
mod prefs;

use core::time::Duration;

use avionics_base::navdata::NavDb;
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;
pub use avionics_terrain::{
    AlertLevel, Call, CautionElevation, HazardAlert, HazardKind, LookAhead, Ownship, Sensitivity,
    StepOutcome, TerrainSetup, TerrainState,
};
pub use grid::{TERRAIN_NO_DATA, TERRAIN_SIDE, TERRAIN_STEP_NM, TerrainGrid};
pub use prefs::{TerrainBadge, TerrainOverlayMode, TerrainPrefs};

use crate::engine_strip::Counted;
use crate::unit::{has_broken, told};
use crate::voices::Saying;

/// Softkey label cycling `Off` / `Topo` / `REL` terrain overlay (`TER-038`).
pub const TER_KEY: &str = "TER";
/// Softkey label toggling terrain alert inhibition on `Map - Terrain-SVS`.
pub const INHIBIT_KEY: &str = "Inhibit";
/// Softkey label starting the terrain self-test.
pub const TEST_KEY: &str = "Test";
/// Softkey label silencing an active terrain alert voice.
pub const MUTE_KEY: &str = "Mute";

/// Duration of a manual terrain self-test cycle.
pub const TEST_DURATION: Duration = Duration::from_secs(8);

/// Deck-owned terrain warning state and controls.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TerrainSystem {
    state: TerrainState,
    last_step: Option<Time>,
    test_started: Option<Time>,
    pending_call: Option<Call>,
    on_ground: bool,
    ground_ft: Option<i32>,
    clearance_ft: Option<i32>,
    has_data: bool,
}

impl TerrainSystem {
    /// Idle terrain warning system as a constant so it can be written directly in place.
    pub(crate) const NONE: Self = Self::new();

    /// Creates an idle terrain warning system.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: TerrainState::new(),
            last_step: None,
            test_started: None,
            pending_call: None,
            on_ground: false,
            ground_ft: None,
            clearance_ft: None,
            has_data: false,
        }
    }

    /// Standing hazard alert, if any.
    #[must_use]
    pub const fn alert(&self) -> Option<HazardAlert> {
        self.state.alert()
    }

    /// Whether a terrain alert is currently active and unmuted.
    #[must_use]
    pub fn is_telling_alert(&self) -> bool {
        self.state.alert().is_some() && !self.state.is_silenced()
    }

    /// Whether the self-test is currently running.
    #[must_use]
    pub const fn is_testing(&self) -> bool {
        self.test_started.is_some()
    }

    /// Pending aural call raised on the most recent step.
    #[must_use]
    pub const fn pending_call(&self) -> Option<Call> {
        self.pending_call
    }

    /// Maps the pending terrain [`Call`] to a voice [`Saying`], if any.
    #[must_use]
    pub const fn pending_saying(&self) -> Option<Saying> {
        match self.pending_call {
            Some(Call::CautionTerrain | Call::CautionTerrainAhead) => Some(Saying::CautionTerrain),
            Some(Call::TerrainPullUp | Call::TerrainTwicePullUp) => Some(Saying::TerrainPullUp),
            Some(Call::CautionObstacle | Call::CautionObstacleAhead) => {
                Some(Saying::CautionObstacle)
            }
            Some(Call::ObstaclePullUp | Call::ObstacleTwicePullUp) => Some(Saying::ObstaclePullUp),
            Some(Call::CautionSinkRate) => Some(Saying::CautionSinkRate),
            Some(Call::SinkRatePullUp | Call::PullUp) => Some(Saying::PullUp),
            None => None,
        }
    }

    /// Resets flight-scoped alerting state (used on new flight and power loss).
    pub fn new_flight(&mut self) {
        *self = Self::new();
    }

    /// Clears timers after a backward clock jump.
    pub const fn hear_clock_set(&mut self) {
        self.last_step = None;
        self.test_started = None;
    }

    /// Handles a softkey press on `Map - Terrain-SVS` or `TER`. Returns `true` when consumed.
    pub fn press(&mut self, label: &str, now: Time, prefs: &mut TerrainPrefs) -> bool {
        match label {
            TER_KEY => prefs.overlay = prefs.overlay.next(),
            INHIBIT_KEY => prefs.inhibited = !prefs.inhibited,
            TEST_KEY => self.test_started = Some(now),
            MUTE_KEY => self.state.silence(),
            _ => return false,
        }
        true
    }

    /// Advances terrain evaluation by one step against `db`.
    pub fn follow(
        &mut self,
        now: Time,
        ownship: Option<&Ownship>,
        db: &dyn NavDb,
        prefs: TerrainPrefs,
    ) {
        self.pending_call = None;
        self.on_ground = ownship.is_some_and(|own| own.on_ground);
        let since_s = self
            .last_step
            .replace(now)
            .and_then(|last| now.since(last))
            .map_or(0.0, |d| d.as_secs_f64().clamp(0.0, 5.0));
        if let Some(started) = self.test_started {
            let expired = now.since(started).is_none_or(|d| d >= TEST_DURATION);
            if expired {
                self.test_started = None;
            } else {
                // Suppress live alerts while self-test runs.
                return;
            }
        }
        let Some(ownship) = ownship else {
            return;
        };
        let setup = prefs.setup();
        let outcome = self.state.step(ownship, &[], &setup, db, since_s);
        self.pending_call = outcome.pull_up.or(outcome.call);
    }

    /// Builds a compact status badge for map rendering.
    #[must_use]
    pub const fn badge(&self, prefs: TerrainPrefs) -> TerrainBadge {
        TerrainBadge {
            overlay: prefs.overlay,
            alert: self.state.alert(),
            is_silenced: self.state.is_silenced(),
            is_inhibited: prefs.inhibited,
            uncharted: self.state.is_uncharted_ahead(),
            testing: self.is_testing(),
            on_ground: self.on_ground,
            ground_ft: self.ground_ft,
            clearance_ft: self.clearance_ft,
            has_data: self.has_data,
        }
    }
}

impl Counted {
    /// Updates terrain, obstacle, and excessive descent-rate alerts from current sensors.
    pub(crate) fn follow_terrain(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        database: &dyn NavDb,
    ) {
        let ground = self.plan.whereabouts(now, readings).either();
        let gps_ok = !has_broken(readings, UnitKind::SatelliteReceiver, 1, now);
        let air_ok = !has_broken(readings, UnitKind::AirData, 1, now);
        let gps = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let air = told(readings.air, UnitKind::AirData, 1, now);
        let on_ground = readings
            .airframe
            .map(|m| m.read_at(now))
            .and_then(|af| af.on_ground.known())
            .unwrap_or(false);
        let gps_alt = gps_ok
            .then(|| gps.height_above_sea.valid().map(|ft| ft.0))
            .flatten();
        self.terrain.ground_ft = None;
        self.terrain.clearance_ft = None;
        self.terrain.has_data = false;
        let ownship = ground.at.map(|at| {
            let (terrain_ft, terrain_failed) = match database.terrain_ft(at) {
                Ok(ft) => (ft, false),
                Err(
                    avionics_base::navdata::NavDbError::Missing
                    | avionics_base::navdata::NavDbError::NotCovered,
                ) => (None, false),
                Err(_) => (None, true),
            };
            let agl_ft = gps_alt.zip(terrain_ft).map(|(alt, terr)| alt - terr);
            self.terrain.has_data = terrain_ft.is_some();
            self.terrain.ground_ft = terrain_ft.map(|ft| libm::round(ft) as i32);
            self.terrain.clearance_ft = agl_ft.map(|ft| libm::round(ft) as i32);
            Ownship {
                at,
                // TER-008: use GPS altitude above GSL for alerting.
                altitude_ft: gps_alt,
                above_ground_ft: agl_ft,
                track_deg: ground.track.valid().map_or(0.0, |trk| trk.0),
                ground_speed_kt: ground.ground_speed.valid().map_or(0.0, |spd| spd.0),
                vertical_fpm: gps_ok
                    .then(|| gps.vertical_speed.valid().map(|vs| vs.0))
                    .flatten(),
                air_vs_fpm: if air_ok {
                    air.vertical_speed.valid().map_or(0.0, |vs| vs.0)
                } else {
                    0.0
                },
                on_ground,
                terrain_failed,
            }
        });
        self.terrain
            .follow(now, ownship.as_ref(), database, self.setup.map.terrain);
    }
}

#[cfg(test)]
mod tests;
