// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plans that the crew has stored.
//!
//! They lie outside of the [deck](crate::deck::Deck), and whoever hosts it lends them to each step: a deck is
//! copied whenever a flight may be taken back, and these are larger than it by far. So a flight that is taken back
//! does not take them back. A step works on one of them, or looks through all places once.
//!
//! Of a procedure its name is stored. Its legs, what it is called and how it guides come from the database again whenever
//! the plan is taken out.
//!
//! Not here yet: what the crew has changed in a procedure, which comes back as it is published, and the points that a
//! new database no longer has.

use core::time::Duration;

use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{PointKind, ProcedureKind};
use avionics_base::time::Time;
use avionics_plan::{
    Catalogue, CatalogueRefusal, LegSource, MemoryShelf, NoSuchPlace, Numbers, Plan, PlanRefusal,
    Shelf, StoredAltitude, StoredPlan, UnitNumber,
};

use crate::flight_plan::{FlightPlan, LEGS, RULES, STORED_NUMBERS, Variation};
pub use crate::plan_comment::PlanComment;
use crate::procedure_loading::{Trouble, again};
use crate::waypoint::Index;

/// How many of them there can be.
pub const PLANS: usize = 99;

/// What a plan is called.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlanName {
    /// What the crew has written. It is empty where the crew has written nothing.
    pub comment: PlanComment,
    /// Where the plan begins and ends, by which it is called then: its airports, and without them its first and
    /// its last point. That the points stand in is assumed.
    pub ends: [Option<Ident>; 2],
}

impl PlanName {
    fn of(stored: &StoredPlan<LEGS>) -> Self {
        let points = stored.legs.items();
        let first = points.first().map(|leg| leg.point.ident);
        // A plan with one point ends nowhere.
        let has_way = points.len() > 1 || stored.origin.is_some();
        let last = points.last().map(|leg| leg.point.ident);
        let [from, to] = [&stored.origin, &stored.destination];
        let [from, to] = [from, to].map(|end| end.as_ref().map(|end| end.airport.ident));
        Self {
            comment: PlanComment::new(&stored.name).unwrap_or_default(),
            ends: [from.or(first), to.or(last.filter(|_| has_way))],
        }
    }
}

/// What there is to tell of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlanInfo {
    /// Where it begins and ends, as in its [name](PlanName::ends).
    pub ends: [Option<Ident>; 2],
    /// How long the way along its waypoints is, in nautical miles. None where the plan cannot be read,
    /// and with a gap in the way.
    pub nm: Option<f64>,
}

/// Whether what was looked up in the database at `then` still counts. The database does not tell when it fails, comes back
/// or has another edition, so that it is asked again after a second. Basis: assumed.
pub(crate) fn is_fresh(then: Time, now: Time) -> bool {
    const SECOND: Duration = Duration::from_secs(1);
    now.since(then).is_some_and(|since| since < SECOND)
}

/// Why nothing was stored or changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredFault {
    /// Every place has a plan.
    Full,
    /// There is no plan at that place, or nothing in the one that is to be stored.
    Invalid,
    /// The database cannot be read, which has the legs of its procedures.
    Unreadable,
    /// The database does not have one of its procedures any more.
    NoProcedure,
    /// The database has more legs for its procedures now than there is room for in the plan.
    NoRoom,
    /// The crew has deleted a waypoint of its own that is in it, or gave that another name.
    NoWaypoint,
}

impl From<Trouble> for StoredFault {
    fn from(trouble: Trouble) -> Self {
        match trouble {
            Trouble::Changed | Trouble::NoneThere => Self::NoProcedure,
            Trouble::TooMany => Self::NoRoom,
            _ => Self::Unreadable,
        }
    }
}

impl From<CatalogueRefusal<NoSuchPlace>> for StoredFault {
    fn from(refusal: CatalogueRefusal<NoSuchPlace>) -> Self {
        match refusal {
            CatalogueRefusal::Full => Self::Full,
            CatalogueRefusal::NothingThere
            | CatalogueRefusal::Plan(_)
            | CatalogueRefusal::Fault(NoSuchPlace) => Self::Invalid,
        }
    }
}

/// The one that the crew looks at and changes on the page for that.
#[derive(Debug, PartialEq)]
struct Opened {
    /// It is changed as the active one is, and nobody flies it.
    plan: FlightPlan,
    place: usize,
    /// It is stored there. A blank one is not until it has a point.
    is_there: bool,
    /// How often one was opened, or deleted while it was.
    number: u32,
    /// Up to which of its changes it is stored.
    written: u32,
}

