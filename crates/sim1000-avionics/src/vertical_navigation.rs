// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Vertical navigation: the way down along the flight plan to the altitudes at which its waypoints are to be
//! crossed.
//!
//! The path itself is that of the core. Here is which altitudes count, whether the crew wants to be led down,
//! how far from the course that is still so, and when the crew is told. There is one for the whole deck, as
//! there is one flight plan.
//!
//! Not here yet: heights by the pressure at a field, a parallel track, and that the path of an approach takes the place of
//! this one.

mod altitudes;
mod by_hand;
mod followed;
mod numbers;
mod on_map;
mod profile;

use avionics_base::navdata::FixRole;
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::{
    Aircraft, CrewAltitude, Descent, DescentPath, LegId, NoDescent, Part, Plan, PlanLeg, Profile,
};

use crate::altitude_entry::CrossingAltitude;
use crate::chimes::Sounds;
use crate::engine_strip::Counted;
use crate::flight_plan::{FlightPlan, LEGS, Navigation};
use crate::instruments::Sea;
use crate::system_messages::Bar;
use crate::voices::Saying;
pub use altitudes::PointAltitude;
pub(crate) use altitudes::{is_open, leads_down};
pub use by_hand::ProfileField;
use numbers::Numbers;
pub use numbers::VerticalNumbersError;
pub(crate) use on_map::WayDown;
pub use on_map::{Constraint, ConstraintKind};
pub use profile::{Until, VerticalProfile};

/// How the aircraft lies to the path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// How far the path lies above the aircraft. One is the second dot.
    pub above: f64,
    /// The rate of climb that leads to the target from here, feet per minute: below nothing. None while nobody
    /// knows how fast the aircraft comes there.
    pub required_fpm: Option<f64>,
}

/// The way down as the flight display shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VerticalPath {
    /// The altitude to which it leads.
    pub target: CrossingAltitude,
    /// How the aircraft lies to it. None: it is too high to come down in time, and the target alone is left.
    pub line: Option<Line>,
}

/// Why there is nothing to follow down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Without {
    /// The crew does not want it.
    Cancelled,
    /// The place of the aircraft is only reckoned.
    Reckoned,
    /// One display stands in for the other, and the crew flies direct to no altitude.
    InReversion,
    /// Nobody knows how the aircraft lies to its course.
    NoTrack,
    /// It is too far beside its course.
    BesideCourse,
    /// It goes in another direction.
    OffTrack,
    /// It is lower than the target already.
    TooLow,
    /// The path itself says why.
    Path(NoDescent),
}

/// A path that is there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    leg: LegId,
    target: CrossingAltitude,
    /// None: the target cannot be reached any more.
    descent: Option<Descent>,
}

/// A descent that the crew has begun at once.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Begun {
    /// It leads to the end of this leg.
    leg: LegId,
    /// How low that was then.
    altitude: CrossingAltitude,
    /// The angle that the crew has chosen since.
    angle_deg: Option<f64>,
}

/// The way down that the deck keeps. The default is what the crew finds after the power has come: it is led down,
/// requirement VNV-095.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct VerticalNavigation {
    is_cancelled: bool,
    /// By what flight levels were told in feet in the last step.
    sea: Sea,
    /// Where the aircraft was then, how high and how fast.
    aircraft: Aircraft,
    /// The path with the numbers for it, once it was looked for.
    path: Option<(Numbers, DescentPath)>,
    /// Where the path leads, also while the aircraft is where it cannot be followed.
    way: Option<Way>,
    /// Whether it can be followed.
    found: Result<Way, Without>,
    /// The descent that the crew has begun at once.
    begun: Option<Begun>,
    /// How many direct courses the plan had had in the last step.
    directs: u32,
    /// The leg to the end of which the path leads that the crew sees, or saw before there was none to follow.
    shows: Option<LegId>,
    /// The voice has not said yet that the descent begins soon.
    is_due: bool,
    speaks: bool,
}

