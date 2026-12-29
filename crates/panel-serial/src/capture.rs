// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Writes down what units send, with the time of each piece, until somebody has enough.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use panel_link::NAMES;

use crate::checklist::Checklist;
use crate::hearing::{News, What};
use crate::units::Units;

/// What each unit has sent, by the name of its port.
type Lists = BTreeMap<Arc<str>, Checklist>;

/// How long it waits for news before it looks whether that was enough.
const PATIENCE: Duration = Duration::from_millis(100);

/// Makes the file for it. One that is there already is left alone: what was captured before is not to be lost.
pub fn new_file_blocking(path: &Path) -> io::Result<File> {
    File::create_new(path)
}

/// Writes all that comes to `file`, byte for byte, and what it means to `screen`, until something comes over
/// `enough`. Then both get the report. The file has it also when the screen was closed before, which is an error.
pub fn capture_blocking(
    units: &Units,
    enough: &Receiver<()>,
    screen: &mut impl Write,
    file: &mut impl Write,
) -> io::Result<()> {
    let mut lists = Lists::new();
    let ended = write_down_blocking(units, enough, &mut lists, screen, file);
    for (port, list) in &lists {
        writeln!(file, "\n{port}\n{list}")?;
    }
    file.flush()?;
    ended?;
    for (port, list) in &lists {
        writeln!(screen, "\n{port}\n{list}")?;
    }
    Ok(())
}

/// Goes on until it was enough and all is written that had come by then: a screen that somebody holds still keeps the
/// writing back, but not the units.
fn write_down_blocking(
    units: &Units,
    enough: &Receiver<()>,
    lists: &mut Lists,
    screen: &mut impl Write,
    file: &mut impl Write,
) -> io::Result<()> {
    let begun = Instant::now();
    let mut last = None;
    loop {
        // Whoever is gone will not say that it was enough: it goes on until the program is ended.
        if last.is_none() && enough.try_recv().is_ok() {
            last = Some(Instant::now());
        }
        let news = units.wait_blocking(PATIENCE);
        let is_over = |last| news.as_ref().is_none_or(|news| news.at > last);
        if last.is_some_and(is_over) {
            return Ok(());
        }
        let Some(news) = news else {
            continue;
        };
        let list = lists.entry(Arc::clone(&news.port)).or_default();
        list.note(&news.what);
        write_blocking(&news, begun, list, screen, file)?;
    }
}

fn write_blocking(
    News { port, at, what }: &News,
    begun: Instant,
    list: &Checklist,
    screen: &mut impl Write,
    file: &mut impl Write,
) -> io::Result<()> {
    let at = at.saturating_duration_since(begun).as_secs_f64();
    let shown = match what {
        What::Bytes(bytes) => {
            writeln!(file, "{at:9.3} {port} \"{}\"", bytes.escape_ascii())?;
            // Whatever happens to this program, this much is on the disk.
            return file.flush();
        }
        What::Line(_) => return Ok(()),
        What::Moved(control, movement) => {
            let heard = list.heard();
            format!(
                "{control:?} {movement:?} ({heard} of {} names)",
                NAMES.len()
            )
        }
        What::Came => "the port is open".to_string(),
        What::Refused(why) => format!("the port cannot be opened yet: {why}"),
        What::Garbled => "a line that cannot be read; is the speed right?".to_string(),
        What::Unknown(line) => format!("not known: {line}"),
        What::Gone(why) => format!("gone: {}", why.as_deref().unwrap_or("it was closed")),
    };
    writeln!(file, "{at:9.3} {port} {shown}")?;
    writeln!(screen, "{at:9.3} {port} {shown}")
}

#[cfg(unix)]
#[cfg(test)]
mod tests;
