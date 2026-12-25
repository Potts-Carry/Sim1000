// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::{Path, PathBuf};

use rows::table::{Table, parse};

/// The top of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(file: &str) -> String {
    let path = root().join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every row of the requirements.
pub fn rows() -> Table {
    let file = "requirements/requirements.md";
    let (mut table, mut findings) = (Table::new(), Vec::new());
    parse("2", Path::new(file), &read(file), &mut table, &mut findings).unwrap();
    assert_eq!(findings, []);
    table
}
