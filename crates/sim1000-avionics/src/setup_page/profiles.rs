// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box with the profiles of the crew, and the windows in which one is made, named anew or deleted:
//! 02177-03b#s1-4-crew-profiles.
//!
//! The guide has the lines of the windows and their order. How the cursor goes through them is assumed to be as on
//! the page: a ring that chooses or enters something does it until the crew confirms it, and only then is it taken.

use super::transfer::TransferWindow;
use super::{Field, Settings};
use crate::plan_comment::CommentEntry;
use crate::setup::profiles::{
    Basis, CrewProfiles, FACTORY_NAME, LETTERS, MOST, Profile, ProfileCard, ProfileName,
};

/// How many names a list has at a time. Basis: assumed.
pub const LINES: usize = 8;

/// The name of a profile while it is being entered.
pub type ProfileNameEntry = CommentEntry<LETTERS>;

/// What a window is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Task {
    /// A new profile is made.
    Create,
    /// One gets another name.
    Rename,
    /// One goes.
    Delete,
}

/// Where the cursor of a window can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Line {
    /// The name that is entered.
    Name,
    /// The profile that is meant, or on which a new one is based.
    Profile,
    /// The button that does it.
    Do,
    /// The one that does it and goes over to the new profile.
    Activate,
    /// The one that does nothing.
    Cancel,
}

impl Task {
    /// The one that the button in this field begins.
    pub(super) const fn of(field: Field) -> Option<Self> {
        match field {
            Field::CreateProfile => Some(Self::Create),
            Field::RenameProfile => Some(Self::Rename),
            Field::DeleteProfile => Some(Self::Delete),
            _ => None,
        }
    }

    /// Whether it can be done while the crew has made so many profiles. With none there is none to change:
    /// 02177-03b#fig-1-14 has both buttons dark then. That the other one is dark without room is assumed.
    #[must_use]
    pub const fn is_possible(self, made: usize) -> bool {
        match self {
            Self::Create => made < MOST,
            Self::Rename | Self::Delete => made > 0,
        }
    }

    /// The lines of its window from the top, in the order of the steps in the guide.
    #[must_use]
    pub const fn lines(self) -> &'static [Line] {
        match self {
            Self::Create => &[
                Line::Name,
                Line::Profile,
                Line::Do,
                Line::Activate,
                Line::Cancel,
            ],
            Self::Rename => &[Line::Profile, Line::Name, Line::Do, Line::Cancel],
            Self::Delete => &[Line::Profile, Line::Do, Line::Cancel],
        }
    }

    /// How many there are to choose from.
    const fn count(self, profiles: &CrewProfiles) -> usize {
        match self {
            Self::Create => profiles.len().saturating_add(2),
            Self::Rename | Self::Delete => profiles.len(),
        }
    }

    /// The name at this place of the list.
    fn name(self, place: usize, profiles: &CrewProfiles) -> &str {
        let profile = match self {
            Self::Create => match basis(place) {
                Basis::Factory => return FACTORY_NAME,
                Basis::Of(profile) => profile,
            },
            Self::Rename | Self::Delete => Profile::Own(place),
        };
        profiles.name(profile)
    }
}

/// What stands at this place of the list for a new one, in the order in which the guide names them.
const fn basis(place: usize) -> Basis {
    match place {
        0 => Basis::Factory,
        1 => Basis::Of(Profile::Default),
        own => Basis::Of(Profile::Own(own.saturating_sub(2))),
    }
}

/// The profile at this place of the list on the page.
pub(super) const fn listed(place: usize) -> Profile {
    match place {
        0 => Profile::Default,
        own => Profile::Own(own.saturating_sub(1)),
    }
}

/// Its place there.
pub(super) const fn place_of(profile: Profile) -> usize {
    match profile {
        Profile::Default => 0,
        Profile::Own(place) => place.saturating_add(1),
    }
}

/// So many clicks from a place in a list of so many, and not beyond its ends.
pub(super) fn moved(place: usize, clicks: i8, count: usize) -> usize {
    let to = place.saturating_add_signed(isize::from(clicks));
    to.min(count.saturating_sub(1))
}

