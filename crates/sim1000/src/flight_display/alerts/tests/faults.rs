// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use sim1000_avionics::map::Layers;

use super::*;
use crate::flight_display::FlightFace;
use crate::seen::of_scene;

/// [2: ANN-064, ANN-065, ANN-066, ANN-067, ANN-068, ANN-069, ANN-070, ANN-072, ANN-073, ANN-074]
/// [2: ANN-082, ANN-085, ANN-086, ANN-087, ANN-088, ANN-089, ANN-090, ANN-091, ANN-092, ANN-093]
/// [2: ANN-094, ANN-096, ANN-097, ANN-098, ANN-099, ANN-100, ANN-101, ANN-103, ANN-104, ANN-105]
/// [2: ANN-107, ANN-108, ANN-118, ANN-124, ANN-125, ANN-127, ANN-129, ANN-130, ANN-131, ANN-132]
/// [2: ANN-133, ANN-134, ANN-135, ANN-136, ANN-137, ANN-138, ANN-139, ANN-140, ANN-141, ANN-142]
/// [2: ANN-143, ANN-145, ANN-146, ANN-147, ANN-148, ANN-149, ANN-150, ANN-151, ANN-152, ANN-153]
/// [2: ANN-154, ANN-155, ANN-156, ANN-157, ANN-158, ANN-159, ANN-160, ANN-161, ANN-162, ANN-163]
/// [2: ANN-164, ANN-165, ANN-166, ANN-167, ANN-168, ANN-169, ANN-170, ANN-174, ANN-175, ANN-176]
/// [2: ANN-177, ANN-178, ANN-179, ANN-182, ANN-183, ANN-185, ANN-192, ANN-193, ANN-194, ANN-195]
/// [2: ANN-196, ANN-197, ANN-198, ANN-199, ANN-204, ANN-206, ANN-207, ANN-209, ANN-210, ANN-211]
/// [2: ANN-212, ANN-214, ANN-215, ANN-216, ANN-217, ANN-218, ANN-219, ANN-220, ANN-221, ANN-222]
/// [2: ANN-227, ANN-228, ANN-229, ANN-230, ANN-231, ANN-232, ANN-234, ANN-235, ANN-236, ANN-237]
/// [2: ANN-238, ANN-239, ANN-240, ANN-244, ANN-245, ANN-246, ANN-247, ANN-248, ANN-249, ANN-250]
/// [2: ANN-251, ANN-252, ANN-257, ANN-258, ANN-260, ANN-267, ANN-276, ANN-277, ANN-288, ANN-290]
/// [2: ANN-291, ANN-292, ANN-293, ANN-294, ANN-296, ANN-297, ANN-298, ANN-299, ANN-301, ANN-303]
/// [2: ANN-304, ANN-109]
#[test]
fn each_fault_that_a_unit_reports_has_its_words_in_the_window() {
    const ALERTS: Act = Act::Softkey(12);
    let units = Units::new();
    let mut face = FlightFace::new().unwrap();
    let second = Duration::from_secs(1);
    for fault in all_faults() {
        let mut deck = Box::<Deck>::default();
        units.step(&mut deck, Time::START, &[ALERTS]);
        deck.take_faults(Faults::of(|each| each == fault));
        units.step(&mut deck, Time::START.after(second), &[]);
        let shown = deck.flight_display().unwrap().unit.shown();
        let frame = face.frame(shown, &Layers::NONE).unwrap();
        let seen = of_scene(&frame, SCENE);
        assert_eq!(said(&seen, BLACK), [fault.head]);
        let expected = format!("- {}", fault.words);
        let words = said(&seen, WHITE).join(" ");
        assert_eq!(words.trim_start(), expected, "{}", fault.row);
        // They are those of the table, which has the words of the guide.
        let unit = if fault.head.contains("#2") { 2 } else { 1 };
        let table = of_the_table(fault.row, Some(unit));
        assert_eq!(format!("{} {expected}", fault.head), table);
    }
}
