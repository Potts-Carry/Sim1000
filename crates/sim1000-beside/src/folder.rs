// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A folder for one test, which goes with it.

use std::path::PathBuf;

pub struct Folder(pub PathBuf);

impl Folder {
    /// Each test needs a `name` of its own.
    pub fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("sim1000-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// How many files are in it.
    pub fn count(&self) -> usize {
        std::fs::read_dir(&self.0).unwrap().count()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