/// The names from which one is chosen, as many of them as are seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProfileList {
    /// Those that are seen, from the top. An empty one is none.
    pub names: [ProfileName; LINES],
    /// How many are above them.
    pub above: usize,
    /// Which one is highlighted, counted from the first of all.
    pub chosen: usize,
    /// How many there are.
    pub all: usize,
}

impl ProfileList {
    pub(super) fn of<'a>(chosen: usize, all: usize, name: impl Fn(usize) -> &'a str) -> Self {
        let last = all.saturating_sub(LINES);
        let above = chosen.saturating_sub(LINES / 2).min(last);
        let mut names = [ProfileName::EMPTY; LINES];
        for (seen, place) in names.iter_mut().zip(above..all) {
            *seen = ProfileName::new(name(place)).unwrap_or_default();
        }
        Self {
            names,
            above,
            chosen,
            all,
        }
    }
}

/// What a window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileWindow {
    /// What it is for.
    pub task: Task,
    /// Where its cursor stands.
    pub line: Line,
    /// The name that was entered.
    pub name: ProfileName,
    /// The one that is being entered.
    pub entry: Option<ProfileNameEntry>,
    /// The name of the profile that is meant, or on which a new one is based.
    pub profile: ProfileName,
    /// The name cannot be given.
    pub is_refused: bool,
}

/// What the crew does in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Window {
    task: Task,
    line: Line,
    name: ProfileName,
    entry: Option<ProfileNameEntry>,
    /// The place in the list that was taken, and the one that is highlighted while it is open.
    taken: usize,
    chosen: Option<usize>,
    is_refused: bool,
}

impl Window {
    /// Opens the one for this. To change is at first the active profile, which is assumed.
    pub(super) fn of(task: Task, profiles: &CrewProfiles) -> Self {
        let taken = match (task, profiles.active()) {
            (Task::Rename | Task::Delete, Profile::Own(place)) => place,
            _ => 0,
        };
        let mut window = Self {
            task,
            line: Line::Cancel,
            name: ProfileName::EMPTY,
            entry: None,
            taken,
            chosen: None,
            is_refused: false,
        };
        window.begin();
        window.name_anew(profiles);
        window
    }

    /// The cursor goes to the first line.
    fn begin(&mut self) {
        self.line = self.task.lines().first().copied().unwrap_or(self.line);
    }

    /// The entry of another name begins with the one that the profile has. Basis: assumed, as for a waypoint of the
    /// crew.
    fn name_anew(&mut self, profiles: &CrewProfiles) {
        if self.task == Task::Rename {
            let name = self.task.name(self.taken, profiles);
            self.name = ProfileName::new(name).unwrap_or_default();
        }
    }

    /// Goes to another line, and what was not confirmed in the one before is lost.
    fn go(&mut self, clicks: i8) {
        let lines = self.task.lines();
        let is = lines.iter().position(|line| *line == self.line);
        let to = moved(is.unwrap_or_default(), clicks, lines.len());
        self.line = lines.get(to).copied().unwrap_or(self.line);
        self.chosen = None;
    }

    /// Turns the large ring: to another letter of a name that is being entered, or else to another line.
    pub(super) fn large(&mut self, clicks: i8) {
        self.is_refused = false;
        match &mut self.entry {
            Some(entry) => entry.go(clicks),
            None => self.go(clicks),
        }
    }

    /// Turns the small ring: it chooses a letter or a profile.
    pub(super) fn small(&mut self, clicks: i8, profiles: &CrewProfiles) {
        self.is_refused = false;
        match self.line {
            Line::Name => {
                let begin = || ProfileNameEntry::of_words(&self.name);
                self.entry.get_or_insert_with(begin).turn(clicks);
            }
            Line::Profile => {
                let from = self.chosen.unwrap_or(self.taken);
                self.chosen = Some(moved(from, clicks, self.task.count(profiles)));
            }
            Line::Do | Line::Activate | Line::Cancel => {}
        }
    }

