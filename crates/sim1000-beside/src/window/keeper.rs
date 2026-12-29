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
    kept: [Option<Kept<T>>; 2],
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

    /// Where in `all` the screens are that the displays keep, from the left.
    fn kept_in(&mut self, all: &[Known<T>]) -> [Option<usize>; 2] {
        let mut found = [None; 2];
        for way in [Way::Number, Way::Name, Way::Last, Way::Place] {
            let both = self.kept.iter_mut().zip(self.wish.named);
            for (index, (kept, number)) in both.enumerate() {
                if found.get(index).is_none_or(Option::is_some) {
                    continue;
                }
                let is_free = |place: &usize| !found.contains(&Some(*place));
                let place = match (way, &mut *kept) {
                    (Way::Number, None) => {
                        let place = number.map(|number| number.get().wrapping_sub(1));
                        let place = place.filter(is_free);
                        let its = place.and_then(|place| all.get(place));
                        *kept = its.cloned().map(Kept::new);
                        place.filter(|_| kept.is_some())
                    }
                    (_, None) => None,
                    (Way::Number, Some(kept)) => {
                        number.and_then(|_| by_name(all, &kept.own, is_free))
                    }
                    (Way::Name, Some(kept)) => by_name(all, &kept.own, is_free),
                    (Way::Last, Some(kept)) => by_name(all, &kept.last, is_free),
                    (Way::Place, Some(kept)) => {
                        let is_its = |(place, (_, screen)): &(usize, &Known<T>)| {
                            is_free(place) && *screen == kept.own.1
                        };
                        let its = all.iter().enumerate().find(is_its);
                        its.map(|(place, _)| place)
                    }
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
            let given = all.get(*place).filter(|(_, screen)| screen.is_of_a_unit());
            match (its, given) {
                (Some(((Some(kept), _), _)), Some(given)) => kept.last = given.clone(),
                // A screen that the user has named is still looked for.
                (Some(((kept, None), _)), Some(given)) => *kept = Some(Kept::new(given.clone())),
                _ => {}
            }
        }
    }
}

/// How a screen is known again, the surest way first. All displays are asked in one way before the next one: a system
/// that moves the screens together when one is gone puts that of the other display in its place.
#[derive(Debug, Clone, Copy)]
enum Way {
    /// The user has named it.
    Number,
    /// By its name.
    Name,
    /// By the name of the one that the display had last, while its own is away.
    Last,
    /// By its place and size, for a system that has another name for it since it was away.
    Place,
}

/// The screen of a display.
#[derive(Debug)]
struct Kept<T> {
    own: Known<T>,
    /// The last unit's that it had, which is another one while its own is away.
    last: Known<T>,
}

impl<T: Clone> Kept<T> {
    fn new(own: Known<T>) -> Self {
        let last = own.clone();
        Self { own, last }
    }
}

/// Where the screen `kept` is among those that are free. Of two with one name it is the one in its place.
fn by_name<T: PartialEq>(
    all: &[Known<T>],
    kept: &Known<T>,
    is_free: impl Fn(&usize) -> bool,
) -> Option<usize> {
    let (name, screen) = kept;
    let named = all.iter().enumerate();
    let named = named.filter(|(place, (its, _))| is_free(place) && its == name);
    let its = named.min_by_key(|(_, (_, its))| its != screen);
    its.map(|(place, _)| place)
}

/// The display of the one hardware unit whose screen is filled. None if there is none, or there are both.
pub(super) fn lone(filled: impl IntoIterator<Item = (Display, Screen)>) -> Option<Display> {
    let filled = filled.into_iter();
    let mut units = filled.filter_map(|(which, screen)| screen.is_of_a_unit().then_some(which));
    units.next().filter(|_| units.next().is_none())
}

#[cfg(test)]
mod tests;
