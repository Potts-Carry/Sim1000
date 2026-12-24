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
        "rs" | "wgsl" => "// ",
        "toml" | "sh" => "# ",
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
        .map(str::to_lowercase)
        .collect()
}

/// Below this length a word is only found on its own: `abc`, `ABC 12` and `Abc1200`, but not in
/// `abcess`. Longer ones are found inside any name.
const SHORT: usize = 5;

/// Every line, and the path itself, that holds one of `words`, in any case.
pub fn foreign(file: &Path, text: &str, words: &[String]) -> Vec<Finding> {
    let path = file.to_string_lossy();
    std::iter::once(path.as_ref())
        .map(|path| (0, path))
        .chain(text.lines().enumerate())
        .flat_map(|(at, line)| {
            let line = line.to_lowercase();
            words
                .iter()
                .filter(|word| holds(&line, word))
                .map(|word| Finding::at(file, at, format!("`{word}` is another maker's name")))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn holds(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, found)| {
        let before = line.get(..at).and_then(|before| before.chars().next_back());
        let after = line
            .get(at.saturating_add(found.len())..)
            .and_then(|after| after.chars().next());
        let alone =
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphabetic);
        alone || word.len() >= SHORT
    })
}

#[cfg(test)]
mod tests;
