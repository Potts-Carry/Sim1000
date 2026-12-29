// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::sync::mpsc::{Sender, channel};

use cockpit_link::{Control, Key, Movement};
use serialport::TTYPort;

use super::*;
use crate::cable::cable;

/// The hand and the eye before the screen: it works the unit once the port is open, and has enough when it has read
/// what came of that.
struct Crew {
    unit: TTYPort,
    read: String,
    has_worked: bool,
    enough: Sender<()>,
}

impl Write for Crew {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.read.push_str(str::from_utf8(bytes).unwrap());
        if !self.has_worked && self.read.contains("the port is open") {
            self.has_worked = true;
            let lines = b"BTN_ENT=1\r\nBTN_NEW\r\nENC_HDG_DN\r\n";
            self.unit.write_all(lines)?;
        }
        if self.read.contains("Turn(-1)") {
            // It may have been told already.
            self.enough.send(()).ok();
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_bytes_are_written_as_they_came_and_the_report_stands_behind_them() {
    let (unit, wanted) = cable();
    let units = Units::listen(wanted).unwrap();
    let (enough, was_enough) = channel();
    let mut crew = Crew {
        unit,
        read: String::new(),
        has_worked: false,
        enough,
    };
    let mut file = Vec::new();
    capture_blocking(&units, &was_enough, &mut crew, &mut file).unwrap();
    let screen = crew.read;
    for text in [
        "Key(Enter) Press",
        "not known: BTN_NEW",
        "Key(Heading) Turn(-1)",
    ] {
        assert!(screen.contains(text), "{text:?} is not in {screen}");
    }
    let file = String::from_utf8(file).unwrap();
    for text in [
        r"BTN_ENT=1\r\n",
        "3 with a carriage return and a line feed",
        "known names that came: 2 of",
    ] {
        assert!(file.contains(text), "{text:?} is not in {file}");
    }
}

/// Somebody has had enough before anything of it is on the screen.
struct Slow(Sender<()>);

impl Write for Slow {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // It may have been told already.
        self.0.send(()).ok();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn all_that_came_before_it_was_enough_is_in_the_file_and_nothing_after_that() {
    let (tells, news) = channel();
    let clicks = |count: usize, at| {
        for _ in 0..count {
            let what = What::Moved(Control::Key(Key::Heading), Movement::Turn(1));
            let port = "a port".into();
            tells.send(News { port, at, what }).unwrap();
        }
    };
    let now = Instant::now();
    clicks(500, now);
    clicks(7, now + Duration::from_secs(3_600));
    let (enough, was_enough) = channel();
    let mut file = Vec::new();
    let units = Units::of(news);
    capture_blocking(&units, &was_enough, &mut Slow(enough), &mut file).unwrap();
    let file = String::from_utf8(file).unwrap();
    let turned = file.lines().filter(|line| line.contains("Turn(1)"));
    assert_eq!(turned.count(), 500);
}

/// A screen that is closed as soon as something is to be read on it.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_report_is_in_the_file_also_when_the_screen_is_closed() {
    let (_unit, wanted) = cable();
    let units = Units::listen(wanted).unwrap();
    let (_enough, was_enough) = channel();
    let mut file = Vec::new();
    let ended = capture_blocking(&units, &was_enough, &mut Closed, &mut file);
    assert_eq!(ended.unwrap_err().kind(), io::ErrorKind::BrokenPipe);
    let file = String::from_utf8(file).unwrap();
    assert!(file.contains("known names that came: 0 of"), "{file}");
}

#[test]
fn a_capture_that_is_there_is_not_written_over() {
    let path = std::env::temp_dir().join(format!("panel capture {}", std::process::id()));
    new_file_blocking(&path)
        .unwrap()
        .write_all(b"a unit")
        .unwrap();
    let again = new_file_blocking(&path).unwrap_err();
    assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read(&path).unwrap(), b"a unit");
    std::fs::remove_file(&path).unwrap();
}
