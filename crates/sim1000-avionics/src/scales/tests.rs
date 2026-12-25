// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "rows\tscale\tunit\tmark\tevery\tfrom\tto\n";

fn all(lines: &str) -> Result<Vec<(Mark, f32, Option<f32>)>, ScalesError> {
    let short = |marks: Result<Marks<'_>, ScalesError>| marks.map(|m| (m.mark, m.every, m.from));
    read(&format!("{HEAD}{lines}"))?.map(short).collect()
}

#[test]
fn a_scale_is_its_figures_its_ticks_and_what_is_in_view() {
    let lines = "A\tpitch\tdeg\tlabel\t10\t-90\t90\nA\tpitch\tdeg\tminor\t5\t-\t-\n\
                 A\tpitch\tdeg\tminor\t2.5\t-7.5\t-\nA\tpitch\tdeg\tview\t17\t-7\t10\n";
    let expected = [
        (Mark::Label, 10.0, Some(-90.0)),
        (Mark::Minor, 5.0, None),
        (Mark::Minor, 2.5, Some(-7.5)),
        (Mark::View, 17.0, Some(-7.0)),
    ];
    assert_eq!(all(lines).unwrap(), expected);
}

#[test]
fn a_line_that_cannot_be_drawn_is_refused_by_its_number() {
    let first = "A\taltitude\tft\tmajor\t100\t-\t-\n";
    for (line, error) in [
        (
            "depth\tft\tminor\t20\t-\t-",
            ScalesError::NoScale { line: 3 },
        ),
        (
            "altitude\tkt\tminor\t20\t-\t-",
            ScalesError::NoScale { line: 3 },
        ),
        (
            "altitude\tft\tthin\t20\t-\t-",
            ScalesError::NoMark { line: 3 },
        ),
        (
            "altitude\tft\tminor\t0\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\t-20\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\tinf\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\tlow\t-",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t10\t-",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t40\t40",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tmajor\t50\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
        (
            "altitude\tft\tlabel\t100\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
        (
            "airspeed\tkt\tminor\t5\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
    ] {
        assert_eq!(all(&format!("{first}A\t{line}\n")), Err(error), "{line}");
    }
    let minor = |every: &str| format!("A\taltitude\tft\tminor\t{every}\t-\t-\n");
    let error = Err(ScalesError::OutOfOrder { line: 4 });
    assert_eq!(
        all(&format!("{first}{}{}", minor("20"), minor("20"))),
        error
    );
}
