// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop of the program.

use std::time::{Duration, Instant};

use avionics_xplane::LinkError;
use sim_glass_screen::Camera;
use sim1000_avionics::deck::DeckError;
use sim1000_avionics::faults::{DATA_LOST, Faults};
use sim1000_avionics::flight_display::HeightUnit;
use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::{Beside, Serving, ServingError};
use tracing::{info, warn};

use crate::arguments::Arguments;
use crate::engine_hours::{EngineHours, EngineHoursError};
use crate::journal::Journal;
use crate::kept_setup::KeptSetup;
use crate::pace::Pace;
use crate::pane::Pane;
use crate::simulator::Simulator;
use crate::sounds::Speaker;
use crate::user_waypoints::{UserWaypoints, UserWaypointsError};
use crate::xplane;

/// The least time between two pictures, but for what the crew has done.
const PICTURE: Duration = Duration::from_millis(33);

/// Why the program ends.
#[derive(Debug, thiserror::Error)]
pub enum FlightError {
    /// X-Plane cannot be heard.
    #[error("X-Plane cannot be heard")]
    XPlane(#[from] LinkError),
    /// No cockpit can be served.
    #[error("no cockpit can be served")]
    Serving(#[from] ServingError),
    /// The deck cannot go on.
    #[error("the deck cannot go on")]
    Deck(#[from] DeckError),
    /// The file with the time of the engine in service cannot be used.
    #[error("the time of the engine in service is not known")]
    EngineHours(#[from] EngineHoursError),
    /// The file with the waypoints of the crew cannot be used.
    #[error("the waypoints of the crew are not known")]
    UserWaypoints(#[from] UserWaypointsError),
    /// What is fitted in the aircraft makes no sense.
    #[error("the ranges of the sensors are none")]
    Fitted,
}

/// What outlasts the program, each in a file if one is named.
struct Kept {
    hours: EngineHours,
    setup: KeptSetup,
    waypoints: UserWaypoints,
}

impl Kept {
    fn read_blocking(arguments: &Arguments) -> Result<Self, FlightError> {
        Ok(Self {
            hours: EngineHours::read_blocking(arguments.engine_hours.as_deref())?,
            setup: KeptSetup::read_blocking(arguments.memory.as_deref()),
            waypoints: UserWaypoints::read_blocking(arguments.user_waypoints.as_deref())?,
        })
    }
}

/// Flies beside X-Plane until `pane` is closed. The `cameras` draw the displays, from the left, and `pane`
/// has the pictures too.
pub fn fly_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
) -> Result<(), FlightError> {
    fly_at_blocking(arguments, cameras, pane, Pace::new(PICTURE))
}

/// The same, drawing at that `pace`.
fn fly_at_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    pace: Pace,
) -> Result<(), FlightError> {
    let mut kept = Kept::read_blocking(&arguments)?;
    // The loop comes round with every record, so that nobody has to ring for it.
    let mut serving = Serving::new(arguments.cockpit, cameras, || {})?;
    let height_unit = if arguments.metric {
        HeightUnit::Meters
    } else {
        HeightUnit::Feet
    };
    *serving.beside() = Beside::with_engine(kept.hours.kept())
        .with_user_points(kept.waypoints.kept())
        .with_setup(kept.setup.begins())
        .with_height_unit(height_unit)
        .with_faults(faults(arguments.faults, &kept.setup));
    let xplane = xplane::Aircraft::open(arguments.xplane)?;
    info!(cockpit = %serving.address(), xplane = %arguments.xplane, "waits");
    if arguments.instants {
        serving.note_instants();
    }
    let mut speaker = if arguments.silent {
        Speaker::default()
    } else {
        Speaker::start_blocking()
    };
    let ended = go_on_blocking(xplane, &mut serving, &mut kept, (pane, &mut speaker), pace);
    kept.hours
        .keep_blocking(serving.beside().engine_in_service());
    kept.setup.keep_blocking(serving.beside().setup());
    kept.waypoints.keep_blocking();
    ended
}

/// The faults that were `asked` for, and that of the display when its memory is damaged.
fn faults(asked: Faults, setup: &KeptSetup) -> Faults {
    asked.and(Faults::of(|fault| {
        fault.head == DATA_LOST && setup.is_lost()
    }))
}

/// The loop itself, until `pane` is closed or something cannot go on.
fn go_on_blocking<S: Simulator, C: Camera>(
    mut simulator: S,
    serving: &mut Serving<S::Seen, C>,
    kept: &mut Kept,
    (pane, speaker): (&Pane, &mut Speaker),
    mut pace: Pace,
) -> Result<(), FlightError> {
    let begun = Instant::now();
    let mut before = S::SILENT;
    let mut journal = Journal::default();
    while !pane.is_closed() {
        let heard = simulator.turn_blocking(Instant::now())?;
        let simulation = S::simulation(&heard);
        if simulation != before {
            info!(?simulation, "{}", S::NAME);
            before = simulation;
        }
        serving.attend();
        for hand in pane.hands() {
            serving.beside().take(hand);
        }
        if simulation == S::SILENT {
            serving.beside().fall_silent();
        }
        serving.go_on(|pacer, events| simulator.turn(&heard, pacer, events))?;
        let beside = serving.beside();
        kept.hours.go_on_blocking(beside.engine_in_service());
        kept.setup.go_on_blocking(Instant::now(), beside.setup());
        kept.waypoints.go_on_blocking(beside.user_points());
        for tune in serving.beside().asks() {
            if let Err(refused) = simulator.tune(tune, Instant::now()) {
                warn!(?tune, %refused, "a radio is not tuned");
            }
        }
        for squawk in serving.beside().squawks() {
            if let Err(refused) = simulator.squawk(squawk, Instant::now()) {
                warn!(?squawk, %refused, "the transponder is not set");
            }
        }
        if S::is_paused(simulation) {
            serving.beside().pause();
        }
        speaker.hear(serving.beside().sounds());
        let beside = serving.beside();
        journal.note(beside.left(), beside.right());
        if pace.is_due(Instant::now(), serving.beside().has_acted()) {
            let now = begun.elapsed();
            let is_paused = serving.beside().is_paused();
            serving.show(now);
            for which in Display::ALL {
                pane.show(which, serving.picture(which), is_paused, now);
            }
        }
        for line in serving.instants() {
            info!("{line}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
