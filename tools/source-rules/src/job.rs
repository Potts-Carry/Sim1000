// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! One whole check: walk the tree and apply every rule to every file.
use std::path::{Path, PathBuf};

use crate::args::Args;
use crate::code::{code, without_tests};
use crate::error::Error;
use crate::finding::Finding;
use crate::{bounded, sizes, text};

/// What was found and how much was looked at.
#[derive(Debug, Default)]
pub struct Report {
    /// Broken rules.
    pub findings: Vec<Finding>,
    /// Files read.
    pub files: usize,
}

/// Runs what the arguments describe.
pub fn run_blocking(args: &Args) -> Result<Report, Error> {
    let list = args.root.join(&args.words);
    let words = text::words(&std::fs::read_to_string(&list).map_err(Error::io(&list))?);
    if words.is_empty() {
        return Err(Error::NoWords { path: list });
    }
    let mut files = Vec::new();
    walk(&args.root, Path::new(""), &mut files)?;
    for logic in &args.logic {
        let rust = |file: &PathBuf| file.starts_with(logic) && is_rust(file);
        if !files.iter().any(rust) {
            return Err(Error::NothingThere {
                path: args.root.join(logic),
            });
        }
    }
    let mut report = Report::default();
    for file in files {
        report.findings.extend(sizes::name(&file));
        let path = args.root.join(&file);
        let bytes = std::fs::read(&path).map_err(Error::io(&path))?;
        // Pictures and other files without text have no words to check.
        let text = std::str::from_utf8(&bytes).unwrap_or_default();
        if file != args.words && !args.exempt.iter().any(|exempt| file.starts_with(exempt)) {
            report.findings.extend(text::foreign(&file, text, &words));
        }
        report.findings.extend(text::licence(&file, text));
        if is_rust(&file) {
            report.findings.extend(rust(&file, text, &args.logic));
        }
        report.files = report.files.saturating_add(1);
    }
    Ok(report)
}

fn is_rust(file: &Path) -> bool {
    file.extension().is_some_and(|kind| kind == "rs")
}

/// Whether the whole file is a test: `tests.rs`, or anything in a folder `tests`.
fn is_test(file: &Path) -> bool {
    file.iter()
        .any(|part| part == "tests" || part == "tests.rs")
}

fn rust(file: &Path, text: &str, logic: &[PathBuf]) -> Vec<Finding> {
    let tokens = code(text);
    let mut findings = sizes::check(file, text, &tokens);
    if !is_test(file) {
        let product = without_tests(&tokens);
        findings.extend(sizes::counters(file, &product));
        if logic.iter().any(|folder| file.starts_with(folder)) {
            findings.extend(bounded::check(file, text, &product));
        }
    }
    findings
}

/// Adds the files below `folder` in a fixed order, without git's own and what cargo made.
fn walk(root: &Path, folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), Error> {
    let whole = root.join(folder);
    let mut entries = std::fs::read_dir(&whole)
        .and_then(Iterator::collect::<std::io::Result<Vec<_>>>)
        .map_err(Error::io(&whole))?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let relative = folder.join(entry.file_name());
        let kind = entry.file_type().map_err(Error::io(&path))?;
        if kind.is_dir() {
            if entry.file_name() != ".git" && !path.join("CACHEDIR.TAG").is_file() {
                walk(root, &relative, files)?;
            }
        } else if kind.is_file() {
            files.push(relative);
        }
    }
    Ok(())
}
