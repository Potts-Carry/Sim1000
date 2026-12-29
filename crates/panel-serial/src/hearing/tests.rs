// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::VecDeque;
use std::io;
use std::sync::mpsc::channel;

use cockpit_link::{Key, Ring, TwoRings};

use super::*;

/// A port that gives these pieces, one with each read, and then this end.
struct Pieces {
    left: VecDeque<io::Result<&'static [u8]>>,
}

impl Read for Pieces {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let piece = self.left.pop_front().unwrap_or(Ok(&[]))?;
        into[..piece.len()].copy_from_slice(piece);
        Ok(piece.len())
    }
}

/// All that is told of it but the bytes and the lines.
fn told(pieces: Vec<io::Result<&'static [u8]>>) -> Vec<What> {
    let (news, heard) = channel();
    let teller = Teller {
        port: "a port".into(),
        news: &news,
    };
    let left = pieces.into();
    hear_blocking(Pieces { left }, &teller, &AtomicBool::new(false)).unwrap();
    let whats = heard.try_iter().map(|news| {
        assert_eq!(&*news.port, "a port");
        news.what
    });
    whats
        .filter(|what| !matches!(what, What::Bytes(_) | What::Line(_)))
        .collect()
}

const ENTER: Control = Control::Key(Key::Enter);
const CLEAR: Control = Control::Key(Key::Clear);

#[test]
fn lines_are_put_together_however_the_bytes_come() {
    let ring = Control::Knob(TwoRings::Pages, Ring::Small);
    let late = || Err(ErrorKind::TimedOut.into());
    let told = told(vec![
        Ok(b"BTN_E"),
        late(),
        Ok(b"NT=1\r"),
        Ok(b"\nBTN_ENT=0\r\nENC_FMS_INNER_UP\r\nENC_FMS_"),
        Ok(b"INNER_UP\n"),
    ]);
    let expected = [
        What::Came,
        What::Moved(ENTER, Movement::Press),
        What::Moved(ENTER, Movement::Release),
        What::Moved(ring, Movement::Turn(1)),
        What::Moved(ring, Movement::Turn(1)),
        What::Gone(Some("it ended".to_string())),
    ];
    assert_eq!(told, expected);
}

/// The key for the transfer exchanges the frequencies when it is let go.
#[test]
fn a_plug_that_is_pulled_is_no_hand_that_lets_a_key_go() {
    let told = told(vec![Ok(b"BTN_CLR=1\n"), Err(io::Error::other("pulled"))]);
    let expected = [
        What::Came,
        What::Moved(CLEAR, Movement::Press),
        What::Gone(Some("pulled".to_string())),
    ];
    assert_eq!(told, expected);
}

#[test]
fn what_nobody_knows_is_told_and_does_nothing() {
    let told = told(vec![Ok(b"\\####A#1/\nBTN_NEW=1\n\xFF\xFE\n")]);
    let expected = [
        What::Came,
        What::Unknown("BTN_NEW=1".to_string()),
        What::Garbled,
        What::Gone(Some("it ended".to_string())),
    ];
    assert_eq!(told, expected);
}
