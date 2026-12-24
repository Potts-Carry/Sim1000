// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Ways to compile code that the other rules do not look at.
use std::path::Path;

use rows::tokens::Token;

use crate::code::{is_punct, is_word};
use crate::finding::Finding;

/// Everything in the product code of one file that brings in code from elsewhere, and a module of
/// tests that is not marked as one: the rules take a file by its name for a test.
pub fn check(file: &Path, product: &[Token]) -> Vec<Finding> {
    let word = |at: usize, text: &str| is_word(product.get(at), text);
    let punct = |at: usize, c: char| is_punct(product.get(at), c);
    let mut findings = Vec::new();
    for (at, token) in product.iter().enumerate() {
        let next = at.saturating_add(1);
        let what = if word(at, "include") && punct(next, '!') {
            "include! compiles text that no rule reads"
        } else if punct(at, '[') && word(next, "path") {
            "a module lies where its name says, without #[path]"
        } else if word(at, "mod") && word(next, "tests") {
            "a module `tests` needs #[cfg(test)] above it"
        } else {
            continue;
        };
        findings.push(Finding::at(file, token.at, what));
    }
    findings
}

#[cfg(test)]
mod tests;
