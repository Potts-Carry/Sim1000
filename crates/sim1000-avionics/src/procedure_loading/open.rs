// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is remembered of the page while it is open, and what the page shows of it.

use avionics_base::memory::Ident;
use avionics_base::navdata::{Airport, NavDb, NavPoint, ProcedureKind};
use avionics_plan::{LoadedProcedure, Plan, PlanEnd};

use super::choices::{Choices, Runways, Titles, Transitions};
use super::minimum::Set;
use super::sequence::{Legs, alone, sequence};
use super::{Choice, Cursor, Item, LINES, LoadingPage, Over, Selection, Sequence, Titled, Trouble};
use crate::approach_radio;
use crate::around::Around;
use crate::flight_plan::{FlightPlan, LEGS};
use crate::map::Viewed;
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::waypoint::{Found, Search, Waypoint};

/// What is remembered of the page of one display while it is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Loading {
    pub(super) kind: ProcedureKind,
    /// The number with which the stored plan was opened that it is for. None: it is for the plan that is flown.
    stored: Option<u32>,
    /// It is for no plan: the procedures of the airport are only looked at.
    pub(super) is_viewed: bool,
    pub(super) has_cursor: bool,
    pub(super) cursor: Cursor,
    pub(super) search: Search,
    pub(super) airport: Option<Found>,
    pub(super) selection: Option<Selection>,
    pub(super) list: Option<Choice>,
    pub(super) frequency: Option<(Ident, u32)>,
    pub(super) sequence: Sequence,
    /// Why the legs of what is highlighted cannot be shown. It is said once the crew wants to go on with it.
    pub(super) fault: Option<Trouble>,
    pub(super) over: Option<Over>,
    pub(super) has_menu: bool,
    /// What the crew has set for the approach that is chosen.
    pub(super) set: Set,
}

/// A procedure with all that the plan takes of it.
pub(super) struct Whole {
    pub(super) procedure: LoadedProcedure,
    /// Where a plan begins or ends with it.
    pub(super) end: PlanEnd,
    pub(super) legs: Legs,
    /// The legs as the page shows them.
    pub(super) sequence: Sequence,
}

/// All that a list has.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one at a time"
)]
pub(super) enum Items {
    Titles(Titles),
    Runways(Runways),
    Transitions(Transitions),
}

/// The airport to which a procedure of this kind belongs by the `plan`: that where it begins, or that where it ends.
fn fitting(kind: ProcedureKind, plan: &FlightPlan) -> Option<NavPoint> {
    let own = plan.navigation().plan();
    if kind != ProcedureKind::Departure {
        return plan.destination().cloned();
    }
    let first = own.legs().first().and_then(|leg| leg.point());
    let first = || first.filter(|point| point.is_airport());
    let origin = own.origin().map(|end| &end.airport);
    origin.or_else(first).cloned()
}

impl Loading {
    /// The page with the airport that fits the `plan`. Without one its field is empty, which is assumed.
    pub(crate) fn new(kind: ProcedureKind, plan: &FlightPlan, database: &dyn NavDb) -> Self {
        let airport = fitting(kind, plan).map(|point| {
            // A plan can have come from somewhere that knows less of the airport than the database.
            let mut known = None;
            let take = &mut |airport: &Airport<'_>| known = Some(airport.point.clone());
            database.airport(&point.ident, take).ok();
            Waypoint::of_the_database(&known.unwrap_or(point), database)
        });
        Self::at(kind, airport)
    }

    /// The page with this `airport`, of which nothing is chosen yet.
    pub(super) fn at(kind: ProcedureKind, airport: Option<Waypoint>) -> Self {
        Self {
            kind,
            stored: None,
            is_viewed: false,
            has_cursor: true,
            cursor: Cursor::Airport,
            search: Search::whole(airport.map(|airport| airport.ident)),
            airport: airport.map(Found::alone),
            selection: None,
            list: None,
            frequency: None,
            sequence: Sequence::default(),
            fault: None,
            over: None,
            has_menu: false,
            set: Set::default(),
        }
    }

    /// The same for the stored plan that was opened with this number, if there is one.
    pub(crate) const fn into_stored(mut self, number: Option<u32>) -> Self {
        self.stored = number;
        self
    }

    /// For which stored plan it is. None: for the one that is flown.
    pub(crate) const fn stored(&self) -> Option<u32> {
        self.stored
    }

    /// Whether something can be loaded into the plan that is flown.
    pub(crate) const fn is_flown(&self) -> bool {
        self.stored.is_none() && !self.is_viewed
    }

    /// What is chosen on it.
    pub(crate) const fn kind(&self) -> ProcedureKind {
        self.kind
    }

    /// Whether a list is open on it.
    pub(crate) const fn has_list(&self) -> bool {
        self.list.is_some()
    }

