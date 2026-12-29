// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::io::Write as _;

use cockpit_link::{Control, Key, Movement};

use super::*;
use crate::cable::cable;

/// More than any of this takes, also on a busy computer.
const LONG: Duration = Duration::from_secs(30);

impl Units {
    /// Units that have only this to tell.
    pub(crate) fn of(news: Receiver<News>) -> Self {
        Self {
            news,
            stop: Arc::new(AtomicBool::new(false)),
            wakes: None,
            looks: None,
        }
    }
}

/// The next news but for the bytes and the lines.
fn next(units: &Units) -> What {
    loop {
        let what = units.wait_blocking(LONG).unwrap().what;
        if !matches!(what, What::Bytes(_) | What::Line(_)) {
            return what;
        }
    }
}

const ENTER: Control = Control::Key(Key::Enter);

#[test]
fn a_key_is_heard_through_a_port_until_the_plug_is_pulled() {
    let (mut unit, wanted) = cable();
    let units = Units::listen(wanted).unwrap();
    assert_eq!(next(&units), What::Came);
    unit.write_all(b"BTN_ENT=1\r\n").unwrap();
    assert_eq!(next(&units), What::Moved(ENTER, Movement::Press));
    drop(unit);
    assert!(matches!(next(&units), What::Gone(_)));
}

/// Its port has the same name again, as the one that the command line gives.
#[test]
fn a_unit_that_was_put_back_is_heard_again() {
    let folder = std::env::temp_dir().join(format!("panel units {}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let name = folder.join("unit");
    let wanted = Wanted {
        ports: vec![name.to_str().unwrap().to_string()],
        speed: 0,
    };
    let mut units = None;
    for _ in 0..2 {
        let (mut unit, its) = cable();
        std::os::unix::fs::symlink(&its.ports[0], &name).unwrap();
        let units = units.get_or_insert_with(|| Units::listen(wanted.clone()).unwrap());
        while next(units) != What::Came {}
        unit.write_all(b"BTN_ENT=1\n").unwrap();
        assert_eq!(next(units), What::Moved(ENTER, Movement::Press));
        std::fs::remove_file(&name).unwrap();
        drop(unit);
        assert!(matches!(next(units), What::Gone(_)));
    }
    drop(units);
    std::fs::remove_dir(&folder).unwrap();
}

/// Two programs that hear one unit would each get a part of its lines.
#[test]
fn a_unit_is_heard_by_one_program_only_and_then_by_the_next() {
    let (_unit, wanted) = cable();
    let first = Units::listen(wanted.clone()).unwrap();
    assert_eq!(next(&first), What::Came);
    let second = Units::listen(wanted).unwrap();
    assert!(matches!(next(&second), What::Refused(_)));
    drop(first);
    assert_eq!(next(&second), What::Came);
}

/// The other end of a cable that never opens. It ends with the test.
fn never_opens(port: &str, speed: u32) -> Result<Box<dyn Read + Send>, String> {
    if port != "never" {
        return open_blocking(port, speed);
    }
    loop {
        std::thread::park();
    }
}

#[test]
fn a_port_that_never_opens_holds_up_neither_the_others_nor_the_end() {
    let (mut unit, mut wanted) = cable();
    wanted.ports.insert(0, "never".to_string());
    let begun = std::time::Instant::now();
    let units = Units::listen_through(wanted, never_opens).unwrap();
    assert_eq!(next(&units), What::Came);
    unit.write_all(b"BTN_ENT=1\n").unwrap();
    assert_eq!(next(&units), What::Moved(ENTER, Movement::Press));
    drop(units);
    assert!(begun.elapsed() < LONG);
}

#[test]
fn only_the_ports_of_known_units_are_opened_unasked() {
    let port = |path: &str, numbers| Port {
        path: path.to_string(),
        numbers,
        product: None,
        serial_number: None,
    };
    let all = vec![
        port("a flight controller", (0x26AC, 0x0011)),
        port("a unit", (0x32B6, 0x02F8)),
        port("another board", (0x2341, 0x0043)),
    ];
    assert_eq!(known(all), ["a unit".into()]);
}

/// Eight bits without parity and one stop bit, and nobody else at the port. A pseudo terminal takes any of it.
#[test]
fn a_port_is_opened_as_the_units_want_it() {
    let expected = serialport::new("a unit", 115_200)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(50))
        .dtr_on_open(true)
        .exclusive(true);
    assert_eq!(builder("a unit", Wanted::default().speed), expected);
}

#[test]
fn a_port_that_is_not_there_is_told_of_once_and_does_not_keep_the_program() {
    let units = Units::listen(Wanted {
        ports: vec!["/dev/no such port".to_string()],
        ..Wanted::default()
    });
    let units = units.unwrap();
    assert!(matches!(next(&units), What::Refused(_)));
    // It is tried again, and is still not there.
    assert_eq!(units.wait_blocking(LOOK * 2 + LOOK / 2), None);
}

#[test]
fn the_threads_end_with_whoever_wanted_them() {
    let (_unit, wanted) = cable();
    let units = Units::listen(wanted).unwrap();
    assert_eq!(next(&units), What::Came);
    let stop = Arc::clone(&units.stop);
    drop(units);
    assert_eq!(Arc::strong_count(&stop), 1);
}
