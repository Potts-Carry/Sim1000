// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop of the program.

use std::time::{Duration, Instant};

use avionics_xplane::LinkError;
use sim_glass_screen::Camera;
use sim1000_avionics::deck::DeckError;
use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::{Beside, Serving, ServingError};
use tracing::{info, warn};

use crate::arguments::Arguments;
use crate::engine_hours::{EngineHours, EngineHoursError};
use crate::journal::Journal;
use crate::pace::Pace;
use crate::pane::Pane;
use crate::simulator::Simulator;
use crate::user_waypoints::{UserWaypoints, UserWaypointsError};
use crate::{msfs, xplane};

/// The least time between two pictures, but for what the crew has done.
const PICTURE: Duration = Duration::from_millis(33);

/// Why the program ends.
#[derive(Debug, thiserror::Error)]
pub enum FlightError {
    /// X-Plane cannot be heard.
    #[error("X-Plane cannot be heard")]
    XPlane(#[from] LinkError),
    /// Microsoft Flight Simulator cannot be called there.
    #[error("Microsoft Flight Simulator cannot be called there")]
    Msfs(#[from] avionics_msfs::Broken),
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
    waypoints: UserWaypoints,
}

/// Flies beside a simulator until `pane` is closed. The `cameras` draw the displays, from the left, and `pane`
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
    let Some(address) = arguments.msfs else {
        let address = arguments.xplane;
        let open = || xplane::Aircraft::open(address);
        info!(%address, "flies beside X-Plane");
        return fly_beside_blocking(open, arguments, cameras, pane, pace);
    };
    let writes = arguments.msfs_writes;
    let open = || msfs::Aircraft::at(address, writes);
    info!(%address, writes, "flies beside Microsoft Flight Simulator");
    fly_beside_blocking(open, arguments, cameras, pane, pace)
}

/// The same beside the simulator that is behind `open`. It is opened when all else is ready.
fn fly_beside_blocking<S: Simulator, C: Camera>(
    open: impl FnOnce() -> Result<S, FlightError>,
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    pace: Pace,
) -> Result<(), FlightError> {
    let mut kept = Kept {
        hours: EngineHours::read_blocking(arguments.engine_hours.as_deref())?,
        waypoints: UserWaypoints::read_blocking(arguments.user_waypoints.as_deref())?,
    };
    // The loop comes round with every record, so that nobody has to ring for it.
    let mut serving = Serving::new(arguments.cockpit, cameras, || {})?;
    *serving.beside() =
        Beside::with_engine(kept.hours.kept()).with_user_points(kept.waypoints.kept());
    let simulator = open()?;
    info!(cockpit = %serving.address(), "waits");
    if arguments.instants {
        serving.note_instants();
    }
    let ended = go_on_blocking(simulator, &mut serving, &mut kept, pane, pace);
    kept.hours
        .keep_blocking(serving.beside().engine_in_service());
    kept.waypoints.keep_blocking();
    ended
}

/// The loop itself, until `pane` is closed or something cannot go on.
fn go_on_blocking<S: Simulator, C: Camera>(
    mut simulator: S,
    serving: &mut Serving<S::Seen, C>,
    kept: &mut Kept,
    pane: &Pane,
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
        for hand in pane
            .hands()
            .into_iter()
            .chain(S::hands(&heard).into_iter().skip(9))
        {
            serving.beside().take(hand);
        }
        serving.go_on(|pacer, events| simulator.turn(&heard, pacer, events))?;
        let beside = serving.beside();
        kept.hours.go_on_blocking(beside.engine_in_service());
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
        let beside = serving.beside();
        journal.note(beside.left(), beside.right());
        if pace.is_due(Instant::now(), serving.beside().has_acted()) {
            serving.show(begun.elapsed());
            for which in Display::ALL {
                pane.show(which, serving.picture(which));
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
