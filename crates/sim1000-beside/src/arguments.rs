// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command line.

use std::net::SocketAddr;
use std::path::PathBuf;

use sim1000_avionics::softkeys::Display;

/// How the program is called.
pub const USAGE: &str = "\
sim1000 [--xplane 127.0.0.1:49000 | --msfs ADDRESS [--msfs-writes]] [--cockpit 127.0.0.1:48100]
        [--window] [--window-right] [--instants]
        [--engine-hours FILE] [--user-waypoints FILE]

  --xplane        where X-Plane listens
  --msfs          where Microsoft Flight Simulator listens for programs. The deck flies beside it instead
                  of X-Plane and only reads
  --msfs-writes   lets the tuning knobs and transfer keys set the frequencies there too
  --cockpit       where the plugin in the cockpit calls this program
  --window        shows the display on the left in a window too
  --window-right  shows the display on the right in a window too
  --instants      for measuring: the log says when a key was heard and when its picture was sent
  --engine-hours  keeps how long the engine has been in service, as whole seconds, in this file. Without it
                  the engine is new at every start
  --user-waypoints  keeps the waypoints that the crew makes in this file, but for the temporary ones: a line
                  for each with its name, latitude, longitude and comment. Without it they end with the program

In a window the mouse presses the softkeys, and so do F1 to F12. The arrows up and down turn the altimeter
knob. The arrows left and right turn the large ring of the knob for the pages, page up and down the small one;
Home pushes it. Enter is the key ENT, Backspace CLR, M MENU and P FPL.

The tuning knobs and transfer keys in the cockpit set the frequencies of X-Plane's radios. The softkeys of the
transponder set its code and its mode, and have it identify the aircraft. Nothing else is written to X-Plane.

To fly with it, build it with `cargo build --release -p sim1000-beside`. Without `--release` it draws
only about a third of the pictures.
With RUST_LOG=info,wgpu_hal=error,sim1000_beside=debug the log says what the display shows.";

/// Where the program finds X-Plane, where the cockpit finds the program, and what it shows and keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Where X-Plane listens.
    pub xplane: SocketAddr,
    /// Where Microsoft Flight Simulator listens, if the deck flies beside that one.
    pub msfs: Option<SocketAddr>,
    /// Whether the frequencies of its radios are written.
    pub msfs_writes: bool,
    /// Where the plugin in the cockpit calls the deck. Windows gives ports from 49152 on to whoever asks
    /// for any, so it is one below.
    pub cockpit: SocketAddr,
    /// The displays that are shown in a window too, from the left, for a screen of their own.
    pub windows: [bool; 2],
    /// Whether the log says when a key was heard, and when the picture after it was made and sent.
    pub instants: bool,
    /// The file with the time that the engine has been in service.
    pub engine_hours: Option<PathBuf>,
    /// The file with the waypoints of the crew.
    pub user_waypoints: Option<PathBuf>,
}

impl Arguments {
    /// The displays that have a window.
    pub fn in_windows(&self) -> impl Iterator<Item = Display> {
        let both = Display::ALL.into_iter().zip(self.windows);
        both.filter_map(|(which, wanted)| wanted.then_some(which))
    }
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            xplane: ([127, 0, 0, 1], 49_000).into(),
            msfs: None,
            msfs_writes: false,
            cockpit: ([127, 0, 0, 1], 48_100).into(),
            windows: [false; 2],
            instants: false,
            engine_hours: None,
            user_waypoints: None,
        }
    }
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    /// To fly.
    Flight(Arguments),
    /// To say how the program is called.
    Help,
}

/// The command line is wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UsageError {
    /// This is no option.
    #[error("{0} is no option; --help says which there are")]
    Unknown(String),
    /// This option has no address behind it.
    #[error("{0} needs an address, such as 127.0.0.1:48100")]
    Address(String),
    /// This option has no file behind it.
    #[error("{0} needs the name of a file")]
    File(String),
    /// The deck flies beside one simulator.
    #[error("--xplane and --msfs name two simulators, and the deck flies beside one")]
    Both,
    /// Nothing is written to a simulator that the deck does not fly beside.
    #[error("--msfs-writes needs --msfs")]
    WritesNowhere,
}

/// Reads what stands behind the name of the program.
pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Wanted, UsageError> {
    let mut arguments = Arguments::default();
    let mut words = words.into_iter();
    let mut names_xplane = false;
    while let Some(option) = words.next() {
        let [left, right] = &mut arguments.windows;
        let place = match option.as_str() {
            "--xplane" => {
                names_xplane = true;
                &mut arguments.xplane
            }
            "--msfs" => arguments.msfs.get_or_insert(arguments.xplane),
            "--msfs-writes" => {
                arguments.msfs_writes = true;
                continue;
            }
            "--cockpit" => &mut arguments.cockpit,
            "--window" => {
                *left = true;
                continue;
            }
            "--window-right" => {
                *right = true;
                continue;
            }
            "--instants" => {
                arguments.instants = true;
                continue;
            }
            "--engine-hours" | "--user-waypoints" => {
                // Another option is no name of a file.
                let file = words.next().filter(|word| !word.starts_with("--"));
                let place = if option == "--engine-hours" {
                    &mut arguments.engine_hours
                } else {
                    &mut arguments.user_waypoints
                };
                *place = Some(file.ok_or(UsageError::File(option))?.into());
                continue;
            }
            "--help" | "-h" => return Ok(Wanted::Help),
            _ => return Err(UsageError::Unknown(option)),
        };
        let address = words.next().and_then(|word| word.parse().ok());
        *place = address.ok_or(UsageError::Address(option))?;
    }
    if names_xplane && arguments.msfs.is_some() {
        return Err(UsageError::Both);
    }
    if arguments.msfs_writes && arguments.msfs.is_none() {
        return Err(UsageError::WritesNowhere);
    }
    Ok(Wanted::Flight(arguments))
}

#[cfg(test)]
mod tests;
