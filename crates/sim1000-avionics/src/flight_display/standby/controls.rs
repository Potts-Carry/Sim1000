// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Pages, menus, and crew controls for the standby instrument.

use core::time::Duration;

use super::comparators::{AdcSource, AhrsSource, ComparatorKind};
use super::settings::{TempKind, WindFormat};

/// Ordered items in the `System` menu: 02177-03a#fig-2-58 (`SYS-403`).
pub const SYSTEM_MENU_ITEMS: [&str; 4] = ["Power Off", "Units", "Info", "External LRUs"];

/// Active top-level page of the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StandbyPage {
    /// Circular attitude indicator with airspeed, altitude, and heading arc.
    #[default]
    Attitude,
    /// Full horizontal situation indicator page (exposes the `HDG` sync button).
    Heading,
}

/// Active menu overlay on the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StandbyMenu {
    /// Normal instrument face with no menu open.
    #[default]
    Closed,
    /// Root menu opened by holding or pushing the knob.
    Root,
    /// `ADI Options` / `Options` menu.
    Options,
    /// `Options > Airspeeds` speed bug editor.
    Airspeeds,
    /// `ADI Options > Misc. Field` switches.
    MiscFields,
    /// `Options > Sensors` manual AHRS / ADC source selection.
    Sensors,
    /// `System` menu: `Power Off`, `Units`, `Info`, `External LRUs`.
    System,
    /// `Backlight` brightness offset editor.
    Backlight,
    /// `System > Units` menu (baro unit toggle).
    Units,
    /// `System > Battery` status screen.
    Battery,
    /// `System > Info` screen.
    Info,
    /// `System > External LRUs` screen.
    ExternalLrus,
}

/// Crew interactions with the standby instrument touchscreen and knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandbyAct {
    /// Switches between the attitude and heading pages.
    SetPage(StandbyPage),
    /// Opens a menu overlay.
    OpenMenu(StandbyMenu),
    /// Leaves the current menu; saves the backlight offset when exiting `Backlight`.
    Back,
    /// Adjusts the backlight offset via arrows or inner knob.
    BacklightStep(i8),
    /// Touches the selected altitude box to arm inner-knob edits.
    SelectAltitude,
    /// Holds the selected altitude box to sync to the present altitude (`SYS-390`).
    SyncAltitude,
    /// Touches the selected heading field to arm inner-knob edits.
    SelectHeading,
    /// Holds the heading field (or pushes `HDG` on the HSI page) to sync (`SYS-393`).
    SyncHeading,
    /// Turns the inner knob (changes selected altitude by 100 ft, heading by 1 deg, or backlight).
    InnerKnob(i8),
    /// Cycles `BARO` unit (`inHg` -> `hPa` -> `mb`) under `System > Units` (`SYS-391`).
    CycleBaroUnit,
    /// Turns all speed bugs on (`All On`).
    SpeedsAllOn,
    /// Turns all speed bugs off (`All Off`).
    SpeedsAllOff,
    /// Restores default speed bugs (`Restore Defaults`).
    SpeedsRestoreDefaults,
    /// Toggles one speed bug on or off.
    SpeedToggle(usize),
    /// Changes one speed bug's knots value.
    SpeedSet {
        /// Index in `speed_references::OF_THE_172S`.
        index: usize,
        /// Target speed in knots.
        knots: u16,
    },
    /// Toggles `TAS` in `Misc. Field`.
    ToggleTas,
    /// Toggles `GS` in `Misc. Field`.
    ToggleGs,
    /// Sets or hides the temperature readout in `Misc. Field`.
    SetTempField(Option<TempKind>),
    /// Sets or hides the wind readout in `Misc. Field`.
    SetWindField(Option<WindFormat>),
    /// Manually switches the AHRS source (`SYS-396`).
    SelectAhrs(AhrsSource),
    /// Manually switches the ADC source (`SYS-396`).
    SelectAdc(AdcSource),
    /// Marks a comparator's system message as viewed, dismissing white `NO COMPARE` flags.
    AcknowledgeComparator(ComparatorKind),
    /// Chooses `Stay On` on the ground power-loss countdown (`SYS-399`).
    StayOn,
    /// Chooses `Pwr Off` on the ground countdown or `Power Off` in `System` (`SYS-399`, `SYS-404`).
    PowerOff,
    /// Touches/holds the inner knob while powered off (`SYS-404`).
    TouchKnobWhileOff {
        /// Hold duration.
        held: Duration,
    },
}

/// Which readout box the inner knob currently edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobFocus {
    /// Selected altitude box (`100 ft` per detent).
    Altitude,
    /// Selected heading field (`1°` per detent).
    Heading,
}
