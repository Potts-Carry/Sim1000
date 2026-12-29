// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use super::*;

/// The lines in these bytes; one that was garbled is a question mark.
fn lines(bytes: &[u8]) -> Vec<String> {
    let mut lines = Lines::new();
    let mut heard = Vec::new();
    for byte in bytes {
        match lines.take(*byte) {
            Some(Line::Text(text)) => heard.push(text.to_string()),
            Some(Line::Garbled) => heard.push("?".to_string()),
            None => {}
        }
    }
    heard
}

#[test]
fn a_line_ends_with_either_sign_or_both() {
    for end in ["\n", "\r", "\r\n"] {
        let sent = ["BTN_ENT=1", "", "ENC_HDG_UP", ""].join(end);
        assert_eq!(
            lines(sent.as_bytes()),
            ["BTN_ENT=1", "ENC_HDG_UP"],
            "{end:?}"
        );
    }
    // What has no end yet is no line.
    assert_eq!(lines(b"BTN_ENT=1"), <[&str; 0]>::default());
}

#[test]
fn a_garbled_line_does_not_spoil_the_next() {
    let whole = [b'A'; MOST_BYTES];
    assert_eq!(
        lines(&[&whole[..], b"\n"].concat()),
        [str::from_utf8(&whole).unwrap()]
    );
    let more = [b'A'; MOST_BYTES + 1];
    let endless = [b'A'; 3 * MOST_BYTES];
    for garbled in [&more[..], &endless, &[0xFF, 0x80], b"BTN\x00ENT", b"\x07"] {
        let sent = [garbled, b"\nBTN_CLR=0\n"].concat();
        assert_eq!(lines(&sent), ["?", "BTN_CLR=0"], "{garbled:?}");
    }
}
