// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Files that are written whole or not at all.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write as _};
use std::path::Path;

/// Puts a finished file with this `text` in the place of the old one. It is on the disk before it goes there,
/// so that after a power cut the old text or the new one is there, and never half of it.
pub fn replace_blocking(file: &Path, text: &str) -> io::Result<()> {
    let mut beside: OsString = file.as_os_str().to_owned();
    beside.push(".new");
    let mut finished = File::create(&beside)?;
    finished.write_all(text.as_bytes())?;
    finished.sync_all()?;
    // Windows does not move a file that is open.
    drop(finished);
    std::fs::rename(&beside, file)
}
