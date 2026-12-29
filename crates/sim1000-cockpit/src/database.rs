// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The navigation database that a host gives its deck.

use std::fmt;

use avionics_base::navdata::{EmptyNavDb, NavDb};

/// A navigation database. The default has nothing in it.
pub struct Database(Box<dyn NavDb + Send + Sync>);

impl Database {
    /// This one.
    #[must_use]
    pub fn new(database: impl NavDb + Send + Sync + 'static) -> Self {
        Self(Box::new(database))
    }

    /// It as the deck takes it.
    #[must_use]
    pub fn get(&self) -> &dyn NavDb {
        &*self.0
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new(EmptyNavDb)
    }
}

impl fmt::Debug for Database {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Database").finish_non_exhaustive()
    }
}
