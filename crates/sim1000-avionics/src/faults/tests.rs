// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;
use std::vec::Vec;

use super::*;
use crate::alerts::{Kind, alerts};

/// Each stands there with the words of the table of alerts, in its order, and one of a pair for each unit.
#[test]
fn every_fault_has_the_words_of_the_table() {
    let mut faults = all().peekable();
    for alert in alerts().unwrap().map(Result::unwrap) {
        let words = alert.detail.unwrap_or_default();
        let is_of_a_pair = alert.text.contains("{unit}");
        let mut units = if is_of_a_pair { "12" } else { "-" }.chars();
        while let Some(fault) = faults.next_if(|fault| fault.row == alert.row) {
            let unit = String::from(units.next().unwrap());
            assert_eq!(alert.kind, Kind::Message);
            assert_eq!(fault.head, alert.text.replace("{unit}", &unit));
            assert_eq!(fault.words, words);
        }
        // Both or none.
        let left = units.count();
        assert!(left == 0 || left == if is_of_a_pair { 2 } else { 1 });
    }
    assert_eq!(faults.next(), None);
}

#[test]
fn those_that_are_there_keep_their_order() {
    assert_eq!(Faults::default().iter().count(), 0);
    assert_eq!(Faults::of(|_| true).iter().count(), COUNT);
    let both = Faults::of(|fault| fault.row == "ANN-088" || fault.head == "ADC1 SERVICE");
    let heads: Vec<_> = both.iter().map(|fault| fault.head).collect();
    let three = ["ADC1 SERVICE", "COM #1 INOP - CAL", "COM #2 INOP - CAL"];
    assert_eq!(heads, three);
}
