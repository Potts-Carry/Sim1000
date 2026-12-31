// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The `Hold at` window for creating user-defined holding patterns (`FPL-149..162`).
//!
//! Supports all three entry points: `Hold At Waypoint`, `Hold At Present Position`, and
//! `Direct To -> Hold?`. Both PFD and MFD share the same state machine and snapshot.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::legs::{Length, Side};
use avionics_base::memory::Ident;
use avionics_base::readings::Degrees;
use avionics_plan::{HoldSpec, LegId, PlanCommand, PlanRefusal};

use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::plan_work::PlanFault;
use crate::setup::North;
use crate::unit::{Act, once_round};
use crate::waypoint::{Sign, Waypoint};

/// Page menu label for holding at the selected active flight plan waypoint (`FPL-158`).
pub(crate) const HOLD_AT_WAYPOINT: &str = "Hold At Waypoint";
/// Page menu label for holding at the aircraft's present position (`FPL-159`).
pub(crate) const HOLD_AT_PPOS: &str = "Hold At Present Position";

/// Default straight-leg time in seconds (`1:00`, `FPL-151`).
const DEFAULT_TIME_S: u16 = 60;
/// Minimum and maximum crew-selectable holding leg time in seconds.
const MIN_TIME_S: u16 = 15;
const MAX_TIME_S: u16 = 3_600;
const STEP_TIME_S: i32 = 15;
/// Default, minimum, maximum, and step holding leg distance in nautical miles.
const DEFAULT_DIST_NM: f64 = 4.0;
const MIN_DIST_NM: f64 = 0.5;
const MAX_DIST_NM: f64 = 99.5;
const STEP_DIST_NM: f64 = 0.5;
/// Minutes per UTC day.
const MINUTES_PER_DAY: i32 = 24 * 60;

/// Which entry point opened the `Hold at` window (`FPL-149`, `FPL-157`).
#[expect(
    clippy::large_enum_variant,
    reason = "zero-alloc Copy state; only one Hold at window exists at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum HoldOrigin {
    /// `Hold At Waypoint` from the active flight plan menu (`Load?`).
    Waypoint {
        leg: LegId,
        ident: Ident,
        sign: Option<Sign>,
    },
    /// `Hold At Present Position` from the active flight plan menu (`Activate?`).
    PresentPosition { at: LatLon },
    /// `Direct To -> Hold?` (`Activate?`).
    DirectTo {
        leg: Option<LegId>,
        waypoint: Waypoint,
        sign: Option<Sign>,
    },
}

impl HoldOrigin {
    /// Whether the action button reads `Activate?` (`true`) or `Load?` (`false`, `FPL-157`).
    const fn is_activate(self) -> bool {
        !matches!(self, Self::Waypoint { .. })
    }

    fn ident(self) -> Ident {
        match self {
            Self::Waypoint { ident, .. } => ident,
            Self::PresentPosition { .. } => Ident::new("PPOS").unwrap_or(Ident::EMPTY),
            Self::DirectTo { waypoint, .. } => waypoint.ident,
        }
    }

    const fn sign(self) -> Option<Sign> {
        match self {
            Self::Waypoint { sign, .. } | Self::DirectTo { sign, .. } => sign,
            Self::PresentPosition { .. } => None,
        }
    }
}

/// Active cursor field inside the `Hold at` window (`FPL-158`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HoldCursor {
    /// Holding course (`001°..=360°`).
    #[default]
    Course,
    /// `Inbound` or `Outbound` direction.
    Direction,
    /// `Time` or `Distance` leg definition.
    LegMode,
    /// Length of the straight leg (`MM:SS` or `NM`).
    Length,
    /// `Right` or `Left` turn direction.
    Turn,
    /// Optional expect-further-clearance UTC time (`HH:MM` or empty `__:__`).
    Efc,
    /// `Load?` or `Activate?` action button.
    Button,
}

impl HoldCursor {
    const ALL: [Self; 7] = [
        Self::Course,
        Self::Direction,
        Self::LegMode,
        Self::Length,
        Self::Turn,
        Self::Efc,
        Self::Button,
    ];

