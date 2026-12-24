// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The licence line, and words that may not appear.
use std::path::Path;

use crate::finding::Finding;

const LICENCE: &str = "SPDX-License-Identifier: AGPL-3.0-or-later";

/// Whether a source file names its licence in the first line, or in the second below a `#!`.
pub fn licence(file: &Path, text: &str) -> Option<Finding> {
    let kind = file.extension()?.to_str()?;
    let comment = match kind {
        "rs" | "wgsl" | "glsl" | "metal" | "js" | "mjs" | "ts" | "swift" | "c" | "h" | "cpp" => {
            "// "
        }
        "toml" | "sh" | "py" | "yml" | "yaml" => "# ",
        _ => return None,
    };
    let mut lines = text.lines().skip_while(|line| line.starts_with("#!/"));
    let named = lines.next().and_then(|line| line.strip_prefix(comment)) == Some(LICENCE);
    (!named).then(|| Finding::at(file, 0, format!("does not start with `{comment}{LICENCE}`")))
}

/// The words of a list, one on a line, in lower case; `#` starts a remark.
pub fn words(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_ascii_lowercase)
        .collect()
}

/// With fewer letters a word is only found on its own, `abc`, `ABC 12` and `Abc1200`, or as a part of
/// a joined name, `UnitAbc` and `ABCMode`, but not in `abcess`. Longer ones are found anywhere.
const SHORT: usize = 5;

/// Every line, and the path itself, that holds one of `words`, in any case.
pub fn foreign(file: &Path, text: &str, words: &[String]) -> Vec<Finding> {
    let path = file.to_string_lossy();
    std::iter::once(path.as_ref())
        .map(|path| (0, path))
        .chain(text.lines().enumerate())
        .flat_map(|(at, line)| {
            let lower = line.to_ascii_lowercase();
            words
                .iter()
                .filter(|word| holds(line, &lower, word))
                .map(|word| Finding::at(file, at, format!("`{word}` is another maker's name")))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether `line`, which is `lower` in lower case, holds `word`.
fn holds(line: &str, lower: &str, word: &str) -> bool {
    let letters = word.chars().filter(|c| c.is_alphabetic()).count();
    lower.match_indices(word).any(|(at, found)| {
        let (before, rest) = line.split_at_checked(at).unwrap_or((line, ""));
        let (found, after) = rest.split_at_checked(found.len()).unwrap_or((rest, ""));
        letters >= SHORT || (starts(before, found) && ends(found, after))
    })
}

/// Whether a name can start with `found` after `before`: at an edge, or where capitals begin.
fn starts(before: &str, found: &str) -> bool {
    let joined = found.starts_with(char::is_uppercase) && !before.ends_with(char::is_uppercase);
    !before.ends_with(char::is_alphanumeric) || joined
}

/// Whether a name can end with `found` before `after`: at an edge, which a letter after a digit is
/// as well, or where another word begins.
fn ends(found: &str, after: &str) -> bool {
    let mut after = after.chars();
    let (first, second) = (after.next(), after.next());
    let next_word = found.ends_with(char::is_lowercase) || second.is_some_and(char::is_lowercase);
    let model = found.ends_with(char::is_numeric);
    model
        || !first.is_some_and(char::is_alphabetic)
        || (first.is_some_and(char::is_uppercase) && next_word)
}

#[cfg(test)]
mod tests;