    /// Confirms what is highlighted. True: the window has done its work and closes.
    pub(super) fn enter(&mut self, set: &mut Settings<'_>) -> bool {
        self.is_refused = false;
        match self.line {
            Line::Name => self.take_name(set.profiles),
            Line::Profile => {
                if let Some(place) = self.chosen.take() {
                    self.taken = place;
                    self.name_anew(set.profiles);
                }
                self.go(1);
            }
            Line::Do => return self.carry_out(set, false),
            Line::Activate => return self.carry_out(set, true),
            Line::Cancel => return true,
        }
        false
    }

    /// Takes the name that was entered. One that a profile cannot have stays there to be corrected.
    fn take_name(&mut self, profiles: &CrewProfiles) {
        let entered = |entry: &ProfileNameEntry| ProfileName::new(entry.written().trim_end());
        let entered = self.entry.as_ref().map(entered);
        let name = entered.map_or(self.name, Result::unwrap_or_default);
        let place = (self.task == Task::Rename).then_some(self.taken);
        if profiles.check(&name, place).is_err() {
            self.is_refused = true;
            return;
        }
        self.name = name;
        self.entry = None;
        self.go(1);
    }

    fn carry_out(&mut self, set: &mut Settings<'_>, activates: bool) -> bool {
        let Settings {
            setup, profiles, ..
        } = set;
        let own = Profile::Own(self.taken);
        let went = match self.task {
            Task::Create => {
                let new = profiles.create(self.name, basis(self.taken), setup);
                new.and_then(|new| match activates {
                    true => profiles.activate(new, setup),
                    false => Ok(()),
                })
            }
            Task::Rename => profiles.rename(own, self.name),
            Task::Delete => profiles.delete(own, setup),
        };
        if went.is_err() {
            self.is_refused = true;
            self.begin();
        }
        went.is_ok()
    }

    /// Takes back what is chosen or entered and not confirmed. True: there is nothing, so the window closes.
    pub(super) fn clear(&mut self) -> bool {
        let was_refused = core::mem::take(&mut self.is_refused);
        let was_entered = self.entry.take().is_some();
        let was_chosen = self.chosen.take().is_some();
        !(was_refused || was_entered || was_chosen)
    }

    /// The list, while one is chosen from it.
    fn list(&self, profiles: &CrewProfiles) -> Option<ProfileList> {
        let name = |place| self.task.name(place, profiles);
        let count = self.task.count(profiles);
        self.chosen
            .map(|chosen| ProfileList::of(chosen, count, name))
    }

    fn shown(&self, profiles: &CrewProfiles) -> ProfileWindow {
        let place = self.chosen.unwrap_or(self.taken);
        ProfileWindow {
            task: self.task,
            line: self.line,
            name: self.name,
            entry: self.entry,
            profile: ProfileName::new(self.task.name(place, profiles)).unwrap_or_default(),
            is_refused: self.is_refused,
        }
    }
}

/// What the page shows of the profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProfileBox {
    /// The name of the active one, or of the one that is being chosen in its place.
    pub name: ProfileName,
    /// How many the crew has made.
    pub made: usize,
    /// The names, while one of them is chosen: in the window if one is open, and otherwise on the page.
    pub list: Option<ProfileList>,
    /// The window over the page.
    pub window: Option<ProfileWindow>,
    /// The importing or exporting window over the page.
    pub transfer: Option<TransferWindow>,
}

impl ProfileBox {
    pub(super) fn of(
        profiles: &CrewProfiles,
        chosen: Option<usize>,
        window: Option<&Window>,
        transfer: Option<&super::transfer::Transfer>,
        card: Option<&dyn ProfileCard>,
    ) -> Self {
        let its = chosen.map_or(profiles.active(), listed);
        let name = |place| profiles.name(listed(place));
        let count = profiles.len().saturating_add(1);
        let on_page = chosen.map(|chosen| ProfileList::of(chosen, count, name));
        let list = on_page
            .or_else(|| window.and_then(|window| window.list(profiles)))
            .or_else(|| transfer.and_then(|transfer| transfer.list(profiles, card)));
        Self {
            name: ProfileName::new(profiles.name(its)).unwrap_or_default(),
            made: profiles.len(),
            list,
            window: window.map(|window| window.shown(profiles)),
            transfer: transfer.map(|transfer| transfer.shown(profiles, card)),
        }
    }
}
