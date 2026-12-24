// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! `source-rules`: exits 0 when every rule holds, 1 on findings, 2 when an input cannot be judged.
use std::io::Write;
use std::process::ExitCode;

fn main() -> std::io::Result<ExitCode> {
    let mut stderr = std::io::stderr().lock();
    let report = source_rules::args::parse(std::env::args().skip(1))
        .and_then(|args| source_rules::job::run_blocking(&args));
    let report = match report {
        Ok(report) => report,
        Err(error) => {
            writeln!(stderr, "source-rules: {error}")?;
            return Ok(ExitCode::from(2));
        }
    };
    for finding in &report.findings {
        writeln!(stderr, "{finding}")?;
    }
    let wrong = report.findings.len();
    writeln!(stderr, "{} files, {wrong} wrong", report.files)?;
    Ok(if report.findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