impl Default for VerticalNavigation {
    fn default() -> Self {
        Self {
            is_cancelled: false,
            sea: Sea::default(),
            aircraft: Aircraft::default(),
            path: None,
            way: None,
            found: Err(Without::Path(NoDescent::NoCrossing)),
            begun: None,
            directs: 0,
            shows: None,
            is_due: false,
            speaks: false,
        }
    }
}

/// The altitude at which the end of this leg is to be crossed. What an arrival or an approach has published counts by
/// itself, and what the crew has entered or confirmed. A departure and a missed approach climb, so that theirs do not:
/// requirement VNV-097. Behind the final fix the path of the approach leads down.
pub(crate) fn designated(plan: &Plan<LEGS>, leg: &PlanLeg) -> Option<CrossingAltitude> {
    let counts = match (leg.crew_altitude(), leg.part()) {
        (CrewAltitude::Off, _) => false,
        (_, Part::Approach) => !leg.role().is_missed() && !is_behind_final(plan, leg),
        (CrewAltitude::Own(_) | CrewAltitude::Level(_), _) => true,
        (CrewAltitude::Published, part) => part == Part::Arrival,
    };
    CrossingAltitude::of(leg.crew_altitude(), leg.leg().altitude).filter(|_| counts)
}

/// The same in feet, as the altimeter shows them.
fn designated_ft(plan: &Plan<LEGS>, leg: &PlanLeg, sea: Sea) -> Option<f64> {
    match designated(plan, leg)? {
        CrossingAltitude::Feet(ft) => Some(ft),
        CrossingAltitude::Level(level) => sea.above(f64::from(level) * 100.0),
    }
}

/// The leg with this number: the one that is flown, as a direct course to it can have an altitude of its own, or
/// another one of the plan.
fn leg_of(navigation: &Navigation, id: LegId) -> Option<&PlanLeg> {
    let flown = navigation.active().map(|active| active.leg());
    let mut legs = flown.into_iter().chain(navigation.plan().legs());
    legs.find(|leg| leg.id() == id)
}

/// Whether this leg is one of the approach that comes behind its final fix.
fn is_behind_final(plan: &Plan<LEGS>, leg: &PlanLeg) -> bool {
    let of_approach = plan.part(Part::Approach).iter();
    let mut behind = of_approach.skip_while(|one| one.role() != FixRole::Final);
    behind.next().is_some() && behind.any(|one| one.id() == leg.id())
}

impl VerticalNavigation {
    /// Whether the crew wants to be led down.
    pub(crate) const fn is_on(&self) -> bool {
        !self.is_cancelled
    }

    /// Begins to lead the crew down, or ends it. What was chosen for a path goes with it. Basis of that: assumed,
    /// requirement VNV-098.
    pub(crate) fn turn(&mut self, on: bool) {
        *self = Self {
            is_cancelled: !on,
            found: if on {
                self.found
            } else {
                Err(Without::Cancelled)
            },
            ..Self::default()
        };
    }

    /// Forgets the flight before. Whether the crew wants to be led down stays.
    pub(crate) fn new_flight(&mut self) {
        self.turn(self.is_on());
        self.found = Self::default().found;
    }

    /// What the path has at the end of each leg. None before the first step.
    fn profile(&self, navigation: &Navigation) -> Option<Profile<LEGS>> {
        let (_, path) = self.path?;
        let plan = navigation.plan();
        Some(path.profile(navigation, |leg| designated_ft(plan, leg, self.sea)))
    }

    /// What the flight display shows of it.
    pub(crate) fn shown(&self) -> Option<VerticalPath> {
        let way = self.found.ok().filter(|way| self.shows == Some(way.leg))?;
        let (numbers, _) = self.path?;
        let line = way.descent.map(|descent| Line {
            above: -descent.above_path_ft / numbers.two_dots_ft,
            required_fpm: descent.needed_fpm.map(|fpm| -fpm),
        });
        Some(VerticalPath {
            target: way.target,
            line,
        })
    }

    /// Whether the box at the top of the flight display says that the descent begins within a minute.
    pub(crate) fn begins_soon(&self) -> bool {
        let way = self.found.ok().filter(|way| self.shows == Some(way.leg));
        let descent = way.and_then(|way| way.descent);
        descent.is_some_and(|descent| !descent.has_begun)
    }

