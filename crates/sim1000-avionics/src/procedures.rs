// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with what can be done with the procedures of an airport, and with those that are in the flight
//! plan.

use avionics_base::navdata::{NavDb, ProcedureKind};
pub use avionics_plan::LoadedProcedure;
use avionics_plan::PlanRefusal;

use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::key_window::Goes;
use crate::menu::{Menu, MenuOption};
use crate::plan_work::PlanFault;
use crate::procedure_loading::Loading;
use crate::unit::Act;

/// What the window is called.
pub const TITLE: &str = "Procedures";

/// The procedures of the plan in the order in which the window has them.
pub const KINDS: [ProcedureKind; 3] = [
    ProcedureKind::Approach,
    ProcedureKind::Arrival,
    ProcedureKind::Departure,
];

/// What can be done with procedures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    VectorToFinal,
    Approach,
    MissedApproach,
    Select(ProcedureKind),
}

const CHOICES: [Choice; 6] = [
    Choice::VectorToFinal,
    Choice::Approach,
    Choice::MissedApproach,
    Choice::Select(ProcedureKind::Approach),
    Choice::Select(ProcedureKind::Arrival),
    Choice::Select(ProcedureKind::Departure),
];

impl Choice {
    const fn label(self) -> &'static str {
        match self {
            Self::VectorToFinal => "Activate Vector-to-Final",
            Self::Approach => "Activate Approach",
            Self::MissedApproach => "Activate Missed Approach",
            Self::Select(ProcedureKind::Approach) => "Select Approach",
            Self::Select(ProcedureKind::Arrival) => "Select Arrival",
            Self::Select(ProcedureKind::Departure) => "Select Departure",
        }
    }

    fn is_available(self, plan: &FlightPlan, by_satellites: bool) -> bool {
        match self {
            Self::VectorToFinal => plan.has_final_leg(),
            Self::Approach => plan.has_approach(),
            Self::MissedApproach => plan.can_go_missed(by_satellites),
            Self::Select(_) => true,
        }
    }
}

/// What stands over the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// Whether to begin the approach that is flown anew.
    Discontinue {
        /// The first answer is highlighted, that it is to begin anew.
        is_yes: bool,
    },
    /// Why the plan is flown on as before. The key that confirms closes it, and the one that takes back does too.
    /// Basis: assumed, as with the flight plan.
    Fault(PlanFault),
    /// The other display has changed the plan while something was asked. It closes as a fault does.
    Modified,
}

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProceduresWindow {
    /// What can be done.
    pub options: Menu,
    /// What is in the plan of each of the [`KINDS`].
    pub loaded: [Option<LoadedProcedure>; 3],
    /// What stands over it.
    pub over: Option<Over>,
}

/// What is remembered of the window while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Open {
    /// What is highlighted. None: nothing can be chosen.
    choice: Option<Choice>,
    over: Option<Over>,
    /// How often the plan was changed as far as the window has shown it.
    known: u32,
}

/// What one display has open of all this.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Procedures {
    /// The window.
    Window(Open),
    /// The page on which a procedure is chosen, to which that leads.
    Loading(Loading),
}

impl Procedures {
    /// The window, with the approach of the `plan` highlighted, or without one the first thing that can be chosen,
    /// which is assumed.
    pub(crate) fn window(plan: &FlightPlan, by_satellites: bool) -> Self {
        Self::Window(Open {
            choice: first(plan, by_satellites),
            over: None,
            known: plan.changes(),
        })
    }

    /// The page for a procedure of this kind.
    pub(crate) fn loading(kind: ProcedureKind, plan: &FlightPlan, database: &dyn NavDb) -> Self {
        Self::Loading(Loading::new(kind, plan, database))
    }

    /// Does what this hand does there. Another one than those of the knob for the pages and of the keys beside it does
    /// nothing here.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) -> Goes {
        let open = match self {
            Self::Loading(loading) => return loading.work(act, around),
            Self::Window(open) => open,
        };
        let stays = match act {
            Act::LargeFms(clicks) | Act::SmallFms(clicks) => {
                open.turn(clicks, around.plan, around.by_satellites);
                true
            }
            Act::Enter => match open.selects() {
                Some(kind) => {
                    *self = Self::loading(kind, around.plan, around.database);
                    true
                }
                None => open.enter(around),
            },
            Act::Clear => open.over.take().is_some(),
            _ => true,
        };
        if stays { Goes::On } else { Goes::Back }
    }
}

