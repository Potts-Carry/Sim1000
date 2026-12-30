// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::sync::mpsc::Sender;

use super::*;
use crate::folder::Folder;

pub(super) const NAME: &str = "log_210219_112408_KNPA.csv";

pub(super) fn line(line: &str) -> LoggedLine {
    LoggedLine {
        begins: None,
        line: line.to_owned(),
    }
}

/// The first line of a file of that name.
pub(super) fn first(text: &str) -> LoggedLine {
    let begins = Some(NewFile {
        name: NAME.to_owned(),
        head: String::from("Head"),
    });
    LoggedLine {
        begins,
        ..line(text)
    }
}

pub(super) fn read(folder: &Folder, name: &str) -> String {
    std::fs::read_to_string(folder.file(name)).unwrap()
}

impl FlightData {
    /// So many lines are lost if the program ends now and the card hangs.
    fn waits(&self) -> usize {
        self.writer.as_ref().unwrap().waits.load(Ordering::Relaxed)
    }
}

/// A card that hangs with each line until it is let go.
struct Hanging {
    card: FlightData,
    /// It is let go when this goes.
    holds: Sender<()>,
    /// The lines with which it has begun.
    taken: Receiver<LoggedLine>,
}

impl Hanging {
    fn new(patience: Duration) -> Self {
        let (holds, waits) = channel::<()>();
        let (to, taken) = channel();
        let write_blocking = move |line: &LoggedLine| {
            to.send(line.clone()).map_err(io::Error::other)?;
            waits.recv().ok();
            Ok(())
        };
        Self {
            card: FlightData::with(write_blocking, patience),
            holds,
            taken,
        }
    }
}

/// Ends the program with this card, and tells when that is done.
fn end(card: FlightData) -> Receiver<()> {
    let (has_ended, ended) = channel();
    std::thread::spawn(move || {
        drop(card);
        has_ended.send(()).ok();
    });
    ended
}

/// Longer than any of this takes, also on a busy computer.
const LONG: Duration = Duration::from_secs(60);

/// [2: ADD-229 normal] [2: ADD-231 normal]
#[test]
fn what_still_waits_at_the_end_is_written() {
    let folder = Folder::new("flight-data-end");
    let mut card = FlightData::in_blocking(Some(folder.0.clone()));
    assert!(card.is_there());
    card.write([first("1"), line("2")].into_iter());
    card.write([line("3")].into_iter());
    drop(card);
    assert_eq!(read(&folder, NAME), "Head\n1\n2\n3\n");
}

/// Whoever hands over a line does not wait for the card. What there is no room for is counted, and a file that was to
/// begin with such a line begins with the next.
///
/// [2: ADD-231 limit] [2: ADD-323]
#[test]
fn a_card_that_hangs_loses_lines_and_stops_nobody() {
    let mut hanging = Hanging::new(LONG);
    let card = &mut hanging.card;
    card.write([line("hangs")].into_iter());
    assert_eq!(hanging.taken.recv().unwrap(), line("hangs"));
    card.write(std::iter::repeat_n(line("waits"), WAITING));
    assert_eq!(card.lost, 0);
    card.write([first("lost"), line("lost")].into_iter());
    assert_eq!(card.lost, 2);
    // The one that is being written is among them, and those that found no room are not.
    assert_eq!(card.waits(), WAITING + 1);
    assert!(card.is_there());

    drop(hanging.holds);
    // With the first two lines that have waited there is room for two again.
    for _ in 0..2 {
        assert_eq!(hanging.taken.recv().unwrap(), line("waits"));
    }
    assert!(
        card.waits() < WAITING + 1,
        "those that are written wait no longer"
    );
    card.write([line("next"), line("last")].into_iter());
    assert_eq!(card.lost, 2);
    drop(hanging.card);
    let written: Vec<_> = hanging.taken.iter().collect();
    assert_eq!(written.len(), WAITING);
    assert_eq!(written[WAITING - 2..], [first("next"), line("last")]);
}

/// [2: ADD-229 normal]
#[test]
fn the_end_of_the_program_waits_until_the_last_line_is_written() {
    let mut hanging = Hanging::new(LONG);
    hanging.card.write([line("1"), line("2")].into_iter());
    let ended = end(hanging.card);
    // As long as the card hangs this can only pass. A longer look would find an end that does not wait more surely.
    let looks = Duration::from_millis(200);
    assert_eq!(ended.recv_timeout(looks), Err(RecvTimeoutError::Timeout));
    drop(hanging.holds);
    assert_eq!(ended.recv_timeout(LONG), Ok(()));
    let written: Vec<_> = hanging.taken.try_iter().collect();
    assert_eq!(written, [line("1"), line("2")]);
}

/// The displays are dark by then, and nobody would know why the program is still there.
///
/// [2: ADD-323 limit]
#[test]
fn the_end_of_the_program_waits_for_a_card_that_hangs_only_so_long() {
    let mut hanging = Hanging::new(Duration::ZERO);
    hanging.card.write([line("1"), line("2")].into_iter());
    assert_eq!(hanging.taken.recv().unwrap(), line("1"));
    assert_eq!(hanging.card.waits(), 2);
    assert_eq!(end(hanging.card).recv_timeout(LONG), Ok(()));
    assert_eq!(hanging.taken.try_recv(), Err(TryRecvError::Empty));
    drop(hanging.holds);
    assert_eq!(hanging.taken.recv().unwrap(), line("2"));
}

/// [2: ADD-233 failure]
#[test]
fn a_folder_that_is_gone_is_no_card() {
    assert!(!FlightData::in_blocking(None).is_there());
    let folder = Folder::new("flight-data-gone");
    let inside = folder.file("card");
    assert!(!FlightData::in_blocking(Some(inside.clone())).is_there());
    assert!(!inside.exists());

    std::fs::create_dir(&inside).unwrap();
    let mut card = FlightData::in_blocking(Some(inside.clone()));
    std::fs::remove_dir(&inside).unwrap();
    assert!(card.is_there());
    card.write([first("1")].into_iter());
    let done = &card.writer.as_ref().unwrap().done;
    assert_eq!(done.recv_timeout(LONG), Err(RecvTimeoutError::Disconnected));
    assert!(!card.is_there());
    card.write([line("2")].into_iter());
    assert_eq!(card.lost, 0);
    assert!(!inside.exists());
}

/// [2: ADD-323 failure]
#[test]
fn what_waits_for_a_card_that_breaks_is_counted() {
    let (to, from) = sync_channel(WAITING);
    for number in ["1", "2", "3", "4"] {
        to.send(line(number)).unwrap();
    }
    drop(to);
    let breaks_at_the_second = |its: &LoggedLine| {
        let is_right = its.line == "1";
        is_right
            .then_some(())
            .ok_or_else(|| io::Error::other("full"))
    };
    assert_eq!(go_on_blocking(&from, breaks_at_the_second), 3);
    assert_eq!(go_on_blocking(&from, |_| Ok(())), 0);
}
