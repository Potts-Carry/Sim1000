// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A Rust file as tokens, without comments and without its tests.
use rows::tokens::{Kind, Token, tokens};

/// The tokens that are code. Strings stay, as one token each.
pub fn code(text: &str) -> Vec<Token> {
    tokens(text)
        .into_iter()
        .filter(|token| !matches!(token.kind, Kind::Doc(_) | Kind::OtherDoc(_)))
        .collect()
}

/// Whether `token` is the word `text`.
pub fn is_word(token: Option<&Token>, text: &str) -> bool {
    matches!(token, Some(Token { kind: Kind::Word(word), .. }) if word == text)
}

/// Whether `token` is the character `c`.
pub fn is_punct(token: Option<&Token>, c: char) -> bool {
    matches!(token, Some(Token { kind: Kind::Punct(p), .. }) if *p == c)
}

/// Index of the bracket that closes the one at `open`, or the last index of an unfinished file.
pub fn closing(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0_usize;
    for (at, token) in tokens.iter().enumerate().skip(open) {
        match token.kind {
            Kind::Punct('(' | '[' | '{') => depth = depth.saturating_add(1),
            Kind::Punct(')' | ']' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at;
                }
            }
            _ => {}
        }
    }
    tokens.len().saturating_sub(1)
}

/// The same tokens without items under `#[cfg(test)]`.
pub fn without_tests(tokens: &[Token]) -> Vec<Token> {
    const GATE: [&str; 7] = ["#", "[", "cfg", "(", "test", ")", "]"];
    let gate = |at: usize| {
        GATE.iter().enumerate().all(|(step, wanted)| {
            tokens
                .get(at.saturating_add(step))
                .is_some_and(|token| match &token.kind {
                    Kind::Word(word) => word == wanted,
                    Kind::Punct(c) => wanted.chars().eq([*c]),
                    _ => false,
                })
        })
    };
    let mut out = Vec::new();
    let mut resume = 0;
    for (at, token) in tokens.iter().enumerate() {
        if at < resume {
            continue;
        }
        if gate(at) {
            resume = item_end(tokens, at.saturating_add(GATE.len()));
        } else {
            out.push(token.clone());
        }
    }
    out
}

/// Index after the item that starts at `from`: past its `;`, or past its closing brace.
fn item_end(tokens: &[Token], from: usize) -> usize {
    let mut at = from;
    while let Some(token) = tokens.get(at) {
        match token.kind {
            Kind::Punct(';') => return at.saturating_add(1),
            Kind::Punct('{') => return closing(tokens, at).saturating_add(1),
            Kind::Punct('(' | '[') => at = closing(tokens, at),
            _ => {}
        }
        at = at.saturating_add(1);
    }
    at
}
