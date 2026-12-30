// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Importing and exporting crew profiles to and from the card in the top slot of the multi-function display:
//! 02177-03b#s1-4-importing-a-profile-from-an-sd-card, 02177-03b#s1-4-exporting-a-profile-to-an-sd-card.

use super::Settings;
use super::profiles::{ProfileList, ProfileNameEntry, listed, moved, place_of};
use crate::setup::profiles::{
    CrewProfiles, DEFAULT_NAME, FACTORY_NAME, MOST, ProfileCard, ProfileIoError, ProfileName,
    ProfileRefusal,
};

/// The menu option that opens the importing window.
pub(crate) const IMPORT_OPTION: &str = "Import Crew Profile";
/// The menu option that opens the exporting window.
pub(crate) const EXPORT_OPTION: &str = "Export Crew Profile";
/// The softkey that opens the importing window.
pub(crate) const IMPORT_KEY: &str = "Import";
/// The softkey that opens the exporting window.
pub(crate) const EXPORT_KEY: &str = "Export";

/// Whether the window imports from or exports to the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransferKind {
    /// Reads a crew profile from the card into the system and activates it.
    Import,
    /// Writes a crew profile from the system onto the card.
    Export,
}

/// Where the cursor stands in the importing or exporting window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransferLine {
    /// The profile selected from the card (import) or the system (export).
    Profile,
    /// The target file name on the card (export only).
    Name,
    /// The button that starts the transfer.
    Do,
    /// The button that closes the window.
    Cancel,
}

/// What the prompt or result box below the transfer window says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransferNotice {
    /// The card has no valid crew profile files.
    NoFiles,
    /// The imported name already exists in the system.
    OverwriteProfile,
    /// The exported file name already exists on the card.
    OverwriteFile,
    /// The entered or selected name is invalid.
    InvalidName,
    /// All crew profile slots in the system are used.
    Full,
    /// Importing failed for another reason.
    ImportFailed,
    /// Importing succeeded and activated the profile.
    ImportSucceeded,
    /// Exporting failed.
    ExportFailed,
    /// Exporting succeeded.
    ExportSucceeded,
}

impl TransferNotice {
    /// Whether this notice asks OK or CANCEL rather than acknowledging a result.
    #[must_use]
    pub const fn is_question(self) -> bool {
        matches!(self, Self::OverwriteProfile | Self::OverwriteFile)
    }

    /// Whether acknowledging this notice closes the transfer window completely.
    const fn closes_window(self) -> bool {
        matches!(
            self,
            Self::NoFiles | Self::ImportSucceeded | Self::ExportSucceeded
        )
    }

    /// The exact message text from 02177-03b#s1-4-crew-profile-import-export-messages.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::NoFiles => "No crew profile files found.",
            Self::OverwriteProfile => "Overwrite existing profile?",
            Self::OverwriteFile => "Overwrite existing file?",
            Self::InvalidName => "Profile name invalid. Enter a different profile name.",
            Self::Full => {
                "All available crew profiles in use. Delete a profile before importing another."
            }
            Self::ImportFailed => "Crew profile import failed.",
            Self::ImportSucceeded => "Crew profile import succeeded.",
            Self::ExportFailed => "Crew profile export failed.",
            Self::ExportSucceeded => "Crew profile export succeeded.",
        }
    }
}

/// What the importing or exporting window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferWindow {
    /// Whether this imports or exports.
    pub kind: TransferKind,
    /// Where the cursor stands.
    pub line: TransferLine,
    /// The profile chosen for import or export.
    pub profile: ProfileName,
    /// The file name for export.
    pub name: ProfileName,
    /// The file name while it is being edited.
    pub entry: Option<ProfileNameEntry>,
    /// The prompt or result shown below the window, and whether `OK` is highlighted.
    pub notice: Option<(TransferNotice, bool)>,
}

/// Internal state of an open importing or exporting window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Transfer {
    kind: TransferKind,
    line: TransferLine,
    profile: ProfileName,
    name: ProfileName,
    entry: Option<ProfileNameEntry>,
    taken: usize,
    chosen: Option<usize>,
    notice: Option<(TransferNotice, bool)>,
}

impl TransferKind {
    /// The menu option or softkey label that opens this transfer window, if any.
    pub(crate) fn of(label: &str) -> Option<Self> {
        match label {
            IMPORT_KEY | IMPORT_OPTION => Some(Self::Import),
            EXPORT_KEY | EXPORT_OPTION => Some(Self::Export),
            _ => None,
        }
    }

    /// The lines of this window from top to bottom.
    #[must_use]
    pub const fn lines(self) -> &'static [TransferLine] {
        match self {
            Self::Import => &[
                TransferLine::Profile,
                TransferLine::Do,
                TransferLine::Cancel,
            ],
            Self::Export => &[
                TransferLine::Profile,
                TransferLine::Name,
                TransferLine::Do,
                TransferLine::Cancel,
            ],
        }
    }
}

