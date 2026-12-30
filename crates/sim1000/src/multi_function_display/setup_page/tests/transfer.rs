// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::setup_page::{
    ProfileList, TransferKind, TransferLine, TransferNotice, TransferWindow,
};

use super::*;

fn window(kind: TransferKind, notice: Option<(TransferNotice, bool)>) -> SetupPage {
    let mut shown = page();
    shown.profiles.transfer = Some(TransferWindow {
        kind,
        line: TransferLine::Do,
        profile: ProfileName::new("DEFAULT PROFILE").unwrap(),
        name: ProfileName::new("DEFAULT COPY").unwrap(),
        entry: None,
        notice,
    });
    shown
}

/// [2: SYS-330] [2: SYS-321]
#[test]
fn draws_import_window_and_result_notice() {
    let scenes = told(window(
        TransferKind::Import,
        Some((TransferNotice::ImportSucceeded, true)),
    ));
    assert_eq!(scenes.len(), 3);
    let modal: Vec<_> = texts(&scenes[1], WHITE)
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    assert!(modal.contains(&"Crew Profile Importing".to_owned()));
    let notice: Vec<_> = texts(&scenes[2], WHITE)
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    assert_eq!(notice, ["Crew profile", "import succeeded."]);
    let ok = texts(&scenes[2], BLACK);
    assert_eq!(ok[0].0, "OK");
}

/// [2: SYS-333] [2: SYS-334] [2: SYS-322] [2: SYS-335]
#[test]
fn draws_export_window_overwrite_prompt_and_dropdown() {
    let mut shown = window(
        TransferKind::Export,
        Some((TransferNotice::OverwriteFile, false)),
    );
    shown.profiles.list = Some(ProfileList {
        names: [
            ProfileName::new("DEFAULT PROFILE").unwrap(),
            ProfileName::new("PILOT").unwrap(),
            ProfileName::EMPTY,
            ProfileName::EMPTY,
            ProfileName::EMPTY,
            ProfileName::EMPTY,
            ProfileName::EMPTY,
            ProfileName::EMPTY,
        ],
        above: 0,
        chosen: 1,
        all: 2,
    });
    let scenes = told(shown);
    assert_eq!(scenes.len(), 4);
    let modal: Vec<_> = texts(&scenes[1], WHITE)
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    assert!(modal.contains(&"Crew Profile Exporting".to_owned()));
    let chosen: Vec<_> = texts(&scenes[2], BLACK)
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    assert_eq!(chosen[0], "PILOT");
    let lit: Vec<_> = texts(&scenes[3], BLACK)
        .into_iter()
        .map(|(w, _)| w)
        .collect();
    assert_eq!(lit[0], "CANCEL");
}
