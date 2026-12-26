// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! `sim1000`: flies this deck beside X-Plane. It ends when it is told to, and when it cannot go on.

use std::error::Error;
use std::io::Write as _;
use std::process::ExitCode;

use sim1000_beside::arguments::{self, Arguments, USAGE, Wanted};
use sim1000_beside::pane::Pane;
use sim1000_beside::{Card, fly_blocking, window};
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env();
    tracing_subscriber::fmt()
        .with_env_filter(filter.unwrap_or_else(|_| EnvFilter::new("info,wgpu_hal=error")))
        .with_writer(std::io::stderr)
        .init();
    let arguments = match arguments::parse(std::env::args().skip(1)) {
        Ok(Wanted::Flight(arguments)) => arguments,
        Ok(Wanted::Help) => {
            return writeln!(std::io::stdout(), "{USAGE}")
                .map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS);
        }
        Err(error) => {
            tracing::error!("{error}");
            return ExitCode::from(2);
        }
    };
    if cfg!(debug_assertions) {
        tracing::warn!(
            "this build is for tests and draws slowly; --help says how to build one to fly with"
        );
    }
    let ended = if arguments.window {
        in_a_window_blocking(arguments)
    } else {
        fly_blocking(arguments, Card::both_blocking(), &Pane::new(false)).map_err(Into::into)
    };
    let Err(error) = ended else {
        return ExitCode::SUCCESS;
    };
    tracing::error!(error = &*error, "the deck stops");
    ExitCode::FAILURE
}

/// Closes the pane when the flight ends in any way, so that no window stays behind.
struct Closes<'a>(&'a Pane);

impl Drop for Closes<'_> {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// Flies on a thread of its own, since a window has to be on the first.
fn in_a_window_blocking(arguments: Arguments) -> Result<(), Box<dyn Error>> {
    let pane = Pane::new(true);
    std::thread::scope(|scope| {
        let flight = scope.spawn(|| {
            let _closes = Closes(&pane);
            fly_blocking(arguments, Card::both_blocking(), &pane)
        });
        let shown = window::show_blocking(&pane);
        pane.close();
        flight.join().map_err(|_| "the flight broke off")??;
        Ok(shown?)
    })
}
