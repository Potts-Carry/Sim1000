// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: ADD-323 limit]
#[test]
fn the_lines_that_give_way_are_counted_until_the_host_comes() {
    let mut waiting = Waiting::default();
    let line = |number: usize| LoggedLine {
        begins: None,
        line: number.to_string(),
    };
    for number in 0..MOST_LINES {
        waiting.push(line(number));
    }
    assert_eq!(waiting.lost, 0);
    waiting.push(line(MOST_LINES));
    waiting.push(line(MOST_LINES + 1));
    assert_eq!(waiting.lost, 2);
    let lines: Vec<_> = waiting.take().collect();
    assert_eq!((lines.len(), &lines[0]), (MOST_LINES, &line(2)));
    // What is told once is not told again.
    assert_eq!(waiting.lost, 0);
    assert_eq!(waiting.take().count(), 0);
}
