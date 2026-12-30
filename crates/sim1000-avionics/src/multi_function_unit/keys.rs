// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the softkeys do on the multi-function display, and how they stand.

use super::MultiFunctionUnit;
use super::pointer::GO_BACK;
use super::stored_page::{NEW_POINT, loaded_by};
use crate::catalogue_page::CATALOGUE;
use crate::deck::{DeckError, Given, Lent};
use crate::engine_strip::Counted;
use crate::flight_plan::Navigation;
use crate::map::{AIRWAYS_KEY, DETAIL_KEY};
use crate::plan_work::{ACTIVATE, ACTIVE_PLAN, PlanOption};
use crate::setup_page::{Part, TransferKind};
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind};
use crate::terrain::{INHIBIT_KEY, TER_KEY};
use crate::traffic::{
    ALT_MODE_KEY, MOTION_KEY, MUTE_KEY, OPERATE_KEY, OVERLAY_KEY, STANDBY_KEY, TEST_KEY,
    TrafficMode,
};

/// The key that asks whether to set the page back.
const DEFAULTS_KEY: &str = "Defaults";

/// The key that asks whether to fly the leg at the cursor.
const ACTIVATE_KEY: &str = "ACT Leg";

/// The key that is there and dead without charts.
const CHARTS_KEY: &str = "Charts";

impl MultiFunctionUnit {
    pub(super) fn press(
        &mut self,
        slot: u8,
        given: Given<'_>,
        counted: &mut Counted,
        lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        if self.setup.is_at_the_channels() {
            return Ok(());
        }
        let now = given.now;
        self.levels.advance(now)?;
        let before = self.levels.open();
        let mut levels = self.levels;
        let pressed = levels.press(slot, now, |key| self.state(key, counted));
        self.levels = levels;
        let Some(key) = pressed? else {
            return Ok(());
        };
        if self.press_checklists(&key, now, lent.checklists)? {
            return Ok(());
        }
        if self.nearest.go_to(key.label) {
            // The knob belongs to the cursor now, and no longer to the window of the pages.
            self.turned = None;
        }
        counted.strip.press(&key, before, &mut counted.fuel);
        if press_hazards(key.label, now, counted) {
            return Ok(());
        }
        self.system.work(key.label);
        if self.gps.work(key.label) {
            self.shown.menu = None;
        }
        if self.trip.work(key.label, &counted.plan) {
            self.shown.menu = None;
            if self.trip.has_cursor() {
                // The knob belongs to the cursor now, and no longer to the window of the pages.
                self.turned = None;
            }
        }
        self.view.press(key.label);
        let _ = counted.setup.map.weather.press(key.label);
        self.press_user(key.label, given, counted);
        self.press_vertical(key.label, counted);
        if self.is_catalogue() && self.catalogue.choose(key.label, false) {
            self.shown.menu = None;
            self.plan.drop_unconfirmed();
        }
        match key.label {
            GO_BACK => return self.go_back_to_pointer(now),
            DEFAULTS_KEY => self.setup.ask(),
            label if self.open_transfer(label, counted, lent.profile_card.as_deref()) => {}
            DETAIL_KEY => self.declutter(counted),
            AIRWAYS_KEY => counted.setup.map.symbols.turn_airways(),
            NEW_POINT if self.is_stored() && self.is_catalogue() => {
                self.shown.menu = None;
                self.catalogue.drop_unconfirmed();
                self.plan.begin();
            }
            label if self.is_stored() && self.is_catalogue() => {
                if let Some(kind) = loaded_by(label) {
                    self.catalogue.load(kind);
                }
            }
            label if self.press_along(label, counted.plan.navigation()) => {}
            ACTIVATE_KEY => {
                if let Some(option) = self.activation(counted.plan.navigation()) {
                    self.shown.menu = None;
                    self.plan.ask(option);
                }
            }
            _ => {}
        }
        if let Some(title) = Part::title_of(key.label) {
            self.open(self.titled(title)?, now)?;
        }
        self.open(self.led_by(key.label)?, now)
    }

    /// What the key for a leg asks: whether to fly the one at the cursor. None where the plan does not allow that.
    fn activation(&self, navigation: &Navigation) -> Option<PlanOption> {
        let is_free = self.shown.page == ACTIVE_PLAN && !self.key.is_direct();
        let spot = self.plan.spot(navigation).filter(|_| is_free);
        PlanOption::of(ACTIVATE, navigation, spot)
            .filter(|option| option.is_available(navigation, false))
    }

    /// Whether this softkey or option puts a point on the way of the plan beside the one at the cursor.
    pub(super) fn offers_along(&self, label: &str, navigation: &Navigation) -> bool {
        self.shown.page == ACTIVE_PLAN
            && !self.key.is_direct()
            && self.plan.offers_along(label, navigation)
    }

