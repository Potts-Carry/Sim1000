// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is left of an approach by satellite when its corrections or its place are lost: 02177-03b#tab-5-18.
//!
//! Not here yet: which levels the approach publishes minimums for. The downgraded level is the one that the table
//! names as an example, requirement PRC-067.

use core::time::Duration;

use avionics_base::navdata::{FixRole, ProcedureKind};
use avionics_base::readings::{Position, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::Part;

use super::Approach;
use crate::flight_plan::FlightPlan;
use crate::integrity::is_sure;
use crate::system_messages::Loss;
use crate::unit::told;

/// For so long something is gone before the approach is another one: a gap between two words of the receiver takes no
/// approach away. Basis: assumed, PRC-122.
const LASTS: Duration = Duration::from_secs(3);
/// So many seconds before the final fix the approach is near it.
const NEAR_S: f64 = 60.0;

/// How far the aircraft is on the approach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// On the way to the final fix, and not near it.
    Ahead,
    /// Near it.
    Near,
    /// Behind it.
    Final,
}

/// What the satellites do not give any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gone {
    Corrections,
    /// The place, or that the receiver vouches for it.
    Place,
}

impl Gone {
    fn of(position: &Position) -> Option<Self> {
        if !is_sure(position) {
            return Some(Self::Place);
        }
        let is_corrected = position.is_corrected.known() != Some(false);
        (!is_corrected).then_some(Self::Corrections)
    }
}

/// What has become of the level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// It is the one that is published.
    Published,
    /// It is still that one, and cannot be relied on.
    Doubtful,
    /// The approach is flown on at this one.
    Fallen(Approach),
    /// The crew has to give up the approach at this one.
    GivenUp(Approach),
}

/// By what the aircraft is led down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Guide {
    Satellites,
    Nothing,
    /// The altimeter, once the crew has read that it is so.
    Air,
}

/// What is left of the approach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Service {
    /// What is gone, and since when.
    gone: Option<(Gone, Time)>,
    stands: Stands,
    pub(super) guide: Guide,
    /// The bar of the course is there. It is not until the crew has read why.
    pub(super) has_bar: bool,
    /// What the crew has not read yet.
    says: Option<Loss>,
}

impl Service {
    pub(super) const WHOLE: Self = Self {
        gone: None,
        stands: Stands::Published,
        guide: Guide::Satellites,
        has_bar: true,
        says: None,
    };

    /// The level at which an approach is flown that is `published` for another one or for this.
    pub(super) const fn level(&self, published: Approach) -> Approach {
        match self.stands {
            Stands::Fallen(level) | Stands::GivenUp(level) => level,
            Stands::Published | Stands::Doubtful => published,
        }
    }

    /// Its name is amber.
    pub(super) const fn is_doubtful(&self) -> bool {
        match self.stands {
            Stands::Doubtful | Stands::GivenUp(_) | Stands::Fallen(Approach::LnavVnav) => true,
            Stands::Published | Stands::Fallen(_) => false,
        }
    }

    /// Goes on to `now` with what is `gone` on an approach that is `published` for this level. `has_read`: the crew
    /// has read what was said.
    fn step(
        &mut self,
        now: Time,
        (published, stage): (Approach, Stage),
        gone: Option<Gone>,
        has_read: bool,
    ) {
        if has_read {
            self.go_on();
        }
        // These do without corrections.
        let does_without = matches!(published, Approach::Lnav | Approach::Visual);
        let gone = gone.filter(|gone| *gone != Gone::Corrections || !does_without);
        let is_that = |(what, since): &(Gone, Time)| Some(*what) == gone && *since <= now;
        let before = self.gone.filter(is_that);
        self.gone = before.or(gone.map(|gone| (gone, now)));
        let Some((gone, since)) = self.gone else {
            self.come_back(stage);
            return;
        };
        if now.since(since).is_none_or(|time| time < LASTS) {
            return;
        }
        match gone {
            _ if matches!(self.stands, Stands::GivenUp(_)) => {}
            Gone::Place if stage == Stage::Final => self.give_up(published),
            Gone::Place if self.stands == Stands::Published => self.doubt(None),
            Gone::Place => {}
            Gone::Corrections => self.lose_corrections(published, stage),
        }
    }

    /// The crew has read what was said, and the approach goes on with what is left.
    fn go_on(&mut self) {
        let said = self.says.take();
        let has_air = matches!(self.stands, Stands::Fallen(Approach::LnavVnav));
        if said == Some(Loss::Advisory) || (said == Some(Loss::Downgrade) && has_air) {
            self.guide = Guide::Air;
        }
        self.has_bar = true;
    }