impl Transfer {
    /// Opens the window for `kind`.
    pub(super) fn open(
        kind: TransferKind,
        profiles: &CrewProfiles,
        card: Option<&dyn ProfileCard>,
    ) -> Self {
        match kind {
            TransferKind::Import => {
                let first = card.filter(|c| c.count() > 0).and_then(|c| c.name(0));
                let (profile, notice) = match first {
                    Some(name) => (name, None),
                    None => (ProfileName::EMPTY, Some((TransferNotice::NoFiles, true))),
                };
                Self {
                    kind,
                    line: TransferLine::Do,
                    profile,
                    name: ProfileName::EMPTY,
                    entry: None,
                    taken: 0,
                    chosen: None,
                    notice,
                }
            }
            TransferKind::Export => {
                let active = profiles.active();
                let taken = place_of(active);
                let profile = ProfileName::new(profiles.name(active)).unwrap_or_default();
                let name = profiles.export_name(active);
                Self {
                    kind,
                    line: TransferLine::Do,
                    profile,
                    name,
                    entry: None,
                    taken,
                    chosen: None,
                    notice: None,
                }
            }
        }
    }

    /// Whether a non-question notice is currently displayed (dismissed by FMS push too).
    pub(super) const fn has_result(&self) -> bool {
        matches!(self.notice, Some((notice, _)) if !notice.is_question())
    }

    /// Turns the large ring inside the transfer window.
    pub(super) fn large(&mut self, clicks: i8) {
        if let Some((notice, is_ok)) = &mut self.notice {
            if notice.is_question() && clicks != 0 {
                *is_ok = clicks < 0;
            }
            return;
        }
        match &mut self.entry {
            Some(entry) => entry.go(clicks),
            None => self.go(clicks),
        }
    }

    /// Turns the small ring inside the transfer window.
    pub(super) fn small(
        &mut self,
        clicks: i8,
        profiles: &CrewProfiles,
        card: Option<&dyn ProfileCard>,
    ) {
        if let Some((notice, is_ok)) = &mut self.notice {
            if notice.is_question() && clicks != 0 {
                *is_ok = clicks < 0;
            }
            return;
        }
        match self.line {
            TransferLine::Name if self.kind == TransferKind::Export => {
                let begin = || ProfileNameEntry::of_words(&self.name);
                self.entry.get_or_insert_with(begin).turn(clicks);
            }
            TransferLine::Profile => {
                let count = match self.kind {
                    TransferKind::Import => card.map_or(0, ProfileCard::count),
                    TransferKind::Export => profiles.len().saturating_add(1),
                };
                if count > 0 {
                    let from = self.chosen.unwrap_or(self.taken);
                    self.chosen = Some(moved(from, clicks, count));
                }
            }
            TransferLine::Name | TransferLine::Do | TransferLine::Cancel => {}
        }
    }

    /// Pushes the FMS knob: acknowledges a result notice if one is open. True: close the window.
    pub(super) fn push(&mut self) -> bool {
        match self.notice {
            Some((notice, _)) if !notice.is_question() => {
                self.notice = None;
                notice.closes_window()
            }
            _ => false,
        }
    }

    /// Presses CLR: cancels a notice or unconfirmed edit; closes the window if nothing is open.
    pub(super) fn clear(&mut self) -> bool {
        if let Some((notice, _)) = self.notice.take() {
            return notice.closes_window();
        }
        let was_entered = self.entry.take().is_some();
        let was_chosen = self.chosen.take().is_some();
        !(was_entered || was_chosen)
    }

    /// Presses ENT. True: the transfer window closes.
    pub(super) fn enter(
        &mut self,
        set: &mut Settings<'_>,
        card: Option<&mut dyn ProfileCard>,
    ) -> bool {
        if let Some((notice, is_ok)) = self.notice.take() {
            if !notice.is_question() {
                return notice.closes_window();
            }
            if is_ok {
                self.execute(set, card, true);
            }
            return false;
        }
        match self.line {
            TransferLine::Name => self.take_name(),
            TransferLine::Profile => self.take_profile(set.profiles, card.as_deref()),
            TransferLine::Do => self.execute(set, card, false),
            TransferLine::Cancel => return true,
        }
        false
    }

    /// Moves to another line in the window.
    fn go(&mut self, clicks: i8) {
        let lines = self.kind.lines();
        let is = lines.iter().position(|line| *line == self.line);
        let to = moved(is.unwrap_or_default(), clicks, lines.len());
        self.line = lines.get(to).copied().unwrap_or(self.line);
        self.chosen = None;
    }

    fn take_name(&mut self) {
        let entered = |entry: &ProfileNameEntry| ProfileName::new(entry.written().trim_end());
        let name = self
            .entry
            .as_ref()
            .map(entered)
            .map_or(self.name, Result::unwrap_or_default);
        if !is_valid_target_name(&name) {
            self.notice = Some((TransferNotice::InvalidName, true));
            return;
        }
        self.name = name;
        self.entry = None;
        self.go(1);
    }

