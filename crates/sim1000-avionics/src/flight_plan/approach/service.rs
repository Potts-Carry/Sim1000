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
use crate::integrity::augmentation::Augmentation;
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

/// What the satellites do not give any more. The one can come and go while the other is gone all the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Gone<T> {
    /// The place, or that the receiver vouches for it.
    place: T,
    corrections: T,
}

impl Gone<bool> {
    fn of(position: &Position, augmentation: &Augmentation) -> Self {
        Self {
            place: !is_sure(position),
            corrections: !augmentation.corrects(position),
        }
    }
}

/// Since when something is gone that `is_gone` now.
fn since(before: Option<Time>, is_gone: bool, now: Time) -> Option<Time> {
    is_gone.then(|| before.filter(|before| *before <= now).unwrap_or(now))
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
    /// Since when each is gone.
    gone: Gone<Option<Time>>,
    stands: Stands,
    pub(super) guide: Guide,
    /// The bar of the course is there. It is not until the crew has read why.
    pub(super) has_bar: bool,
    /// What the crew has not read yet.
    says: Option<Loss>,
}

impl Service {
    pub(super) const WHOLE: Self = Self {
        gone: Gone {
            place: None,
            corrections: None,
        },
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
        gone: Gone<bool>,
        has_read: bool,
    ) {
        if has_read {
            self.go_on();
        }
        self.pass_unread(stage);
        // These do without corrections.
        let does_without = matches!(published, Approach::Lnav | Approach::Visual);
        self.gone = Gone {
            place: since(self.gone.place, gone.place, now),
            corrections: since(
                self.gone.corrections,
                gone.corrections && !does_without,
                now,
            ),
        };
        let Gone { place, corrections } = self.gone;
        if place.or(corrections).is_none() {
            self.come_back(stage);
        }
        let is_lost = |since: Option<Time>| {
            let time = since.and_then(|since| now.since(since));
            time.is_some_and(|time| time >= LASTS)
        };
        if matches!(self.stands, Stands::GivenUp(_)) {
            return;
        }
        if !is_lost(place) {
            if is_lost(corrections) {
                self.lose_corrections(published, stage);
            }
        } else if stage == Stage::Final {
            self.give_up(published);
        } else if self.stands == Stands::Published {
            self.doubt(None);
        }
    }

    /// Behind the final fix nobody is led down by what nobody has read before it, also where the corrections have come
    /// back meanwhile. A message that has a path coming goes. Basis: assumed, PRC-124.
    fn pass_unread(&mut self, stage: Stage) {
        let is_unread = matches!(self.says, Some(Loss::Advisory | Loss::Downgrade));
        let has_course = matches!(
            self.stands,
            Stands::Doubtful | Stands::Fallen(Approach::LnavVnav)
        );
        if stage == Stage::Final && is_unread && has_course {
            let still = self.says.filter(|says| *says == Loss::Downgrade);
            self.fall(Approach::Lnav, still);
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
    pub(crate) fn follow_service(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        augmentation: &Augmentation,
        has_read: bool,
    ) {
        let flown = self.published().zip(self.stage(now, readings));
        let Some(flown) = flown else {
            self.approach.service = Service::WHOLE;
            return;
        };
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let gone = Gone::of(&position, augmentation);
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

    /// Until the crew activates a leg the approach has no path down any more: what is left of it has none, or it has to
    /// be given up. One that the altimeter gives once the crew has read of it is not lost.
    pub(crate) const fn has_lost_glidepath(&self) -> bool {
        match self.approach.service.stands {
            Stands::GivenUp(_) => true,
            Stands::Fallen(level) => !level.has_glidepath(),
            Stands::Published | Stands::Doubtful => false,
        }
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
