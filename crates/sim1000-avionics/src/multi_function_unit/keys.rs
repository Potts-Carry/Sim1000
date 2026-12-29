// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the softkeys do on the multi-function display, and how they stand.

use super::stored_page::{NEW_POINT, loaded_by};
use super::{MultiFunctionUnit, is_installed, vertical};
use crate::catalogue_page::CATALOGUE;
use crate::deck::{DeckError, Given};
use crate::engine_strip::Counted;
use crate::flight_plan::Navigation;
use crate::plan_work::{ACTIVATE, ACTIVE_PLAN, PlanOption};
use crate::setup_page::Part;
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind};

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
    ) -> Result<(), DeckError> {
        let now = given.now;
        self.levels.advance(now)?;
        let before = self.levels.open();
        let mut levels = self.levels;
        let pressed = levels.press(slot, now, |key| self.state(key, counted));
        self.levels = levels;
        let Some(key) = pressed? else {
            return Ok(());
        };
        self.nearest.go_to(key.label);
        counted.strip.press(&key, before, &mut counted.fuel);
        self.system.work(key.label);
        if self.trip.work(key.label, &counted.plan) {
            self.shown.menu = None;
            if self.trip.has_cursor() {
                // The knob belongs to the cursor now, and no longer to the window of the pages.
                self.turned = None;
            }
        }
        self.view.press(key.label);
        self.press_user(key.label, given, counted);
        if vertical::is_key(key.label) {
            counted.turn_vertical();
        }
        if self.is_catalogue() && self.catalogue.choose(key.label, false) {
            self.shown.menu = None;
            self.plan.drop_unconfirmed();
        }
        match key.label {
            DEFAULTS_KEY => self.setup.ask(),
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

    /// Whether the softkeys are for the page with the stored plans. None of them does what needs the aircraft on
    /// the ground.
    fn is_catalogue(&self) -> bool {
        self.shown.page == CATALOGUE && !self.key.is_direct()
    }

    /// How a key stands, with what is counted.
    pub(super) fn state(&self, key: &Key<'_>, counted: &Counted) -> KeyState {
        if key.needs.is_some_and(|option| !is_installed(option)) {
            return KeyState::Missing;
        }
        if let Some(state) = counted.strip.state(key) {
            return state;
        }
        let navigation = counted.plan.navigation();
        match (key.label, key.kind) {
            (CHARTS_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) | (DEFAULTS_KEY, _) => KeyState::Ready,
            (label, _) if self.nearest.offers(label) => KeyState::Ready,
            (label, _) if self.system.hides(label) => KeyState::Missing,
            (label, _) if self.system.has(label) == Some(true) => KeyState::On,
            (label, _) if self.system.has(label).is_some() => KeyState::Ready,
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
            (label, _) if vertical::is_key(label) => KeyState::Ready,
            (label, _) if self.leads(label) => KeyState::Ready,
            (label, _) if Part::title_of(label) == Some(self.shown.title) => KeyState::On,
            (label, _) if Part::title_of(label).is_some() => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }
}
