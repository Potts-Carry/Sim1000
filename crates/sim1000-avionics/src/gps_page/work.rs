// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on the page.
//!
//! The receiver that it looks at stays while the display has power, as the box does and what the crew has entered there,
//! and the cursor goes with the page. Basis: assumed.

use super::{GpsPage, page, prediction};
use crate::deck::{Almanac, Given};
use crate::engine_strip::Counted;
use crate::integrity::augmentation::Service;
use crate::setup_page::Moment;
use crate::trip_page::HERE_OPTION;
use crate::unit::Act;

/// The title of the page.
const TITLE: &str = "GPS Status";
/// The keys of the receivers, and the options of the menu, whose words are assumed.
const RECEIVERS: [(&str, u8); 2] = [("GPS1", 1), ("GPS2", 2)];
/// The keys of the two boxes, of which one is shown: the services, and what a receiver will have at another time.
const SERVICES_KEY: &str = "SBAS";
const PREDICTION_KEY: &str = "RAIM";

/// What the display remembers of the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Work {
    is_open: bool,
    receiver: u8,
    cursor: Option<Service>,
    prediction: prediction::Work,
    has_prediction: bool,
    /// There is an almanac. Without one the box with the prediction stays away.
    can_foresee: bool,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            is_open: false,
            receiver: 1,
            cursor: None,
            prediction: prediction::Work::default(),
            has_prediction: false,
            can_foresee: false,
        }
    }
}

fn receiver(label: &str) -> Option<u8> {
    let its = RECEIVERS.iter().find(|(name, _)| *name == label);
    its.map(|(_, number)| *number)
}

impl Work {
    /// The page with this title is opened.
    pub(crate) fn turn_to(&mut self, title: &str) {
        self.is_open = title == TITLE;
        self.leave();
    }

    fn leave(&mut self) {
        self.cursor = None;
        self.prediction.leave();
    }

    /// What is entered and is not confirmed goes. The cursor stays.
    pub(crate) fn drop_unconfirmed(&mut self) {
        self.prediction.drop_unconfirmed();
    }

    /// Whether the box with the prediction is shown.
    const fn foresees(&self) -> bool {
        self.has_prediction && self.can_foresee
    }

    pub(crate) fn page(&self, given: Given<'_>, counted: &Counted) -> Option<GpsPage> {
        if !self.is_open {
            return None;
        }
        let ground = || counted.plan.whereabouts(given.now, given.readings);
        let north = counted.setup.units.north;
        let shown = || self.prediction.show(ground(), north);
        Some(GpsPage {
            cursor: self.cursor,
            prediction: self.foresees().then(shown),
            ..page(given, counted, self.receiver)
        })
    }

    /// Goes by the almanac, if there is one: it is asked for one of the times that the prediction needs.
    pub(crate) fn foresee(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        almanac: Option<Almanac>,
    ) {
        self.can_foresee = almanac.is_some();
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let index = given.index(&counted.points, &counted.plan);
        self.prediction.follow(ground.either().at, index);
        self.prediction.step(almanac);
        if self.is_open && self.foresees() {
            let moment = Moment::of(given.now, given.readings, counted);
            let now = (moment.time_of_day, moment.date);
            self.prediction.tell(counted.setup.time, now);
        }
    }

    /// Whether a softkey is on. None: it is no key of this page that does something.
    pub(crate) fn has(&self, label: &str) -> Option<bool> {
        if !self.is_open {
            return None;
        }
        match label {
            SERVICES_KEY => Some(!self.foresees()),
            PREDICTION_KEY => self.can_foresee.then(|| self.foresees()),
            label => receiver(label).map(|number| number == self.receiver),
        }
    }

    /// Whether an option of the menu is one of this page that can be chosen now: the receiver that is not looked at, or
    /// the place of the aircraft while the cursor stands on the waypoint.
    pub(crate) fn offers(&self, option: &str) -> bool {
        self.is_open
            && if option == HERE_OPTION {
                self.prediction.is_at_the_waypoint()
            } else {
                receiver(option).is_some_and(|number| number != self.receiver)
            }
    }

    /// Does what this softkey or this option of the menu says. False: that is not of this page.
    pub(crate) fn work(&mut self, label: &str) -> bool {
        if !self.is_open {
            return false;
        }
        match label {
            SERVICES_KEY | PREDICTION_KEY => {
                self.leave();
                self.has_prediction = label == PREDICTION_KEY;
            }
            HERE_OPTION => self.prediction.choose_here(),
            label => match receiver(label) {
                Some(number) => self.receiver = number,
                None => return false,
            },
        }
        true
    }

    /// Does what a hand on the knob or a key beside it does there while no menu is open. False: it is for something else.
    pub(crate) fn hand(&mut self, act: Act, given: Given<'_>, counted: &mut Counted) -> bool {
        if !self.is_open {
            return false;
        }
        if self.foresees() {
            let index = given.index(&counted.points, &counted.plan);
            let ground = counted.plan.whereabouts(given.now, given.readings);
            return self.prediction.hand(act, index, ground.either().at);
        }
        match (act, self.cursor) {
            (Act::PushFms, None) => self.cursor = Service::ALL.first().copied(),
            (Act::PushFms, Some(_)) => self.cursor = None,
            (Act::LargeFms(clicks), Some(service)) => {
                let place = Service::ALL.iter().position(|one| *one == service);
                let to = place.unwrap_or_default();
                let to = to.saturating_add_signed(clicks.into());
                let to = to.min(Service::ALL.len().saturating_sub(1));
                self.cursor = Service::ALL.get(to).copied();
            }
            // The small ring has nothing to choose here.
            (Act::SmallFms(_), Some(_)) => {}
            (Act::Enter, Some(service)) => counted.augmentation.services.turn(service),
            _ => return false,
        }
        true
    }
}
