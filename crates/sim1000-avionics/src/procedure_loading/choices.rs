// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which departures, arrivals and approaches an airport has, for which runways, and with which transitions.
//!
//! The database has a departure and an arrival once for each of its runways. Here those of one title are one, and
//! where two have the title and the runway too, the list has the title twice: nothing is guessed. A visual approach
//! is not in the database: there is one for each end of a runway.

use core::cmp::Ordering;
use core::ops::ControlFlow;

use avionics_base::memory::{Ident, List};
use avionics_base::navdata::{ApproachGuidance, NavDb, NavPoint, ProcedureHead, ProcedureKind};
use avionics_plan::{EndRunway, LoadedProcedure, PlanEnd, ProcedureName};

use super::{Titled, Trouble};

/// So many lines can a list have. The busiest airports of the United States need about half of them, for some fifty
/// published approaches and the visual one to each end of a runway.
const MOST: usize = 128;
/// So many transitions of one procedure, and so many runways: there both are about twice as many as any airport has.
const TRANSITIONS: usize = 64;
const RUNWAYS: usize = 32;

/// How a visual approach is called, before its runway.
pub(super) const VISUAL: &str = "VISUAL";
/// The transition with which that begins at its first waypoint.
pub(super) const STRAIGHT: &str = "STRAIGHT";

pub(super) type Titles = List<Titled, MOST>;
/// None: it serves every runway.
pub(super) type Runways = List<Option<Ident>, RUNWAYS>;
/// None: there is none, or with an approach the crew is led to its final course.
pub(super) type Transitions = List<Option<ProcedureName>, TRANSITIONS>;

/// A line of the list.
#[derive(Clone, Copy)]
struct Row {
    titled: Titled,
    /// The runway for which it comes first in the database.
    runway: Option<Ident>,
    /// Those that it serves, a bit for each by the places in which the database brings them.
    serves: u32,
}

/// The procedures of one kind at one airport.
#[derive(Clone, Copy)]
pub(super) struct Choices<'a> {
    pub(super) database: &'a dyn NavDb,
    pub(super) airport: Ident,
    pub(super) kind: ProcedureKind,
}

