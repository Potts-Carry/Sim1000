// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Loops without a limit and functions that call themselves, for the pure logic.
use std::path::Path;

use rows::tokens::{Kind, Token};

use crate::code::{closing, is_punct, is_word};
use crate::finding::Finding;

/// Iterators that never end by themselves.
const ENDLESS: [&str; 5] = ["repeat", "repeat_with", "cycle", "successors", "from_fn"];

/// The comment that names the limit of the line below it.
const REASON: &str = "// bounded: ";

/// Everything in one file that may not end. A line whose predecessor is a comment `// bounded:`
/// with a reason is passed over.
pub fn check(file: &Path, text: &str, tokens: &[Token]) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let explained = |at: usize| {
        at.checked_sub(1)
            .and_then(|before| lines.get(before))
            .and_then(|line| line.trim().strip_prefix(REASON))
            .is_some_and(|reason| !reason.trim().is_empty())
    };
    let mut findings = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let what = endless(tokens, at).or_else(|| calls_itself(tokens, at));
        if let Some(what) = what
            && !explained(token.at)
        {
            findings.push(Finding::at(file, token.at, what));
        }
    }
    findings
}

fn endless(tokens: &[Token], at: usize) -> Option<String> {
    match &tokens.get(at)?.kind {
        Kind::Word(word) if word == "while" || word == "loop" => {
            Some(format!("`{word}` has no limit that a reader can see"))
        }
        Kind::Word(word) if ENDLESS.contains(&word.as_str()) => {
            Some(format!("`{word}` never ends by itself"))
        }
        Kind::Punct('.') if open_range(tokens, at) => {
            Some("a range without an end never ends by itself".into())
        }
        _ => None,
    }
}

/// `0..` followed by what closes an expression. `[1..]` cuts a slice, which has an end.
fn open_range(tokens: &[Token], at: usize) -> bool {
    let after = tokens.get(at.saturating_add(2)).map(|token| &token.kind);
    let before = at.checked_sub(1).and_then(|before| tokens.get(before));
    is_punct(tokens.get(at.saturating_add(1)), '.')
        && matches!(after, Some(Kind::Punct(')' | '{' | ';')))
        && matches!(
            before.map(|token| &token.kind),
            Some(Kind::Word(_) | Kind::Punct(')' | ']'))
        )
}

/// For the `fn` at `at`: whether its body names it as `f(`, `self.f(` or `Self::f(`.
fn calls_itself(tokens: &[Token], at: usize) -> Option<String> {
    if !is_word(tokens.get(at), "fn") {
        return None;
    }
    let Some(Kind::Word(name)) = tokens.get(at.saturating_add(1)).map(|token| &token.kind) else {
        return None;
    };
    let open = body(tokens, at)?;
    let calls = (open..closing(tokens, open)).any(|here| {
        is_word(tokens.get(here), name)
            && is_punct(tokens.get(here.saturating_add(1)), '(')
            && own(tokens, here)
    });
    calls.then(|| format!("function {name} calls itself"))
}

/// Whether the name at `at` stands alone or behind `self.` or `Self::`.
fn own(tokens: &[Token], at: usize) -> bool {
    let back = |steps: usize| at.checked_sub(steps).and_then(|at| tokens.get(at));
    if is_punct(back(1), '.') {
        return is_word(back(2), "self") && !is_punct(back(3), '.');
    }
    if is_punct(back(1), ':') {
        return is_word(back(3), "Self");
    }
    !is_word(back(1), "fn")
}

/// The `{` of the function at `at`; none for a declaration in a trait.
fn body(tokens: &[Token], at: usize) -> Option<usize> {
    let mut at = at;
    loop {
        match tokens.get(at)?.kind {
            Kind::Punct(';') => return None,
            Kind::Punct('{') => return Some(at),
            Kind::Punct('(' | '[') => at = closing(tokens, at),
            _ => {}
        }
        at = at.saturating_add(1);
    }
}

#[cfg(test)]
mod tests;
