// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The checklists, from the page on which a procedure is loaded.

use super::*;
use crate::checklists::tests::some;
use crate::pages::Group;

/// The key, by its slot.
const CHECKLIST: u8 = 12;

fn looks(crew: &Crew) -> Look {
    let key = crew.page().softkeys[usize::from(CHECKLIST.saturating_sub(1))].unwrap();
    assert_eq!(key.label, "Checklist");
    key.look
}

/// [2: ADD-257]
#[test]
fn the_key_leads_there_and_what_was_chosen_is_gone() {
    let (mut crew, _) = crew(Display::MultiFunction, &[&two_points]);
    crew.open(ProcedureKind::Departure);
    assert_eq!(looks(&crew), Look::Subdued);
    crew.work(&[Act::Softkey(CHECKLIST)]);
    assert!(crew.is_open());

    crew.flight.checklists = Some(Box::new(some()));
    crew.work(&[]);
    assert_eq!(looks(&crew), Look::Plain);
    crew.work(&[Act::Softkey(CHECKLIST)]);
    assert!(!crew.is_open());
    assert_eq!(crew.page().group, Group::Checklists);
    crew.work(&[Act::Enter]);
    assert!(crew.page().checklist.unwrap().lines[0].unwrap().is_checked);
}