    /// Nothing is gone any more. What has been downgraded stays so, and behind the final fix the aircraft is not led
    /// from the one path to the other. Basis: assumed, PRC-123.
    fn come_back(&mut self, stage: Stage) {
        let is_led_on = stage == Stage::Final && self.guide == Guide::Air;
        if matches!(self.stands, Stands::Published | Stands::Doubtful) && !is_led_on {
            *self = Self::WHOLE;
        }
    }

    fn lose_corrections(&mut self, published: Approach, stage: Stage) {
        // It goes on down by the air data also behind the final fix.
        if self.guide == Guide::Air || matches!(self.stands, Stands::Fallen(Approach::Lnav)) {
            return;
        }
        match (published, stage) {
            (Approach::Lnav | Approach::Visual, _) => {}
            (Approach::LnavPlusV | Approach::LnavVnav | Approach::Lpv, Stage::Final) => {
                self.fall(Approach::Lnav, None);
            }
            (Approach::LnavPlusV | Approach::LnavVnav, _) => self.doubt(Some(Loss::Advisory)),
            (Approach::Lpv, Stage::Near) => {
                self.fall(Approach::LnavVnav, Some(Loss::Downgrade));
            }
            (Approach::Lp | Approach::LpPlusV, Stage::Near) => {
                self.fall(Approach::Lnav, Some(Loss::Downgrade));
                self.has_bar = false;
            }
            (Approach::Lp | Approach::LpPlusV, Stage::Final) => self.give_up(published),
            (Approach::Lp | Approach::LpPlusV | Approach::Lpv, Stage::Ahead) => {
                // One that has fallen near the fix does not rise again where the aircraft becomes slower.
                if !matches!(self.stands, Stands::Fallen(_)) {
                    self.doubt(None);
                }
            }
        }
    }

    const fn doubt(&mut self, says: Option<Loss>) {
        self.stands = Stands::Doubtful;
        self.guide = Guide::Nothing;
        self.says = says;
    }

    const fn fall(&mut self, to: Approach, says: Option<Loss>) {
        self.stands = Stands::Fallen(to);
        self.guide = Guide::Nothing;
        self.says = says;
    }

    const fn give_up(&mut self, published: Approach) {
        self.stands = Stands::GivenUp(self.level(published));
        self.guide = Guide::Nothing;
        self.has_bar = false;
        self.says = Some(Loss::Abort);
    }
}

impl FlightPlan {
    /// Goes on with what the satellites still give for the approach. `has_read`: the crew has read
    /// [what was said](Self::loss) of it.
    pub(crate) fn follow_service(&mut self, now: Time, readings: &Readings<'_>, has_read: bool) {
        let flown = self.published().zip(self.stage(now, readings));
        let Some(flown) = flown else {
            self.approach.service = Service::WHOLE;
            return;
        };
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let gone = Gone::of(&position);
        self.approach.service.step(now, flown, gone, has_read);
    }

    /// What the crew has to read before the approach goes on.
    pub(crate) const fn loss(&self) -> Option<Loss> {
        self.approach.service.says
    }

    /// The level for which the approach in the plan is published, if satellites guide on it.
    pub(super) fn published(&self) -> Option<Approach> {
        let loaded = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        Approach::of(loaded.guidance)
    }

    /// How far the aircraft is on the approach. None before the leg to its final fix, and on the missed approach.
    /// Without such a fix all of the leg to the missed approach point is behind it. Basis of that: assumed, PRC-122.
    fn stage(&self, now: Time, readings: &Readings<'_>) -> Option<Stage> {
        let plan = self.navigation.plan();
        let find = |role| plan.legs().iter().position(|leg| leg.role() == role);
        let end = find(FixRole::MissedApproachPoint)?;
        let first = find(FixRole::Final);
        let active = self.navigation.active_place()?;
        let is_there = (first.unwrap_or(end)..=end).contains(&active);
        if !is_there || plan.legs().get(active)?.part() != Part::Approach {
            return None;
        }
        if first != Some(active) {
            return Some(Stage::Final);
        }
        let ground = self.whereabouts(now, readings).measured();
        let to_go = ground.as_ref().and_then(|ground| {
            let fix = plan.legs().get(active)?.known_end()?;
            Some(ground.at?.distance_nm(fix))
        });
        let kt = ground.and_then(|ground| ground.ground_speed.valid());
        let is_near = to_go.zip(kt);
        let is_near = is_near.is_some_and(|(nm, kt)| nm <= kt.0 * NEAR_S / 3_600.0);
        Some(if is_near { Stage::Near } else { Stage::Ahead })
    }
}
