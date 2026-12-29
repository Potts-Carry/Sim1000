// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the softkeys do on the multi-function display, and how they stand.

use avionics_base::time::Time;

use super::stored_page::NEW_POINT;
use super::{MultiFunctionUnit, is_installed};
use crate::catalogue_page::CATALOGUE;
use crate::deck::DeckError;
use crate::engine_strip::{Counted, StripPage};
use crate::flight_plan::Navigation;
use crate::plan_work::{ACTIVATE, ACTIVE_PLAN, PlanOption};
use crate::setup_page::Part;
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind, TOP};
use crate::totalizer::Entry;

/// The level of the softkeys for the engine.
const ENGINE_KEYS: &str = "Engine";

/// The key that asks whether to set the page back.
const DEFAULTS_KEY: &str = "Defaults";

/// The key that asks whether to fly the leg at the cursor.
const ACTIVATE_KEY: &str = "ACT Leg";

/// The key that is there and dead without charts.
const CHARTS_KEY: &str = "Charts";

/// The keys for leaning.
const NEXT_CYLINDER: &str = "CYL SLCT";
const ASSISTANCE: &str = "Assist";

impl MultiFunctionUnit {
    pub(super) fn press(
        &mut self,
        slot: u8,
        now: Time,
        counted: &mut Counted,
    ) -> Result<(), DeckError> {
        self.levels.advance(now)?;
        let before = self.levels.open();
        let navigation = counted.plan.navigation();
        let mut levels = self.levels;
        let pressed = levels.press(slot, now, |key| self.state(key, navigation));
        self.levels = levels;
        let Some(key) = pressed? else {
            return Ok(());
        };
        self.nearest.go_to(key.label);
        self.system.work(key.label);
        self.view.press(key.label);
        if self.is_catalogue() && self.catalogue.choose(key.label, false) {
            self.shown.menu = None;
            self.plan.drop_unconfirmed();
        }
        match key.label {
            NEXT_CYLINDER => self.leaning.select_next(self.shown.engine.selected),
            ASSISTANCE => self.leaning.turn_assistance(),
            DEFAULTS_KEY => self.setup.ask(),
            NEW_POINT if self.is_stored() && self.is_catalogue() => {
                self.shown.menu = None;
                self.catalogue.drop_unconfirmed();
                self.plan.begin();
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
        if let Some(entry) = Entry::of(key.label) {
            counted.fuel.enter(entry);
        }
        // Time has closed the level with the key that ends the assistance, and its page is still there: the way
        // back to that key is not to end it.
        let is_way_back = self.leaning.is_assisting() && before == TOP;
        if let Kind::Level(to) = key.kind
            && let Some(page) = page_after(before, to).filter(|_| !is_way_back)
        {
            self.shown.engine.page = page;
            self.leaning.turn_to(page);
        }
        Ok(())
    }

    /// What the key for a leg asks: whether to fly the one at the cursor. None where the plan does not allow that.
    fn activation(&self, navigation: &Navigation) -> Option<PlanOption> {
        let is_free = self.shown.page == ACTIVE_PLAN && !self.direct.is_open();
        let spot = self.plan.spot(navigation).filter(|_| is_free);
        PlanOption::of(ACTIVATE, spot).filter(|option| option.is_available(navigation, false))
    }

    /// Whether the softkeys are for the page with the stored plans. None of them does what needs the aircraft on
    /// the ground.
    fn is_catalogue(&self) -> bool {
        self.shown.page == CATALOGUE && !self.direct.is_open()
    }

    /// How a key stands while the plan is flown like this.
    pub(super) fn state(&self, key: &Key<'_>, navigation: &Navigation) -> KeyState {
        let assisting = self.leaning.is_assisting();
        match (key.label, key.kind) {
            _ if key.needs.is_some_and(|option| !is_installed(option)) => KeyState::Missing,
            (CHARTS_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) => KeyState::Ready,
            (label, _) if Entry::of(label).is_some() => KeyState::Ready,
            (NEXT_CYLINDER, _) if !assisting && !self.shown.engine.is_alarming => KeyState::Ready,
            (ASSISTANCE, _) if assisting => KeyState::On,
            (ASSISTANCE | DEFAULTS_KEY, _) => KeyState::Ready,
            (label, _) if self.nearest.offers(label) => KeyState::Ready,
            (label, _) if self.system.hides(label) => KeyState::Missing,
            (label, _) if self.system.has(label) == Some(true) => KeyState::On,
            (label, _) if self.system.has(label).is_some() => KeyState::Ready,
            (label, _) if self.view.has(label) == Some(true) => KeyState::On,
            (label, _) if self.view.has(label).is_some() => KeyState::Ready,
            (NEW_POINT, _) if self.is_stored() && self.is_catalogue() => KeyState::Ready,
            (label, _) if self.is_catalogue() && self.catalogue.offers(label, false) => {
                KeyState::Ready
            }
            (ACTIVATE_KEY, _) if self.activation(navigation).is_some() => KeyState::Ready,
            (label, _) if Part::title_of(label) == Some(self.shown.title) => KeyState::On,
            (label, _) if Part::title_of(label).is_some() => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }
}

/// The page of the strip after a key that opens the level `to`, and `before` which level was open. None
/// when the key has nothing to do with the strip.
fn page_after(before: &str, to: &str) -> Option<StripPage> {
    match (before, to) {
        (_, "Lean") => Some(StripPage::Lean),
        (_, "System" | "GAL REM") => Some(StripPage::System),
        // Back from the level of the engine, too.
        (_, ENGINE_KEYS) | (ENGINE_KEYS, TOP) => Some(StripPage::Engine),
        _ => None,
    }
}
