// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Traffic advisory tracking, filtering, operating modes, and display snapshots.
//!
//! Wraps [`avionics_traffic::TrafficState`] with fixed capacity, zero allocation, and
//! flight-deck controls for `Map - Traffic Map`, PFD `TFC Map` / `HSI Trfc`, and map overlays.

mod prefs;

use core::time::Duration;

use avionics_base::memory::List;
use avionics_base::time::Time;
pub use avionics_traffic::{
    AltitudeMode, Call, LOST_S, NEAR_FT, NEAR_NM, Ownship, ReceiverState, Threat, Traffic,
    TrafficOutcome, TrafficService, TrafficSetup, TrafficState, TrafficTrack,
};
pub use prefs::{
    ALTITUDE_MODES, TrafficBadge, TrafficFilter, TrafficMode, TrafficPrefs, VectorMode,
    altitude_label, altitude_short, next_altitude_mode,
};

/// Maximum number of assessed traffic tracks held at one time.
pub const MOST_TRACKS: usize = 30;

/// Duration of a self-test cycle on the traffic page.
pub const TEST_DURATION: Duration = Duration::from_secs(8);

/// Softkey label for switching to active operation.
pub const OPERATE_KEY: &str = "Operate";
/// Softkey label for placing traffic into standby.
pub const STANDBY_KEY: &str = "Standby";
/// Softkey label for running the traffic self-test.
pub const TEST_KEY: &str = "Test";
/// Softkey label for cycling the altitude display band.
pub const ALT_MODE_KEY: &str = "ALT";
/// Softkey label for cycling motion vector display.
pub const MOTION_KEY: &str = "MOT";
/// Softkey label for muting an active traffic advisory chime.
pub const MUTE_KEY: &str = "Mute";
/// Softkey label toggling the traffic overlay on navigation maps.
pub const OVERLAY_KEY: &str = "Traffic";

/// Raw traffic receiver state and targets supplied by a host for one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrafficFeed<'a> {
    /// Receiver health.
    pub receiver: ReceiverState,
    /// Available traffic service level.
    pub service: TrafficService,
    /// Targets heard on this step.
    pub targets: &'a [Traffic],
}

impl Default for TrafficFeed<'_> {
    fn default() -> Self {
        Self {
            receiver: ReceiverState::Operating,
            service: TrafficService::Full,
            targets: &[],
        }
    }
}

/// Snapshot of assessed traffic tracks stored in [`Layers`](crate::map::Layers).
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficView {
    /// Status badge matching this snapshot.
    pub badge: TrafficBadge,
    /// Tracks eligible to be drawn (filtered for ground visibility and overlay filter).
    pub tracks: List<TrafficTrack, MOST_TRACKS>,
}

impl Default for TrafficView {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl TrafficView {
    /// Empty traffic snapshot with no receiver.
    pub const EMPTY: Self = Self {
        badge: TrafficBadge {
            mode: TrafficMode::Operating,
            receiver: ReceiverState::Failed,
            service: TrafficService::None,
            altitude: AltitudeMode::Normal,
            vectors: VectorMode::Off,
            filter: TrafficFilter::All,
            has_alert: false,
            is_silenced: false,
            is_own_ground: false,
        },
        tracks: List::new(),
    };

    /// Clears all tracks and resets status.
    pub fn clear(&mut self) {
        *self = Self::EMPTY;
    }
}

/// Deck-owned traffic state and controls.
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficSystem {
    state: TrafficState<MOST_TRACKS>,
    mode: TrafficMode,
    receiver: ReceiverState,
    own_ground: bool,
    test_started: Option<Time>,
    pending_call: Option<Call>,
    /// True once a host has supplied a feed at least once since power-on.
    seen_feed: bool,
}

impl Default for TrafficSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl TrafficSystem {
    /// Idle traffic system as a constant so it can be written directly in place.
    pub(crate) const NONE: Self = Self::new();