    fn take_profile(&mut self, profiles: &CrewProfiles, card: Option<&dyn ProfileCard>) {
        if let Some(place) = self.chosen.take() {
            self.taken = place;
            match self.kind {
                TransferKind::Import => {
                    if let Some(name) = card.and_then(|c| c.name(place)) {
                        self.profile = name;
                    }
                }
                TransferKind::Export => {
                    let selected = listed(place);
                    self.profile = ProfileName::new(profiles.name(selected)).unwrap_or_default();
                    self.name = profiles.export_name(selected);
                }
            }
        }
        self.go(1);
    }

    fn execute(
        &mut self,
        set: &mut Settings<'_>,
        card: Option<&mut dyn ProfileCard>,
        overwrite: bool,
    ) {
        let notice = match self.kind {
            TransferKind::Import => self.import(set, card.as_deref(), overwrite),
            TransferKind::Export => self.export(set, card, overwrite),
        };
        self.notice = Some((notice, true));
    }

    fn import(
        &mut self,
        set: &mut Settings<'_>,
        card: Option<&dyn ProfileCard>,
        overwrite: bool,
    ) -> TransferNotice {
        let Some(card) = card.filter(|c| c.count() > 0) else {
            return TransferNotice::NoFiles;
        };
        let target = card.name(self.taken).unwrap_or(self.profile);
        if !is_valid_target_name(&target) {
            return TransferNotice::InvalidName;
        }
        if !overwrite && set.profiles.has_own(&target) {
            return TransferNotice::OverwriteProfile;
        }
        if !set.profiles.has_own(&target) && set.profiles.len() >= MOST {
            return TransferNotice::Full;
        }
        let Ok(setup) = card.read(&target) else {
            return TransferNotice::ImportFailed;
        };
        match set.profiles.import(target, setup, set.setup, overwrite) {
            Ok(_) => TransferNotice::ImportSucceeded,
            Err(ProfileRefusal::Full) => TransferNotice::Full,
            Err(ProfileRefusal::NoName) => TransferNotice::InvalidName,
            Err(ProfileRefusal::Taken) => TransferNotice::OverwriteProfile,
            Err(ProfileRefusal::Lasting | ProfileRefusal::Unknown) => TransferNotice::ImportFailed,
        }
    }

    fn export(
        &mut self,
        set: &mut Settings<'_>,
        card: Option<&mut dyn ProfileCard>,
        overwrite: bool,
    ) -> TransferNotice {
        if !is_valid_target_name(&self.name) {
            return TransferNotice::InvalidName;
        }
        let Some(card) = card else {
            return TransferNotice::ExportFailed;
        };
        if !overwrite && card.has(&self.name) {
            return TransferNotice::OverwriteFile;
        }
        let Some((_, setup)) = set.profiles.exported(listed(self.taken), set.setup) else {
            return TransferNotice::ExportFailed;
        };
        match card.write(&self.name, &setup, overwrite) {
            Ok(()) => TransferNotice::ExportSucceeded,
            Err(ProfileIoError::Exists) => TransferNotice::OverwriteFile,
            Err(ProfileIoError::InvalidName) => TransferNotice::InvalidName,
            Err(ProfileIoError::NotFound | ProfileIoError::Failed) => TransferNotice::ExportFailed,
        }
    }

    /// The dropdown list while selecting a profile in the transfer window.
    pub(super) fn list(
        &self,
        profiles: &CrewProfiles,
        card: Option<&dyn ProfileCard>,
    ) -> Option<ProfileList> {
        let chosen = self.chosen?;
        match self.kind {
            TransferKind::Import => {
                let card = card?;
                let count = card.count();
                if count == 0 {
                    return None;
                }
                let mut names = [ProfileName::EMPTY; super::profiles::LINES];
                let last = count.saturating_sub(super::profiles::LINES);
                let above = chosen.saturating_sub(super::profiles::LINES / 2).min(last);
                for (seen, place) in names.iter_mut().zip(above..count) {
                    *seen = card.name(place).unwrap_or_default();
                }
                Some(ProfileList {
                    names,
                    above,
                    chosen,
                    all: count,
                })
            }
            TransferKind::Export => {
                let name = |place| profiles.name(listed(place));
                let count = profiles.len().saturating_add(1);
                Some(ProfileList::of(chosen, count, name))
            }
        }
    }

    /// The view shown to the renderer.
    pub(super) fn shown(
        &self,
        profiles: &CrewProfiles,
        card: Option<&dyn ProfileCard>,
    ) -> TransferWindow {
        let place = self.chosen.unwrap_or(self.taken);
        let profile = match self.kind {
            TransferKind::Import => card.and_then(|c| c.name(place)).unwrap_or(self.profile),
            TransferKind::Export => {
                ProfileName::new(profiles.name(listed(place))).unwrap_or(self.profile)
            }
        };
        TransferWindow {
            kind: self.kind,
            line: self.line,
            profile,
            name: self.name,
            entry: self.entry,
            notice: self.notice,
        }
    }
}

/// Whether a name can be used for a crew profile on the system or card.
fn is_valid_target_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(' ')
        && name != DEFAULT_NAME
        && name != FACTORY_NAME
        && !name.contains("..")
        && name != "."
        && !name.chars().any(|ch| matches!(ch, '/' | '\\' | '\0'))
}
