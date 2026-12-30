// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of the multi-function display on which the crew works through the checklists: 02177-03b#s8-9.
//!
//! Not here yet: what the page with which the display starts says of the file, as there is no such page.

use crate::checklists::{Response, Title, What};

mod work;

pub(crate) use work::{EXIT, Work};

/// Its name.
pub(crate) const CHECKLIST: &str = "Checklist";

/// So many items are in sight at a time: 02177-03b#fig-8-64 has room for them between its edges.
pub const LINES: usize = 13;
/// So many names a window shows from which a group or a list is chosen. Basis: assumed.
pub const NAMES: usize = 10;

/// One item as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Line {
    /// What it is about.
    pub what: What,
    /// What is to be done with that. It can be empty.
    pub response: Response,
    /// The crew has done it.
    pub is_checked: bool,
}

/// What the cursor is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected {
    /// The item on this line of those in sight.
    Line(usize),
    /// The question whether to go to the next list.
    Next,
}

/// Whether everything in the list is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// It is.
    Finished,
    /// The crew is at the end, and something is left.
    NotFinished,
}

/// The field in which something is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choosing {
    /// That with the group.
    Group,
    /// That with the list.
    List,
}

/// The window from which a group or a list is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// Which of them.
    pub of: Choosing,
    /// The names in sight.
    pub names: [Option<Title>; NAMES],
    /// Which of these the crew has turned to.
    pub chosen: usize,
    /// So many are above those in sight, and there are so many in all.
    pub reach: [usize; 2],
}

/// The page as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChecklistPage {
    /// The name of the group.
    pub group: Title,
    /// The name of the list.
    pub list: Title,
    /// The items in sight.
    pub lines: [Option<Line>; LINES],
    /// So many are above those in sight, and there are so many in all.
    pub reach: [usize; 2],
    /// Where the cursor is, if there is one and nothing is being chosen.
    pub selected: Option<Selected>,
    /// What is said at the foot.
    pub ending: Option<Ending>,
    /// There is a list after this one.
    pub has_next: bool,
    /// The window over it.
    pub choice: Option<Choice>,
}
