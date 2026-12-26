// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command line.

use std::net::SocketAddr;

/// How the program is called.
pub const USAGE: &str = "\
sim1000 [--xplane 127.0.0.1:49000] [--cockpit 127.0.0.1:48100] [--window]

  --xplane   where X-Plane listens
  --cockpit  where the plugin in the cockpit calls this program
  --window   shows the display on the left in a window too

To fly with it, build it with `cargo build --release -p sim1000-beside`. Without `--release` it draws
only about a third of the pictures.
With RUST_LOG=info,wgpu_hal=error,sim1000_beside=debug the log says what the display shows.";

/// Where the program finds X-Plane, and where the cockpit finds the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arguments {
    /// Where X-Plane listens.
    pub xplane: SocketAddr,
    /// Where the plugin in the cockpit calls the deck. Windows gives ports from 49152 on to whoever asks
    /// for any, so it is one below.
    pub cockpit: SocketAddr,
    /// The display on the left is shown in a window too, for a screen of its own.
    pub window: bool,
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            xplane: ([127, 0, 0, 1], 49_000).into(),
            cockpit: ([127, 0, 0, 1], 48_100).into(),
            window: false,
        }
    }
}

/// What the command line asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

/// Reads what stands behind the name of the program.
pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Wanted, UsageError> {
    let mut arguments = Arguments::default();
    let mut words = words.into_iter();
    while let Some(option) = words.next() {
        let place = match option.as_str() {
            "--xplane" => &mut arguments.xplane,
            "--cockpit" => &mut arguments.cockpit,
            "--window" => {
                arguments.window = true;
                continue;
            }
            "--help" | "-h" => return Ok(Wanted::Help),
            _ => return Err(UsageError::Unknown(option)),
        };
        let address = words.next().and_then(|word| word.parse().ok());
        *place = address.ok_or(UsageError::Address(option))?;
    }
    Ok(Wanted::Flight(arguments))
}

#[cfg(test)]
mod tests;