/// What is highlighted when the window opens.
fn first(plan: &FlightPlan, by_satellites: bool) -> Option<Choice> {
    let mut there = CHOICES
        .iter()
        .filter(|choice| choice.is_available(plan, by_satellites));
    let approach = Choice::Approach;
    if approach.is_available(plan, by_satellites) {
        return Some(approach);
    }
    there.next().copied()
}

fn menu(plan: &FlightPlan, highlighted: Option<Choice>, by_satellites: bool) -> Menu {
    let options = CHOICES.map(|choice| MenuOption {
        label: choice.label(),
        is_available: choice.is_available(plan, by_satellites),
    });
    let line = CHOICES
        .iter()
        .position(|choice| Some(*choice) == highlighted);
    Menu::new(options, line)
}

impl Open {
    /// Takes the plan as it is now. What was asked about another one is not answered any more, and the crew is told so:
    /// it may have been about an approach that is not there now. Basis: assumed, as with the flight plan. True: it was
    /// changed.
    pub(crate) fn notice(&mut self, plan: &FlightPlan) -> bool {
        let is_changed = self.known != plan.changes();
        self.known = plan.changes();
        if is_changed && matches!(self.over, Some(Over::Discontinue { .. })) {
            self.over = Some(Over::Modified);
        }
        is_changed
    }

    /// The window with the procedures of the `plan`.
    pub(crate) fn shown(&self, plan: &FlightPlan, by_satellites: bool) -> ProceduresWindow {
        let own = plan.navigation().plan();
        ProceduresWindow {
            options: menu(plan, self.highlighted(plan, by_satellites), by_satellites),
            loaded: KINDS.map(|kind| own.procedure(kind).copied()),
            over: self.over,
        }
    }

    /// What is highlighted now. The other display may have changed the plan, so that what was highlighted cannot
    /// be chosen any more.
    fn highlighted(&self, plan: &FlightPlan, by_satellites: bool) -> Option<Choice> {
        let stays = self
            .choice
            .filter(|choice| choice.is_available(plan, by_satellites));
        stays.or_else(|| first(plan, by_satellites))
    }

    /// The kind of procedure that is to be chosen, if that is highlighted and nothing stands over the window.
    const fn selects(&self) -> Option<ProcedureKind> {
        match (self.choice, self.over) {
            (Some(Choice::Select(kind)), None) => Some(kind),
            _ => None,
        }
    }

    fn turn(&mut self, clicks: i8, plan: &FlightPlan, by_satellites: bool) {
        match &mut self.over {
            Some(Over::Discontinue { is_yes }) if clicks != 0 => *is_yes = clicks < 0,
            Some(_) => {}
            None => {
                let mut menu = menu(plan, self.highlighted(plan, by_satellites), by_satellites);
                menu.turn(clicks);
                let line = menu.highlighted;
                self.choice = line.and_then(|line| CHOICES.get(line)).copied();
            }
        }
    }

    /// Confirms. False: the window has done its work.
    fn enter(&mut self, around: &mut Around<'_>) -> bool {
        // The other display may have been first in this step, and the crew has not seen yet what it would confirm.
        if self.notice(around.plan) {
            self.choice = self.highlighted(around.plan, around.by_satellites);
            return true;
        }
        match self.over.take() {
            Some(Over::Discontinue { is_yes: true }) => {
                let done = around.plan.activate_approach(around.here);
                return self.stays_after(done);
            }
            Some(Over::Discontinue { is_yes: false } | Over::Fault(_) | Over::Modified) => {
                return true;
            }
            None => {}
        }
        let shown = self.choice;
        self.choice = self.highlighted(around.plan, around.by_satellites);
        if self.choice != shown {
            // The crew has not seen yet what it would choose.
            return true;
        }
        let done = match shown {
            Some(Choice::Approach) if around.plan.is_on_approach() => {
                self.over = Some(Over::Discontinue { is_yes: true });
                return true;
            }
            Some(Choice::Approach) => around.plan.activate_approach(around.here),
            Some(Choice::VectorToFinal) => around.plan.activate_final_leg(around.here),
            Some(Choice::MissedApproach) => around.plan.activate_missed(around.here),
            Some(Choice::Select(_)) | None => return true,
        };
        self.stays_after(done)
    }

    /// Whether the window stays: what the plan refuses is said over it.
    fn stays_after(&mut self, done: Result<(), PlanRefusal>) -> bool {
        let fault = done.err().map(|refusal| match refusal {
            PlanRefusal::NoPosition => PlanFault::NoPosition,
            _ => PlanFault::Invalid,
        });
        self.over = fault.map(Over::Fault);
        fault.is_some()
    }
}