    /// Begins that. False: it is for something else, or does nothing now.
    pub(super) fn press_along(&mut self, label: &str, navigation: &Navigation) -> bool {
        let is_begun =
            self.offers_along(label, navigation) && self.plan.begin_along(label, navigation);
        if is_begun {
            self.shown.menu = None;
        }
        is_begun
    }

    /// Whether the softkeys are for the page with the stored plans. None of them does what needs the aircraft on
    /// the ground.
    fn is_catalogue(&self) -> bool {
        self.shown.page == CATALOGUE && !self.key.is_direct()
    }

    /// How a key stands, with what is counted.
    pub(super) fn state(&self, key: &Key<'_>, counted: &Counted) -> KeyState {
        if key.needs.is_some_and(|option| !self.installed()(option)) {
            return KeyState::Missing;
        }
        if let Some(state) = counted.strip.state(key) {
            return state;
        }
        if let Some(state) = self.checklists_key(key) {
            return state;
        }
        if let Some(state) = counted.setup.map.weather.state(key.label) {
            return state;
        }
        let navigation = counted.plan.navigation();
        match (key.label, key.kind) {
            (CHARTS_KEY, _) => KeyState::Unavailable,
            (OVERLAY_KEY, _) if counted.setup.map.traffic.overlay_on => KeyState::On,
            (OVERLAY_KEY, _) => KeyState::Ready,
            (OPERATE_KEY, _) if counted.traffic.mode() == TrafficMode::Operating => KeyState::On,
            (STANDBY_KEY, _) if counted.traffic.mode() == TrafficMode::Standby => KeyState::On,
            (OPERATE_KEY | STANDBY_KEY | TEST_KEY | ALT_MODE_KEY | MOTION_KEY, _) => {
                KeyState::Ready
            }
            (TER_KEY, _) => KeyState::Ready,
            (INHIBIT_KEY, _) if counted.setup.map.terrain.inhibited => KeyState::On,
            (INHIBIT_KEY, _) => KeyState::Ready,
            (MUTE_KEY, _)
                if counted.traffic.is_telling_alert() || counted.terrain.is_telling_alert() =>
            {
                KeyState::Ready
            }
            (MUTE_KEY, _) => KeyState::Unavailable,
            (GO_BACK, _) if self.is_opened() => KeyState::Ready,
            (GO_BACK, _) => KeyState::Missing,
            (_, Kind::Level(_)) | (DEFAULTS_KEY | DETAIL_KEY | AIRWAYS_KEY, _) => KeyState::Ready,
            (label, _)
                if Part::titled(self.shown.title).is_some()
                    && self.setup.has_card()
                    && TransferKind::of(label).is_some() =>
            {
                KeyState::Ready
            }
            (label, _) if self.nearest.offers(label) => KeyState::Ready,
            (label, _) if self.system.hides(label) => KeyState::Missing,
            (label, _) if self.system.has(label) == Some(true) => KeyState::On,
            (label, _) if self.system.has(label).is_some() => KeyState::Ready,
            (label, _) if self.gps.has(label) == Some(true) => KeyState::On,
            (label, _) if self.gps.has(label).is_some() => KeyState::Ready,
            (label, _) if self.trip.has(label) == Some(true) => KeyState::On,
            (label, _) if self.trip.has(label).is_some() => KeyState::Ready,
            (label, _) if self.view.has(label) == Some(true) => KeyState::On,
            (label, _) if self.view.has(label).is_some() => KeyState::Ready,
            (label, _)
                if self.is_stored()
                    && self.is_catalogue()
                    && (label == NEW_POINT || loaded_by(label).is_some()) =>
            {
                KeyState::Ready
            }
            (label, _) if self.is_catalogue() && self.catalogue.offers(label, false) => {
                KeyState::Ready
            }
            (label, _) if self.offer(label, counted).is_some() => KeyState::Ready,
            (ACTIVATE_KEY, _) if self.activation(navigation).is_some() => KeyState::Ready,
            (label, _) if self.offers_vertical(label, counted) => KeyState::Ready,
            (label, _) if self.offers_along(label, navigation) => KeyState::Ready,
            (label, _) if self.leads(label) => KeyState::Ready,
            (label, _) if Part::title_of(label) == Some(self.shown.title) => KeyState::On,
            (label, _) if Part::title_of(label).is_some() => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }
}

/// Handles traffic and terrain softkeys shared across map pages.
fn press_hazards(label: &str, now: avionics_base::time::Time, counted: &mut Counted) -> bool {
    if counted
        .traffic
        .press(label, now, &mut counted.setup.map.traffic)
        || counted
            .terrain
            .press(label, now, &mut counted.setup.map.terrain)
    {
        return true;
    }
    if label == OVERLAY_KEY {
        counted.setup.map.traffic.overlay_on = !counted.setup.map.traffic.overlay_on;
        return true;
    }
    false
}