    /// Whether an altitude that is ahead cannot be reached any more, so that the way leads to the one behind it, or
    /// nowhere.
    pub(crate) fn is_out_of_reach(&self) -> bool {
        self.found
            .is_ok_and(|way| way.descent.is_none_or(|descent| descent.unable.is_some()))
    }

    /// What keeps the crew from being led down to an altitude that is ahead, where the crew is told of that.
    ///
    /// Where the aircraft flies is a reason only while the path would be shown: requirement VNV-111.
    pub(crate) fn bar(&self) -> Option<Bar> {
        let would_be_shown = || {
            let path = self.path.zip(self.way);
            path.is_some_and(|((numbers, _), way)| {
                self.is_near(&numbers, &way) && !is_too_low(&numbers, &way)
            })
        };
        match self.found {
            Err(Without::BesideCourse) if would_be_shown() => Some(Bar::BesideCourse),
            Err(Without::OffTrack) if would_be_shown() => Some(Bar::OffTrack),
            Err(Without::Path(NoDescent::Gap(_))) => Some(Bar::Leg),
            _ => None,
        }
    }

    /// Whether the voice says so in this step.
    pub(crate) const fn speaks(&self) -> bool {
        self.speaks
    }

    /// Goes on to where the aircraft is now. `is_heard` is false while the voice says something else.
    fn step(
        &mut self,
        plan: &FlightPlan,
        aircraft: &Aircraft,
        is_in_reversion: bool,
        is_heard: bool,
    ) -> Result<(), VerticalNumbersError> {
        self.speaks = false;
        self.aircraft = *aircraft;
        let (numbers, mut path) = match self.path {
            Some(path) => path,
            None => {
                let numbers = Numbers::load()?;
                (numbers, DescentPath::new(numbers.rules))
            }
        };
        self.path = Some((numbers, path));
        if self.is_cancelled {
            return Ok(());
        }
        self.keep_what_counts(plan, &mut path);
        let way = find(&mut path, plan, aircraft, self.sea);
        let leads_elsewhere = way
            .ok()
            .and_then(|way| way.descent)
            .is_some_and(|descent| !descent.is_direct);
        if leads_elsewhere && self.begun.take().is_some() {
            // The altitude is behind or out of reach, and the path to it does not come back with another one there.
            path.forget();
        }
        self.way = way.ok();
        self.found = way.and_then(|way| follow(&numbers, plan, way, is_in_reversion));
        self.path = Some((numbers, path));
        // While there is nothing to follow for a time it stays known what the crew was told of.
        let before = self.shows;
        if let Ok(way) = &self.found {
            self.shows = self.is_near(&numbers, way).then_some(way.leg);
        }
        let is_new = self.shows != before;
        self.is_due = (is_new || self.is_due) && self.begins_soon();
        self.speaks = self.is_due && is_heard;
        self.is_due &= !is_heard;
        Ok(())
    }

    /// Forgets what the crew has chosen for the path once it does not count any more. A direct course has its way down
    /// by the usual angle, and a descent that has begun at once was one to the altitude of then. An angle that the crew
    /// has chosen on the way down is one for every altitude: requirement VNV-110.
    fn keep_what_counts(&mut self, plan: &FlightPlan, path: &mut DescentPath) {
        let navigation = plan.navigation();
        let is_as_it_was = |begun: &Begun| {
            let leg = leg_of(navigation, begun.leg);
            leg.and_then(|leg| designated(navigation.plan(), leg)) == Some(begun.altitude)
        };
        let ended = self.begun.filter(|begun| !is_as_it_was(begun));
        let is_same_course = self.directs == plan.directs();
        self.directs = plan.directs();
        if ended.is_none() && is_same_course {
            return;
        }
        path.forget();
        self.begun = None;
        let chosen = ended.filter(|_| is_same_course);
        if let Some((leg, angle_deg)) = chosen.and_then(|begun| Some((begun.leg, begun.angle_deg?)))
        {
            path.choose_angle(leg, angle_deg).ok();
        }
    }

