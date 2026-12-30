// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether a receiver will vouch for its place at a waypoint around the time of arrival.
//!
//! Not here yet: the lists from which the crew can take the waypoint, requirement SYS-132, and that an approach is not
//! activated without this, SYS-130.

use core::time::Duration;

use avionics_base::calendar::Date;
use avionics_base::earth::{FEET_PER_NM, LatLon};
use avionics_base::navdata::PointKind;
use avionics_base::outlook::{Asked, Outlook};

use crate::dead_reckoning::Placed;
use crate::deck::Almanac;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::setup::{North, TimeSetting};
use crate::trip_page::{Chosen, End};
use crate::unit::Act;
use crate::user_page::Entry as NameEntry;
use crate::utility::{SOME_DAY, other_day, turned};
use crate::waypoint::{Duplicates, Index, Naming, Settled};

/// So long before the arrival and after it a receiver has to vouch for its place, and so far apart are the times at
/// which that is asked: 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction has the first, and the
/// second is assumed.
const AROUND_S: f64 = 15.0 * 60.0;
const APART_S: f64 = 5.0 * 60.0;
const TIMES: u8 = 7;
/// No further off than that a place may be on an approach, which begins at the waypoint.
const LIMIT_NM: f64 = 0.3;
/// How far the aircraft may move before a prediction for `P.POS` is cleared. Basis: assumed.
const MOVED_NM: f64 = 1.0;
/// The highest hour and the highest minute.
const HIGHEST: [u8; 2] = [23, 59];

/// A field of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    /// The waypoint.
    Waypoint,
    /// The time of arrival.
    Time,
    /// The date of arrival.
    Date,
    /// The button that asks.
    Compute,
}

impl Field {
    /// All of them from the top.
    const ALL: [Self; 4] = [Self::Waypoint, Self::Time, Self::Date, Self::Compute];

    /// So many fields further, and none beyond the first and the last.
    fn after(self, clicks: i8) -> Self {
        let place = Self::ALL.iter().position(|one| *one == self);
        let to = place
            .unwrap_or_default()
            .saturating_add_signed(clicks.into());
        let to = to.min(Self::ALL.len().saturating_sub(1));
        Self::ALL.get(to).copied().unwrap_or(self)
    }
}

/// What is being entered in the field of the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Entry {
    /// Nothing.
    #[default]
    Nothing,
    /// The name of a waypoint.
    Name(NameEntry),
    /// Hours and minutes, and which of the two has the cursor.
    Clock([u8; 2], usize),
    /// A day, and which of its day, its month and its year has the cursor.
    Day(Date, usize),
}

/// What is known of the waypoint at the time of arrival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Verdict {
    /// Nothing yet.
    #[default]
    Unknown,
    /// It is being worked out.
    Runs,
    /// The receiver will vouch for its place.
    Available,
    /// It will not at some time.
    Unavailable,
}

impl Verdict {
    /// What the button says.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unknown => "Compute RAIM?",
            Self::Runs => "Computing Availability",
            Self::Available => "RAIM Available",
            Self::Unavailable => "RAIM not Available",
        }
    }
}

/// What the box shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prediction {
    /// The waypoint.
    pub waypoint: End,
    /// The time of arrival since midnight, in the form that the crew has chosen.
    pub time: Option<Duration>,
    /// The date of arrival, in the same form.
    pub date: Option<Date>,
    /// What the button says.
    pub verdict: Verdict,
    /// The field of the cursor, and what the crew enters there.
    pub cursor: Option<(Field, Entry)>,
    /// The waypoints with one name, among which the crew has to choose.
    pub duplicates: Option<Duplicates>,
    /// The way to the one of them that is highlighted.
    pub way: Placed<Ahead>,
}

/// How far it is with the times at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Rests(Verdict),
    Runs {
        at: LatLon,
        arrival_s: f64,
        next: u8,
    },
}

/// What the display remembers of the box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Work {
    waypoint: Chosen,
    /// Whether the chosen waypoint is a user waypoint, whose place can move or go away.
    is_own: bool,
    /// Where the aircraft was when the current `P.POS` prediction was started.
    asked_at: Option<LatLon>,
    time: Option<Duration>,
    date: Option<Date>,
    /// The form in which these two are told.
    setting: TimeSetting,
    cursor: Option<(Field, Entry)>,
    naming: Naming,
    state: State,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            waypoint: Chosen::Here,
            is_own: false,
            asked_at: None,
            time: None,
            date: None,
            setting: TimeSetting::default(),
            cursor: None,
            naming: Naming::default(),
            state: State::Rests(Verdict::Unknown),
        }
    }
}

impl Work {
    pub(super) fn show(&self, ground: Placed<Whereabouts>, north: North) -> Prediction {
        Prediction {
            waypoint: self.waypoint.end(),
            time: self.time,
            date: self.date,
            verdict: match self.state {
                State::Rests(verdict) => verdict,
                State::Runs { .. } => Verdict::Runs,
            },
            cursor: self.cursor,
            duplicates: self.naming.duplicates(),
            way: self.naming.way(ground, north),
        }
    }