    /// The page, for the plan that it is to go into, with the minimum altitude that is in force. Of a stored plan it has
    /// none.
    pub(crate) fn page(
        &self,
        (plan, in_force): (&FlightPlan, Option<(&Minimum, &MinimumOf)>),
        zero_ft: i16,
        is_dark: bool,
    ) -> LoadingPage {
        let is_entering = self.cursor == Cursor::Airport && !self.search.is_whole();
        let is_approach = self.kind == ProcedureKind::Approach;
        let in_force = in_force.filter(|_| is_approach);
        let minimum = in_force.map(|in_force| self.page_minimum(plan, in_force, zero_ft));
        LoadingPage {
            kind: self.kind,
            is_viewed: self.is_viewed,
            has_cursor: self.has_cursor,
            cursor: self.cursor,
            is_dark: is_dark && is_entering,
            search: self.search,
            airport: self.airport,
            selection: self.selection,
            has_none: self.fault == Some(Trouble::NoneThere),
            list: self.list,
            minimum,
            frequency: self.frequency,
            sequence: self.sequence,
            over: self.over,
            has_menu: self.has_menu,
        }
    }
}

impl Loading {
    /// What the database has for the airport.
    pub(super) fn choices<'a>(&self, around: &'a Around<'_>) -> Option<Choices<'a>> {
        Some(Choices {
            database: around.database,
            airport: self.airport?.waypoint.ident,
            kind: self.kind,
        })
    }

    /// Takes what is highlighted, and with it the first of what comes behind it. What cannot be told of it stands
    /// empty.
    pub(super) fn choose(&mut self, item: Item, around: &Around<'_>) {
        let is_same = |own: Selection| match item {
            Item::Title(to) => (to.title, to.nth) == (own.titled.title, own.titled.nth),
            Item::Runway(_) | Item::Transition(_) => true,
        };
        if !self.selection.is_some_and(is_same) {
            self.set = Set::default();
        }
        let whole = self.completed(item, around);
        let looked = whole.and_then(|selection| self.look(&selection, 0, around));
        self.selection = whole.ok().or_else(|| self.alone(item));
        (self.sequence, self.frequency, self.fault) = match looked {
            Ok(whole) => (whole.sequence, radio(&whole, around), None),
            Err(trouble) => (Sequence::default(), None, Some(trouble)),
        };
    }

    /// Asks the database again for what is chosen. Where the page shows something else than there is now, in its legs or
    /// in how the approach guides and by which aid, it shows that from now on, and nothing is confirmed.
    pub(super) fn look_again(&mut self, around: &Around<'_>) -> Result<Whole, Trouble> {
        let own = self.selection.ok_or(Trouble::Changed)?;
        let looked = self.look(&own, self.sequence.above, around);
        let whole = looked.inspect_err(|trouble| {
            if *trouble == Trouble::Changed {
                self.choose(Item::Title(own.titled), around);
            }
        })?;
        let titled = Titled {
            guidance: whole.procedure.guidance,
            ..own.titled
        };
        let frequency = radio(&whole, around);
        let is_as_shown = (titled, frequency) == (own.titled, self.frequency);
        if is_as_shown && whole.sequence.is_as(&self.sequence) {
            return Ok(whole);
        }
        self.selection = Some(Selection { titled, ..own });
        (self.sequence, self.frequency, self.fault) = (whole.sequence, frequency, None);
        Err(Trouble::Changed)
    }

    /// What is chosen when nothing is known but this `item`.
    fn alone(&self, item: Item) -> Option<Selection> {
        let before = self.selection;
        match item {
            Item::Title(titled) => Some(Selection {
                titled,
                runway: None,
                transition: None,
            }),
            Item::Runway(runway) => before.map(|before| Selection { runway, ..before }),
            Item::Transition(transition) => before.map(|before| Selection {
                transition,
                ..before
            }),
        }
    }

    fn completed(&self, item: Item, around: &Around<'_>) -> Result<Selection, Trouble> {
        let choices = self.choices(around).ok_or(Trouble::Changed)?;
        let is_arrival = self.kind == ProcedureKind::Arrival;
        let (titled, runway, transition) = match item {
            Item::Title(titled) => (titled, None, None),
            Item::Runway(runway) => {
                let own = self.selection.ok_or(Trouble::Changed)?;
                let kept = is_arrival.then_some(own.transition);
                (own.titled, Some(runway), kept)
            }
            Item::Transition(transition) => {
                let own = self.selection.ok_or(Trouble::Changed)?;
                let kept = (!is_arrival).then_some(own.runway);
                (own.titled, kept, Some(transition))
            }
        };
        let first_runway = |transition| {
            let all = choices.runways(&titled, transition)?;
            all.first().copied().ok_or(Trouble::Changed)
        };
        let first_transition = |runway| {
            let all = choices.transitions(&titled, runway)?;
            all.first().copied().ok_or(Trouble::Changed)
        };
        let (runway, transition) = if is_arrival {
            let transition = transition.map_or_else(|| first_transition(None), Ok)?;
            let runway = runway.map_or_else(|| first_runway(Some(transition)), Ok)?;
            (runway, transition)
        } else {
            let runway = runway.map_or_else(|| first_runway(None), Ok)?;
            let transition = transition.map_or_else(|| first_transition(Some(runway)), Ok)?;
            (runway, transition)
        };
        Ok(Selection {
            titled,
            runway,
            transition,
        })
    }