    fn moved(self, clicks: i8) -> Self {
        let pos = Self::ALL.iter().position(|c| *c == self).unwrap_or(0);
        let next = pos
            .saturating_add_signed(isize::from(clicks))
            .min(Self::ALL.len().saturating_sub(1));
        Self::ALL.get(next).copied().unwrap_or(self)
    }
}

/// Snapshot of the `Hold at` popup rendered identically by PFD and MFD (`FPL-150..158`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldWindow {
    /// Highlighted field.
    pub cursor: HoldCursor,
    /// Dark phase of cursor blink.
    pub is_dark: bool,
    /// Compass side on which the hold lies relative to the fix (`"East"`, `"North"`, ...).
    pub side: &'static str,
    /// Fix identifier (`"PPOS"` for present-position holds).
    pub ident: Ident,
    /// Optional waypoint symbol for the mini-map preview.
    pub sign: Option<Sign>,
    /// Displayed course in whole degrees (`1..=360`, in the display's `north` frame).
    pub course_deg: u16,
    /// `false` for `Inbound`, `true` for `Outbound`.
    pub is_outbound: bool,
    /// `false` for `Time`, `true` for `Distance`.
    pub is_distance: bool,
    /// Straight-leg time in seconds when `!is_distance`.
    pub time_s: u16,
    /// Straight-leg distance in nautical miles when `is_distance`.
    pub distance_nm: f64,
    /// Turn direction (`Side::Right` or `Side::Left`).
    pub turn: Side,
    /// Optional UTC EFC time encoded as `HH * 100 + MM` (`None` displays `__:__`).
    pub efc_hhmm: Option<u16>,
    /// `true` for `Activate?`, `false` for `Load?`.
    pub is_activate: bool,
    /// Optional refusal message shown if execution failed.
    pub fault: Option<PlanFault>,
}

/// Internal state of an open `Hold at` window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HoldWork {
    origin: HoldOrigin,
    cursor: HoldCursor,
    course_deg: u16,
    is_outbound: bool,
    is_distance: bool,
    time_s: u16,
    distance_nm: f64,
    turn: Side,
    efc_min: Option<u16>,
    fault: Option<PlanFault>,
}

impl HoldWork {
    /// Opens `Hold at` for a waypoint leg of the active flight plan (`Load?`).
    pub(crate) fn open_waypoint(leg: LegId, waypoint: &Waypoint, course_deg: Option<u16>) -> Self {
        Self::new(
            HoldOrigin::Waypoint {
                leg,
                ident: waypoint.ident,
                sign: Some(Sign::of(&waypoint.point(), waypoint.sends)),
            },
            course_deg,
        )
    }

    /// Opens `Hold at` for the aircraft's present position (`Activate?`).
    pub(crate) fn open_present_position(at: LatLon, course_deg: Option<u16>) -> Self {
        Self::new(HoldOrigin::PresentPosition { at }, course_deg)
    }

    /// Opens `Hold at` from the `Direct To` window (`Activate?`).
    pub(crate) fn open_direct_to(
        leg: Option<LegId>,
        waypoint: &Waypoint,
        course_deg: Option<u16>,
    ) -> Self {
        Self::new(
            HoldOrigin::DirectTo {
                leg,
                waypoint: *waypoint,
                sign: Some(Sign::of(&waypoint.point(), waypoint.sends)),
            },
            course_deg,
        )
    }

    const fn new(origin: HoldOrigin, course_deg: Option<u16>) -> Self {
        let course = match course_deg {
            Some(deg) if deg >= 1 && deg <= 360 => deg,
            _ => 360,
        };
        Self {
            origin,
            cursor: HoldCursor::Course,
            course_deg: course,
            is_outbound: false,
            is_distance: false,
            time_s: DEFAULT_TIME_S,
            distance_nm: DEFAULT_DIST_NM,
            turn: Side::Right,
            efc_min: None,
            fault: None,
        }
    }

