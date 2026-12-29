// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The faults with which the table begins: those of the units behind the panel.

use super::{Fault, fault};
use crate::faults::DATA_LOST;

pub(super) const ALL: [Fault; 98] = [
    fault(
        "ANN-064",
        "ADC1 ALT EC",
        "ADC1 altitude error correction is unavailable",
    ),
    fault(
        "ANN-065",
        "ADC1 AS EC",
        "ADC1 airspeed error correction is unavailable.",
    ),
    fault(
        "ANN-066",
        "ADC1 SERVICE",
        "ADC1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-067",
        "AHRS MAG DB",
        "AHRS magnetic model database version mismatch.",
    ),
    fault(
        "ANN-068",
        "AHRS1 CAL",
        "AHRS1 calibration version error. Srvc req'd.",
    ),
    fault(
        "ANN-069",
        "AHRS1 CONFIG",
        "AHRS1 config error. Config service req'd.",
    ),
    fault("ANN-070", "AHRS1 GPS", "AHRS1 using backup GPS source."),
    fault(
        "ANN-072",
        "AHRS1 GPS",
        "AHRS1 not receiving backup GPS information.",
    ),
    fault(
        "ANN-073",
        "AHRS1 GPS",
        "AHRS1 operating exclusively in no-GPS mode.",
    ),
    fault(
        "ANN-074",
        "AHRS1 SERVICE",
        "AHRS1 Magnetic-field model needs update.",
    ),
    fault(
        "ANN-082",
        "AUDIO MANIFEST",
        "Audio software mismatch, communication halted.",
    ),
    fault(
        "ANN-085",
        "CNFG MODULE",
        "PFD1 configuration module is inoperative.",
    ),
    fault(
        "ANN-086",
        "CO DET SRVC",
        "The carbon monoxide detector needs service.",
    ),
    fault(
        "ANN-087",
        "CO DET FAIL",
        "The carbon monoxide detector is inoperative.",
    ),
    fault("ANN-088", "COM #1 INOP - CAL", "Check COM calibration."),
    fault("ANN-088", "COM #2 INOP - CAL", "Check COM calibration."),
    fault("ANN-089", "COM #1 INOP - CRNT", "Check COM current."),
    fault("ANN-089", "COM #2 INOP - CRNT", "Check COM current."),
    fault("ANN-090", "COM #1 INOP - INTRL", "Com internal fault."),
    fault("ANN-090", "COM #2 INOP - INTRL", "Com internal fault."),
    fault(
        "ANN-091",
        "COM #1 INOP - SYNTH",
        "COM synthesizer lock fault.",
    ),
    fault(
        "ANN-091",
        "COM #2 INOP - SYNTH",
        "COM synthesizer lock fault.",
    ),
    fault("ANN-092", "COM #1 INOP - VOLT", "Check COM voltage."),
    fault("ANN-092", "COM #2 INOP - VOLT", "Check COM voltage."),
    fault(
        "ANN-093",
        "COM #1 REDUCED TX POWER",
        "COM synthesizer lock fault.",
    ),
    fault(
        "ANN-093",
        "COM #2 REDUCED TX POWER",
        "COM synthesizer lock fault.",
    ),
    fault(
        "ANN-094",
        "COM1 CONFIG",
        "COM1 config error. Config service req'd.",
    ),
    fault(
        "ANN-096",
        "COM1 RMT XFR",
        "COM1 remote transfer key is stuck.",
    ),
    fault(
        "ANN-097",
        "COM1 MANIFEST",
        "COM1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-098",
        "COM1 SERVICE",
        "COM1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-099",
        "COM1 TEMP",
        "COM1 over temp. Reducing transmitter power.",
    ),
    fault(
        "ANN-100",
        "COM2 CONFIG",
        "COM2 config error. Config service req'd.",
    ),
    fault(
        "ANN-101",
        "COM2 MANIFEST",
        "COM2 software mismatch, communication halted.",
    ),
    fault(
        "ANN-103",
        "COM2 RMT XFR",
        "COM2 remote transfer key is stuck.",
    ),
    fault(
        "ANN-104",
        "COM2 SERVICE",
        "COM2 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-105",
        "COM2 TEMP",
        "COM2 over temp. Reducing transmitter power.",
    ),
    fault(
        "ANN-107",
        "COPILOT PRIM PTT KEYSTK",
        "Copilot primary push-to-talk key is stuck.",
    ),
    fault(
        "ANN-108",
        "COPILOT SEC PTT KEYSTK",
        "Copilot secondary push-to-talk key is stuck.",
    ),
    fault(
        "ANN-109",
        DATA_LOST,
        "Pilot stored data was lost. Recheck settings.",
    ),
    fault(
        "ANN-118",
        "DIG AUD1 MANIFEST",
        "DIG AUD 1 software mismatch, communication halted.",
    ),
    fault("ANN-124", "WLAN MANIFEST", "WLAN software mismatch."),
    fault(
        "ANN-125",
        "WLAN CARD ERROR",
        "WLAN not detected in MFD Bottom Slot.",
    ),
    fault(
        "ANN-127",
        "G/S1 SERVICE",
        "G/S1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-129",
        "G/S2 SERVICE",
        "G/S2 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-130",
        "ADC1 MANIFEST",
        "ADC1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-131",
        "DLR CONFIG",
        "DLR config error. Config service req'd.",
    ),
    fault("ANN-132", "DLR FAIL", "DLR has failed."),
    fault(
        "ANN-133",
        "DLR MANIFEST",
        "DLR software mismatch, communication halted.",
    ),
    fault(
        "ANN-134",
        "EAU #1 CM INOP - COMM",
        "Check EAU config module connection.",
    ),
    fault(
        "ANN-135",
        "EAU #1 CM INOP - TEMP",
        "Check EAU config module cooling.",
    ),
    fault("ANN-136", "EAU #1 INOP - CAL", "Check EAU rigging."),
    fault(
        "ANN-137",
        "EAU #1 INOP - CNFG",
        "Check EAU software and configuration.",
    ),
    fault("ANN-138", "EAU #1 INOP - INTRL", "EAU internal fault."),
    fault("ANN-139", "EAU #1 INOP - SENS", "Check EAU configuration."),
    fault(
        "ANN-140",
        "EAU #1 INOP - TEMP",
        "Check EAU cooling arrangement.",
    ),
    fault("ANN-141", "EAU #1 INOP - VOLT", "Check EAU voltages."),
    fault(
        "ANN-142",
        "EAU #1 INSPECT REQD",
        "Redundant power supply is not present.",
    ),
    fault(
        "ANN-143",
        "EAU1 MANIFEST",
        "EAU1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-145",
        "AFCS MANIFEST",
        "AFCS software mismatch, communication halted.",
    ),
    fault("ANN-146", "IAU #1 INOP - CRNT", "Check IAU current."),
    fault("ANN-146", "IAU #2 INOP - CRNT", "Check IAU current."),
    fault(
        "ANN-147",
        "IAU #1 INOP - SERL",
        "Check IAU Serial Communication.",
    ),
    fault(
        "ANN-147",
        "IAU #2 INOP - SERL",
        "Check IAU Serial Communication.",
    ),
    fault("ANN-148", "IAU #1 INOP - VOLT", "Check IAU voltages."),
    fault("ANN-148", "IAU #2 INOP - VOLT", "Check IAU voltages."),
    fault("ANN-149", "IAU #1 OVER TEMP", "Check IAU temperature."),
    fault("ANN-149", "IAU #2 OVER TEMP", "Check IAU temperature."),
    fault(
        "ANN-150",
        "IAU1 CONFIG",
        "IAU1 audio config error. Config service req'd.",
    ),
    fault(
        "ANN-151",
        "IAU1 CONFIG",
        "IAU1 config error. Config service req'd.",
    ),
    fault("ANN-152", "IAU1 COOLING", "IAU1 temperature too low."),
    fault("ANN-153", "IAU1 COOLING", "IAU1 over temperature."),
    fault(
        "ANN-154",
        "IAU1 MANIFEST",
        "IAU1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-155",
        "IAU1 SERVICE",
        "IAU1 needs service. Return the unit for repair.",
    ),
    fault(
        "ANN-156",
        "IAU2 CONFIG",
        "IAU2 audio config error. Config service req'd.",
    ),
    fault(
        "ANN-157",
        "IAU2 CONFIG",
        "IAU2 config error. Config service req'd.",
    ),
    fault("ANN-158", "IAU2 COOLING", "IAU2 over temperature."),
    fault("ANN-159", "IAU2 COOLING", "IAU2 temperature too low."),
    fault(
        "ANN-160",
        "IAU2 MANIFEST",
        "IAU2 software mismatch, communication halted.",
    ),
    fault(
        "ANN-161",
        "IAU2 SERVICE",
        "IAU2 needs service. Return the unit for repair.",
    ),
    fault(
        "ANN-162",
        "AUD1 AUX MANIFEST",
        "AUD 1 AUX software mismatch, communication halted.",
    ),
    fault(
        "ANN-163",
        "AUD1 CONFIG",
        "AUD1 config error. Config service req'd.",
    ),
    fault(
        "ANN-164",
        "AUD1 INSPECTION REQUIRED",
        "Redundant power supply is not present.",
    ),
    fault("ANN-165", "AUD1 FAIL", "AUD1 is inoperative."),
    fault(
        "ANN-166",
        "AUD1 MANIFEST",
        "AUD1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-167",
        "AUD1 SERVICE",
        "AUD1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-168",
        "MAG1 MANIFEST",
        "MAG1 software mismatch, communication halted.",
    ),
    fault("ANN-169", "GPS #1 INOP - CAL", "Calibration Fault."),
    fault("ANN-169", "GPS #2 INOP - CAL", "Calibration Fault."),
    fault(
        "ANN-170",
        "GPS #1 INSPECT RQRD - BATT",
        "Check GPS Battery.",
    ),
    fault(
        "ANN-170",
        "GPS #2 INSPECT RQRD - BATT",
        "Check GPS Battery.",
    ),
    fault(
        "ANN-174",
        "GPS1 SERVICE",
        "GPS1 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-175",
        "GPS2 SERVICE",
        "GPS2 needs service. Return unit for repair.",
    ),
    fault(
        "ANN-176",
        "AHRS1 MANIFEST",
        "AHRS1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-177",
        "TFC CONFIG",
        "TFC config error. Config service req'd.",
    ),
    fault(
        "ANN-178",
        "TFC MANIFEST",
        "TFC software mismatch, communication halted.",
    ),
    fault(
        "ANN-179",
        "XPDR1 MANIFEST",
        "XPDR1 software mismatch, communication halted.",
    ),
    fault(
        "ANN-182",
        "HW MISMATCH",
        "IAU hardware mismatch. IAU1 communication halted.",
    ),
    fault(
        "ANN-183",
        "HW MISMATCH",
        "IAU hardware mismatch. IAU2 communication halted.",
    ),
];