    /// The airport whose procedures these are.
    pub(crate) fn airport(&self) -> Option<&Waypoint> {
        self.airport.as_ref().map(|found| &found.waypoint)
    }

    /// The procedure that is chosen, as far as there is one.
    pub(crate) fn seen_on_map(&self) -> Option<Viewed> {
        let airport = self.airport()?.ident;
        Some(Viewed::Procedure(self.kind, airport, self.selection?))
    }

    /// A plan with nothing but that.
    pub(crate) fn preview(&self, around: &Around<'_>) -> Result<Plan<LEGS>, Trouble> {
        let selection = self.selection.as_ref().ok_or(Trouble::Changed)?;
        let (procedure, end, legs) = self.find(selection, around)?;
        alone(&procedure, &end, &legs)
    }

    /// Asks the database for the whole of it, with so many legs above those in sight.
    pub(super) fn look(
        &self,
        selection: &Selection,
        above: usize,
        around: &Around<'_>,
    ) -> Result<Whole, Trouble> {
        let (procedure, end, legs) = self.find(selection, around)?;
        let plan = alone(&procedure, &end, &legs)?;
        let variation = around.north.everywhere(around.plan.variation);
        let sequence = sequence(&plan, (procedure.kind, &legs), variation, above);
        Ok(Whole {
            procedure,
            end,
            legs,
            sequence,
        })
    }

    fn find(
        &self,
        selection: &Selection,
        around: &Around<'_>,
    ) -> Result<(LoadedProcedure, PlanEnd, Legs), Trouble> {
        let choices = self.choices(around).ok_or(Trouble::Changed)?;
        let Selection {
            titled,
            runway,
            transition,
        } = selection;
        let procedure = choices.procedure(titled, *runway, *transition)?;
        let legs = choices.legs(&procedure)?;
        let airport = self.airport().ok_or(Trouble::Changed)?.point();
        let end = choices.end(airport, procedure.0.runway)?;
        Ok((procedure.0, end, legs))
    }

    /// Everything there is to choose from in the box of this `cursor`.
    pub(super) fn items(&self, cursor: Cursor, around: &Around<'_>) -> Result<Items, Trouble> {
        let choices = self.choices(around).ok_or(Trouble::Changed)?;
        if cursor == Cursor::Title {
            return choices.titles().map(Items::Titles);
        }
        let own = self.selection.ok_or(Trouble::Changed)?;
        let is_arrival = self.kind == ProcedureKind::Arrival;
        if cursor == Cursor::Runway {
            let transition = is_arrival.then_some(own.transition);
            let runways = choices.runways(&own.titled, transition)?;
            return Ok(Items::Runways(runways));
        }
        let runway = (!is_arrival).then_some(own.runway);
        let transitions = choices.transitions(&own.titled, runway)?;
        Ok(Items::Transitions(transitions))
    }
}

/// The station of an approach, to which the radios are tuned for it.
fn radio(whole: &Whole, around: &Around<'_>) -> Option<(Ident, u32)> {
    let procedure = Some(&whole.procedure).filter(|one| one.kind == ProcedureKind::Approach)?;
    let station = approach_radio::station(around.database, &procedure.airport, &procedure.key);
    let station = station.ok().flatten()?;
    Some((station.letters, station.khz))
}

impl Items {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Titles(all) => all.len(),
            Self::Runways(all) => all.len(),
            Self::Transitions(all) => all.len(),
        }
    }

    pub(super) fn get(&self, place: usize) -> Option<Item> {
        match self {
            Self::Titles(all) => all.get(place).copied().map(Item::Title),
            Self::Runways(all) => all.get(place).copied().map(Item::Runway),
            Self::Transitions(all) => all.get(place).copied().map(Item::Transition),
        }
    }

    /// The place of what is chosen already, or the first one.
    pub(super) fn place_of(&self, own: Option<&Selection>) -> usize {
        let is_it = |place: &usize| match (self.get(*place), own) {
            (Some(Item::Title(titled)), Some(own)) => titled == own.titled,
            (Some(Item::Runway(runway)), Some(own)) => runway == own.runway,
            (Some(Item::Transition(transition)), Some(own)) => transition == own.transition,
            _ => false,
        };
        (0..self.len()).find(is_it).unwrap_or_default()
    }

    /// The lines in sight with this one highlighted. No more of them move than that needs, `above` which so many
    /// were.
    pub(super) fn seen(&self, selected: usize, above: usize) -> Choice {
        let all = self.len();
        let selected = selected.min(all.saturating_sub(1));
        let lowest = selected.saturating_add(1).saturating_sub(LINES);
        let above = above.clamp(lowest, selected);
        let mut lines = [None; LINES];
        for (below, line) in lines.iter_mut().enumerate() {
            *line = self.get(above.saturating_add(below));
        }
        Choice {
            lines,
            above,
            all,
            selected,
        }
    }
}

impl Choice {
    /// What is highlighted.
    pub(super) fn chosen(&self) -> Option<Item> {
        let line = self.selected.checked_sub(self.above)?;
        self.lines.get(line).copied().flatten()
    }
}
