// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The faults behind them in the table: those of the displays, with the receivers and the rest of the units.

use super::{Fault, fault};

pub(super) const ALL: [Fault; 70] = [
    fault(
        "ANN-185",
        "INVALID ADM",
        "Invalid ADM: ATN communication halted.",
    ),
    fault("ANN-192", "LRU CARD1 ERR", "LRU card 1 is invalid."),
    fault(
        "ANN-193",
        "LRU CARD1 REM",
        "LRU card 1 was removed. Reinsert card.",
    ),
    fault("ANN-194", "LRU CARD2 ERR", "LRU card 2 is invalid."),
    fault(
        "ANN-195",
        "LRU CARD2 REM",
        "LRU card 2 was removed. Reinsert card.",
    ),
    fault("ANN-196", "LRU CARD3 ERR", "LRU card 3 is invalid."),
    fault(
        "ANN-197",
        "LRU CARD3 REM",
        "LRU card 3 was removed. Reinsert card.",
    ),
    fault(
        "ANN-198",
        "LRU CONFIG",
        "LRU config error. Config service req'd.",
    ),
    fault(
        "ANN-199",
        "LRU COOLING",
        "LRU has poor cooling. Reducing power usage.",
    ),
    fault(
        "ANN-204",
        "LRU FAN FAIL",
        "LRU internal fan failure. Unit needs service.",
    ),
    fault(
        "ANN-206",
        "LRU SERVICE",
        "LRU needs service. Return unit for repair.",
    ),
    fault(
        "ANN-207",
        "LRU SOFTWARE",
        "LRU mismatch, communication halted.",
    ),
    fault(
        "ANN-209",
        "LRU VOLTAGE",
        "LRU has low voltage. Reducing power usage.",
    ),
    fault(
        "ANN-210",
        "MANIFEST",
        "MFD1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-211",
        "MANIFEST",
        "PFD1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-212",
        "MFD SOFTWARE",
        "MFD mismatch, communication halted.",
    ),
    fault(
        "ANN-214",
        "MFD1 BACKLIGHT CALIBRATION",
        "MFD1 calibration. Return for repair.",
    ),
    fault("ANN-215", "MFD1 CARD1 ERR", "MFD1 card 1 is invalid."),
    fault(
        "ANN-216",
        "MFD1 CARD1 REM",
        "MFD1 card 1 was removed. Reinsert card.",
    ),
    fault("ANN-217", "MFD1 CARD2 ERR", "MFD1 card 2 is invalid."),
    fault(
        "ANN-218",
        "MFD1 CARD2 REM",
        "MFD1 card 2 was removed. Reinsert card.",
    ),
    fault("ANN-219", "MFD1 CARD3 ERR", "MFD1 card 3 is invalid."),
    fault(
        "ANN-220",
        "MFD1 CARD3 REM",
        "MFD1 card 3 was removed. Reinsert card.",
    ),
    fault(
        "ANN-221",
        "MFD1 CONFIG",
        "MFD1 config error. Config service req'd.",
    ),
    fault(
        "ANN-222",
        "MFD1 COOLING",
        "MFD1 has poor cooling. Reducing power usage.",
    ),
    fault(
        "ANN-227",
        "MFD1 MANIFEST",
        "MFD1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-228",
        "MFD1 SERVICE",
        "MFD1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-229",
        "MFD1 VOLTAGE",
        "MFD1 has low voltage. Reducing power usage",
    ),
    fault("ANN-230", "NAV #1 INOP - CAL", "Check NAV calibration."),
    fault("ANN-230", "NAV #2 INOP - CAL", "Check NAV calibration."),
    fault(
        "ANN-231",
        "NAV #1 INOP - CONFIG",
        "Check NAV Software and Config.",
    ),
    fault(
        "ANN-231",
        "NAV #2 INOP - CONFIG",
        "Check NAV Software and Config.",
    ),
    fault("ANN-232", "NAV #1 INOP - INTRL", "NAV internal fault."),
    fault("ANN-232", "NAV #2 INOP - INTRL", "NAV internal fault."),
    fault(
        "ANN-234",
        "NAV #1 INOP - SYNTH",
        "NAV synthesizer lock fault.",
    ),
    fault(
        "ANN-234",
        "NAV #2 INOP - SYNTH",
        "NAV synthesizer lock fault.",
    ),
    fault(
        "ANN-235",
        "NAV1 MANIFEST",
        "NAV1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-236",
        "NAV1 RMT XFR",
        "NAV1 remote transfer key is stuck.",
    ),
    fault(
        "ANN-237",
        "NAV1 SERVICE",
        "NAV1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-238",
        "NAV2 MANIFEST",
        "NAV2 software mismatch, communication halted.",
    ),
    fault(
        "ANN-239",
        "NAV2 RMT XFR",
        "NAV2 remote transfer key is stuck.",
    ),
    fault(
        "ANN-240",
        "NAV2 SERVICE",
        "NAV2 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-244",
        "PFD1 BACKLIGHT CALIBRATION",
        "PFD1 calibration lost. Return for repair.",
    ),
    fault(
        "ANN-245",
        "PFD1 CONFIG",
        "PFD1 config error. Config service req'd.",
    ),
    fault(
        "ANN-246",
        "PFD1 COOLING",
        "PFD1 has poor cooling. Reducing power usage.",
    ),
    fault("ANN-247", "PFD1 CARD1 ERR", "PFD1 card 1 is invalid."),
    fault("ANN-248", "PFD1 CARD2 ERR", "PFD1 card 2 is invalid."),
    fault("ANN-249", "PFD1 CARD3 ERR", "PFD1 card 3 is invalid."),
    fault(
        "ANN-250",
        "PFD1 CARD1 REM",
        "PFD1 card 1 was removed. Reinsert card.",
    ),
    fault(
        "ANN-251",
        "PFD1 CARD2 REM",
        "PFD1 card 2 was removed. Reinsert card.",
    ),
    fault(
        "ANN-252",
        "PFD1 CARD3 REM",
        "PFD1 card 3 was removed. Reinsert card.",
    ),
    fault(
        "ANN-257",
        "PFD1 MANIFEST",
        "PFD1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-258",
        "PFD1 SERVICE",
        "PFD1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-260",
        "PFD1 VOLTAGE",
        "PFD1 has low voltage. Reducing power usage",
    ),
    fault("ANN-267", "LTNG DET FAIL", "Lightning Detector has failed."),
    fault(
        "ANN-276",
        "SYSTEM CONFIG",
        "SYSTEM config error. Config service req'd.",
    ),
    fault(
        "ANN-277",
        "TERRAIN AUD CFG",
        "Trn Awareness audio config error. Service req'd.",
    ),
    fault(
        "ANN-288",
        "XPDR1 ADS-B 1090",
        "Datalinik: ADS-B 1090 receiver has failed.",
    ),
    fault(
        "ANN-290",
        "XPDR1 ADS-B NO TX",
        "Transponder: ADS-B out has failed.",
    ),
    fault(
        "ANN-291",
        "XPDR1 ADS-B TRFC",
        "Transponder: ADS-B traffic has failed",
    ),
    fault(
        "ANN-292",
        "XPDR1 ADS-B UAT",
        "Datalink: ADS-B in UAT receiver has failed.",
    ),
    fault(
        "ANN-293",
        "XPDR1 CONFIG",
        "XPDR1 config error. Config service req'd.",
    ),
    fault(
        "ANN-294",
        "XPDR1 CSA FAIL",
        "Traffic: ADS-B In traffic alerting has failed.",
    ),
    fault("ANN-296", "XPDR1 FAULT", "Datalink: ADS-B in has failed."),
    fault(
        "ANN-297",
        "XPDR1 FIS-B WX",
        "Datalink: FIS-B Weather has failed.",
    ),
    fault(
        "ANN-298",
        "XPDR1 GND TEST",
        "Transponder: Ground test mode active.",
    ),
    fault(
        "ANN-299",
        "XPDR1 OVER TEMP",
        "Transponder: Transponder over temp.",
    ),
    fault(
        "ANN-301",
        "XPDR1 SERVICE",
        "XPDR1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-303",
        "XPDR1 UNDER TEMP",
        "Transponder: Transponder under temp.",
    ),
    fault(
        "ANN-304",
        "XTALK ERROR",
        "A flight display crosstalk error has occurred.",
    ),
];