/// The places for them, counted from zero. They are large, more than a megabyte: keep them behind a pointer.
#[derive(Debug, PartialEq)]
pub struct StoredPlans {
    shelf: MemoryShelf<PLANS, LEGS>,
    /// What the plan at each place is called. None: it is free.
    names: [Option<PlanName>; PLANS],
    /// How often something was stored, changed or deleted here.
    changes: u32,
    /// The plan on its way to the shelf or back.
    lent: StoredPlan<LEGS>,
    /// The same with its legs.
    plan: Plan<LEGS>,
    opened: Opened,
    /// The active plan, for the time after a loss of power.
    active: active::Active,
}

impl Default for StoredPlans {
    fn default() -> Self {
        Self::new()
    }
}

impl StoredPlans {
    /// Every place is free.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            shelf: MemoryShelf::new(),
            names: [None; PLANS],
            changes: 0,
            lent: StoredPlan::new(),
            plan: Plan::new(RULES),
            opened: Opened {
                plan: FlightPlan::NONE,
                place: 0,
                is_there: false,
                number: 0,
                written: 0,
            },
            active: active::Active::NONE,
        }
    }

    /// What the plan at `place` is called. None: there is none.
    #[must_use]
    pub fn name(&self, place: usize) -> Option<&PlanName> {
        self.names.get(place)?.as_ref()
    }

    /// How many there are.
    #[must_use]
    pub fn used(&self) -> usize {
        self.names.iter().flatten().count()
    }

    /// How often something was stored, changed or deleted. It begins again after the last number.
    #[must_use]
    pub const fn changes(&self) -> u32 {
        self.changes
    }

    /// The plan at `place` as it is kept, for a host that writes them to a file. None: there is none.
    pub fn kept(&mut self, place: usize) -> Option<&StoredPlan<LEGS>> {
        self.name(place)?;
        self.shelf.read(place, &mut self.lent).ok()?;
        Some(&self.lent)
    }

    /// Puts back the plan that a host has read from a file, for the time before the first step.
    ///
    /// # Errors
    ///
    /// There is no such place, or it is no plan: there is nothing in it, or something that no crew could have stored.
    /// The place is as it was then.
    pub fn put_back(&mut self, place: usize, kept: &StoredPlan<LEGS>) -> Result<(), StoredFault> {
        let is_plan = self.plan.restore(kept, &mut STORED_NUMBERS.clone());
        if kept.is_empty() || is_plan.is_err() {
            return Err(StoredFault::Invalid);
        }
        self.lent.clone_from(kept);
        self.settle(place)
    }

    /// What there is to tell of the plan at `place`. None: there is none.
    pub(crate) fn info(&mut self, place: usize, index: Index<'_>) -> Option<PlanInfo> {
        let ends = self.name(place)?.ends;
        let plan = self.look(place, index);
        let way = plan.map(|plan| plan.distance(plan.to_landing()));
        let nm = way.filter(|way| way.is_whole).map(|way| way.nm);
        Some(PlanInfo { ends, nm })
    }

    /// The plan at `place`, for whoever only looks at it.
    pub(crate) fn look(&mut self, place: usize, index: Index<'_>) -> Option<&Plan<LEGS>> {
        self.name(place)?;
        // Nobody keeps the numbers of its legs.
        let mut numbers = Numbers::of(UnitNumber::ONLY);
        self.take_out((place, false), &mut numbers, index).ok()
    }

    /// Makes `plan` the one at `place`, with its procedures as the database has them and the waypoints of the crew
    /// where they are now. A procedure that is not there any more is left out, and a waypoint stays where it was. Then
    /// the reason comes back beside the plan: that of the procedure first, as nothing else tells the crew of it.
    fn read(
        &mut self,
        place: usize,
        numbers: &mut Numbers,
        index: Index<'_>,
    ) -> Result<Option<StoredFault>, StoredFault> {
        let mut catalogue = Catalogue::on(&mut self.shelf, &mut self.lent);
        catalogue.open(place, &mut self.plan, numbers)?;
        self.complete(numbers, index)
    }

    /// Gives the plan on its way back what is not kept with it, as [`Self::read`] says.
    fn complete(
        &mut self,
        numbers: &mut Numbers,
        index: Index<'_>,
    ) -> Result<Option<StoredFault>, StoredFault> {
        let has_all = take_up_own(&mut self.plan, index);
        let mut lacks = None;
        for kind in [
            ProcedureKind::Departure,
            ProcedureKind::Arrival,
            ProcedureKind::Approach,
        ] {
            let Some(procedure) = self.lent.procedure(kind) else {
                continue;
            };
            match again(procedure, index.database()).map_err(StoredFault::from) {
                Ok((published, legs)) => {
                    let done = self.plan.load(published, legs.items(), numbers);
                    done.map_err(|refusal| match refusal {
                        PlanRefusal::Full => StoredFault::NoRoom,
                        _ => StoredFault::Invalid,
                    })?;
                }
                Err(fault @ StoredFault::NoProcedure) => {
                    // The points that stood before a departure join the others. Without any there is nothing to do.
                    self.plan.remove_part(kind.into()).ok();
                    lacks = Some(fault);
                }
                Err(fault) => return Err(fault),
            }
        }
        Ok(lacks.or((!has_all).then_some(StoredFault::NoWaypoint)))
    }

    /// The first place without a plan.
    pub(crate) fn free(&self) -> Option<usize> {
        self.names.iter().position(Option::is_none)
    }

    /// The plan at `place`, or what it is when it is turned round, to be flown. Its legs get these `numbers`. The
    /// one that is stored stays as it is. One that lacks a procedure or a waypoint is not flown before the crew has
    /// looked at it.
    pub(crate) fn take_out(
        &mut self,
        (place, is_turned): (usize, bool),
        numbers: &mut Numbers,
        index: Index<'_>,
    ) -> Result<&Plan<LEGS>, StoredFault> {
        if let Some(lacks) = self.read(place, numbers, index)? {
            return Err(lacks);
        }
        if is_turned {
            self.plan.invert().map_err(|_| StoredFault::Invalid)?;
        }
        Ok(&self.plan)
    }

    /// Stores the plan at `place` a second time, at the first free one. Which place that is.
    pub(crate) fn copy(&mut self, place: usize) -> Result<usize, StoredFault> {
        let to = Catalogue::on(&mut self.shelf, &mut self.lent).copy(place)?;
        self.settle(to)?;
        Ok(to)
    }

    /// Stores `plan` at the first free place, with what the crew has written about it. Which place that is.
    pub(crate) fn store(&mut self, plan: &FlightPlan) -> Result<usize, StoredFault> {
        // A comment is shorter than a name can be.
        let name = Name::new(plan.comment()).unwrap_or_default();
        let plan = plan.navigation().plan();
        let place = Catalogue::on(&mut self.shelf, &mut self.lent).store(plan, name)?;
        self.settle(place)?;
        Ok(place)
    }

    /// Deletes the plan at `place`. The others keep their places. If it is opened that ends too: a flight that is
    /// taken back would store it again, at a place that another plan can have by then.
    pub(crate) fn delete(&mut self, place: usize) -> Result<(), StoredFault> {
        Catalogue::on(&mut self.shelf, &mut self.lent).remove(place)?;
        self.note(place, None);
        if self.opened.is_there && self.opened.place == place {
            self.opened.is_there = false;
            self.opened.number = self.opened.number.wrapping_add(1);
        }
        Ok(())
    }

    /// Deletes all of them.
    pub(crate) fn delete_all(&mut self) {
        for place in 0..PLANS {
            // Where none is there is nothing to delete.
            self.delete(place).ok();
        }
    }

    /// Opens the plan at `place`, or a blank one where there is none, whose courses are told by this `variation`.
    /// The number by which it is known until another one is opened, and why it lacks a procedure or a waypoint, if it
    /// does. It is stored without that procedure when it is [written](Self::write_opened) next.
    pub(crate) fn open(
        &mut self,
        place: usize,
        variation: Variation,
        index: Index<'_>,
    ) -> Result<(u32, Option<StoredFault>), StoredFault> {
        let is_there = self.name(place).is_some();
        let mut lacks = None;
        if is_there {
            lacks = self.read(place, &mut STORED_NUMBERS.clone(), index)?;
        }
        let comment = self.name(place).map(|name| name.comment);
        let opened = &mut self.opened;
        let taken = opened
            .plan
            .take(is_there.then_some(&self.plan), comment.unwrap_or_default());
        taken.map_err(|_| StoredFault::Invalid)?;
        opened.plan.variation = variation;
        (opened.place, opened.is_there) = (place, is_there);
        let changes = opened.plan.changes();
        opened.written = changes.wrapping_sub(u32::from(lacks.is_some()));
        opened.number = opened.number.wrapping_add(1);
        Ok((opened.number, lacks))
    }

    /// The plan that was opened with this `number`. None: another one was opened since, or it was deleted.
    pub(crate) fn opened(&mut self, number: u32) -> Option<&mut FlightPlan> {
        (self.opened.number == number).then_some(&mut self.opened.plan)
    }

    /// The place of that plan, and what it is called there. A blank one is not there yet and has no name.
    pub(crate) fn opened_at(&self, number: u32) -> Option<(usize, Option<&PlanName>)> {
        let Opened {
            place, is_there, ..
        } = self.opened;
        let name = self.name(place).filter(|_| is_there);
        (self.opened.number == number).then_some((place, name))
    }

    /// Stores what the crew has changed in it. Without a point it has no place any more, and a blank one goes to the
    /// next free place if another plan was stored at its own meanwhile. Where none is free it stays blank.
    pub(crate) fn write_opened(&mut self) -> Result<(), StoredFault> {
        let changes = self.opened.plan.changes();
        if self.opened.written == changes {
            return Ok(());
        }
        self.opened.written = changes;
        let place = self.opened.place;
        let is_blank = self.opened.plan.navigation().plan().legs().is_empty();
        if is_blank && self.opened.is_there {
            // The crew goes on with it as with a blank one.
            self.opened.is_there = false;
            return self.delete(place);
        }
        if is_blank {
            return Ok(());
        }
        if !self.opened.is_there && self.name(place).is_some() {
            let Some(free) = self.free() else {
                self.opened.plan.clear();
                return Err(StoredFault::Full);
            };
            self.opened.place = free;
        }
        self.opened.plan.navigation().plan().store(&mut self.lent);
        self.lent.name = Name::new(self.opened.plan.comment()).unwrap_or_default();
        self.settle(self.opened.place)?;
        self.opened.is_there = true;
        Ok(())
    }

    /// Writes the plan on its way to `place`, without the altitudes of the crew, which are not stored, and notes what
    /// it is called.
    fn settle(&mut self, place: usize) -> Result<(), StoredFault> {
        for at in 0..self.lent.legs.len() {
            let leg = self.lent.legs.items().get(at).copied();
            if let Some(mut leg) = leg.filter(|leg| leg.altitude != StoredAltitude::NONE) {
                leg.altitude = StoredAltitude::NONE;
                let range = at..at.saturating_add(1);
                // It takes the place of the one that is there.
                self.lent.legs.splice(range, &[leg]).ok();
            }
        }
        if let Some(end) = &mut self.lent.destination {
            end.altitude = StoredAltitude::NONE;
        }
        let written = self.shelf.write(place, &self.lent);
        written.map_err(|NoSuchPlace| StoredFault::Invalid)?;
        self.note(place, Some(PlanName::of(&self.lent)));
        Ok(())
    }

    fn note(&mut self, place: usize, name: Option<PlanName>) {
        if let Some(there) = self.names.get_mut(place) {
            *there = name;
        }
        self.changes = self.changes.wrapping_add(1);
    }
}

