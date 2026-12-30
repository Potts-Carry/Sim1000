// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has set on the pages for that, kept under a name: 02177-03b#s1-4-crew-profiles.
//!
//! What the pages set counts for the profile that is active, as the guide has it of the one that is always there. So
//! the settings that count now are those of the active one, and what is kept here of that is as old as its activation.

use avionics_base::memory::{List, Name};
use serde::{Deserialize, Serialize};

use super::Setup;

/// How many the crew can make.
pub const MOST: usize = 25;
/// The most letters of a name.
pub const LETTERS: usize = 16;
/// The name of the one that is always there.
pub const DEFAULT_NAME: &str = "DEFAULT PROFILE";
/// The file name under which [`DEFAULT_NAME`] is exported: 02177-03b#s1-4-importing-a-profile-from-an-sd-card.
pub const EXPORT_DEFAULT_NAME: &str = "DEFAULT COPY";
/// The words for the settings of a new display, on which a profile can be based. Basis of the words: assumed.
pub const FACTORY_NAME: &str = "FACTORY DEFAULTS";

/// Why a crew profile file on the card could not be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ProfileIoError {
    /// There is no file with that name on the card.
    #[error("no crew profile file with this name")]
    NotFound,
    /// A file with that name already exists and overwriting was not confirmed.
    #[error("a crew profile file with this name already exists")]
    Exists,
    /// The name cannot be used as a crew profile file name.
    #[error("crew profile file name is invalid")]
    InvalidName,
    /// Reading or writing failed for another reason.
    #[error("crew profile card operation failed")]
    Failed,
}

/// The crew profile files on the card in the top slot of the multi-function display, lent by a host for a step.
pub trait ProfileCard: core::fmt::Debug {
    /// How many valid crew profile files are on the card.
    fn count(&self) -> usize;
    /// The name of the file at `place`, in order.
    fn name(&self, place: usize) -> Option<ProfileName>;
    /// Whether a file with this `name` already exists on the card.
    fn has(&self, name: &ProfileName) -> bool;
    /// Reads the settings stored in the file with this `name`.
    fn read(&self, name: &ProfileName) -> Result<Setup, ProfileIoError>;
    /// Writes `setup` to the file with this `name`, replacing an existing file only when `overwrite` is true.
    fn write(
        &mut self,
        name: &ProfileName,
        setup: &Setup,
        overwrite: bool,
    ) -> Result<(), ProfileIoError>;
}

/// The name of a profile.
pub type ProfileName = Name<LETTERS>;

/// Which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    /// The one that is always there.
    #[default]
    Default,
    /// One that the crew has made, by its place.
    Own(usize),
}

/// On what a new one is based.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Basis {
    /// The settings of a new display.
    #[default]
    Factory,
    /// Those of a profile.
    Of(Profile),
}

/// Why nothing was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ProfileRefusal {
    /// A name has a letter at its beginning.
    #[error("a profile has no name, or one that begins with a blank")]
    NoName,
    /// Two of the same name could not be told apart.
    #[error("another profile has this name")]
    Taken,
    /// There is no room.
    #[error("there are {MOST} profiles")]
    Full,
    /// The one that is always there keeps its name and stays.
    #[error("the profile is always there")]
    Lasting,
    /// There is none at this place.
    #[error("there is no such profile")]
    Unknown,
}

/// One that the crew has made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Own {
    name: ProfileName,
    setup: Setup,
}

/// All of them. The default has none of the crew.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "Read")]
pub struct CrewProfiles {
    /// The settings of the one that is always there.
    lasting: Setup,
    own: List<Own, MOST>,
    /// Which of its own is active. None: the one that is always there.
    active: Option<usize>,
}

/// The same as a host reads it, before it is known to make sense.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Read {
    lasting: Setup,
    own: List<Own, MOST>,
    active: Option<usize>,
}

impl TryFrom<Read> for CrewProfiles {
    type Error = ProfileRefusal;

    fn try_from(read: Read) -> Result<Self, ProfileRefusal> {
        let Read {
            lasting,
            own,
            active,
        } = read;
        if active.is_some_and(|place| place >= own.len()) {
            return Err(ProfileRefusal::Unknown);
        }
        let all = Self {
            lasting,
            own,
            active,
        };
        for (place, own) in all.own.items().iter().enumerate() {
            all.check(&own.name, Some(place))?;
        }
        Ok(all)
    }
}

