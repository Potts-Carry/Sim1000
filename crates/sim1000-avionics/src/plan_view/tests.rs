// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: FPL-060]
#[test]
fn of_each_pair_of_keys_one_is_on() {
    let mut view = PlanView::default();
    let is_on = |view: PlanView| [WIDE, NARROW, LEGS, SUMS].map(|label| view.has(label).unwrap());
    assert_eq!(is_on(view), [false, true, true, false]);
    for (label, after) in [
        (WIDE, [true, false, true, false]),
        (WIDE, [true, false, true, false]),
        (SUMS, [true, false, false, true]),
        (NARROW, [false, true, false, true]),
        (LEGS, [false, true, true, false]),
    ] {
        view.press(label);
        assert_eq!(is_on(view), after, "{label}");
    }
    let before = view;
    view.press("View");
    assert_eq!((view, view.has("View")), (before, None));
}
