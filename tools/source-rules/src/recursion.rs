// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Functions that call themselves by their own name.
use rows::tokens::{Kind, Token};

use crate::code::{around, closing, is_punct, is_word, opening};

/// Where a function stands, and with that how it can be named.
enum Home<'a> {
    /// In a module of this name.
    Module(&'a str),
    /// In an `impl` or a `trait`.
    Type {
        /// The type, or the trait.
        name: Option<&'a str>,
        /// Whether `<Type as Trait>` can mean it.
        by_trait: bool,
    },
}

/// For the `fn` at `at` of a file whose module is `module`: whether its body names it.
pub fn calls_itself(tokens: &[Token], at: usize, module: &str) -> Option<String> {
    if !is_word(tokens.get(at), "fn") {
        return None;
    }
    let name = word(tokens, at.checked_add(1)?)?;
    let open = opening(tokens, at, &['{'])?;
    let home = in_type(tokens, at).unwrap_or(Home::Module(module));
    let calls = (open..closing(tokens, open))
        .any(|here| is_word(tokens.get(here), name) && is_itself(tokens, here, &home));
    calls.then(|| format!("function {name} calls itself"))
}

fn word(tokens: &[Token], at: usize) -> Option<&str> {
    match &tokens.get(at)?.kind {
        Kind::Word(word) => Some(word),
        _ => None,
    }
}

/// Whether the name at `at` means the function at `home`: alone if it is called, behind `self.`,
/// or as a value or a call behind a path that leads to it.
fn is_itself(tokens: &[Token], at: usize, home: &Home<'_>) -> bool {
    let next = |steps: usize| tokens.get(at.saturating_add(steps));
    let called = is_punct(next(1), '(') || (is_punct(next(1), ':') && is_punct(next(3), '<'));
    let method = matches!(home, Home::Type { .. });
    let Some(before) = at.checked_sub(1) else {
        return false;
    };
    if is_punct(tokens.get(before), '.') {
        return method && called && is_self(tokens, before);
    }
    if let Some(end) = path_end(tokens, at) {
        return leads_to(tokens, end, home);
    }
    called && !method && !is_word(tokens.get(before), "fn")
}

/// Index of what stands before the `::` in front of `at`.
fn path_end(tokens: &[Token], at: usize) -> Option<usize> {
    let colons = at.checked_sub(2)?;
    let both = [colons, colons.saturating_add(1)];
    let path = both.iter().all(|at| is_punct(tokens.get(*at), ':'));
    path.then(|| colons.checked_sub(1))?
}

/// Whether what stands before the dot is `self`, also as `(&mut *self)`.
fn is_self(tokens: &[Token], dot: usize) -> bool {
    let Some(last) = dot.checked_sub(1) else {
        return false;
    };
    let before = |at: usize| at.checked_sub(1).and_then(|at| tokens.get(at));
    if is_word(tokens.get(last), "self") {
        return !is_punct(before(last), '.');
    }
    let Some(open) = around(tokens, last).filter(|_| is_punct(tokens.get(last), ')')) else {
        return false;
    };
    let inside = tokens.get(open.saturating_add(1)..last).unwrap_or_default();
    let plain = |token: &Token| match &token.kind {
        Kind::Word(word) => word == "self" || word == "mut",
        Kind::Punct(c) => *c == '&' || *c == '*',
        _ => false,
    };
    let call = matches!(
        before(open),
        Some(Token {
            kind: Kind::Word(_),
            ..
        })
    );
    !call && inside.iter().all(plain) && inside.iter().any(|token| is_word(Some(token), "self"))
}

/// Whether the path that ends at `end` leads to `home`. A path from another crate does not.
fn leads_to(tokens: &[Token], end: usize, home: &Home<'_>) -> bool {
    let mut last = end;
    if is_punct(tokens.get(end), '>') {
        let Some(open) = angle(tokens, end) else {
            return false;
        };
        let Some(before) = path_end(tokens, open) else {
            // `<Type>::` or `<Type as Trait>::`.
            let by_trait = matches!(home, Home::Type { by_trait: true, .. });
            let mut inside = tokens.get(open..end).unwrap_or_default().iter();
            return is_home(word(tokens, open.saturating_add(1)), home)
                && (by_trait || !inside.any(|token| is_word(Some(token), "as")));
        };
        last = before;
    }
    let mut first = last;
    while let Some(before) = path_end(tokens, first) {
        first = before;
    }
    let from_here = word(tokens, first).is_some_and(|w| ["crate", "self", "super"].contains(&w));
    is_home(word(tokens, last), home) && (first == last || from_here)
}

fn is_home(name: Option<&str>, home: &Home<'_>) -> bool {
    match home {
        Home::Module(module) => name == Some("self") || name == Some(module),
        Home::Type { name: own, .. } => name == Some("Self") || (own.is_some() && name == *own),
    }
}

/// Index of the `<` that the `>` at `end` closes.
fn angle(tokens: &[Token], end: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for at in (0..=end).rev() {
        if is_punct(tokens.get(at), '>') && !is_arrow(tokens, at) {
            depth = depth.saturating_add(1);
        } else if is_punct(tokens.get(at), '<') {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

/// Whether the `>` at `at` belongs to `->`.
fn is_arrow(tokens: &[Token], at: usize) -> bool {
    is_punct(at.checked_sub(1).and_then(|at| tokens.get(at)), '-')
}

/// The `impl` or `trait` whose braces are the innermost around `at`.
fn in_type(tokens: &[Token], at: usize) -> Option<Home<'_>> {
    let open = around(tokens, at)?;
    // `impl` also stands in types; there something else comes before it.
    let begins = |start: usize| {
        let before = start.checked_sub(1).and_then(|before| tokens.get(before));
        before.is_none()
            || is_word(before, "unsafe")
            || ['}', '{', ';', ']'].iter().any(|c| is_punct(before, *c))
    };
    let start = (0..open).rev().find(|start| {
        let implements = is_word(tokens.get(*start), "impl") && begins(*start);
        (implements || is_word(tokens.get(*start), "trait"))
            && opening(tokens, *start, &['{']) == Some(open)
    })?;
    if is_word(tokens.get(start), "trait") {
        let name = word(tokens, start.checked_add(1)?);
        return Some(Home::Type {
            name,
            by_trait: true,
        });
    }
    let (mut angles, mut name, mut by_trait) = (0_usize, None, false);
    for at in start.saturating_add(1)..open {
        match &tokens.get(at)?.kind {
            Kind::Punct('<') => angles = angles.saturating_add(1),
            Kind::Punct('>') if !is_arrow(tokens, at) => angles = angles.saturating_sub(1),
            Kind::Word(word) if angles == 0 && word == "where" => break,
            Kind::Word(word) if angles == 0 && word == "for" => by_trait = true,
            Kind::Word(word) if angles == 0 => name = Some(word.as_str()),
            _ => {}
        }
    }
    Some(Home::Type { name, by_trait })
}

#[cfg(test)]
mod tests;