    /// The cursor goes, and what was not confirmed.
    pub(super) fn leave(&mut self) {
        self.drop_unconfirmed();
        self.cursor = None;
    }

    /// What is entered and is not confirmed goes. The cursor stays.
    pub(super) fn drop_unconfirmed(&mut self) {
        self.naming = Naming::default();
        if let Some((_, entry)) = &mut self.cursor {
            *entry = Entry::Nothing;
        }
    }

    /// Whether the crew can take the place of the aircraft now.
    pub(super) const fn is_at_the_waypoint(&self) -> bool {
        matches!(self.cursor, Some((Field::Waypoint, _)))
    }

    /// Takes the place of the aircraft. The cursor stays, and the crew confirms it by the key that goes on.
    pub(super) fn choose_here(&mut self) {
        self.drop_unconfirmed();
        self.waypoint = Chosen::Here;
        self.is_own = false;
        self.asked_at = None;
        // What was found at another place of the aircraft says nothing of this one.
        self.state = State::Rests(Verdict::Unknown);
    }

    /// Does what a hand does there, with the aircraft `here`. False: it is for something else.
    pub(super) fn hand(&mut self, act: Act, index: Index<'_>, here: Option<LatLon>) -> bool {
        let has_cursor = self.cursor.is_some();
        match act {
            Act::PushFms => {
                self.leave();
                self.cursor = (!has_cursor).then_some((Field::Waypoint, Entry::Nothing));
            }
            Act::LargeFms(clicks) if has_cursor => self.large(clicks, index),
            Act::SmallFms(clicks) if has_cursor => self.small(clicks, index),
            Act::Enter if has_cursor => self.enter(index, here),
            Act::Clear if has_cursor => {
                if !self.naming.clear() {
                    self.drop_unconfirmed();
                }
            }
            _ => return false,
        }
        true
    }

    fn go_to(&mut self, field: Field) {
        self.drop_unconfirmed();
        self.cursor = Some((field, Entry::Nothing));
    }

    /// Turns the large ring: to another letter or number of what is entered, or else to another field.
    fn large(&mut self, clicks: i8, index: Index<'_>) {
        if self.naming.turn_duplicates(clicks, index) {
            return;
        }
        let to = |place: usize, last: usize| {
            let to = place.saturating_add_signed(clicks.into());
            to.min(last)
        };
        match &mut self.cursor {
            Some((_, Entry::Name(name))) => name.go(clicks),
            Some((_, Entry::Clock(_, place))) => *place = to(*place, 1),
            Some((_, Entry::Day(_, place))) => *place = to(*place, 2),
            Some((field, Entry::Nothing)) => *field = field.after(clicks),
            None => {}
        }
    }

    /// Turns the small ring: another letter or number at the cursor.
    fn small(&mut self, clicks: i8, index: Index<'_>) {
        if self.naming.turn_duplicates(clicks, index) || clicks == 0 {
            return;
        }
        let Some((field, entry)) = &mut self.cursor else {
            return;
        };
        match field {
            Field::Waypoint => {
                let name = match *entry {
                    Entry::Name(name) => Some(name),
                    _ => None,
                };
                *entry = Entry::Name(self.naming.turn(name, clicks, index));
            }
            Field::Time => {
                let (mut clock, place) = match *entry {
                    Entry::Clock(clock, place) => (clock, place),
                    _ => (self.time.map(clock).unwrap_or_default(), 0),
                };
                if let Some((number, highest)) = clock.iter_mut().zip(HIGHEST).nth(place) {
                    *number = turned(*number, highest, clicks);
                }
                *entry = Entry::Clock(clock, place);
            }
            Field::Date => {
                let (day, place) = match *entry {
                    Entry::Day(day, place) => (day, place),
                    _ => (self.date.unwrap_or(SOME_DAY), 0),
                };
                *entry = Entry::Day(other_day(day, place, clicks), place);
            }
            Field::Compute => {}
        }
    }

    /// Confirms what is entered at the cursor, which goes on to the next field. What cannot be stays there to be
    /// corrected.
    fn enter(&mut self, index: Index<'_>, here: Option<LatLon>) {
        if let Some(settled) = self.naming.enter_duplicates(index) {
            self.settle(settled);
            return;
        }
        let was = (self.time, self.date);
        match self.cursor {
            None => return,
            Some((Field::Compute, _)) => {
                self.ask(here);
                return;
            }
            Some((field, Entry::Nothing)) => {
                self.go_to(field.after(1));
                return;
            }
            Some((_, Entry::Name(name))) => {
                let settled = self.naming.enter(name, index);
                self.settle(settled);
                return;
            }
            Some((_, Entry::Clock([hours, minutes], _))) => {
                let hours = Duration::from_secs(3_600).saturating_mul(hours.into());
                let minutes = Duration::from_secs(60).saturating_mul(minutes.into());
                self.time = Some(hours.saturating_add(minutes));
                self.go_to(Field::Date);
            }
            // It is no day of the calendar.
            Some((_, Entry::Day(day, _))) if day.begins_s().is_none() => return,
            Some((_, Entry::Day(day, _))) => {
                self.date = Some(day);
                self.go_to(Field::Compute);
            }
        }
        if was != (self.time, self.date) {
            self.state = State::Rests(Verdict::Unknown);
            self.asked_at = None;
        }
    }

