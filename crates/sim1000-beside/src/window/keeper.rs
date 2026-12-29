// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which screen each display keeps while screens come and go.
//!
//! The system may name the screens in another order each time that one comes or goes. So a number that the user has
//! given is looked up once, and from then on it means the screen that it meant at first. The screen of a hardware unit
//! keeps its display in the same way, because the keys beside it work that one: it has it as long as it is there, and
//! again when it is back.

use std::num::NonZeroUsize;

use sim1000_avionics::softkeys::Display;

use super::screens::{Screen, Wish, places};

/// A screen by what the system calls it, and what it is like.
type Known<T> = (T, Screen);

/// The screens that the displays keep.
#[derive(Debug)]
pub(super) struct Keeper<T> {
    wish: Wish,
    /// From the left.
    kept: [Option<Known<T>>; 2],
}

impl<T: Clone + PartialEq> Keeper<T> {
    pub(super) const fn new(wish: Wish) -> Self {
        Self {
            wish,
            kept: [None, None],
        }
    }

    /// The places in `all` of the screens for these displays; none when there are not enough of them. A display that
    /// keeps none which is there has what [`places`] gives it of the others.
    pub(super) fn give(&mut self, all: &[Known<T>], displays: &[Display]) -> Option<Vec<usize>> {
        let kept = self.kept_in(all);
        let mine = displays.iter().map(|which| {
            let its = kept.iter().zip(Display::ALL);
            its.filter(|(_, display)| display == which)
                .find_map(|(place, _)| *place)
        });
        let mine: Vec<_> = mine.collect();
        let free = (0..all.len()).filter(|place| !mine.contains(&Some(*place)));
        let (free, screens): (Vec<_>, Vec<_>) = free
            .filter_map(|place| Some((place, all.get(place)?.1)))
            .unzip();
        let others = displays.iter().zip(&mine);
        let others = others.filter_map(|(which, mine)| mine.is_none().then_some(*which));
        let others: Vec<_> = others.collect();
        let mut found = if others.is_empty() {
            Vec::new()
        } else {
            places(&screens, &others, self.wish.lone)?
        }
        .into_iter();
        let given = mine.into_iter();
        let given = given.map(|mine| mine.or_else(|| free.get(found.next()?).copied()));
        let given: Vec<_> = given.collect::<Option<_>>()?;
        self.remember(all, displays, &given);
        Some(given)
    }

    /// The numbers that the user has given and that no screen has had yet.
    pub(super) fn not_found(&self) -> impl Iterator<Item = NonZeroUsize> {
        let named = self.wish.named.iter().zip(&self.kept);
        named.filter_map(|(number, kept)| number.filter(|_| kept.is_none()))
    }

    /// Where in `all` the screens are that the displays keep, from the left. Those that the user has named come first.
    fn kept_in(&mut self, all: &[Known<T>]) -> [Option<usize>; 2] {
        let mut found = [None; 2];
        for is_named in [true, false] {
            for (index, number) in self.wish.named.into_iter().enumerate() {
                if number.is_some() != is_named {
                    continue;
                }
                let is_free = |place: &usize| !found.contains(&Some(*place));
                let kept = self.kept.get_mut(index);
                let place = match kept {
                    Some(Some(kept)) => find(all, kept, is_free),
                    Some(kept) => {
                        let place = number.map(|number| number.get().wrapping_sub(1));
                        let place = place.filter(is_free);
                        *kept = place.and_then(|place| all.get(place).cloned());
                        place.filter(|_| kept.is_some())
                    }
                    None => None,
                };
                if let Some(its) = found.get_mut(index) {
                    *its = place;
                }
            }
        }
        found
    }

    /// The screens of hardware units stay with their displays.
    fn remember(&mut self, all: &[Known<T>], displays: &[Display], given: &[usize]) {
        for (which, place) in displays.iter().zip(given) {
            let kept = self.kept.iter_mut().zip(self.wish.named);
            let its = kept.zip(Display::ALL).find(|(_, display)| display == which);
            if let Some(((kept, None), _)) = its
                && let Some(known) = all.get(*place).filter(|(_, screen)| screen.is_of_a_unit())
            {
                *kept = Some(known.clone());
            }
        }
    }
}

/// Where the screen `kept` is among those that are free. A system that has another name for it since it was away knows
/// it by its place and size.
fn find<T: PartialEq>(
    all: &[Known<T>],
    kept: &Known<T>,
    is_free: impl Fn(&usize) -> bool,
) -> Option<usize> {
    let (name, screen) = kept;
    let free = || all.iter().enumerate().filter(|(place, _)| is_free(place));
    let by_name = free().find(|(_, (its, _))| its == name);
    let found = by_name.or_else(|| free().find(|(_, (_, its))| its == screen));
    found.map(|(place, _)| place)
}

/// The display of the one hardware unit whose screen is filled. None if there is none, or there are both.
pub(super) fn lone(filled: impl IntoIterator<Item = (Display, Screen)>) -> Option<Display> {
    let filled = filled.into_iter();
    let mut units = filled.filter_map(|(which, screen)| screen.is_of_a_unit().then_some(which));
    units.next().filter(|_| units.next().is_none())
}

#[cfg(test)]
mod tests;
