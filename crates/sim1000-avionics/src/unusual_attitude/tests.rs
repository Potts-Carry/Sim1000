// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;

#[test]
fn a_part_has_one_of_four_fates() {
    let fates = |text| -> Result<Vec<Fate>, PartsError> {
        read(text)?.map(|part| part.map(|part| part.fate)).collect()
    };
    let text = "row\tpart\tfate\nA\ta\tstays\nA\tb\tmay\nA\tc\tgoes\nA\td\tcloses\n";
    let expected = [Fate::Stays, Fate::May, Fate::Goes, Fate::Closes];
    assert_eq!(fates(text).unwrap(), expected);
    let text = "row\tpart\tfate\nA\ta\tstays\nA\tb\tfades\n";
    assert_eq!(fates(text), Err(PartsError::NoFate { line: 3 }));
}
