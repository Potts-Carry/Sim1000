// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

impl Tried {
    fn open_menu(&mut self) {
        self.work.open_menu(self.plan.navigation()).unwrap();
    }

    fn chosen(&self) -> Option<&'static str> {
        self.work.menu().and_then(|menu| menu.chosen())
    }
}

/// [2: FPL-153] [2: FPL-154]
#[test]
fn the_menu_offers_what_can_be_done_with_the_plan() {
    let mut tried = Tried::new();
    tried.work.small(1);
    tried.open_menu();
    // What was being entered is gone.
    assert_eq!(
        (tried.window(), tried.chosen()),
        (None, Some("Delete Flight Plan"))
    );
    let menu = tried.work.menu().unwrap();
    let options = menu.options();
    let there: Vec<_> = options
        .filter(|option| option.is_available)
        .map(|option| option.label)
        .collect();
    assert_eq!(there, ["Delete Flight Plan", "Invert Flight Plan"]);
    assert_eq!(menu.options().count(), 18);
    // The knobs belong to it, and not to the list. Opened again it stays as it is.
    tried.large(1);
    tried.open_menu();
    assert_eq!(
        (tried.chosen(), tried.at()),
        (Some("Invert Flight Plan"), String::from("AAAA"))
    );
    tried.work.small(-1);
    assert_eq!(tried.chosen(), Some("Delete Flight Plan"));
    // It closes alone.
    assert!(tried.clear());
    assert_eq!((tried.work.menu(), tried.window()), (None, None));
    tried.open_menu();
    tried.work.close_menu();
    assert_eq!(
        (tried.work.menu(), tried.at()),
        (None, String::from("AAAA"))
    );

    // Without the window there is none.
    tried.work.leave();
    tried.open_menu();
    assert_eq!(tried.work.menu(), None);
}

/// [2: FPL-154 limit]
#[test]
fn an_empty_plan_can_neither_be_inverted_nor_deleted() {
    let mut tried = Tried::empty();
    tried.open_menu();
    assert_eq!(tried.chosen(), None);
    tried.large(1);
    tried.enter();
    assert!(tried.work.menu().is_some());
    assert_eq!(tried.window(), None);
}

/// [2: FPL-199]
#[test]
fn the_plan_is_inverted_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    let question = |is_yes| Some((PlanQuestion::Whole(PlanOption::Invert), is_yes));
    let there = ["AAAA", "ONE", "TWO", "BBBB"];
    let ask = |tried: &mut Tried| {
        tried.open_menu();
        tried.large(1);
        tried.enter();
        assert_eq!((tried.work.menu(), tried.asks()), (None, question(true)));
    };
    ask(&mut tried);
    assert!(tried.clear());
    assert_eq!(
        (tried.asks(), tried.names()),
        (None, there.map(String::from).to_vec())
    );
    ask(&mut tried);
    tried.large(1);
    assert_eq!(tried.asks(), question(false));
    tried.enter();
    assert_eq!(
        (tried.asks(), tried.names()),
        (None, there.map(String::from).to_vec())
    );
    ask(&mut tried);
    tried.enter();
    assert_eq!(
        (tried.window(), tried.names()),
        (
            None,
            ["BBBB", "TWO", "ONE", "AAAA"].map(String::from).to_vec()
        )
    );
}

/// No leg is flown any more either.
///
/// [2: FPL-203]
#[test]
fn everything_goes_out_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    let one = tried.plan.navigation().plan().legs()[1].id();
    tried
        .plan
        .command_at(&PlanCommand::Activate(one), tried.here);
    tried.open_menu();
    tried.enter();
    let question = |is_yes| Some((PlanQuestion::Whole(PlanOption::Delete), is_yes));
    assert_eq!(tried.asks(), question(true));
    tried.large(1);
    tried.enter();
    assert_eq!((tried.names().len(), tried.asks()), (4, None));
    assert!(tried.plan.navigation().active().is_some());
    tried.open_menu();
    tried.enter();
    tried.enter();
    assert_eq!((tried.names().len(), tried.window()), (0, None));
    assert_eq!(tried.plan.navigation().active(), None);
    assert_eq!(tried.at(), "room");
}

/// The other display may have emptied the plan in the meantime.
///
/// [2: FPL-203 failure]
#[test]
fn what_can_no_longer_be_done_is_said() {
    let mut tried = Tried::new();
    tried.open_menu();
    tried.enter();
    tried.plan.command(&PlanCommand::Clear);
    tried.enter();
    assert_eq!(tried.window(), Some(PlanWindow::Fault(PlanFault::Invalid)));
}
