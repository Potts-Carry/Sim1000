// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From one page of the multi-function display to another.

use avionics_base::time::Time;

use super::MultiFunctionUnit;
use crate::deck::DeckError;
use crate::multi_function_display::PageNames;
use crate::pages::{Group, PagesError, Title, pages, titles};
use crate::softkeys::page_with_keys;

impl MultiFunctionUnit {
    /// Goes so many groups to the right, to the first page there. After the last group there is none.
    /// Basis: assumed; the original does not say what lies beyond the last one, nor which page of a group comes.
    pub(super) fn go_to_group(&mut self, clicks: i8, now: Time) -> Result<(), DeckError> {
        let mut groups = Group::ALL.iter();
        let place = groups.position(|group| *group == self.shown.group);
        // That of the checklists is the last one, and is there only with them.
        let without = usize::from(!self.shown.has_checklists);
        let last = Group::ALL.len().saturating_sub(1).saturating_sub(without);
        let to = moved(place.unwrap_or_default(), clicks, last);
        match Group::ALL.get(to) {
            Some(group) if *group != self.shown.group => self.open(self.first(*group)?, now),
            _ => Ok(()),
        }
    }

    /// Goes so many pages down the list. After the last page there is none. Basis: assumed, as that of
    /// the groups.
    pub(super) fn go_to_page(&mut self, clicks: i8, now: Time) -> Result<(), DeckError> {
        let mut place = 0;
        let mut last = 0;
        for (number, page) in pages(self.shown.group, self.installed())?.enumerate() {
            if page?.page == self.shown.page {
                place = number;
            }
            last = number;
        }
        let to = moved(place, clicks, last);
        match pages(self.shown.group, self.installed())?.nth(to) {
            Some(page) => self.open(Some(page?), now),
            None => Ok(()),
        }
    }

    /// The first page of a group.
    pub(super) fn first(&self, group: Group) -> Result<Option<Title<'static>>, PagesError> {
        pages(group, self.installed())?.next().transpose()
    }

    /// Opens a page with the first level of its softkeys. The page that is open stays as it is.
    pub(super) fn open(
        &mut self,
        page: Option<Title<'static>>,
        now: Time,
    ) -> Result<(), DeckError> {
        let Some(to) = page else {
            return Ok(());
        };
        if self.shown.page != to.page {
            self.cursor = None;
            self.user.leave();
            self.plan.leave();
            self.catalogue.leave();
            self.checklists.leave();
        }
        if self.shown.title != to.title {
            self.setup.leave();
            self.system.turn_to(to.title);
            self.trip.turn_to(to.title);
            self.plan.leave();
            self.waypoints.drop_cursor();
            self.catalogue.drop_unconfirmed();
        }
        if self.shown.group != Group::FlightPlan && to.group == Group::FlightPlan {
            self.before_plan = self.first_title(self.shown.group, self.shown.page)?;
        }
        if self.shown.group != Group::Checklists && to.group == Group::Checklists {
            self.before_checklists = self.first_title(self.shown.group, self.shown.page)?;
        }
        self.shown.group = to.group;
        self.shown.page = to.page;
        self.shown.title = to.title;
        // A title of its own can have softkeys of its own.
        let group = to.group.name();
        let keys = match page_with_keys(group, to.title)? {
            none if none == to.title => page_with_keys(group, to.page)?,
            keys => keys,
        };
        self.levels.turn_to(keys, now);
        Ok(())
    }

    /// The first title of a page.
    fn first_title(&self, group: Group, page: &str) -> Result<Option<Title<'static>>, PagesError> {
        let is_it =
            |title: &Result<Title<'_>, _>| title.as_ref().map_or(true, |title| title.page == page);
        pages(group, self.installed())?.find(is_it).transpose()
    }

    /// The page with this title.
    pub(super) fn titled(&self, title: &str) -> Result<Option<Title<'static>>, PagesError> {
        let is_it =
            |one: &Result<Title<'_>, _>| one.as_ref().map_or(true, |one| one.title == title);
        titles()?.find(is_it).transpose()
    }

    /// The names of the pages of the group.
    pub(super) fn names(&self) -> Result<PageNames, PagesError> {
        let mut names = PageNames::default();
        for (page, name) in pages(self.shown.group, self.installed())?.zip(&mut names) {
            *name = Some(page?.page);
        }
        Ok(names)
    }
}

/// `clicks` from `place`, but not beyond the first and the `last`.
fn moved(place: usize, clicks: i8, last: usize) -> usize {
    place.saturating_add_signed(isize::from(clicks)).min(last)
}