/// Puts the waypoints of the crew in a `plan` where they are now. False: one is not there any more, or it was moved and
/// a point lies at a distance along the way to it or from it, which does not move with it.
fn take_up_own(plan: &mut Plan<LEGS>, index: Index<'_>) -> bool {
    let mut has_all = true;
    for place in 0..plan.legs().len() {
        let leg = plan.legs().get(place);
        let leg = leg.filter(|leg| *leg.source() == LegSource::Own);
        let had = leg.and_then(|leg| Some((leg.id(), leg.point()?)));
        let Some((id, had)) = had.filter(|(_, had)| had.kind == PointKind::User) else {
            continue;
        };
        let now = index.own_point(had.ident);
        let is_there = match now {
            Some(now) if now.at == had.at => true,
            Some(now) if !has_offset(plan, place, had.ident) => plan.look_up(id, Some(now)).is_ok(),
            Some(_) | None => false,
        };
        has_all &= is_there;
    }
    has_all
}

/// Whether a point at a distance is measured from the waypoint with this `name` at this `place` of the plan, or lies on
/// the way beside it.
fn has_offset(plan: &Plan<LEGS>, place: usize, name: Ident) -> bool {
    let mut legs = plan.legs().iter().enumerate();
    legs.any(|(at, leg)| {
        matches!(leg.source(), LegSource::Along(way) if way.of == name || at.abs_diff(place) == 1)
    })
}

mod active;

#[cfg(test)]
pub(crate) mod tests;
