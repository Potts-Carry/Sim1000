// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Manifests: every crate keeps the lints of the workspace, and none is left out of it. Cargo only
//! warns about the first and says nothing about the second.
use std::path::Path;

use crate::finding::Finding;

/// The lines `key = value` under one `[head]`, without spaces and remarks.
struct Section<'a> {
    head: &'a str,
    at: usize,
    lines: Vec<String>,
}

fn sections(text: &str) -> Vec<Section<'_>> {
    let mut out: Vec<Section<'_>> = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let line = line.trim();
        if let Some(head) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let lines = Vec::new();
            out.push(Section { head, at, lines });
        } else if let Some(section) = out.last_mut()
            && !line.is_empty()
            && !line.starts_with('#')
        {
            section.lines.push(line.replace(' ', ""));
        }
    }
    out
}

/// Checks the manifest `text` of `file` against that of the workspace.
pub fn check(file: &Path, text: &str, workspace: &str) -> Vec<Finding> {
    let own = sections(text);
    let find = |head: &str| own.iter().find(|section| section.head == head);
    let mut findings = Vec::new();
    if let Some(section) = find("workspace")
        && section.lines.iter().any(|line| line.starts_with("exclude"))
    {
        let what = "a crate that is left out of the workspace is not checked";
        findings.push(Finding::at(file, section.at, what));
    }
    let inherits =
        |section: &Section<'_>| section.lines.iter().any(|line| line == "workspace=true");
    if find("package").is_none() || find("lints").is_some_and(inherits) {
        return findings;
    }
    for wanted in sections(workspace) {
        let Some(head) = wanted.head.strip_prefix("workspace.lints.") else {
            continue;
        };
        let head = format!("lints.{head}");
        let held = find(&head);
        for line in &wanted.lines {
            if !held.is_some_and(|section| section.lines.contains(line)) {
                let at = held.map_or(0, |section| section.at);
                let what = format!("[{head}] lacks `{line}` of the workspace");
                findings.push(Finding::at(file, at, what));
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests;