    fn settle(&mut self, settled: Settled) {
        if let (Some(name), Some((_, entry))) = (settled.name, &mut self.cursor) {
            *entry = Entry::Name(name);
        }
        if let Some(waypoint) = settled.waypoint {
            let to = Chosen::of(&waypoint);
            let is_own = waypoint.kind == PointKind::User;
            if (self.waypoint, self.is_own) != (to, is_own) {
                self.state = State::Rests(Verdict::Unknown);
                self.asked_at = None;
            }
            self.waypoint = to;
            self.is_own = is_own;
            self.go_to(Field::Time);
        }
    }

    /// The moment of arrival, in seconds since 1970, once the crew has said all of it.
    fn arrival_s(&self) -> Option<f64> {
        self.setting.instant(self.date?, self.time?)
    }

    /// Begins to ask for the times around the arrival. Without all that goes in, the cursor goes to what lacks.
    fn ask(&mut self, here: Option<LatLon>) {
        let at = self.waypoint.at(here);
        match (at, self.arrival_s(), self.state) {
            (_, _, State::Runs { .. }) => {}
            (None, _, _) => self.go_to(Field::Waypoint),
            (_, None, _) if self.time.is_none() => self.go_to(Field::Time),
            (_, None, _) => self.go_to(Field::Date),
            (Some(at), Some(arrival_s), State::Rests(_)) => {
                self.asked_at = (self.waypoint == Chosen::Here).then_some(at);
                self.state = State::Runs {
                    at,
                    arrival_s,
                    next: 0,
                };
            }
        }
    }

    /// Asks for one of the times, if any is left. An almanac that does not answer has said nothing of the satellites.
    pub(super) fn step(&mut self, almanac: Option<Almanac>) {
        let State::Runs {
            at,
            arrival_s,
            next,
        } = self.state
        else {
            return;
        };
        let asked = Asked {
            at,
            unix_s: arrival_s - AROUND_S + APART_S * f64::from(next),
        };
        let answer = almanac.and_then(|almanac| almanac(asked));
        let next = next.saturating_add(1);
        self.state = match answer.filter(|answer| answer.asked == asked) {
            None => State::Rests(Verdict::Unknown),
            Some(answer) if !is_enough(&answer) => State::Rests(Verdict::Unavailable),
            Some(_) if next == TIMES => State::Rests(Verdict::Available),
            Some(_) => State::Runs {
                at,
                arrival_s,
                next,
            },
        };
    }

    /// Follows movement away from a `P.POS` prediction and edits or deletion of a chosen user waypoint.
    pub(super) fn follow(&mut self, here: Option<LatLon>, index: Index<'_>) {
        if self.waypoint == Chosen::Here
            && let (Some(asked_at), Some(at)) = (self.asked_at, here)
            && at.distance_nm(asked_at) > MOVED_NM
        {
            self.asked_at = None;
            self.state = State::Rests(Verdict::Unknown);
        }
        if self.is_own
            && let Chosen::Waypoint(ident, at) = self.waypoint
        {
            match index.own_point(ident) {
                Some(point) if point.at == at => {}
                Some(point) => {
                    self.waypoint = Chosen::Waypoint(ident, point.at);
                    self.state = State::Rests(Verdict::Unknown);
                }
                None => {
                    self.waypoint = Chosen::Nothing;
                    self.is_own = false;
                    self.state = State::Rests(Verdict::Unknown);
                }
            }
        }
    }

    /// Goes by this form of the time, in which it is `now` this time and this date. The arrival begins with them.
    pub(super) fn tell(
        &mut self,
        setting: TimeSetting,
        (time, date): (Option<Duration>, Option<Date>),
    ) {
        if self.setting != setting {
            // It is the same moment, told in another way.
            if let Some(arrival) = self.arrival_s() {
                let (day, of_day) = setting.told(arrival);
                self.date = Some(day);
                self.time = of_day;
            } else if let Some(entered) = self.time {
                self.time = self
                    .setting
                    .universal(entered)
                    .and_then(|utc| setting.time_of_day(utc));
            }
            self.setting = setting;
            self.drop_unconfirmed();
        }
        let whole = |time: Duration| {
            let minutes = time.as_secs() / 60;
            Duration::from_secs(minutes.saturating_mul(60))
        };
        self.time = self.time.or_else(|| time.map(whole));
        self.date = self.date.or(date);
    }
}

/// Hours and minutes of this time since midnight.
fn clock(time: Duration) -> [u8; 2] {
    let minutes = time.as_secs() / 60;
    [minutes / 60, minutes % 60].map(|number| u8::try_from(number).unwrap_or_default())
}

/// Whether the receiver vouches there for a place that is good enough for an approach.
fn is_enough(answer: &Outlook) -> bool {
    let off = answer.place.and_then(|place| place.protection);
    off.is_some_and(|off| off.across.0 <= LIMIT_NM * FEET_PER_NM)
}
