// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn parsed(line: &str) -> Result<Asked, UsageError> {
    parse(line.split_whitespace().map(str::to_string))
}

#[test]
fn every_option_is_read() {
    let wanted = Wanted::default();
    let file = None;
    assert_eq!(parsed(""), Ok(Asked::Capture { wanted, file }));
    let wanted = Wanted {
        ports: vec!["/dev/cu.a".to_string(), "COM3".to_string()],
        speed: 9_600,
    };
    let file = Some("keys.txt".into());
    let line = "--port /dev/cu.a --port COM3 --speed 9600 --file keys.txt";
    assert_eq!(parsed(line), Ok(Asked::Capture { wanted, file }));
    assert_eq!(parsed("--list"), Ok(Asked::List));
    assert_eq!(parsed("--help"), Ok(Asked::Help));
    // Nobody is told of an option that is not there.
    for option in ["--list", "--port", "--speed", "--file"] {
        assert!(USAGE.contains(&format!("  {option} ")), "{option}");
    }
}

#[test]
fn a_wrong_line_is_refused() {
    for line in [
        "--port",
        "--port --list",
        "--speed fast",
        "--speed 0",
        "--speed",
        "--file",
    ] {
        let option = line.split_whitespace().next().unwrap().to_string();
        assert_eq!(parsed(line), Err(UsageError::Missing(option)));
    }
    assert_eq!(
        parsed("--loud"),
        Err(UsageError::Unknown("--loud".to_string()))
    );
}
