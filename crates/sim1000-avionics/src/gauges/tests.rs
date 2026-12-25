// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "row\tgauge\tunit\tpart\tfrom\tto\n";

fn all(lines: &str) -> Result<Vec<(Part, f32, f32)>, GaugesError> {
    let part = |span: Result<Span<'_>, GaugesError>| span.map(|s| (s.part, s.from, s.to));
    read(&format!("{HEAD}{lines}"))?.map(part).collect()
}

#[test]
fn a_gauge_is_its_scale_and_the_bands_on_it() {
    let lines = "A\trpm\trpm\tscale\t0\t30\nA\trpm\trpm\tgreen\t0\t10\nA\trpm\trpm\tred\t20\t30\n";
    let spans = all(lines).unwrap();
    let expected = [
        (Part::Scale, 0.0, 30.0),
        (Part::Green, 0.0, 10.0),
        (Part::Red, 20.0, 30.0),
    ];
    assert_eq!(spans, expected);
}

#[test]
fn a_line_that_cannot_be_drawn_is_refused_by_its_number() {
    let scale = "A\trpm\trpm\tscale\t0\t30\n";
    let green = "A\trpm\trpm\tgreen\t0\t10\n";
    for (line, error) in [
        (
            "A\tegt\tdegF\tscale\t0\t30",
            GaugesError::NoGauge { line: 4 },
        ),
        ("A\trpm\tpsi\tred\t10\t30", GaugesError::NoGauge { line: 4 }),
        ("A\trpm\trpm\tblue\t10\t30", GaugesError::NoPart { line: 4 }),
        ("A\trpm\trpm\tred\t10\tten", GaugesError::NoSpan { line: 4 }),
        ("A\trpm\trpm\tred\t10\tinf", GaugesError::NoSpan { line: 4 }),
        ("A\trpm\trpm\tred\tNaN\t30", GaugesError::NoSpan { line: 4 }),
        ("A\trpm\trpm\tred\t20\t20", GaugesError::NoSpan { line: 4 }),
        (
            "A\trpm\trpm\tscale\t0\t30",
            GaugesError::OutOfOrder { line: 4 },
        ),
        (
            "A\tvacuum\tinHg\tred\t10\t30",
            GaugesError::OutOfOrder { line: 4 },
        ),
        (
            "A\trpm\trpm\tred\t9\t30",
            GaugesError::OutOfScale { line: 4 },
        ),
        (
            "A\trpm\trpm\tred\t10\t31",
            GaugesError::OutOfScale { line: 4 },
        ),
        (
            "A\trpm\trpm\tred\t10",
            GaugesError::Table(TableError::OtherCells { line: 4 }),
        ),
    ] {
        assert_eq!(
            all(&format!("{scale}{green}{line}\n")),
            Err(error),
            "{line}"
        );
    }
}

#[test]
fn a_gauge_does_not_come_back_behind_another_one() {
    let rpm = "A\trpm\trpm\tscale\t0\t30\n";
    let vacuum = "A\tvacuum\tinHg\tscale\t3\t7\n";
    assert_eq!(
        all(&format!("{rpm}{vacuum}")).map(|spans| spans.len()),
        Ok(2)
    );
    let error = Err(GaugesError::OutOfOrder { line: 4 });
    assert_eq!(all(&format!("{rpm}{vacuum}{rpm}")), error);
}