impl CrewProfiles {
    /// How many the crew has made.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.own.len()
    }

    /// Whether it has made none.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.own.is_empty()
    }

    /// The one whose settings count.
    #[must_use]
    pub const fn active(&self) -> Profile {
        match self.active {
            Some(place) => Profile::Own(place),
            None => Profile::Default,
        }
    }

    /// The name of this one. Empty: there is none.
    #[must_use]
    pub fn name(&self, profile: Profile) -> &str {
        match profile {
            Profile::Default => DEFAULT_NAME,
            Profile::Own(place) => self.own.items().get(place).map_or("", |own| &own.name),
        }
    }

    /// The settings that are kept for this one, which the active one leaves behind.
    fn kept(&self, profile: Profile) -> Option<&Setup> {
        match profile {
            Profile::Default => Some(&self.lasting),
            Profile::Own(place) => self.own.items().get(place).map(|own| &own.setup),
        }
    }

    /// Whether a profile can have this name, that at `place` for one.
    pub(crate) fn check(&self, name: &str, place: Option<usize>) -> Result<(), ProfileRefusal> {
        if name.is_empty() || name.starts_with(' ') {
            return Err(ProfileRefusal::NoName);
        }
        let mut all = self.own.items().iter().enumerate();
        let is_taken = all.any(|(other, own)| Some(other) != place && *own.name == *name);
        if is_taken || name == DEFAULT_NAME || name == FACTORY_NAME {
            return Err(ProfileRefusal::Taken);
        }
        Ok(())
    }

    /// Makes one of this name, with the settings of the `basis`. What is `set` are those of the active one.
    pub(crate) fn create(
        &mut self,
        name: ProfileName,
        basis: Basis,
        set: &Setup,
    ) -> Result<Profile, ProfileRefusal> {
        self.check(&name, None)?;
        let setup = match basis {
            Basis::Factory => Setup::default(),
            Basis::Of(profile) if profile == self.active() => *set,
            Basis::Of(profile) => *self.kept(profile).ok_or(ProfileRefusal::Unknown)?,
        };
        let place = self.own.len();
        let is_kept = self.own.push(Own { name, setup });
        is_kept.map_err(|_| ProfileRefusal::Full)?;
        Ok(Profile::Own(place))
    }

    /// Goes over to the settings of this one: what was `set` until now stays with the one that was active.
    pub(crate) fn activate(
        &mut self,
        profile: Profile,
        set: &mut Setup,
    ) -> Result<(), ProfileRefusal> {
        let setup = *self.kept(profile).ok_or(ProfileRefusal::Unknown)?;
        if profile == self.active() {
            return Ok(());
        }
        match self.active {
            None => self.lasting = *set,
            Some(place) => {
                if let Some(own) = self.own.get_mut(place) {
                    own.setup = *set;
                }
            }
        }
        *set = set.with_pages_of(&setup);
        self.active = match profile {
            Profile::Default => None,
            Profile::Own(place) => Some(place),
        };
        Ok(())
    }

    /// The place of one that the crew can change.
    fn place(&self, profile: Profile) -> Result<usize, ProfileRefusal> {
        match profile {
            Profile::Default => Err(ProfileRefusal::Lasting),
            Profile::Own(place) if place < self.own.len() => Ok(place),
            Profile::Own(_) => Err(ProfileRefusal::Unknown),
        }
    }

    /// Gives it another name.
    pub(crate) fn rename(
        &mut self,
        profile: Profile,
        name: ProfileName,
    ) -> Result<(), ProfileRefusal> {
        let place = self.place(profile)?;
        self.check(&name, Some(place))?;
        if let Some(own) = self.own.get_mut(place) {
            own.name = name;
        }
        Ok(())
    }

    /// Takes it away. With the active one its settings go, and those of the one that is always there count.
    pub(crate) fn delete(
        &mut self,
        profile: Profile,
        set: &mut Setup,
    ) -> Result<(), ProfileRefusal> {
        let place = self.place(profile)?;
        if self.active == Some(place) {
            self.activate(Profile::Default, set)?;
        }
        self.own.remove(place);
        // Those behind it have moved up.
        let is_behind = |active: &usize| *active > place;
        if let Some(active) = self.active.as_mut().filter(|active| is_behind(active)) {
            *active = active.saturating_sub(1);
        }
        Ok(())
    }

    /// Whether a crew-made profile with this `name` already exists.
    #[must_use]
    pub fn has_own(&self, name: &str) -> bool {
        self.own.items().iter().any(|own| *own.name == *name)
    }

    /// The default exported file name for `profile`.
    #[must_use]
    pub fn export_name(&self, profile: Profile) -> ProfileName {
        let raw = match profile {
            Profile::Default => EXPORT_DEFAULT_NAME,
            Profile::Own(_) => self.name(profile),
        };
        ProfileName::new(raw).unwrap_or_default()
    }

    /// The default exported name and current settings for `profile`.
    #[must_use]
    pub fn exported(&self, profile: Profile, set: &Setup) -> Option<(ProfileName, Setup)> {
        let setup = if profile == self.active() {
            *set
        } else {
            *self.kept(profile)?
        };
        Some((self.export_name(profile), setup))
    }

    /// Stores imported settings under `name` and makes that profile active.
    pub fn import(
        &mut self,
        name: ProfileName,
        setup: Setup,
        set: &mut Setup,
        overwrite: bool,
    ) -> Result<Profile, ProfileRefusal> {
        if name.is_empty() || name.starts_with(' ') {
            return Err(ProfileRefusal::NoName);
        }
        if *name == *DEFAULT_NAME || *name == *FACTORY_NAME {
            return Err(ProfileRefusal::Taken);
        }
        let existing = self.own.items().iter().position(|own| *own.name == *name);
        let profile = match existing {
            Some(_) if !overwrite => return Err(ProfileRefusal::Taken),
            Some(place) => {
                if let Some(own) = self.own.get_mut(place) {
                    own.setup = setup;
                }
                if self.active == Some(place) {
                    *set = set.with_pages_of(&setup);
                }
                Profile::Own(place)
            }
            None => {
                let place = self.own.len();
                self.own
                    .push(Own { name, setup })
                    .map_err(|_| ProfileRefusal::Full)?;
                Profile::Own(place)
            }
        };
        self.activate(profile, set)?;
        Ok(profile)
    }
}

#[cfg(test)]
mod tests;
