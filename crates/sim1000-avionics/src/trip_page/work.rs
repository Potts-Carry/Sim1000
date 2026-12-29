// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on the page, and what that shows.
//!
//! What it has chosen and entered stays while the display has power, also when another page is open. Basis: assumed.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavDb, NavPoint};
use avionics_base::readings::UnitKind;
use avionics_base::time::Time;

use super::fields::Entered;
use super::sensed::automatic;
use super::ways::{self, Named};
use super::{Cursor, End, Entry, Field, Inputs, Legs, Mode, TRIP, TripPage};
use crate::data_bar::Sources;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::{FlightPlan, Variation};
use crate::navigation_status::Ahead;
use crate::setup::begins_s;
use crate::stored_plans::{StoredPlans, is_fresh};
use crate::unit::told;
use crate::user_page::Entry as NameEntry;
use crate::waypoint::{Confirmed, Duplicates, Found, Index, Waypoint};

const AUTOMATIC_KEY: &str = "Auto";
const MANUAL_KEY: &str = "Manual";
const PLAN_KEY: &str = "FPL";
const WAYPOINTS_KEY: &str = "WPTs";
const AUTOMATIC_OPTION: &str = "Auto Mode";
const MANUAL_OPTION: &str = "Manual Mode";
const PLAN_OPTION: &str = "Flight Plan Mode";
const WAYPOINTS_OPTION: &str = "Waypoints Mode";
const HERE_OPTION: &str = "Set WPT to Present Position";

/// An end that the crew has chosen.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Chosen {
    #[default]
    Nothing,
    Here,
    Waypoint(Ident, LatLon),
}

impl Chosen {
    const fn of(waypoint: &Waypoint) -> Self {
        Self::Waypoint(waypoint.ident, waypoint.at)
    }

    const fn end(self) -> End {
        match self {
            Self::Nothing => End::Unknown,
            Self::Here => End::Here,
            Self::Waypoint(ident, _) => End::Waypoint(ident),
        }
    }

    const fn at(self, here: Option<LatLon>) -> Option<LatLon> {
        match self {
            Self::Nothing => None,
            Self::Here => here,
            Self::Waypoint(_, at) => Some(at),
        }
    }
}

/// What a stored plan told when it was looked at last, and how often one had been changed by then.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Looked {
    of: (usize, Legs, Variation, u32),
    named: Named,
    /// How many legs it has.
    legs: usize,
    at: Time,
}

/// What the display remembers of the page.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Work {
    is_open: bool,
    mode: Mode,
    is_by_waypoints: bool,
    plan: usize,
    legs: Legs,
    ends: [Chosen; 2],
    /// One of them is of the crew's choice.
    has_chosen: bool,
    /// What the crew has entered.
    manual: Inputs,
    cursor: Option<(Field, Entry)>,
    /// What the letters of a name have found.
    found: Option<Found>,
    duplicates: Option<Duplicates>,
    looked: Option<Looked>,
}

impl Work {
    /// The page with this title is opened, or another one, with which the cursor goes. A stored plan is looked at
    /// again then, as the database may not have been readable before.
    pub(crate) fn turn_to(&mut self, title: &str) {
        self.is_open = title == TRIP;
        self.looked = None;
        self.leave();
    }

    fn leave(&mut self) {
        self.drop_unconfirmed();
        self.cursor = None;
    }

    /// What is entered and is not confirmed goes. The cursor stays.
    pub(crate) fn drop_unconfirmed(&mut self) {
        (self.found, self.duplicates) = (None, None);
        if let Some((_, entry)) = &mut self.cursor {
            *entry = Entry::Nothing;
        }
    }