    /// Creates an idle traffic system with no receiver heard yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: TrafficState::new(),
            mode: TrafficMode::Operating,
            receiver: ReceiverState::Failed,
            own_ground: false,
            test_started: None,
            pending_call: None,
            seen_feed: false,
        }
    }

    /// Current operating mode.
    #[must_use]
    pub const fn mode(&self) -> TrafficMode {
        self.mode
    }

    /// Current receiver health.
    #[must_use]
    pub const fn receiver(&self) -> ReceiverState {
        self.receiver
    }

    /// Current traffic service level.
    #[must_use]
    pub const fn service(&self) -> TrafficService {
        self.state.service()
    }

    /// Whether there is an active unmuted traffic advisory.
    #[must_use]
    pub fn is_telling_alert(&self) -> bool {
        self.state.is_telling_alert()
    }

    /// Whether any traffic advisory is currently active (even if muted).
    #[must_use]
    pub fn has_alert(&self) -> bool {
        self.state.alert().is_some()
    }

    /// Takes the voice call raised on the most recent step, if any.
    pub const fn take_call(&mut self) -> Option<Call> {
        self.pending_call.take()
    }

    /// Peeks at the pending voice call raised on the most recent step.
    #[must_use]
    pub const fn pending_call(&self) -> Option<Call> {
        self.pending_call
    }

    /// Resets flight-scoped traffic state while retaining crew preferences.
    pub fn new_flight(&mut self) {
        self.state = TrafficState::new();
        self.mode = TrafficMode::Operating;
        self.receiver = ReceiverState::Failed;
        self.own_ground = false;
        self.test_started = None;
        self.pending_call = None;
        self.seen_feed = false;
    }

    /// Clears test timers after a backward clock jump.
    pub const fn hear_clock_set(&mut self) {
        self.test_started = None;
    }

    /// Handles a softkey press on the traffic page or map overlay. Returns `true` when consumed.
    pub fn press(&mut self, label: &str, now: Time, prefs: &mut TrafficPrefs) -> bool {
        match label {
            OPERATE_KEY => {
                self.mode = TrafficMode::Operating;
                self.test_started = None;
            }
            STANDBY_KEY => {
                self.mode = TrafficMode::Standby;
                self.test_started = None;
            }
            TEST_KEY => {
                self.mode = TrafficMode::Test;
                self.test_started = Some(now);
            }
            ALT_MODE_KEY => prefs.altitude = next_altitude_mode(prefs.altitude),
            MOTION_KEY => prefs.vectors = prefs.vectors.next(),
            MUTE_KEY => self.state.silence(),
            _ => return false,
        }
        true
    }

    /// Advances traffic evaluation by one step.
    pub fn follow(
        &mut self,
        now: Time,
        ownship: Option<&Ownship>,
        feed: Option<&TrafficFeed<'_>>,
        prefs: TrafficPrefs,
    ) {
        self.pending_call = None;
        self.own_ground = ownship.is_some_and(|own| own.on_ground);
        if self.mode == TrafficMode::Test {
            let expired = self
                .test_started
                .is_none_or(|start| now.since(start).is_none_or(|d| d >= TEST_DURATION));
            if expired {
                self.mode = TrafficMode::Operating;
                self.test_started = None;
            }
        }
        let setup = TrafficSetup {
            alerts: true,
            page: true,
            altitude: prefs.altitude,
            idents: true,
            relative_vectors: prefs.vectors == VectorMode::Relative,
        };
        let (service, targets, lost_called) = match (self.mode, feed) {
            (TrafficMode::Standby, _) => {
                self.receiver = ReceiverState::Standby;
                (TrafficService::None, None, false)
            }
            (TrafficMode::Test, Some(feed)) => {
                self.receiver = feed.receiver;
                (feed.service, None, false)
            }
            (TrafficMode::Test, None) => {
                self.receiver = ReceiverState::Operating;
                (TrafficService::None, None, false)
            }
            (TrafficMode::Operating, Some(feed)) => {
                self.seen_feed = true;
                self.receiver = feed.receiver;
                if feed.receiver == ReceiverState::Operating {
                    (feed.service, Some(feed.targets), true)
                } else {
                    (TrafficService::None, None, true)
                }
            }
            (TrafficMode::Operating, None) => {
                let lost = self.seen_feed;
                self.receiver = ReceiverState::Failed;
                (TrafficService::None, None, lost)
            }
        };
        let outcome = self
            .state
            .follow(service, ownship, targets, setup, lost_called);
        self.pending_call = outcome.calls.items().first().copied();
    }

    /// Compact status badge for a map using `prefs`.
    #[must_use]
    pub fn badge(&self, prefs: TrafficPrefs) -> TrafficBadge {
        TrafficBadge {
            mode: self.mode,
            receiver: self.receiver,
            service: self.state.service(),
            altitude: prefs.altitude,
            vectors: prefs.vectors,
            filter: prefs.filter,
            has_alert: self.has_alert(),
            is_silenced: self.state.is_silenced(),
            is_own_ground: self.own_ground,
        }
    }

    /// Builds a display snapshot. When `is_dedicated_page` is false, applies `prefs.filter`.
    #[must_use]
    pub fn snapshot(&self, prefs: TrafficPrefs, is_dedicated_page: bool) -> TrafficView {
        let mut tracks: List<TrafficTrack, MOST_TRACKS> = List::new();
        for track in self.state.tracks() {
            let ground_hidden = track.threat == Threat::Ground && !self.own_ground;
            let filtered = !is_dedicated_page && !prefs.filter.allows(track.threat);
            if ground_hidden || filtered {
                continue;
            }
            if tracks.push(*track).is_err() {
                break;
            }
        }
        TrafficView {
            badge: self.badge(prefs),
            tracks,
        }
    }
}

impl crate::engine_strip::Counted {
    /// Updates traffic advisories from the host `feed` and current ownship sensors.
    pub(crate) fn follow_traffic(
        &mut self,
        now: Time,
        readings: &avionics_base::readings::Readings<'_>,
        feed: Option<&TrafficFeed<'_>>,
    ) {
        use avionics_base::readings::UnitKind;
        let ground = self.plan.whereabouts(now, readings).either();
        let air_ok = !crate::unit::has_broken(readings, UnitKind::AirData, 1, now);
        let air = crate::unit::told(readings.air, UnitKind::AirData, 1, now);
        let gps = crate::unit::told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let airframe = readings.airframe.map(|m| m.read_at(now));
        let on_ground = airframe
            .and_then(|af| af.on_ground.known())
            .unwrap_or(false);
        let ownship = ground.at.map(|at| Ownship {
            at,
            pressure_altitude_ft: air_ok
                .then(|| air.pressure_altitude.valid().map(|alt| alt.0))
                .flatten(),
            gps_altitude_ft: gps.height_above_sea.valid().map(|alt| alt.0),
            vs_fpm: if air_ok {
                air.vertical_speed.valid().map_or(0.0, |vs| vs.0)
            } else {
                0.0
            },
            gps_vertical_fpm: gps.vertical_speed.valid().map(|vs| vs.0),
            track_deg: ground.track.valid().map_or(0.0, |trk| trk.0),
            ground_speed_kt: ground.ground_speed.valid().map_or(0.0, |spd| spd.0),
            on_ground,
        });
        self.traffic
            .follow(now, ownship.as_ref(), feed, self.setup.map.traffic);
    }
}

#[cfg(test)]
mod tests;