impl Choices<'_> {
    /// Goes through all of the database.
    pub(super) fn each(
        &self,
        mut take: impl FnMut(&ProcedureHead<'_>) -> Result<(), Trouble>,
    ) -> Result<(), Trouble> {
        let mut taken = Ok(false);
        let found = self
            .database
            .procedures(&self.airport, usize::MAX, &mut |head| {
                if head.kind != self.kind {
                    return ControlFlow::Continue(());
                }
                taken = take(head).map(|()| true);
                if taken.is_err() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            });
        let has_some = taken?;
        // One that covers nothing there says nothing, and what it has left out would be missed.
        let is_told = found.is_ok_and(|found| found.left_out == 0 && (found.covered || has_some));
        is_told.then_some(()).ok_or(Trouble::Unreadable)
    }

    /// The one in the database with the key and the transition of `another`. None: it is not there.
    pub(super) fn keyed(
        &self,
        another: &LoadedProcedure,
    ) -> Result<Option<LoadedProcedure>, Trouble> {
        let mut found = None;
        self.each(|head| {
            if another.key == *head.key && self.has_transition(head, another.transition) {
                let transition = another.transition.as_ref().map(|name| name.as_str());
                let published = LoadedProcedure::of(self.airport, head, transition);
                found = Some(published.map_err(|_| Trouble::TooMany)?);
            }
            Ok(())
        })?;
        Ok(found)
    }

    /// Goes through those that are one with `titled`.
    fn each_of(
        &self,
        titled: &Titled,
        mut take: impl FnMut(&ProcedureHead<'_>, Option<Ident>) -> Result<(), Trouble>,
    ) -> Result<(), Trouble> {
        let mut seen = Runways::new();
        self.each(|head| {
            if head.title != titled.title.as_str() {
                return Ok(());
            }
            let runway = runway(head)?;
            let nth = self.nth(seen.iter().copied(), runway);
            seen.push(runway).map_err(|_| Trouble::TooMany)?;
            if nth == titled.nth {
                take(head, runway)
            } else {
                Ok(())
            }
        })
    }

    /// How many of one title were `seen` before this one that are not one with it. Each approach is one by itself.
    fn nth(&self, seen: impl Iterator<Item = Option<Ident>>, runway: Option<Ident>) -> usize {
        let is_approach = self.kind == ProcedureKind::Approach;
        seen.filter(|one| is_approach || *one == runway).count()
    }

    /// The lines of the list, in the order of the database. A departure and an arrival have one for all their runways, or
    /// it would be too long for a large airport.
    fn rows(&self) -> Result<List<Row, MOST>, Trouble> {
        let mut runways = Runways::new();
        let mut rows: List<Row, MOST> = List::new();
        self.each(|head| {
            let title = ProcedureName::new(head.title).map_err(|_| Trouble::TooMany)?;
            let runway = runway(head)?;
            let place = runways.iter().position(|one| *one == runway);
            let place = place.unwrap_or(runways.len());
            if place == runways.len() {
                runways.push(runway).map_err(|_| Trouble::TooMany)?;
            }
            let bit = u32::try_from(place).ok();
            let bit = bit.and_then(|place| 1_u32.checked_shl(place));
            let bit = bit.ok_or(Trouble::TooMany)?;
            let is_approach = self.kind == ProcedureKind::Approach;
            let has_it = |row: &&Row| is_approach || row.serves & bit != 0;
            let nth = {
                let alike = rows.iter().filter(|row| row.titled.title == title);
                alike.filter(has_it).count()
            };
            let mut there = rows.iter_mut();
            let own = there.find(|row| row.titled.title == title && row.titled.nth == nth);
            if let Some(own) = own {
                own.serves |= bit;
                return Ok(());
            }
            let titled = Titled {
                title,
                guidance: head.guidance,
                nth,
            };
            let row = Row {
                titled,
                runway,
                serves: bit,
            };
            rows.push(row).map_err(|_| Trouble::TooMany)
        })?;
        Ok(rows)
    }

    /// What the crew can choose from, in the order of the list.
    pub(super) fn titles(&self) -> Result<Titles, Trouble> {
        let mut rows = self.rows()?;
        if self.kind == ProcedureKind::Approach {
            self.each_end(|end| {
                let titled = visual(end.ident)?;
                if rows.iter().any(|one| one.titled.title == titled.title) {
                    return Ok(());
                }
                let row = Row {
                    titled,
                    runway: Some(end.ident),
                    serves: 0,
                };
                rows.push(row).map_err(|_| Trouble::TooMany)
            })?;
        }
        let mut titles = Titles::new();
        let mut last = None;
        // The next one of the order each time: the list is short, and nothing here is sorted in place.
        for _ in 0..rows.len() {
            let order = |a: &Row, b: &Row| order(self.kind, [a, b]);
            let behind = |row: &&Row| last.is_none_or(|last| order(row, last).is_gt());
            let Some(next) = rows.iter().filter(behind).min_by(|a, b| order(a, b)) else {
                break;
            };
            titles.push(next.titled).map_err(|_| Trouble::TooMany)?;
            last = Some(next);
        }
        if titles.is_empty() {
            return Err(Trouble::NoneThere);
        }
        Ok(titles)
    }

    /// Where a plan begins with this procedure, or where it ends. A departure for one runway leads from there, as in
    /// 02177-03b#fig-5-69, and the others lead to the airport.
    pub(super) fn end(&self, airport: NavPoint, runway: Option<Ident>) -> Result<PlanEnd, Trouble> {
        let mut end = PlanEnd::at(airport);
        let runway = runway.filter(|_| self.kind == ProcedureKind::Departure);
        if let Some(runway) = runway {
            self.each_end(|its| {
                if number(&its.ident) == number(&runway) {
                    end.runway = Some(EndRunway {
                        ident: threshold(&runway)?,
                        ..*its
                    });
                }
                Ok(())
            })?;
        }
        Ok(end)
    }

    /// Goes through the ends of the runways, each of which has a visual approach.
    fn each_end(
        &self,
        mut take: impl FnMut(&EndRunway) -> Result<(), Trouble>,
    ) -> Result<(), Trouble> {
        let mut taken = Ok(());
        let is_there = self.database.airport(&self.airport, &mut |airport| {
            let mut ends = airport.runways.iter().flat_map(|runway| &runway.ends);
            taken = ends.try_for_each(|end| {
                let end = EndRunway::try_from(end).map_err(|_| Trouble::TooMany)?;
                take(&end)
            });
        });
        taken?;
        is_there.map(drop).map_err(|_| Trouble::Unreadable)
    }

    /// The end of the runway to which this visual approach leads.
    pub(super) fn visual_end(&self, titled: &Titled) -> Result<Option<EndRunway>, Trouble> {
        let mut found = None;
        self.each_end(|end| {
            if visual(end.ident)?.title == titled.title {
                found = Some(*end);
            }
            Ok(())
        })?;
        Ok(found)
    }

    /// The runways for which there is one, and of those only the ones with this `transition` if one is given.
    pub(super) fn runways(
        &self,
        titled: &Titled,
        transition: Option<Option<ProcedureName>>,
    ) -> Result<Runways, Trouble> {
        let mut runways = Runways::new();
        self.each_of(titled, |head, runway| {
            if transition.is_none_or(|name| self.has_transition(head, name)) {
                put(&mut runways, runway)?;
            }
            Ok(())
        })?;
        if runways.is_empty()
            && let Some(end) = self.own_visual(titled)?
        {
            put(&mut runways, Some(end.ident))?;
        }
        Ok(runways)
    }

    /// The transitions of the one for this `runway`, or of all of them together. An approach has also the way
    /// without one, which stands first: assumed.
    pub(super) fn transitions(
        &self,
        titled: &Titled,
        runway: Option<Option<Ident>>,
    ) -> Result<Transitions, Trouble> {
        let mut transitions = Transitions::new();
        let mut is_there = false;
        self.each_of(titled, |head, its| {
            if runway.is_some_and(|runway| runway != its) {
                return Ok(());
            }
            is_there = true;
            if self.kind == ProcedureKind::Approach || head.transitions.is_empty() {
                put(&mut transitions, None)?;
            }
            head.transitions.iter().try_for_each(|name| {
                let name = ProcedureName::new(name).map_err(|_| Trouble::TooMany)?;
                put(&mut transitions, Some(name))
            })
        })?;
        if !is_there && self.own_visual(titled)?.is_some() {
            let straight = ProcedureName::new(STRAIGHT).map_err(|_| Trouble::TooMany)?;
            for way in [Some(straight), None] {
                transitions.push(way).map_err(|_| Trouble::TooMany)?;
            }
        }
        Ok(transitions)
    }

    fn has_transition(&self, head: &ProcedureHead<'_>, wanted: Option<ProcedureName>) -> bool {
        match wanted {
            Some(wanted) => head.transitions.iter().any(|name| wanted == **name),
            None => self.kind == ProcedureKind::Approach || head.transitions.is_empty(),
        }
    }

    /// The end of the runway, if this is a visual approach that is not in the database.
    fn own_visual(&self, titled: &Titled) -> Result<Option<EndRunway>, Trouble> {
        let is_visual = titled.guidance == ApproachGuidance::Visual;
        if self.kind == ProcedureKind::Approach && is_visual {
            self.visual_end(titled)
        } else {
            Ok(None)
        }
    }

    /// What the plan is to be called by. True: it is in the database, and not made here.
    pub(super) fn procedure(
        &self,
        titled: &Titled,
        runway: Option<Ident>,
        transition: Option<ProcedureName>,
    ) -> Result<(LoadedProcedure, bool), Trouble> {
        let mut found = None;
        self.each_of(titled, |head, its| {
            if its == runway && self.has_transition(head, transition) {
                let transition = transition.as_ref().map(|name| name.as_str());
                let loaded = LoadedProcedure::of(self.airport, head, transition);
                found = Some(loaded.map_err(|_| Trouble::TooMany)?);
            }
            Ok(())
        })?;
        if let Some(found) = found {
            return Ok((found, true));
        }
        let end = self.own_visual(titled)?.ok_or(Trouble::Changed)?;
        let own = LoadedProcedure {
            airport: self.airport,
            key: titled.title,
            title: titled.title,
            kind: self.kind,
            guidance: titled.guidance,
            transition,
            runway: Some(end.ident),
            is_changed: false,
        };
        Ok((own, false))
    }
}

fn runway(head: &ProcedureHead<'_>) -> Result<Option<Ident>, Trouble> {
    let runway = head.runway.map(Ident::new).transpose();
    runway.map_err(|_| Trouble::TooMany)
}

/// Puts what is not there yet where its order has it. What stands for all, or for none, comes first.
fn put<T: Ord + Clone, const N: usize>(list: &mut List<T, N>, item: T) -> Result<(), Trouble> {
    if list.contains(&item) {
        return Ok(());
    }
    let at = list.iter().position(|one| *one > item);
    list.insert(at.unwrap_or(list.len()), item)
        .map_err(|_| Trouble::TooMany)
}

/// A runway without the letters that some put before it.
fn number(runway: &Ident) -> &str {
    runway.as_str().trim_start_matches("RW")
}

/// What the waypoint at the threshold of this `runway` is called.
pub(crate) fn threshold(runway: &Ident) -> Result<Ident, Trouble> {
    Ident::written(format_args!("RW{}", number(runway))).map_err(|_| Trouble::TooMany)
}

/// The visual approach to this runway.
fn visual(runway: Ident) -> Result<Titled, Trouble> {
    let title = ProcedureName::written(format_args!("{VISUAL} {}", number(&runway)));
    Ok(Titled {
        title: title.map_err(|_| Trouble::TooMany)?,
        guidance: ApproachGuidance::Visual,
        nth: 0,
    })
}

/// Departures and arrivals stand by their names, and approaches by their aids and then by their runways, as in
/// 02177-03b#fig-5-72 and #fig-5-74. Where the aids come that these do not show is assumed.
fn order(kind: ProcedureKind, [a, b]: [&Row; 2]) -> Ordering {
    let by = |Row { titled, runway, .. }: &Row| {
        let of_an_approach = || (rank(titled.title.as_str()), *runway);
        let first = (kind == ProcedureKind::Approach).then(of_an_approach);
        (first, titled.title, titled.nth)
    };
    by(a).cmp(&by(b))
}

/// The place of an approach in the list, by the aid after which it is called.
fn rank(title: &str) -> usize {
    const AIDS: [&[&str]; 6] = [
        &["ILS"],
        &["LOC", "LDA", "SDF", "IGS"],
        &["RNAV", "RNP", "GPS", "GLS"],
        &["VOR", "TACAN"],
        &["NDB"],
        &[VISUAL],
    ];
    let is_of = |aids: &&[&str]| aids.iter().any(|aid| title.starts_with(aid));
    AIDS.iter().position(is_of).unwrap_or(AIDS.len())
}