    /// Handles an input action inside the window. Returns `false` when the window closes.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) -> bool {
        match act {
            Act::LargeFms(clicks) => {
                self.fault = None;
                self.cursor = self.cursor.moved(clicks);
                true
            }
            Act::SmallFms(clicks) => {
                self.fault = None;
                self.turn_field(clicks);
                true
            }
            Act::Enter => {
                if self.fault.take().is_some() {
                    return true;
                }
                if self.cursor == HoldCursor::Button {
                    return self.execute(around);
                }
                self.cursor = self.cursor.moved(1);
                true
            }
            Act::Clear => {
                if self.fault.take().is_some() {
                    return true;
                }
                if self.cursor == HoldCursor::Efc && self.efc_min.take().is_some() {
                    return true;
                }
                false
            }
            Act::PushFms => false,
            _ => true,
        }
    }

    /// Builds the public window snapshot for rendering.
    pub(crate) fn shown(&self, north: North, east: Option<Degrees>, is_dark: bool) -> HoldWindow {
        let inbound_true = self.spec(north, east).inbound_true_deg;
        let efc_hhmm = self
            .efc_min
            .map(|mins| (mins / 60).saturating_mul(100).saturating_add(mins % 60));
        HoldWindow {
            cursor: self.cursor,
            is_dark,
            side: HoldSpec::side_cardinal(inbound_true, self.turn),
            ident: self.origin.ident(),
            sign: self.origin.sign(),
            course_deg: self.course_deg,
            is_outbound: self.is_outbound,
            is_distance: self.is_distance,
            time_s: self.time_s,
            distance_nm: self.distance_nm,
            turn: self.turn,
            efc_hhmm,
            is_activate: self.origin.is_activate(),
            fault: self.fault,
        }
    }

    fn turn_field(&mut self, clicks: i8) {
        if clicks == 0 {
            return;
        }
        match self.cursor {
            HoldCursor::Course => {
                self.course_deg =
                    once_round(i32::from(self.course_deg).saturating_add(i32::from(clicks)));
            }
            HoldCursor::Direction => self.is_outbound = !self.is_outbound,
            HoldCursor::LegMode => self.is_distance = !self.is_distance,
            HoldCursor::Length if self.is_distance => {
                let next = self.distance_nm + f64::from(clicks) * STEP_DIST_NM;
                self.distance_nm = next.clamp(MIN_DIST_NM, MAX_DIST_NM);
            }
            HoldCursor::Length => {
                let next = i32::from(self.time_s)
                    .saturating_add(i32::from(clicks).saturating_mul(STEP_TIME_S));
                self.time_s = next.clamp(i32::from(MIN_TIME_S), i32::from(MAX_TIME_S)) as u16;
            }
            HoldCursor::Turn => {
                self.turn = match self.turn {
                    Side::Right => Side::Left,
                    Side::Left => Side::Right,
                };
            }
            HoldCursor::Efc => {
                let base = i32::from(self.efc_min.unwrap_or(0));
                let wrapped = base
                    .saturating_add(i32::from(clicks))
                    .rem_euclid(MINUTES_PER_DAY);
                self.efc_min = Some(wrapped as u16);
            }
            HoldCursor::Button => {}
        }
    }

    fn spec(&self, north: North, east: Option<Degrees>) -> HoldSpec {
        let course_true_deg = match north {
            North::True => f64::from(self.course_deg),
            North::Magnetic => wrap_360(f64::from(self.course_deg) + east.map_or(0.0, |e| e.0)),
        };
        let length = if self.is_distance {
            Length::Distance(self.distance_nm)
        } else {
            Length::Time(f64::from(self.time_s))
        };
        let efc_utc_s = self.efc_min.map(|mins| f64::from(mins) * 60.0);
        HoldSpec::from_course(
            course_true_deg,
            self.is_outbound,
            self.turn,
            length,
            efc_utc_s,
        )
    }

    fn execute(&mut self, around: &mut Around<'_>) -> bool {
        let east = around
            .here
            .at
            .and_then(|at| (around.plan.variation.0)(at))
            .map(Degrees);
        let hold = self.spec(around.north, east);
        let command = match self.origin {
            HoldOrigin::Waypoint { leg, .. } => PlanCommand::HoldAtLeg { leg, hold },
            HoldOrigin::PresentPosition { .. } => {
                if around.here.at.is_none() {
                    self.fault = Some(PlanFault::NoPosition);
                    return true;
                }
                PlanCommand::HoldAtPresentPosition { hold }
            }
            HoldOrigin::DirectTo { leg, waypoint, .. } => {
                if around.here.at.is_none() {
                    self.fault = Some(PlanFault::NoPosition);
                    return true;
                }
                PlanCommand::DirectToHold {
                    leg,
                    point: waypoint.point(),
                    hold,
                }
            }
        };
        let result = around.plan.carry_hold(&command, around.here);
        match result {
            Ok(()) => false,
            Err(err) => {
                self.fault = Some(match err {
                    PlanRefusal::Full => PlanFault::Full,
                    _ => PlanFault::Invalid,
                });
                true
            }
        }
    }
}