    /// Whether the page is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether the knob belongs to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.cursor.is_some()
    }

    /// The first two fields, which say what the way is.
    const fn first(&self) -> [Field; 2] {
        if self.is_by_waypoints {
            [Field::From, Field::To]
        } else {
            [Field::Plan, Field::Legs]
        }
    }

    /// Pushes the knob: the cursor comes to the first field, or goes with what was not confirmed.
    pub(crate) fn push(&mut self) {
        let [first, _] = self.first();
        let had = self.has_cursor();
        self.leave();
        self.cursor = (!had).then_some((first, Entry::Nothing));
    }

    /// Whether a softkey is on. None: it is no key of this page.
    pub(crate) fn has(&self, label: &str) -> Option<bool> {
        if !self.is_open {
            return None;
        }
        Some(match label {
            AUTOMATIC_KEY => self.mode == Mode::Automatic,
            MANUAL_KEY => self.mode == Mode::Manual,
            PLAN_KEY => !self.is_by_waypoints,
            WAYPOINTS_KEY => self.is_by_waypoints,
            _ => return None,
        })
    }

    /// Whether an option of the menu is one of this page that can be chosen now.
    pub(crate) fn offers(&self, option: &str) -> bool {
        let is_at_waypoint = || self.chooses().is_some();
        self.is_open
            && match option {
                AUTOMATIC_OPTION | MANUAL_OPTION | PLAN_OPTION | WAYPOINTS_OPTION => true,
                HERE_OPTION => is_at_waypoint(),
                _ => false,
            }
    }

    /// Does what this softkey or this option of the menu says. False: that is not of this page.
    pub(crate) fn work(&mut self, label: &str, plan: &FlightPlan) -> bool {
        if !self.is_open {
            return false;
        }
        match label {
            AUTOMATIC_KEY | AUTOMATIC_OPTION => {
                self.mode = Mode::Automatic;
                if self.cursor.is_some_and(|(field, _)| field.is_number()) {
                    self.leave();
                }
            }
            MANUAL_KEY | MANUAL_OPTION => self.mode = Mode::Manual,
            PLAN_KEY | PLAN_OPTION => {
                if self.is_by_waypoints {
                    self.leave();
                }
                self.is_by_waypoints = false;
            }
            WAYPOINTS_KEY | WAYPOINTS_OPTION => {
                self.is_by_waypoints = true;
                if !self.has_chosen {
                    self.ends = ends_of_the_active_leg(plan);
                }
                self.leave();
                self.cursor = Some((Field::From, Entry::Nothing));
            }
            HERE_OPTION => self.choose(Chosen::Here),
            _ => return false,
        }
        true
    }

    /// Which of the two waypoints the cursor stands on.
    fn chooses(&self) -> Option<usize> {
        match self.cursor?.0 {
            Field::From => Some(0),
            Field::To => Some(1),
            _ => None,
        }
    }

    /// Takes over the waypoint at the cursor, which goes on to the next field.
    fn choose(&mut self, chosen: Chosen) {
        let place = self.chooses();
        if let Some(end) = place.and_then(|place| self.ends.get_mut(place)) {
            (*end, self.has_chosen) = (chosen, true);
            self.go(1);
        }
    }

    /// Goes to another field.
    fn go(&mut self, clicks: i8) {
        self.drop_unconfirmed();
        let (first, is_manual) = (self.first(), self.mode == Mode::Manual);
        if let Some((field, _)) = &mut self.cursor {
            *field = field.after(clicks, first, is_manual);
        }
    }

    /// Turns the large ring: to another figure or letter of what is entered, or else to another field.
    pub(crate) fn large(&mut self, clicks: i8, index: Index<'_>) {
        if self.turn_duplicates(clicks, index) {
            return;
        }
        match &mut self.cursor {
            Some((_, Entry::Number(entry))) => entry.go(clicks),
            Some((_, Entry::Name(entry))) => entry.go(clicks),
            Some((_, Entry::Nothing)) => self.go(clicks),
            None => {}
        }
    }

    /// Turns the small ring: another plan, another leg, or the figure or the letter at the cursor. The figures follow
    /// a plan and a leg at once.
    pub(crate) fn small(
        &mut self,
        clicks: i8,
        index: Index<'_>,
        counted: &Counted,
        stored: Option<&StoredPlans>,
    ) {
        if self.turn_duplicates(clicks, index) || clicks == 0 {
            return;
        }
        let by = self.entered(counted);
        let legs = self.count(&counted.plan);
        let Some((field, entry)) = &mut self.cursor else {
            return;
        };
        match field {
            Field::Plan => {
                let plan = ways::plan_after(self.plan, clicks, stored);
                if plan != self.plan {
                    (self.plan, self.legs) = (plan, Legs::All);
                }
            }
            Field::Legs => {
                let number = match self.legs {
                    Legs::All => 0,
                    Legs::Leg(number) => number,
                };
                let to = number
                    .saturating_add_signed(clicks.into())
                    .min(legs.saturating_sub(1));
                self.legs = if to == 0 { Legs::All } else { Legs::Leg(to) };
            }
            Field::From | Field::To => {
                let mut name = match *entry {
                    Entry::Name(name) => name,
                    Entry::Nothing | Entry::Number(_) => NameEntry::of(None),
                };
                name.turn(clicks);
                self.found = index.follow(&mut name);
                *entry = Entry::Name(name);
            }
            _ => {
                let begun = match *entry {
                    Entry::Number(number) => Some(number),
                    Entry::Nothing | Entry::Name(_) => field.entry(&self.manual, by),
                };
                if let Some(mut number) = begun {
                    number.turn(clicks);
                    *entry = Entry::Number(number);
                }
            }
        }
    }

    /// Highlights another one of several waypoints with the same name. False: none are shown.
    fn turn_duplicates(&mut self, clicks: i8, index: Index<'_>) -> bool {
        let Some(all) = &mut self.duplicates else {
            return false;
        };
        if let Some(now) = index.turned(all, clicks) {
            *all = now;
        }
        true
    }

    /// Confirms what is entered at the cursor, which goes on to the next field. What cannot be stays there to be
    /// corrected.
    pub(crate) fn enter(&mut self, index: Index<'_>, counted: &Counted) {
        if let Some(all) = self.duplicates.take() {
            self.confirm(index.confirm_of(&all));
            return;
        }
        match self.cursor {
            None => {}
            Some((_, Entry::Nothing)) => self.go(1),
            Some((_, Entry::Name(name))) => {
                self.confirm(index.confirm(name.ident(), self.found.as_ref()));
            }
            Some((field, Entry::Number(number))) => {
                let by = self.entered(counted);
                if field.accept(number.number(), &mut self.manual, by) {
                    self.go(1);
                }
            }
        }
    }

    fn confirm(&mut self, what: Confirmed) {
        match what {
            Confirmed::It(waypoint) => self.choose(Chosen::of(&waypoint)),
            Confirmed::Several(all) => self.duplicates = Some(all),
            Confirmed::Another(found) => {
                // It is shown first, as the crew has not seen it.
                self.found = Some(found);
                if let Some((_, entry)) = &mut self.cursor {
                    *entry = Entry::Name(NameEntry::of(Some(found.waypoint.ident)));
                }
            }
            Confirmed::Nobody | Confirmed::Unreadable => {}
        }
    }

    /// Takes back: the window with the waypoints of one name goes, or what is entered.
    pub(crate) fn clear(&mut self) {
        if self.duplicates.take().is_none() {
            self.drop_unconfirmed();
        }
    }

    const fn entered(&self, counted: &Counted) -> Entered {
        Entered::new(&counted.setup, counted.instruments.pressure)
    }

    /// How many points the plan has that is chosen. A stored one has to be looked at first.
    fn count(&self, active: &FlightPlan) -> usize {
        if self.plan == 0 {
            return active.navigation().plan().legs().len();
        }
        let looked = self.looked.filter(|looked| looked.of.0 == self.plan);
        looked.map_or(0, |looked| looked.legs)
    }

    /// Looks at the stored plan that is chosen, if there is something new to it.
    pub(crate) fn look(
        &mut self,
        counted: &Counted,
        stored: Option<&mut StoredPlans>,
        (database, now): (&dyn NavDb, Time),
    ) {
        let place = self.plan.checked_sub(1).filter(|_| self.is_open);
        let (Some(place), Some(stored)) = (place, stored) else {
            return;
        };
        let variation = counted.setup.units.north.everywhere(counted.plan.variation);
        let of = (self.plan, self.legs, variation, stored.changes());
        let is_known = |looked: Looked| looked.of == of && is_fresh(looked.at, now);
        if self.looked.is_some_and(is_known) {
            return;
        }
        let plan = stored.look(place, database);
        let named = plan.map(|plan| ways::of_stored(plan, self.legs, variation));
        self.looked = Some(Looked {
            of,
            named: named.unwrap_or_default(),
            legs: plan.map_or(0, |plan| plan.legs().len()),
            at: now,
        });
    }

    /// What the page shows.
    pub(crate) fn page(&self, sources: &Sources<'_>) -> Option<TripPage> {
        if !self.is_open {
            return None;
        }
        let counted = sources.counted;
        let clock = counted.setup.time;
        let variation = counted.setup.units.north.everywhere(counted.plan.variation);
        let ground = counted.plan.whereabouts(sources.now, sources.readings);
        let (is_reckoned, here) = (ground.is_reckoned(), ground.either().at);
        let inputs = match self.mode {
            Mode::Automatic => automatic(sources),
            Mode::Manual => self.manual,
        };
        let Named { ends, way } = if self.is_by_waypoints {
            Named {
                ends: self.ends.map(Chosen::end),
                way: ways::between(self.ends.map(|end| end.at(here)), variation),
            }
        } else if self.plan == 0 {
            ways::of_active(&counted.plan, self.legs, here, variation)
        } else {
            self.looked.map(|looked| looked.named).unwrap_or_default()
        };
        let time = told(
            sources.readings.utc,
            UnitKind::SatelliteReceiver,
            1,
            sources.now,
        );
        let day_s = counted
            .utility
            .time_of_day()
            .and_then(|utc| begins_s(&time, utc));
        let setting = inputs.setting;
        Some(TripPage {
            mode: self.mode,
            is_by_waypoints: self.is_by_waypoints,
            plan: self.plan,
            legs: self.legs,
            ends,
            inputs,
            departure: inputs.departure.and_then(|utc| clock.time_of_day(utc)),
            setting: setting.map(|setting| setting.in_unit(counted.instruments.pressure)),
            told_in: (clock.format, counted.instruments.pressure),
            is_speed_reckoned: is_reckoned && self.mode == Mode::Automatic,
            is_way_reckoned: is_reckoned && ends.contains(&End::Here),
            trip: inputs.trip(&way, day_s, clock),
            fuel: inputs.fuel(&way),
            other: inputs.other(),
            cursor: self.cursor.map(|(field, entry)| Cursor {
                field,
                entry,
                is_dark: is_dark(sources.now),
            }),
            duplicates: self.duplicates,
            way: ground.map(|ground| {
                let ground = ground.seen_from(counted.setup.units.north);
                let to = self.duplicates.as_ref().and_then(Duplicates::chosen);
                to.map(|to| Ahead::straight(to.at, ground.here(), ground.east.valid()))
                    .unwrap_or_default()
            }),
        })
    }
}

/// Where the active leg begins and ends. One without a waypoint at its beginning is flown from where the aircraft
/// was, for which its place stands. Basis of that: assumed.
fn ends_of_the_active_leg(plan: &FlightPlan) -> [Chosen; 2] {
    let Some(to) = plan.flown_to() else {
        return [Chosen::Nothing; 2];
    };
    let from = plan
        .navigation()
        .active()
        .and_then(|active| active.from_leg());
    let from = from.and_then(|id| plan.end_of(id));
    let [from, to] = [from, Some(to)].map(|end| end.map(|end| end.point));
    let of = |point: NavPoint| Chosen::Waypoint(point.ident, point.at);
    [
        from.map_or(Chosen::Here, of),
        to.map_or(Chosen::Nothing, of),
    ]
}
