// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Loops without a limit and functions that call themselves, for the pure logic.
use std::path::Path;

use rows::tokens::{Kind, Token};

use crate::code::{closing, is_punct, is_word, opening};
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
    let stem = file.file_stem().and_then(|stem| stem.to_str());
    let module = stem.filter(|stem| *stem != "lib").unwrap_or("crate");
    let mut findings = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let what = endless(tokens, at).or_else(|| calls_itself(tokens, at, module));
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

/// `0..` followed by what closes an expression. `[1..]` and `get(1..)` cut a slice, which has an end.
fn open_range(tokens: &[Token], at: usize) -> bool {
    let after = tokens.get(at.saturating_add(2)).map(|token| &token.kind);
    let before = at.checked_sub(1).and_then(|before| tokens.get(before));
    is_punct(tokens.get(at.saturating_add(1)), '.')
        && matches!(after, Some(Kind::Punct(')' | '{' | ';' | ',')))
        && matches!(
            before.map(|token| &token.kind),
            Some(Kind::Word(_) | Kind::Punct(')' | ']'))
        )
        && !cuts(tokens, at)
}

/// Whether `at` stands directly inside the brackets of `get(…)` or `get_mut(…)`.
fn cuts(tokens: &[Token], at: usize) -> bool {
    let mut depth = 0_usize;
    for open in (0..at).rev() {
        match tokens.get(open).map(|token| &token.kind) {
            Some(Kind::Punct(')' | ']' | '}')) => depth = depth.saturating_add(1),
            Some(Kind::Punct('(' | '[' | '{')) if depth == 0 => {
                let name = open.checked_sub(1).and_then(|name| tokens.get(name));
                return is_word(name, "get") || is_word(name, "get_mut");
            }
            Some(Kind::Punct('(' | '[' | '{')) => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    false
}

/// For the `fn` at `at` in module `module`: whether its body names it.
fn calls_itself(tokens: &[Token], at: usize, module: &str) -> Option<String> {
    if !is_word(tokens.get(at), "fn") {
        return None;
    }
    let Some(Kind::Word(name)) = tokens.get(at.saturating_add(1)).map(|token| &token.kind) else {
        return None;
    };
    let open = opening(tokens, at, &['{'])?;
    let owner = owner(tokens, at);
    let homes = ["Self", "self", module, owner.unwrap_or("Self")];
    let calls = (open..closing(tokens, open))
        .any(|here| is_word(tokens.get(here), name) && is_itself(tokens, here, &homes));
    calls.then(|| format!("function {name} calls itself"))
}

/// Whether the name at `at` means the function around it: called alone or behind `self.`, or
/// named, called or not, behind one of its `homes`.
fn is_itself(tokens: &[Token], at: usize, homes: &[&str]) -> bool {
    let back = |steps: usize| at.checked_sub(steps).and_then(|at| tokens.get(at));
    let next = |steps: usize| tokens.get(at.saturating_add(steps));
    let called = is_punct(next(1), '(') || (is_punct(next(1), ':') && is_punct(next(3), '<'));
    if is_punct(back(1), '.') {
        return called && is_word(back(2), "self") && !is_punct(back(3), '.');
    }
    if is_punct(back(1), ':') && is_punct(back(2), ':') {
        return homes.iter().any(|home| is_word(back(3), home));
    }
    called && !is_word(back(1), "fn")
}

/// The type of the `impl` around `at`.
fn owner(tokens: &[Token], at: usize) -> Option<&str> {
    let starts = |start: &usize| {
        let before = start.checked_sub(1).and_then(|before| tokens.get(before));
        is_word(tokens.get(*start), "impl")
            && (before.is_none()
                || is_word(before, "unsafe")
                || ['}', '{', ';', ']'].iter().any(|c| is_punct(before, *c)))
    };
    (0..at).rev().filter(starts).find_map(|start| {
        let open = opening(tokens, start, &['{'])?;
        (open < at && at < closing(tokens, open)).then(|| of_type(tokens, start, open))?
    })
}

/// The last name outside `<…>` between an `impl` and its body or its `where`.
fn of_type(tokens: &[Token], start: usize, open: usize) -> Option<&str> {
    let (mut angles, mut name) = (0_usize, None);
    for token in tokens.get(start.saturating_add(1)..open)? {
        match &token.kind {
            Kind::Punct('<') => angles = angles.saturating_add(1),
            Kind::Punct('>') => angles = angles.saturating_sub(1),
            Kind::Word(word) if angles == 0 && word == "where" => break,
            Kind::Word(word) if angles == 0 => name = Some(word.as_str()),
            _ => {}
        }
    }
    name
}

#[cfg(test)]
mod tests;