/// Whether `Hold At Waypoint` is available for the leg at the cursor (`FPL-154`, `FPL-158`).
pub(crate) fn can_hold_at_leg(plan: &FlightPlan, leg: Option<LegId>) -> bool {
    let Some(leg) = leg else {
        return false;
    };
    plan.navigation()
        .plan()
        .legs()
        .iter()
        .find(|one| one.id() == leg)
        .is_some_and(|one| one.ends_at().is_some())
}

/// Builds a [`Waypoint`] view of a plan leg's ending fix for opening `Hold at`.
pub(crate) fn waypoint_of_leg(
    plan: &FlightPlan,
    leg: LegId,
    database: &dyn avionics_base::navdata::NavDb,
) -> Option<Waypoint> {
    let point = plan.end_of(leg)?.point;
    Some(Waypoint::of_the_database(&point, database))
}

/// Whether the active holding pattern's expect-further-clearance time has passed (`ANN-181`).
pub(crate) fn is_efc_expired(
    plan: &FlightPlan,
    readings: &avionics_base::readings::Readings<'_>,
    now: avionics_base::time::Time,
) -> bool {
    let tod_s = crate::unit::told(
        readings.utc,
        avionics_base::readings::UnitKind::SatelliteReceiver,
        1,
        now,
    )
    .time
    .valid()
    .map(|t| t.0);
    plan.navigation()
        .active_hold()
        .zip(tod_s)
        .is_some_and(|(hold, s)| hold.is_efc_expired(s))
}

/// Whether `label` is an active flight plan hold menu item that can be opened now (`FPL-154`).
pub(crate) fn offers_menu_hold(
    label: &str,
    plan: &FlightPlan,
    leg: Option<LegId>,
    has_position: bool,
) -> bool {
    match label {
        HOLD_AT_WAYPOINT => can_hold_at_leg(plan, leg),
        HOLD_AT_PPOS => has_position,
        _ => false,
    }
}

/// Opens a [`HoldWork`] for the active flight plan menu item `label`, if available.
pub(crate) fn begin_menu_hold(
    label: &str,
    leg: Option<LegId>,
    around: &Around<'_>,
    at: Option<LatLon>,
) -> Option<HoldWork> {
    match label {
        HOLD_AT_WAYPOINT => {
            let leg_id = leg?;
            let waypoint = waypoint_of_leg(around.plan, leg_id, around.database)?;
            let course = around
                .here
                .at
                .and_then(|pos| around.plan.course_into(waypoint.at, pos, around.north));
            Some(HoldWork::open_waypoint(leg_id, &waypoint, course))
        }
        HOLD_AT_PPOS => {
            let pos = at?;
            let course = around
                .plan
                .navigation()
                .active()
                .and_then(|active| active.figures().course_deg)
                .map(|deg| {
                    let east = (around.plan.variation.0)(pos);
                    match around.north {
                        North::True => once_round(libm::round(deg) as i32),
                        North::Magnetic => {
                            once_round(libm::round(deg - east.unwrap_or(0.0)) as i32)
                        }
                    }
                });
            Some(HoldWork::open_present_position(pos, course))
        }
        _ => None,
    }
}
