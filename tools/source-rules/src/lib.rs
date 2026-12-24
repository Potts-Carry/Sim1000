// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Rules about source files that neither rustc nor Clippy can express: names and sizes, the
//! licence line, words of other makers, and loops without a limit in pure logic.
//!
//! It reads text, not types. A call through another name, a trait or a second function that calls
//! back is not seen as recursion.

pub mod args;
pub mod bounded;
pub mod code;
pub mod error;
pub mod finding;
pub mod job;
pub mod sizes;
pub mod text;

pub use error::Error;
pub use finding::Finding;
