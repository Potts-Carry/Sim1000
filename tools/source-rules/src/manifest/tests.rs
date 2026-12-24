// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const WORKSPACE: &str = "[workspace]\nmembers = [\"a\"]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n\n[workspace.lints.clippy]\npanic = \"forbid\"\nexit = \"forbid\"\n";

fn found(text: &str) -> Vec<String> {
    check(Path::new("Cargo.toml"), text, WORKSPACE)
        .into_iter()
        .map(|finding| finding.what)
        .collect()
}

#[test]
fn a_crate_inherits_the_lints_or_repeats_them_all() {
    let package = "[package]\nname = \"a\"\n";
    assert_eq!(
        found(&format!("{package}\n[lints]\nworkspace = true\n")),
        [""; 0]
    );
    let rust = "[lints.rust]\nunsafe_code=\"forbid\"\n";
    let clippy = "[lints.clippy]\nexit = \"forbid\"\n# why\npanic = \"forbid\"\nmore = \"deny\"\n";
    assert_eq!(found(&format!("{package}{rust}{clippy}")), [""; 0]);
    assert_eq!(found(package).len(), 3);
    assert_eq!(
        found(&format!("{package}[lints]\nworkspace = false\n")).len(),
        3
    );
    let weaker = clippy.replace("exit = \"forbid\"", "exit = \"warn\"");
    assert_eq!(
        found(&format!("{package}{rust}{weaker}")),
        ["[lints.clippy] lacks `exit=\"forbid\"` of the workspace"]
    );
}

#[test]
fn the_workspace_leaves_no_crate_out() {
    assert_eq!(found(WORKSPACE), [""; 0]);
    let without = WORKSPACE.replace("[workspace]\n", "[workspace]\nexclude = [\"b\"]\n");
    assert_eq!(found(&without).len(), 1);
}