    /// Whether the crew sees this path: from a minute before it begins, and until it lies well ahead again.
    fn is_near(&self, numbers: &Numbers, way: &Way) -> bool {
        let is_shown = self.shows == Some(way.leg);
        way.descent.is_none_or(|descent| {
            let more_s = if is_shown { numbers.again_s } else { 0.0 };
            let until_s = numbers.before_s + more_s;
            let is_soon = descent.top_s.is_some_and(|seconds| seconds <= until_s);
            (descent.has_begun || is_soon) && self.leads_down(numbers, way, &descent)
        })
    }

    /// Whether the aircraft is so much higher than where the path ends that it comes down on it, or was so before.
    fn leads_down(&self, numbers: &Numbers, way: &Way, descent: &Descent) -> bool {
        self.shows == Some(way.leg) || descent.above_crossing_ft > numbers.least_ft
    }
}

/// Looks for the way down.
fn find(
    path: &mut DescentPath,
    plan: &FlightPlan,
    aircraft: &Aircraft,
    sea: Sea,
) -> Result<Way, Without> {
    let navigation = plan.navigation();
    if plan.is_reckoning() {
        return Err(Without::Reckoned);
    }
    let its = navigation.plan();
    let found = path.step(navigation, aircraft, |leg| designated_ft(its, leg, sea));
    let (crossing, descent) = match found {
        Ok(descent) => (descent.crossing, Some(descent)),
        Err(NoDescent::Unable(crossing)) => (crossing, None),
        Err(why) => return Err(Without::Path(why)),
    };
    let target = leg_of(navigation, crossing.leg).and_then(|leg| designated(its, leg));
    Ok(Way {
        leg: crossing.leg,
        target: target.unwrap_or(CrossingAltitude::Feet(crossing.ft)),
        descent,
    })
}

/// Whether the aircraft is where it can be followed: 02177-03b#tab-2-2.
fn follow(
    numbers: &Numbers,
    plan: &FlightPlan,
    way: Way,
    is_in_reversion: bool,
) -> Result<Way, Without> {
    let is_direct = || {
        let active = plan.navigation().active();
        let flown = active.filter(|active| active.direct().is_some());
        flown.is_some_and(|active| active.leg().id() == way.leg)
            || way.descent.is_some_and(|descent| descent.is_direct)
    };
    if is_in_reversion && !is_direct() {
        return Err(Without::InReversion);
    }
    let [beside_nm, off_deg] = plan.off_the_line().ok_or(Without::NoTrack)?;
    if beside_nm > numbers.beside_nm {
        return Err(Without::BesideCourse);
    }
    if off_deg > numbers.off_deg {
        return Err(Without::OffTrack);
    }
    if is_too_low(numbers, &way) {
        return Err(Without::TooLow);
    }
    Ok(way)
}

/// Whether the aircraft is so far below the target that nothing leads down to it.
fn is_too_low(numbers: &Numbers, way: &Way) -> bool {
    way.descent
        .is_some_and(|descent| descent.above_crossing_ft < -numbers.below_ft)
}

impl Counted {
    /// What the crew is to hear of the instruments and of the way down after the last step.
    pub(crate) fn sounds(&self) -> Sounds {
        let sounds = self.instruments.sounds();
        let descends = self.vertical.speaks().then_some(Saying::VerticalTrack);
        Sounds {
            says: sounds.says.or(descends),
            ..sounds
        }
    }

    /// Goes on with the way down, once a step and after the instruments, whose altitude it goes by.
    pub(crate) fn lead_down(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        is_in_reversion: bool,
    ) -> Result<(), VerticalNumbersError> {
        let altitude = self.altitude_above_sea(now, readings);
        let ground = self.plan.whereabouts(now, readings).either();
        let aircraft = Aircraft {
            at: ground.at,
            altitude_ft: altitude.map(|altitude| altitude.0),
            ground_kt: ground.ground_speed.valid().map(|speed| speed.0),
        };
        let is_heard = !self.instruments.minimum.speaks();
        self.vertical.sea = self.sea();
        self.vertical
            .step(&self.plan, &aircraft, is_in_reversion, is_heard)
    }
}

#[cfg(test)]
mod tests;
