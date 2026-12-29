// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the page with the active flight plan shows it: narrow or wide, and with the length of each leg or with the
//! way to each point.

use core::time::Duration;

use avionics_plan::Here;

use crate::data_bar::Sources;
use crate::dead_reckoning::Placed;
use crate::multi_function_display::PLAN_LINES;
use crate::plan_list::{Line, PlanList, Stands, places};
use crate::setup::TimeFormat;

/// The labels of the keys with which the crew chooses. Of each pair one is on.
const WIDE: &str = "Wide";
const NARROW: &str = "Narrow";
const LEGS: &str = "Leg-Leg";
const SUMS: &str = "CUM";

/// What the crew has chosen. At first it is narrow and has each leg by itself, as in 02177-03b#fig-5-41.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlanView {
    /// It has fuel, times and bearings too.
    pub is_wide: bool,
    /// The distances are those from the aircraft, or from the beginning of the plan while none of it is flown.
    pub adds_up: bool,
}

/// How the aircraft comes to a point of the plan, if it goes on as it does now. What is not known is not there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coming {
    /// The gallons that are left there, below zero when there are not enough.
    pub fuel_gal: Option<f64>,
    /// How long they last from there on.
    pub endurance: Option<Duration>,
    /// How long the leg takes that ends there. Of the active one what is left of it.
    pub enroute: Option<Duration>,
    /// The time of day there.
    pub at: Option<Duration>,
    /// The form in which the crew wants that.
    pub format: TimeFormat,
    /// Whole degrees from the aircraft to it.
    pub bearing: Option<u16>,
}

/// What the wide view has beside each line of the list. None beside one that the aircraft does not come to.
pub type Columns = [Option<Placed<Coming>>; PLAN_LINES];

impl PlanView {
    /// Presses the key with this label. One that is no key of the views does nothing here.
    pub(crate) fn press(&mut self, label: &str) {
        match label {
            WIDE | NARROW => self.is_wide = label == WIDE,
            LEGS | SUMS => self.adds_up = label == SUMS,
            _ => {}
        }
    }

    /// Whether the choice of the key with this label is the one that counts. None: it is no key of the views.
    pub(crate) fn has(self, label: &str) -> Option<bool> {
        Some(match label {
            WIDE => self.is_wide,
            NARROW => !self.is_wide,
            LEGS => !self.adds_up,
            SUMS => self.adds_up,
            _ => return None,
        })
    }

    /// Gives the points of the `list` the distances of this view, and tells what stands beside its lines when that
    /// is wide.
    pub(crate) fn show(
        self,
        list: &mut PlanList<PLAN_LINES>,
        sources: &Sources<'_>,
    ) -> Option<Columns> {
        let plan = &sources.counted.plan;
        let here = plan.whereabouts(sources.now, sources.readings);
        let here = here.map(|ground| ground.here());
        let mut columns = Columns::default();
        let lines = list.lines.iter_mut().zip(&mut columns);
        for ((line, column), place) in lines.zip(places(plan.navigation(), list.above)) {
            let Some((Line::Point(point), place)) = line.as_mut().zip(place) else {
                continue;
            };
            if matches!(point.stands, Stands::First | Stands::Behind) {
                continue;
            }
            let leg_nm = point.distance_nm.map(Placed::either);
            *column = self
                .is_wide
                .then(|| here.map(|_| sources.coming(place, leg_nm)));
            if self.adds_up {
                point.distance_nm = way_to(sources, place, here);
            }
        }
        self.is_wide.then_some(columns)
    }
}

/// The whole way to the point at `place` of the plan, unless a part of it is not known.
fn way_to(sources: &Sources<'_>, place: usize, here: Placed<Here>) -> Option<Placed<f64>> {
    let navigation = sources.counted.plan.navigation();
    let whole = |way: Option<avionics_plan::Distance>| way.filter(|way| way.is_whole);
    if navigation.active().is_some() {
        let way = here.map(|here| whole(navigation.distance_to(place, here)));
        return way.map(|way| way.map(|way| way.nm)).transpose();
    }
    let all = navigation.plan().distance(0..place.saturating_add(1));
    whole(Some(all)).map(|way| Placed::Measured(way.nm))
}

#[cfg(test)]
mod tests;
