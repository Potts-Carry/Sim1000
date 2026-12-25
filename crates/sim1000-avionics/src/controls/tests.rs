// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "rows\tnumber\tcontrol\tmove\tseconds\tdisplay\tneeds\n";

fn all(lines: &str) -> Result<Vec<(u8, Move)>, ControlsError> {
    let short = |control: Result<Control<'_>, ControlsError>| control.map(|c| (c.number, c.how));
    read(&format!("{HEAD}{lines}"))?.map(short).collect()
}

#[test]
fn a_control_has_its_movements_in_order() {
    let lines =
        "A\t2\tK\tpress\t-\t-\t-\nA\t2\tK\thold\t3\tMFD\t-\nA\t5\tL\ttilt\t-\t-\tautopilot\n";
    let expected = [(2, Move::Press), (2, Move::Hold(Some(3))), (5, Move::Tilt)];
    assert_eq!(all(lines).unwrap(), expected);
}

#[test]
fn a_line_that_no_bezel_has_is_refused_by_its_number() {
    let first = "A\t2\tK\thold\t3\t-\t-\n";
    for (line, error) in [
        (
            "A\t0\tK\tturn\t-\t-\t-",
            ControlsError::NoControl { line: 3 },
        ),
        (
            "A\t30\tK\tturn\t-\t-\t-",
            ControlsError::NoControl { line: 3 },
        ),
        ("A\t2\tK\tpull\t-\t-\t-", ControlsError::NoMove { line: 3 }),
        ("A\t2\tK\tturn\t2\t-\t-", ControlsError::NoMove { line: 3 }),
        ("A\t3\tK\thold\t0\t-\t-", ControlsError::NoMove { line: 3 }),
        (
            "A\t2\tK\tturn\t-\tHUD\t-",
            ControlsError::NoDisplay { line: 3 },
        ),
        (
            "A\t2\tK\tturn\t-\t-\tradar",
            ControlsError::NoNeed { line: 3 },
        ),
        (
            "A\t2\tK\tpress\t-\t-\t-",
            ControlsError::OutOfOrder { line: 3 },
        ),
        (
            "A\t2\tK\thold\t4\t-\t-",
            ControlsError::OutOfOrder { line: 3 },
        ),
        (
            "A\t1\tK\tturn\t-\t-\t-",
            ControlsError::OutOfOrder { line: 3 },
        ),
        (
            "A\t2\tL\tturn\t-\t-\t-",
            ControlsError::OtherControl { line: 3 },
        ),
        (
            "A\t2\tK\tturn\t-\t-\tautopilot",
            ControlsError::OtherControl { line: 3 },
        ),
    ] {
        assert_eq!(all(&format!("{first}{line}\n")), Err(error), "{line}");
    }
}
