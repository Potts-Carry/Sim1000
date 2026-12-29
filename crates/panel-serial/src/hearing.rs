// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is heard of one unit, from its first byte until its plug is pulled.

use std::io::{ErrorKind, Read};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SendError, Sender};
use std::time::Instant;

use cockpit_link::{Control, Movement};
use panel_link::{Heard, Line, Lines, Unit};

/// Something new of a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    /// The name of its port.
    pub port: Arc<str>,
    /// When it came.
    pub at: Instant,
    /// What it is.
    pub what: What,
}

/// What can be new of a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// Its port is open.
    Came,
    /// Its port cannot be opened, for this reason. It is tried again.
    Refused(String),
    /// These bytes came, before anybody has made anything of them.
    Bytes(Vec<u8>),
    /// They ended this line.
    Line(String),
    /// They ended a line that cannot be read.
    Garbled,
    /// A hand moved a control.
    Moved(Control, Movement),
    /// The line has a name or a value that is not known.
    Unknown(String),
    /// It is gone, for this reason if there was one. What was held on it is held no longer, but no hand has let it
    /// go: a deck ends what lasts for as long as a key is held, such as a transmission, and does not do what the key
    /// does when it is let go.
    Gone(Option<String>),
}

/// Tells the news of one unit.
pub(crate) struct Teller<'a> {
    pub(crate) port: Arc<str>,
    pub(crate) news: &'a Sender<News>,
}

impl Teller<'_> {
    /// Fails when nobody listens any more.
    pub(crate) fn tell(&self, what: What) -> Result<(), SendError<News>> {
        self.news.send(News {
            port: Arc::clone(&self.port),
            at: Instant::now(),
            what,
        })
    }

    fn hear(&self, unit: &mut Unit, line: Line<'_>) -> Result<(), SendError<News>> {
        let Line::Text(line) = line else {
            return self.tell(What::Garbled);
        };
        self.tell(What::Line(line.to_string()))?;
        match unit.hear(line) {
            Heard::Moved(moved) => {
                self.tell(What::Moved(moved.control, moved.movement))?;
                if moved.is_let_go {
                    self.tell(What::Moved(moved.control, Movement::Release))?;
                }
            }
            Heard::Unknown => self.tell(What::Unknown(line.to_string()))?,
            Heard::Nothing | Heard::OfItself => {}
        }
        Ok(())
    }
}

/// Hears the unit behind `port` until that ends or fails, somebody wants to `stop`, or nobody listens. A read that
/// brings nothing has to come back after a moment.
pub(crate) fn hear_blocking(
    mut port: impl Read,
    teller: &Teller<'_>,
    stop: &AtomicBool,
) -> Result<(), SendError<News>> {
    teller.tell(What::Came)?;
    let mut lines = Lines::new();
    let mut unit = Unit::new();
    let mut bytes = [0; 256];
    let why = loop {
        if stop.load(Ordering::Relaxed) {
            break None;
        }
        let count = match port.read(&mut bytes) {
            Ok(0) => break Some("it ended".to_string()),
            Ok(count) => count,
            Err(error) => match error.kind() {
                ErrorKind::TimedOut | ErrorKind::Interrupted | ErrorKind::WouldBlock => continue,
                _ => break Some(error.to_string()),
            },
        };
        let came = bytes.get(..count).unwrap_or_default();
        teller.tell(What::Bytes(came.to_vec()))?;
        for byte in came {
            if let Some(line) = lines.take(*byte) {
                teller.hear(&mut unit, line)?;
            }
        }
    };
    teller.tell(What::Gone(why))
}

#[cfg(test)]
mod tests;
