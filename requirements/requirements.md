# Requirements

One row is one behaviour that can be tested. `tools/rows` reads this file, `steps.md` (which step closes a row), `done.txt` (which steps are finished), `anchors.txt` (which places of the originals a row may cite) and `reasons.tsv` (why a row is not `sourced`); `scripts/check-rows.sh` runs it.

- `id`: a group and a number, never used again for something else. SYS system and displays, PFD flight instruments, SVT synthetic vision, EIS engine, CNS radios and audio, MAP maps, WPT waypoints, ASP airspace, FPL flight plan, VNV vertical navigation, PRC procedures, TRP trip planning, WXR weather, LTG lightning, TER terrain, TFC traffic, AFC autopilot, ESP stability protection, ADD further functions, ANN alerts and messages, DBM databases.
- `source`: where an original says it, as `<document>#<anchor>`, several with a comma between. The document is the maker's number without the leading `190-`, with its revision in lower case; that of the aeroplane is `172sphus-05`, the handbook with single instruments in revision 5. The anchor is a section (`s2-1-altimeter`), a figure (`fig-2-8`) or a table (`tab-5-1`), the smallest that holds it. No page numbers. An anchor cited for the first time is added to `anchors.txt`.
- `requirement`: words in single quotes stand on the screen as written, words in double quotes are spoken. Colour values in a row were measured on printed figures: they name a colour and are not the colour of the screen, which is in `crates/sim1000/src/colours.rs`.
- `gear`: `std`, or `opt: <device>` for what exists only with that device.
- `basis`: `sourced` when an original says or shows it, `derived` when it follows from what they say, `assumed` when it was chosen. A row takes the weakest of its parts. Each row that is not `sourced` has its reason in `reasons.tsv`.
- `level`: `high`, `medium` or `low`. It decides how much evidence a row needs and is provisional; it is not a software level.

## Standard

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-001 | 02177-03b#s1-1-line-replaceable-units-lru | Two 10.4-inch display units; the left one is the flight display, the right one the multi-function display. | std | sourced | high |
| SYS-002 | 02177-03b#s1-1-line-replaceable-units-lru | Autopilot installed: both display units carry the autopilot keys and the altitude knob (without the autopilot they are absent). | std | sourced | high |
| SYS-003 | 02177-03b#s1-1-line-replaceable-units-lru | Two integrated avionics units; each holds a GPS receiver with satellite-based augmentation, a VHF COM, a NAV and glideslope receiver and a flight director; unit 1 is paired with the flight display, unit 2 with the multi-function display. | std | sourced | high |
| SYS-004 | 02177-03b#s1-1-line-replaceable-units-lru | One air data, attitude and heading reference unit gives pressure altitude, airspeed, vertical speed, outside air temperature, attitude and heading to both displays. | std | sourced | high |
| SYS-005 | 02177-03b#s1-1-line-replaceable-units-lru | One magnetometer, powered from the attitude unit, gives the magnetic heading input. | std | sourced | high |
| SYS-006 | 02177-03b#s1-1-line-replaceable-units-lru | One engine and airframe unit feeds the engine indications. | std | sourced | high |
| SYS-007 | 02177-03b#s1-1-line-replaceable-units-lru | One audio panel with intercom, marker beacon controls, wireless audio and the red DISPLAY BACKUP button. | std | sourced | high |
| SYS-008 | 02177-03b#s1-1-line-replaceable-units-lru | Transponder with Mode A, C and S and with ADS-B In and Out. | std | sourced | high |
| SYS-009 | 02177-03b#s1-1-line-replaceable-units-lru | Three servos with gearboxes: roll, pitch, pitch trim. | std | sourced | high |
| SYS-011 | 02177-03b#s1-1-line-replaceable-units-lru | Wireless transceiver in a card slot: shares GPS, attitude, ADS-B, traffic, audio and weather with a tablet, transfers flight plans both ways, loads databases. | std | sourced | high |
| SYS-014 | 02177-03b#s1-1-line-replaceable-units-lru | Electronic standby instrument; receives the barometric setting one way from the integrated system and is a second attitude and air data source. | std | sourced | high |
| SYS-016 | 02177-03b#s1-1-line-replaceable-units-lru | Block diagram: unit 1 and unit 2 each carry VHF COM, GPS, VOR/LOC, glideslope, flight director, autopilot mode logic, servo logic; loss of a unit takes its COM, NAV and GPS with it. | std | sourced | high |
| SYS-017 | 02177-03b#fig-1-2 | Each display bezel has 29 controls numbered in Figure 1-2: 16 always present, 13 (17 to 29) only with the autopilot. | std | sourced | low |
| SYS-018 | 02177-03b#s1-2-pfd-mfd-controls | NAV VOL/ID knob, turn: makes the sound of the NAV receiver louder or softer; the NAV frequency box shows the volume in percent. | std | sourced | medium |
| SYS-019 | 02177-03b#s1-2-pfd-mfd-controls | NAV VOL/ID knob, push: toggles the Morse identifier audio on and off. | std | sourced | medium |
| SYS-020 | 02177-03b#s1-2-pfd-mfd-controls | NAV frequency transfer key: exchanges standby and active NAV frequency. | std | sourced | medium |
| SYS-021 | 02177-03b#s1-2-pfd-mfd-controls | NAV knob: large knob tunes MHz, small knob kHz, in the standby field. | std | sourced | medium |
| SYS-022 | 02177-03b#s1-2-pfd-mfd-controls | NAV knob, push: the cyan tuning box changes over between NAV1 and NAV2. | std | sourced | medium |
| SYS-023 | 02177-03b#s1-2-pfd-mfd-controls | Heading knob, turn: sets the selected heading; it is the flight director reference in heading mode. | std | sourced | medium |
| SYS-024 | 02177-03b#s1-2-pfd-mfd-controls | Heading knob, push: the present heading becomes the selected one. | std | sourced | medium |
| SYS-025 | 02177-03b#s1-2-pfd-mfd-controls | Joystick, turn: changes the map range. | std | sourced | medium |
| SYS-026 | 02177-03b#s1-2-pfd-mfd-controls | Joystick, push: activates the map pointer for panning. | std | sourced | medium |
| SYS-027 | 02177-03b#s1-2-pfd-mfd-controls | CRS/BARO knob, large knob: altimeter setting. | std | sourced | medium |
| SYS-028 | 02177-03b#s1-2-pfd-mfd-controls | CRS/BARO knob, small knob: selected course when VOR1, VOR2 or OBS/SUSP is selected. | std | sourced | medium |
| SYS-029 | 02177-03b#s1-2-pfd-mfd-controls | CRS/BARO knob, push: centres the deviation bar by setting the course to the bearing TO the active VOR or OBS waypoint. | std | sourced | medium |
| SYS-030 | 02177-03b#s1-2-pfd-mfd-controls | COM knob: large knob MHz, small knob kHz, in the standby field. | std | sourced | medium |
| SYS-031 | 02177-03b#s1-2-pfd-mfd-controls | COM knob, push: the cyan tuning box changes over between COM1 and COM2. | std | sourced | medium |
| SYS-032 | 02177-03b#s1-2-pfd-mfd-controls | The COM shown in green is the one chosen with the COM MIC key of the audio panel. | std | sourced | medium |
| SYS-033 | 02177-03b#s1-2-pfd-mfd-controls | COM frequency transfer key (EMERG), press: exchanges standby and active COM frequency. | std | sourced | medium |
| SYS-034 | 02177-03b#s1-2-pfd-mfd-controls | COM frequency transfer key, held two seconds: puts 121.5 MHz into the active field. | std | sourced | medium |
| SYS-035 | 02177-03b#s1-2-pfd-mfd-controls | COM VOL/SQ knob, turn: makes the sound of the COM radio louder or softer; the COM frequency box shows the volume in percent. | std | sourced | medium |
| SYS-036 | 02177-03b#s1-2-pfd-mfd-controls | COM VOL/SQ knob, push: switches the automatic squelch off, or on again. | std | sourced | medium |
| SYS-037 | 02177-03b#s1-2-pfd-mfd-controls | Direct-to key: opens the direct-to function for a destination given by identifier or taken from the active route. | std | sourced | medium |
| SYS-038 | 02177-03b#s1-2-pfd-mfd-controls | FPL key: shows flight plan information. | std | sourced | medium |
| SYS-039 | 02177-03b#s1-2-pfd-mfd-controls | CLR key: takes back an entry, deletes what a field holds, closes a menu. | std | sourced | medium |
| SYS-040 | 02177-03b#s1-2-pfd-mfd-controls, 02177-03b#s3-1-enabling-disabling-the-fuel-range-ring-and-selecting-a | CLR key held two seconds on the multi-function display (DFLT MAP): shows the navigation map page. On the flight display holding has no such effect. | std | sourced | medium |
| SYS-041 | 02177-03b#s1-2-pfd-mfd-controls | MENU key: shows a list of options for the current context. | std | sourced | medium |
| SYS-042 | 02177-03b#s1-2-pfd-mfd-controls | PROC key: opens the departures, arrivals and approaches, those for a flight plan or those of a chosen airport. | std | sourced | medium |
| SYS-043 | 02177-03b#s1-2-pfd-mfd-controls | ENT key: confirms a menu selection or a data entry. | std | sourced | medium |
| SYS-044 | 02177-03b#s1-2-pfd-mfd-controls | FMS knob, push: the selection cursor comes, or goes again. | std | sourced | medium |
| SYS-045 | 02177-03b#s1-2-pfd-mfd-controls | FMS knob with the cursor on, data entry: large knob moves the cursor, small knob chooses the character at the cursor. | std | sourced | medium |
| SYS-046 | 02177-03b#s1-2-pfd-mfd-controls | Cursor switched on at the active flight plan page: it stands on the line below the insertion pointer; new data goes in above the selected line. | std | sourced | medium |
| SYS-047 | 02177-03b#s1-2-pfd-mfd-controls | FMS knob, scrolling: a list longer than its box shows a scroll bar; with the cursor on the large knob scrolls. | std | sourced | medium |
| SYS-048 | 02177-03b#s1-2-pfd-mfd-controls | FMS knob on the multi-function display without cursor: large knob selects the page group, small knob the page in the group. | std | sourced | medium |
| SYS-049 | 02177-03b#s1-2-pfd-mfd-controls | ALT knob: large knob thousands, small knob hundreds of the selected altitude; used by the altitude alerter and by altitude capture and hold. | std | sourced | medium |
| SYS-050 | 02177-03b#s1-2-pfd-mfd-controls | AP key: switches the autopilot together with the flight director on, each axis in its default mode, and off again. | std | sourced | medium |
| SYS-051 | 02177-03b#s1-2-pfd-mfd-controls | HDG key: selects and deselects heading select mode. | std | sourced | medium |
| SYS-052 | 02177-03b#s1-2-pfd-mfd-controls | NAV key: selects and deselects navigation mode. | std | sourced | medium |
| SYS-053 | 02177-03b#s1-2-pfd-mfd-controls | APR key: selects and deselects approach mode. | std | sourced | medium |
| SYS-054 | 02177-03b#s1-2-pfd-mfd-controls | VS key: selects and deselects vertical speed mode. | std | sourced | medium |
| SYS-055 | 02177-03b#s1-2-pfd-mfd-controls | FLC key: selects and deselects flight level change mode. | std | sourced | medium |
| SYS-056 | 02177-03b#s1-2-pfd-mfd-controls | FD key: turns the flight director on in the default modes, pressed again turns it off and removes the command bars; without effect while the autopilot is engaged. | std | sourced | medium |
| SYS-057 | 02177-03b#s1-2-pfd-mfd-controls | ALT key: selects and deselects altitude hold mode. | std | sourced | medium |
| SYS-058 | 02177-03b#s1-2-pfd-mfd-controls | VNV key: selects and deselects vertical navigation mode. The list of the controls marks this key '(if equipped)'. | std | sourced | medium |
| SYS-059 | 02177-03b#s1-2-pfd-mfd-controls | BC key: selects and deselects back course mode. | std | sourced | medium |
| SYS-060 | 02177-03b#s1-2-pfd-mfd-controls | NOSE UP and NOSE DN keys: shift the reference that the pitch axis flies by, be it in pitch hold, in vertical speed or in flight level change mode. | std | sourced | medium |
| SYS-061 | 02177-03b#s1-2-sd-cards | Each bezel has two memory card slots at the top right; a card is pushed in until it latches, and pushed again to eject. | std | sourced | medium |
| SYS-062 | 02177-03b#s1-3-system-power-on | At power-on the displays show test annunciations and light the key lamps of the audio panel and the bezels for a moment. | std | sourced | high |
| SYS-063 | 02177-03b#s1-3-system-power-on | During alignment the flight display shows the text 'ADAHRS (AHRS) ALIGN: Remain Stationary'; the picture of Table 1-1 reads "AHRS ALIGN: Keep Wings Level". | std | sourced | high |
| SYS-064 | 02177-03b#s1-3-system-power-on | All annunciations of the start disappear typically within one minute after power is applied. | std | sourced | high |
| SYS-065 | 02177-03b#s1-3-system-power-on | Start page of the multi-function display, list at the right, each entry with its icon, name and value: 'Cessna 172S' with 'System 2501.08', 'Checklist File:', 'Basemap Land:', 'SafeTaxi Data:', 'Terrain Data:', 'Obstacle Data:', 'Navigation Data:', 'Apt Directory:', 'FliteCharts Data:' (the text says FliteCharts/ChartView), 'IFR/VFR charts:' (optional), 'Crew Profile:'. | std | sourced | high |
| SYS-066 | 02177-03b#s1-3-system-power-on | Start page with stability protection: two light blue lines under the airplane's name, 'With Electronic Stability and Protection System' and 'Garmin ESP' (the text prints it without 'With'); without the protection no such line. | std | sourced | high |
| SYS-067 | 02177-03b#s1-3 | Start page: 'Checklist File:' reads 'N/A' without a file, 'Crew Profile:' names the active profile ('DEFAULT PROFILE'); at the lower right stands 'Press ENT or rightmost softkey to continue'. | std | sourced | high |
| SYS-068 | 02177-03b#s1-3-system-power-on | Start page values: a version number for Basemap Land and Terrain ('5.16', '3.00'), 'Expires 25-FEB-2021' for SafeTaxi, Obstacle, Navigation, Apt Directory and FliteCharts, 'Date: 25-FEB-2021' for IFR/VFR charts. | std | sourced | high |
| SYS-069 | 02177-03b#s1-3 | Start page, top left: 'GARMIN' over 'G1000 NXi'; in the picture block 'SKYHAWK' underlined, the mark 'Cessna' and 'TEXTRON AVIATION'. | std | sourced | high |
| SYS-070 | 02177-03b#s1-3 | Start page, bottom left: 'All map and terrain data provided is only to be used as a general reference to aid in situational awareness.' and the copyright line '(c) 2002-21 Garmin Ltd or subs'. | std | sourced | high |
| SYS-071 | 02177-03b#s1-3-system-power-on | ENT on the start page acknowledges the database information and opens 'Map - Navigation Map'. | std | sourced | high |
| SYS-072 | 02177-03b#s1-3-normal-operation | Normal operation: flight display shows attitude, heading, airspeed, altitude, vertical speed; multi-function display shows the moving map with the engine strip at its left edge. | std | sourced | high |
| SYS-073 | 02177-03b#s1-3-normal-operation | Both displays allow COM and NAV tuning. | std | sourced | high |
| SYS-074 | 02177-03b#s1-3-normal-operation | In normal operation backlighting is adjusted on the flight display only; in reversion on the remaining display. | std | sourced | high |
| SYS-075 | 02177-03b#s1-3-reversionary-mode | A display failure switches the other display to reversion automatically. | std | sourced | high |
| SYS-076 | 02177-03b#s1-3-reversionary-mode | In reversion the remaining display shows all important flight information in the same format, with the engine strip at the left. | std | sourced | high |
| SYS-077 | 02177-03b#s1-3-reversionary-mode | When a display fails the paired avionics unit can no longer reach the remaining display: its NAV and COM are flagged invalid there (failed flight display: NAV1 and COM1). | std | sourced | high |
| SYS-078 | 02177-03b#s1-3-reversionary-mode | Attitude, air data, engine and transponder data move to backup paths without pilot action. | std | sourced | high |
| SYS-079 | 02177-03b#s1-3-reversionary-mode | DISPLAY BACKUP button (red, audio panel): switches both displays to reversion at any time; pressed again it ends it. | std | sourced | high |
| SYS-080 | 02177-03b#s1-3-system-annunciations, 02177-03b#fig-1-6 | In reversion the NAV box and COM box of a failed unit are covered by a red X. The figure crosses out all four rows; text and caption name NAV1 and COM1 only, and the text is followed. | std | sourced | high |
| SYS-081 | 02177-03b#s1-3-system-annunciations | A window that is invalid at the start becomes valid within one minute; if not, it stays flagged. | std | sourced | high |
| SYS-082 | 02177-03b#s1-3-system-annunciations | A failed unit or function puts a large red X over the windows of the failed data. | std | sourced | high |
| SYS-083 | 02177-03b#s1-3-system-annunciations | Attitude reference aligning: dark attitude field, white alignment text, roll scale and symbol kept, no horizon. | std | sourced | high |
| SYS-084 | 02177-03b#tab-1-1 | No attitude data: red X over the attitude field. | std | sourced | high |
| SYS-085 | 02177-03b#s1-3-system-annunciations | Calibration incomplete or configuration module failure: "CALIBRATE AHRS/MAG" near-black on amber under the roll scale. | std | sourced | high |
| SYS-086 | 02177-03b#s1-3-system-annunciations | GPS missing or invalid for navigation: "GPS LOI" near-black on amber at the right of the compass card. | std | sourced | high |
| SYS-087 | 02177-03b#tab-1-1 | No airspeed: red X over the airspeed tape. | std | sourced | high |
| SYS-088 | 02177-03b#tab-1-1 | No vertical speed: red X over the vertical speed scale. | std | sourced | high |
| SYS-089 | 02177-03b#tab-1-1 | No valid heading: red X over the heading box. | std | sourced | high |
| SYS-090 | 02177-03b#s1-3-system-annunciations | No altitude: red X over the altimeter tape. | std | sourced | high |
| SYS-091 | 02177-03b#tab-1-1 | No valid outside air temperature: red X in the temperature field. | std | sourced | high |
| SYS-092 | 02177-03b#s1-3-system-annunciations | No valid transponder data: "XPDR FAIL" amber with red X in the transponder box. | std | sourced | high |
| SYS-093 | 02177-03b#tab-1-1 | Any other field without valid data (for example an engine field): red X through that field. | std | sourced | high |
| SYS-094 | 02177-03b#s1-3-system-status, 02765-04r3#s5-1 | 'Aux - System Status' page, box 'LRU Information': the detected units with the columns 'Status' (green check mark active, red X failed), 'Serial Number' and 'Version'; dashes where a unit gives none. The red X also stands when the display cannot reach the unit. | std | sourced | high |
| SYS-095 | 02177-03b#s1-3-system-status | 'Aux - System Status' page, box 'Airframe': 'Airframe' (picture: another model; here 172S, without the name of its maker), 'SYS Software Version', 'Configuration ID', 'CRG Part Number', 'System ID', 'Checklist' ('Not Available' without a file). | std | sourced | high |
| SYS-096 | 02177-03b#s1-3-system-status | 'Aux - System Status' page, box 'MFD1 Database', scrollable: per database a head line ('Navigation - INTERNAL', 'BASEMAP - INTERNAL', 'SAFETAXI - INTERNAL'), then 'Region' with 'Cycle', 'Effective' and 'Expires' or with 'Version', then the copyright line ('Copyright 2021. Jeppesen', 'GARMIN LTD. AND ITS SUBSIDI...'). | std | sourced | high |
| SYS-097 | 02177-03b#s1-3-system-status | LRU softkey (slot 4): places the cursor in the unit list; the FMS knob scrolls. | std | sourced | high |
| SYS-098 | 02177-03b#s1-3-system-status | ARFRM softkey (slot 5): places the cursor in the airframe window; the FMS knob scrolls. | std | sourced | high |
| SYS-099 | 02177-03b#s1-3-system-status | MFD1 DB softkey (slot 6): places the cursor in the database window (annunciator green); pressed again the label becomes PFD1 DB (slot 6) and the window shows the flight display's databases; pressed a third time back to MFD1 DB. | std | sourced | high |
| SYS-100 | 02177-03b#s1-3-system-status | ANN Test softkey (slot 9): plays the annunciation test tone. | std | sourced | high |
| SYS-101 | 02177-03b#s1-3-viewing-lru-information | MENU on this page offers 'Select LRU'; ENT puts the cursor in the unit list. | std | sourced | high |
| SYS-102 | 02177-03b#s1-3-viewing-lru-information | Unit names in the box 'LRU Information', in alphabetical order as printed: CO GUARDIAN, COM1, COM2, GDC1, GDL69, GEA1, GIA1, GIA2, GMA1, GMU1, GPS1, GPS2, GRS1, GS1, GS2, GSA PTCH CTL (the picture ends here, the list scrolls on; CO GUARDIAN and GDL69 only with that equipment). | std | sourced | high |
| SYS-103 | 02177-03b#tab-1-2 | Reference mode normal (GPS yes, magnetometer yes, air data yes): valid pitch, roll and heading. | std | sourced | high |
| SYS-104 | 02177-03b#tab-1-2 | Reference mode no air data (GPS yes, magnetometer yes, air data no): valid pitch, roll and heading. | std | sourced | high |
| SYS-105 | 02177-03b#tab-1-2 | Reference mode no GPS (GPS no, magnetometer yes, air data yes): valid pitch, roll and heading (one cell of table 1-2 across three rows). | std | sourced | high |
| SYS-106 | 02177-03b#tab-1-2 | Reference mode no GPS, no magnetometer (air data yes): valid pitch and roll; the heading coasts on gyros until it becomes invalid. | std | sourced | high |
| SYS-107 | 02177-03b#tab-1-2 | Reference mode no magnetometer (GPS yes, air data yes): valid pitch and roll, invalid heading. | std | sourced | high |
| SYS-108 | 02177-03b#tab-1-2 | Reference mode no magnetometer, no air data (GPS yes): valid pitch and roll, invalid heading. | std | sourced | high |
| SYS-109 | 02177-03b#tab-1-2 | Reference mode "coast-on-gyros until invalid" (GPS no, magnetometer yes, air data no): condition "Invalid Pitch/Roll/Heading."; picture with the red cross over the attitude. Reading: values coast, then the cross. | std | derived | high |
| SYS-110 | 02177-03b#s1-3-adahrs-operation | Reference mode "no-Mag/coast-on-gyros until invalid" (all three missing): condition "Invalid Pitch/Roll/Heading."; picture with the red cross over the attitude. Reading: values coast, then the cross. | std | derived | high |
| SYS-111 | 02177-03b#s1-3-adahrs-operation | Loss of an air data, GPS or magnetometer input to the attitude unit is reported by a system message. | std | sourced | high |
| SYS-112 | 02177-03b#s1-3-adahrs-operation | The system prompts at the start when a magnetic field database update is available. | std | sourced | high |
| SYS-113 | 02177-03b#s1-3-gps-input-failure | Without GPS and above approximately 200 knots true airspeed an in-flight start of the attitude unit is not guaranteed. | std | sourced | high |
| SYS-114 | 02177-03b#s1-3-gps-input-failure | One GPS receiver failed or unreliable: the attitude unit uses the other one without interruption, and a message reports the backup GPS path. | std | sourced | high |
| SYS-115 | 02177-03b#s1-3-gps-input-failure | Both GPS inputs failed: the attitude unit goes on in its no-GPS mode while air data and magnetometer are valid. | std | sourced | high |
| SYS-116 | 02177-03b#s1-3-air-data-input-failure | Air data failed in normal mode: no effect on attitude and heading; failed in the no-GPS mode: attitude and heading become invalid (red X). | std | sourced | high |
| SYS-117 | 02177-03b#s1-3-magnetometer-failure | Magnetometer failed: attitude stays valid, heading becomes invalid (red X) while airborne. | std | sourced | high |
| SYS-118 | 02177-03b#s1-3-gps-receiver-operation | 'Aux - GPS Status' page shows the data of the chosen receiver: GPS1 (unit 1) or GPS2 (unit 2). | std | sourced | high |
| SYS-119 | 02177-03b#s1-3-gps-receiver-operation | The receiver with the better solution is coupled to the flight display automatically. | std | sourced | high |
| SYS-120 | 02177-03b#s1-3-gps-receiver-operation | GPS1 (slot 4) and GPS2 (slot 5) softkeys choose the receiver shown; the same through MENU with the receiver not selected and ENT. | std | sourced | high |
| SYS-121 | 02177-03b#s1-3-satellite-constellation-diagram | Constellation diagram: north up; outer circle the horizon, inner circle 45° above the horizon, centre overhead. | std | sourced | high |
| SYS-122 | 02177-03b#s1-3-satellite-constellation-diagram | A satellite is an oval with its number; solid when its signal is in use. | std | sourced | high |
| SYS-123 | 02177-03b#s1-3-satellite-signal-status | 'Satellite Status' box: EPU (95 % radius), HDOP, HFOM and VFOM; below them position, time, altitude, ground speed, track. | std | sourced | high |
| SYS-124 | 02177-03b#s1-3-satellite-signal-status | Dilution of precision range 0.0 to 9.9, lower is better. | std | sourced | high |
| SYS-125 | 02177-03b#s1-3-gps-solution-status | 'GPS Status' box: active receiver, GPS solution, augmentation status. | std | sourced | high |
| SYS-126 | 02177-03b#s1-3-gps-solution-status | Solution texts: ACQUIRING, 2D NAV, 2D DIFF NAV, 3D NAV, 3D DIFF NAV. | std | sourced | high |
| SYS-127 | 02177-03b#s1-3-gps-solution-status | Augmentation status reads 'Active' while messages are received; 'Inactive' after 4 seconds without a message with providers enabled; 'Disabled' when the providers are disabled. A position fix is not needed for it. | std | sourced | high |
| SYS-128 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | Integrity protection limits: 2.0 nm enroute, 0.3 nm for approaches. | std | sourced | high |
| SYS-129 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | Integrity prediction covers ±15 min around the given arrival date and time. | std | sourced | high |
| SYS-130 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | Integrity not predicted for the final approach course: the approach stays inactive, with the messages "Approach is not active" and "RAIM not available from FAF to Map". | std | sourced | high |
| SYS-131 | 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint | RAIM softkey (slot 7) shows the 'RAIM Prediction' box: Waypoint, ARV Time, ARV Date, 'Compute RAIM?'. | std | sourced | high |
| SYS-132 | 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint | Waypoint entry in the prediction box: by identifier, facility or city; the small knob turned counter-clockwise lists the flight plan waypoints (only while a flight plan is navigated), clockwise the lists Flight Plan, Nearest, Recent, User. | std | sourced | high |
| SYS-133 | 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint | Prediction state text 'Compute RAIM?': there is no result yet for this waypoint at this time and date. | std | sourced | high |
| SYS-134 | 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint | Prediction state text 'Computing Availability': calculation running. | std | sourced | high |
| SYS-135 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | Prediction state text 'RAIM Available'. | std | sourced | high |
| SYS-136 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | Prediction state text 'RAIM not Available'. | std | sourced | high |
| SYS-137 | 02177-03b#s1-3-predicting-raim-availability-at-present-position | MENU with the waypoint field highlighted offers 'Set WPT to Present Position'; ENT enters the present position (shown as P.POS). | std | sourced | high |
| SYS-138 | 02177-03b#s1-3-sbas-selection-sbas-softkey-selected | SBAS softkey (slot 8) shows the 'SBAS Selection' box with check boxes EGNOS, MSAS, WAAS, GAGAN; ENT on a name toggles its check mark. | std | sourced | high |
| SYS-139 | 02177-03b#s1-3-sbas-selection-sbas-softkey-selected | All providers are enabled by default; a disabled state shows 'Disabled' in the 'GPS Status' box, possibly after a small delay. | std | sourced | high |
| SYS-140 | 02177-03b#s1-3-gps-satellite-signal-strengths | Signal strength display: one bar per satellite in view with its number below. | std | sourced | high |
| SYS-141 | 02177-03b#s1-3-gps-satellite-signal-strengths | No bar: the satellite has not been found yet. | std | sourced | high |
| SYS-142 | 02177-03b#s1-3-gps-satellite-signal-strengths | Hollow bar: satellite found, data being collected. | std | sourced | high |
| SYS-143 | 02177-03b#s1-3-gps-satellite-signal-strengths | Cyan bar: data collected, signal usable. | std | sourced | high |
| SYS-144 | 02177-03b#s1-3-gps-satellite-signal-strengths | Green bar: satellite used for the solution. | std | sourced | high |
| SYS-145 | 02177-03b#s1-3-gps-satellite-signal-strengths | Checkered bar: satellite excluded by fault detection. | std | sourced | high |
| SYS-146 | 02177-03b#s1-3-gps-satellite-signal-strengths | "D" in the bar: satellite used in the differential computation. | std | sourced | high |
| SYS-147 | 02177-03b#s1-3-gps-satellite-signal-strengths | A satellite needs 30 seconds of data (hollow bar) before its bar becomes solid. | std | sourced | high |
| SYS-148 | 02177-03b#s1-4-softkey-function | Softkeys lie along the bottom of each display, 12 per display; the labels depend on the level chosen. | std | sourced | low |
| SYS-149 | 02177-03b#s1-4-softkey-function | Softkey kind 1: on/off; annunciator bar on the label green when on, gray when off. | std | sourced | low |
| SYS-150 | 02177-03b#s1-4-softkey-function | Softkey kind 2: choice among options; the label (or the word after it) changes to the chosen option, except the map range keys. | std | sourced | low |
| SYS-151 | 02177-03b#s1-4-pfd-softkeys | Softkey kind 3: opens another set of softkeys. | std | sourced | low |
| SYS-152 | 02177-03b#s1-4-softkey-function | Softkeys that nobody uses for 45 seconds go back to the level before. | std | sourced | low |
| SYS-153 | 02177-03b#s1-4-softkey-function | The label of an unavailable softkey is subdued and the key does nothing. | std | sourced | low |
| SYS-154 | 02177-03b#s1-4-pfd-softkeys | Every sublevel of the flight display has a Back softkey (slot 11) that returns to the previous level. | std | sourced | low |
| SYS-155 | 02177-03b#s1-4-pfd-softkeys | The Alerts softkey (slot 12) is visible in all levels. | std | sourced | low |
| SYS-156 | 02177-03b#s1-4-pfd-softkeys | After acknowledgement the Alerts softkey stays black on white as long as there are messages. | std | sourced | low |
| SYS-157 | 02177-03b#s1-4-pfd-softkeys | The Ident softkey (slot 9) stays visible in the top level and in the transponder levels. | std | sourced | low |
| SYS-158 | 02177-03b#s1-4-pfd-softkeys | Top level of the flight display, slot 1 CAS: opens the scroll keys; selectable only when there are more crew alert messages than the window holds. | std | sourced | low |
| SYS-159 | 02177-03b#s1-4-pfd-softkeys | CAS level: CAS Up scrolls the list up. | std | sourced | low |
| SYS-160 | 02177-03b#s1-4-pfd-softkeys | CAS level: CAS Down scrolls the list down. | std | sourced | low |
| SYS-161 | 02177-03b#s1-4-pfd-softkeys | Top level, slot 2 Map/HSI: opens the map display settings. | std | sourced | low |
| SYS-162 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 1 Layout: opens the map selection keys. | std | sourced | low |
| SYS-163 | 02177-03b#s1-4-pfd-softkeys | Layout level, Map Off: removes the flight display's map (inset, compass card or traffic). | std | sourced | low |
| SYS-164 | 02177-03b#s1-4-pfd-softkeys | Layout level, Inset Map: shows the inset map. | std | sourced | low |
| SYS-165 | 02177-03b#s1-4-pfd-softkeys | Layout level, HSI Map: shows the map in the compass card. | std | sourced | low |
| SYS-166 | 02177-03b#s1-4-pfd-softkeys | Layout level, Inset Trfc: a traffic display takes the place of the inset map. | std | sourced | low |
| SYS-167 | 02177-03b#s1-4-pfd-softkeys | Layout level, HSI Trfc: replaces the map in the compass card by a traffic display. | std | sourced | low |
| SYS-168 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 2 Detail: cycles All (everything), Detail 3 (without land data), Detail 2 (without land and special use airspace), Detail 1 (only the active flight plan). | std | sourced | low |
| SYS-169 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 3 Traffic: traffic on the flight display's map. | std | sourced | low |
| SYS-170 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 4 TER: cycles Topo (topography with elevation scale), REL (relative terrain), Off. | std | sourced | low |
| SYS-171 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 5 WX LGND: shows or removes the name of the selected weather provider (printed example: SiriusXM), the product icon and the age box. | std | sourced | low |
| SYS-172 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 6 NEXRAD: radar mosaic on the flight display's map. | std | sourced | low |
| SYS-173 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 7 METAR: airport weather flags on the inset map. | std | sourced | low |
| SYS-178 | 02177-03b#s1-4-pfd-softkeys | Top level, slot 3 TFC Map: replaces the flight display's map by a traffic display; it has an annunciator bar. | std | sourced | low |
| SYS-179 | 02177-03b#s1-4-pfd-softkeys | Top level, slot 4 PFD Opt: opens further flight display options. | std | sourced | low |
| SYS-180 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, SVT: opens the synthetic vision keys. | std | sourced | low |
| SYS-181 | 02177-03b#s1-4-pfd-softkeys | SVT level, slot 1 Pathways: gates on the synthetic vision display. | std | sourced | low |
| SYS-182 | 02177-03b#s1-4-pfd-softkeys | SVT level, slot 2 Terrain: synthetic terrain. | std | sourced | low |
| SYS-183 | 02177-03b#s1-4-pfd-softkeys | SVT level, slot 3 HDG LBL: compass headings along the zero pitch line. | std | sourced | low |
| SYS-184 | 02177-03b#s1-4-pfd-softkeys | SVT level, slot 4 APT Sign: marks for airports within approximately 15 nm; identifiers within approximately 9 nm (02177-03b#s2-3-airport-signs: eight). | std | sourced | low |
| SYS-185 | 02177-03b#s1-4-pfd-softkeys | SVT level, slot 8 Wire: draws power lines into the synthetic view. | std | sourced | low |
| SYS-186 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, Wind: opens the wind keys. | std | sourced | low |
| SYS-187 | 02177-03b#s1-4-pfd-softkeys | Wind level, slot 2 Off: no wind shown. | std | sourced | low |
| SYS-188 | 02177-03b#s1-4-pfd-softkeys | Wind level, slot 3 Option 1: head/tail and crosswind arrows with components. | std | sourced | low |
| SYS-189 | 02177-03b#s1-4-pfd-softkeys | Wind level, slot 4 Option 2: total wind arrow and speed. | std | sourced | low |
| SYS-190 | 02177-03b#s1-4-pfd-softkeys | Wind level, slot 5 Option 3: total wind arrow with direction and speed in figures. | std | sourced | low |
| SYS-192 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, Bearing 1: cycles the bearing 1 window NAV1, NAV2, GPS (waypoint identifier and GPS distance), ADF (frequency), Off. | std | sourced | low |
| SYS-193 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, Bearing 2: the same cycle for bearing 2. | std | sourced | low |
| SYS-194 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, ALT Units: opens the altitude unit keys. | std | sourced | low |
| SYS-195 | 02177-03b#tab-1-3 | ALT Units level, Meters: adds the altitude in meters. | std | sourced | low |
| SYS-196 | 02177-03b#tab-1-3 | ALT Units level, IN: altimeter setting in inches of mercury. | std | sourced | low |
| SYS-197 | 02177-03b#tab-1-3 | ALT Units level, HPA: altimeter setting in hectopascals. | std | sourced | low |
| SYS-198 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, STD Baro: puts the altimeter on the standard setting, 29.92 in Hg (1013 hPa). | std | sourced | low |
| SYS-199 | 02177-03b#tab-1-3 | Top level, slot 5 OBS: OBS mode while navigating by GPS, available only with an active leg; annunciator green when on. | std | sourced | low |
| SYS-200 | 02177-03b#tab-1-3 | Top level, slot 6 CDI: cycles GPS (printed FMS), NAV1, NAV2. | std | sourced | low |
| SYS-202 | 02177-03b#tab-1-3 | Top level, slot 8 XPDR: opens the transponder keys. | std | sourced | low |
| SYS-203 | 02177-03b#tab-1-3 | XPDR level, slot 3 Standby: no replies to any interrogation. | std | sourced | low |
| SYS-204 | 02177-03b#tab-1-3 | XPDR level, slot 4 On: the transponder answers when it is asked for its identity. | std | sourced | low |
| SYS-205 | 02177-03b#tab-1-3 | XPDR level, slot 5 ALT: the transponder answers when it is asked for its identity and when it is asked for its altitude. | std | sourced | low |
| SYS-206 | 02177-03b#tab-1-3 | XPDR level, slot 7 VFR: sets the code for VFR, which is 1200 in the U.S.A. only. | std | sourced | low |
| SYS-207 | 02177-03b#tab-1-3 | XPDR level, slot 8 Code: opens the Code level with the digit keys 0 to 7 (slots 1 to 8). | std | sourced | low |
| SYS-208 | 02177-03b#tab-1-3 | Ident (slot 9 in the Top level, the XPDR level and the Code level): identification pulse for 18 seconds. | std | sourced | low |
| SYS-209 | 02177-03b#tab-1-3 | Code level, slot 10 BKSP: removes the digits one at a time. | std | sourced | low |
| SYS-210 | 02177-03b#s1-4-pfd-softkeys | Top level, slot 10 TMR/REF: opens the timer and references window. | std | sourced | low |
| SYS-211 | 02177-03b#tab-1-3 | Top level, slot 11 Nearest: opens the 'Nearest Airports' window. | std | sourced | low |
| SYS-212 | 02177-03b#tab-1-3 | Top level, slot 12 Alerts: opens the 'Alerts' window. A new system message changes the label to a flashing 'Message'; pressing it opens the window, acknowledges the message and restores the label 'Alerts'. | std | sourced | low |
| SYS-213 | 02177-03b#s1-4-mfd-softkeys | Top level of the navigation map page (multi-function display), slot 1 Engine: opens the engine keys. | std | sourced | low |
| SYS-214 | 02177-03b#s1-4-mfd-softkeys | Engine level, Engine: default engine page. | std | sourced | low |
| SYS-215 | 02177-03b#s1-4-mfd-softkeys | Engine level, Lean: leaning page and keys. | std | sourced | low |
| SYS-216 | 02177-03b#s1-4-mfd-softkeys | Lean level, CYL SLCT: chooses the cylinder shown in detail. | std | sourced | low |
| SYS-217 | 02177-03b#s1-4-mfd-softkeys | Lean level, Assist: leaning assist on and off. | std | sourced | low |
| SYS-218 | 02177-03b#s1-4-mfd-softkeys | Engine level, System: oil pressure and temperature, fuel calculation, electrical data and system keys. | std | sourced | low |
| SYS-219 | 02177-03b#s1-4-mfd-softkeys | System level, RST Fuel: fuel remaining and fuel used to zero, as EIS-032 says; the table calls the zero of the fuel remaining its default. | std | sourced | low |
| SYS-220 | 02177-03b#s1-4-mfd-softkeys | System level, GAL REM: opens the fuel totalizer keys. | std | sourced | low |
| SYS-221 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, -10 GAL: less fuel in steps of 10 gallons. | std | sourced | low |
| SYS-222 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, -1 GAL: less fuel in steps of 1 gallon. | std | sourced | low |
| SYS-223 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, +1 GAL: more fuel in steps of 1 gallon. | std | sourced | low |
| SYS-224 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, +10 GAL: more fuel in steps of 10 gallons. | std | sourced | low |
| SYS-225 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, 35 GAL: sets fuel remaining to 35 gallons (this airplane). | std | sourced | low |
| SYS-226 | 02177-03b#s1-4-mfd-softkeys | GAL REM level, 53 GAL: sets fuel remaining to 53 gallons (this airplane). | std | sourced | low |
| SYS-227 | 02177-03b#s1-4-mfd-softkeys | Top level of the navigation map page, slot 3 Map Opt: opens the map option keys. | std | sourced | low |
| SYS-228 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 1 Traffic: traffic on the navigation map. | std | sourced | low |
| SYS-229 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74, 02177-03b#fig-6-64 | Map Opt level, slot 3 Inset: opens the keys of the vertical profile inset (Inset level), where slot 1 Off removes it. | std | sourced | low |
| SYS-230 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-64 | Inset level, slot 3 VSD: vertical profile with terrain and obstacles, vertical track vector and selected altitude; slot 5 VSD, with the mode after the word: cycles Auto (flight plan if one is active, else current track), FPL, TRK. | std | sourced | low |
| SYS-231 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 4 TER: cycles Off, Topo, REL. | std | sourced | low |
| SYS-232 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 5 AWY: cycles Off, On (all airways), LO (low), HI (high). | std | sourced | low |
| SYS-234 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 7 NEXRAD: radar mosaic on the navigation map. | std | sourced | low |
| SYS-236 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 9 METAR: airport weather flags. | std | sourced | low |
| SYS-237 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 10 Legend: legends of the weather products shown. | std | sourced | low |
| SYS-238 | 02177-03b#s1-4-mfd-softkeys | Top level of the navigation map page, slot 10 Detail: cycles All, Detail-3 (without land data), Detail-2 (without land and special use airspace), Detail-1 (only the active flight plan); the chosen level stands in cyan after the word. | std | sourced | low |
| SYS-239 | 02177-03b#s1-4-mfd-softkeys | Top level of the navigation map page, slot 11 Charts: opens the charts of airports and terminal procedures; subdued when there are none. | std | sourced | low |
| SYS-240 | 02177-03b#s1-4-mfd-softkeys | Charts level, slot 3 CHRT Opt: opens the chart display keys. | std | sourced | low |
| SYS-241 | 02177-03b#s1-4-mfd-softkeys | CHRT Opt level, ROT CCW: turns the chart 90 degrees counter-clockwise. | std | sourced | low |
| SYS-242 | 02177-03b#s1-4-mfd-softkeys | CHRT Opt level, ROT CW: turns the chart 90 degrees clockwise. | std | sourced | low |
| SYS-248 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10 | CHRT Opt level, slot 8 Fit WDTH: zoom to the display's width. | std | sourced | low |
| SYS-249 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10 | CHRT Opt level, slot 9 Full SCN: annunciator green in full screen, gray in split screen. | std | sourced | low |
| SYS-250 | 02177-03b#s1-4-mfd-softkeys | Charts level, slot 4 SYNC: chart belonging to the current phase of flight. | std | sourced | low |
| SYS-251 | 02177-03b#tab-1-4 | Charts level, slot 5 Info: back to the airport information chart (airport diagram, alternate minimums, climb/descent table, diverse vector area, hot spot, inoperative components, land and hold short, takeoff minimums). | std | sourced | low |
| SYS-252 | 02177-03b#tab-1-4 | Charts level, slot 6 DP: departure chart. | std | sourced | low |
| SYS-253 | 02177-03b#tab-1-4 | Charts level, slot 7 STAR: arrival chart. | std | sourced | low |
| SYS-254 | 02177-03b#tab-1-4 | Charts level, slot 8 APR: approach chart. | std | sourced | low |
| SYS-255 | 02177-03b#tab-1-4 | Charts level, WX: weather information. | std | sourced | low |
| SYS-256 | 02177-03b#tab-1-4 | Charts level, NOTAM: notices for the chosen airport when available. | std | sourced | low |
| SYS-257 | 02177-03b#s1-4-mfd-softkeys | Top level of the navigation map page, slot 12 Checklist: shows the checklists when available; subdued otherwise. | std | sourced | low |
| SYS-258 | 02177-03b#s1-4-menus | MENU shows a 'Page Menu' for the current window or page; there is no menu that covers everything. | std | sourced | low |
| SYS-259 | 02177-03b#s1-4-menus | A window or page without options shows 'No Options'. | std | sourced | low |
| SYS-260 | 02177-03b#s1-4-menus | Pressing a softkey never shows a menu. | std | sourced | low |
| SYS-261 | 02177-03b#s1-4-navigating-the-page-menu-window | Page menu: the FMS knob scrolls (scroll bar at the right when longer than the window), ENT chooses, CLR or a push of the FMS knob removes it without action. | std | sourced | low |
| SYS-262 | 02177-03b#s1-4 | Unavailable menu entries are subdued and skipped. | std | sourced | low |
| SYS-263 | 02177-03b#s1-4-mfd-page-groups | Page group and page title stand in the upper centre of the multi-function display under the navigation data bar, cyan, in the form 'Map - Navigation Map'. | std | sourced | low |
| SYS-264 | 02177-03b#s1-4-mfd-page-groups | Turning either FMS knob shows the page group window at the lower right: group tabs along its bottom, page titles in a list above; current group and page cyan. | std | sourced | low |
| SYS-265 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Order of the group tabs: Map, WPT, Aux, FPL, NRST. | std | sourced | low |
| SYS-266 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Large FMS knob: chooses the group; small FMS knob: chooses the page. | std | sourced | low |
| SYS-267 | 02177-03b#s1-4-selecting-a-page-using-the-knob | A page with several titles keeps its name in the list while the title changes with the softkey (for example Info and Radio). | std | sourced | low |
| SYS-268 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: Navigation Map. | std | sourced | low |
| SYS-269 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: IFR/VFR Charts. | std | sourced | low |
| SYS-270 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: Traffic Map. | std | sourced | low |
| SYS-272 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: Weather Data Link. | std | sourced | low |
| SYS-273 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: terrain page, here Terrain SVT (the table prints 'Terrain Proximity / TAWS / Terrain SVT', one of them by equipment). | std | sourced | low |
| SYS-274 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: Airport Information, one page with six titles: Airport Information (Info 1 softkey), Airport Directory (Info 2 softkey), Departure Information (DP softkey), Arrival Information (STAR softkey), Approach Information (APR softkey), Weather Information (WX softkey). | std | sourced | low |
| SYS-275 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: Intersection Information. | std | sourced | low |
| SYS-276 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: NDB Information. | std | sourced | low |
| SYS-277 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: VOR Information. | std | sourced | low |
| SYS-278 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: VRP Information. | std | sourced | low |
| SYS-279 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group WPT: User Waypoint Information. | std | sourced | low |
| SYS-280 | 02177-03b#tab-1-5 | Group Aux: Trip Planning. | std | sourced | low |
| SYS-281 | 02177-03b#tab-1-5 | Group Aux: Utility. | std | sourced | low |
| SYS-282 | 02177-03b#tab-1-5 | Group Aux: GPS Status. | std | sourced | low |
| SYS-283 | 02177-03b#tab-1-5 | Group Aux: System Setup 1/2, one page with two titles: 'Aux - System Setup 1' (Setup 1 softkey) and 'Aux - System Setup 2' (Setup 2 softkey). | std | sourced | low |
| SYS-286 | 02177-03b#tab-1-5 | Group Aux: System Status. | std | sourced | low |
| SYS-288 | 02177-03b#tab-1-5 | Group Aux: ADS-B Status. | std | sourced | low |
| SYS-289 | 02177-03b#tab-1-5 | Group Aux: Connext Setup. | std | sourced | low |
| SYS-290 | 02177-03b#tab-1-5 | Group Aux: Databases. | std | sourced | low |
| SYS-291 | 02177-03b#tab-1-5 | Group FPL: Active Flight Plan; the View softkey changes between its wide and narrow view. | std | sourced | low |
| SYS-292 | 02177-03b#tab-1-5 | Group FPL: Flight Plan Catalog; from it 'FPL - Stored Flight Plan' (New softkey). | std | sourced | low |
| SYS-294 | 02177-03b#tab-1-5 | Group NRST: Nearest Airports. | std | sourced | low |
| SYS-295 | 02177-03b#tab-1-5 | Group NRST: Nearest Intersections. | std | sourced | low |
| SYS-296 | 02177-03b#tab-1-5 | Group NRST: Nearest NDB. | std | sourced | low |
| SYS-297 | 02177-03b#tab-1-5 | Group NRST: Nearest VOR. | std | sourced | low |
| SYS-298 | 02177-03b#tab-1-5 | Group NRST: Nearest VRP. | std | sourced | low |
| SYS-299 | 02177-03b#tab-1-5 | Group NRST: Nearest User WPTS. | std | sourced | low |
| SYS-300 | 02177-03b#tab-1-5 | Group NRST: Nearest Frequencies. | std | sourced | low |
| SYS-301 | 02177-03b#tab-1-5 | Group NRST: Nearest Airspaces. | std | sourced | low |
| SYS-302 | 02177-03b#s1-4-procedure-pages-proc | PROC on the multi-function display opens a menu, and the choice opens Departure Loading, Arrival Loading or Approach Loading; the FMS knob does not page through these. | std | sourced | low |
| SYS-303 | 02177-03b#s1-4-split-screen-functionality | Charts softkey on the navigation map page: split screen with the title 'Map - Chart + Navigation Map'. | std | sourced | low |
| SYS-304 | 02177-03b#s1-4-split-screen-functionality | Charts softkey on the active flight plan page: split screen with the title 'FPL - Chart + Active Flight Plan'. | std | sourced | low |
| SYS-305 | 02177-03b#s1-4-controlling-display-panes | The active pane has a cyan outline; softkeys and menus belong to the active pane. | std | sourced | low |
| SYS-306 | 02177-03b#s1-4-controlling-display-panes | Narrow view: panes side by side, joystick left or right moves the outline. Wide view: panes one above the other, joystick up or down moves it. | std | sourced | low |
| SYS-307 | 02177-03b#s1-4-controlling-display-panes | Split screen, which only the multi-function display has: joystick pushed and held changes between wide and narrow view. | std | sourced | low |
| SYS-308 | 02177-03b#s1-4-enabling-disabling-split-screen-mode | Split screen off: Charts softkey again, or MENU and 'Chart Mode Off'; the display goes back to the base page. On through MENU: 'Chart Mode On'. | std | sourced | low |
| SYS-309 | 02177-03b#s1-4-system-settings | 'Aux - System Setup' pages: a field in cyan can be edited, a white one cannot. | std | sourced | low |
| SYS-310 | 02177-03b#s1-4-restoring-system-setup-defaults | Defaults softkey (slot 10), or MENU and 'Restore Page Defaults': shows 'Restore Setup X Page Defaults?'; ENT on 'OK' restores. | std | sourced | low |
| SYS-311 | 02177-03b#s1-4-system-settings | Setup 1 (slot 6) and Setup 2 (slot 7) softkeys choose the setup page. | std | sourced | low |
| SYS-312 | 02177-03b#s1-4-system-settings | Setup 1 holds the boxes Crew Profile, Date / Time, Display Units, BARO Transition Alert, Airspace Alerts, Arrival Alert, SurfaceWatch (only with the runway monitor), Flight Director, BARO QFE, MFD Data Bar Fields, GPS CDI, COM Configuration, Nearest Airport. | std | sourced | low |
| SYS-313 | 02177-03b#s1-4-crew-profiles | Setup 2 holds the boxes Crew Profile, Stability & Protection, Page Navigation, Audio, Charts. | std | sourced | low |
| SYS-314 | 02177-03b#s1-4-crew-profiles | Up to 25 crew profiles; the box shows the active profile, used and available places, and the buttons Create, Delete, Rename. | std | sourced | low |
| SYS-315 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'No crew profile files found.': the card holds no valid profile. | std | sourced | low |
| SYS-316 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Overwrite existing profile?': the name equals an existing profile. | std | sourced | low |
| SYS-317 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Profile name invalid. Enter a different profile name.' | std | sourced | low |
| SYS-319 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'All available crew profiles in use. Delete a profile before importing another.' | std | sourced | low |
| SYS-320 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Crew profile import failed.' | std | sourced | low |
| SYS-321 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Crew profile import succeeded.' | std | sourced | low |
| SYS-322 | 02177-03b#tab-1-6 | Message 'Overwrite existing file?': the file name exists on the card. | std | sourced | low |
| SYS-323 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Crew profile export failed.' | std | sourced | low |
| SYS-324 | 02177-03b#s1-4-crew-profile-import-export-messages | Message 'Crew profile export succeeded.' | std | sourced | low |
| SYS-325 | 02177-03b#s1-4-creating-a-profile | Create profile: name up to 16 characters, the first not blank; then the settings to start from (factory defaults, default profile or another profile); then 'Create', 'Create & Activate' or 'Cancel'. | std | sourced | low |
| SYS-326 | 02177-03b#s1-4-selecting-an-active-profile | Choosing the active profile field and ENT loads and shows that profile's settings. | std | sourced | low |
| SYS-327 | 02177-03b#s1-4-selecting-an-active-profile | "DEFAULT PROFILE" cannot be renamed. | std | sourced | low |
| SYS-328 | 02177-03b#s1-4-renaming-a-profile | Rename: choose the profile, new name up to 16 characters, 'Rename' or 'Cancel'. | std | sourced | low |
| SYS-329 | 02177-03b#s1-4-deleting-a-profile | Delete: choose the profile, 'Delete' or 'Cancel'. | std | sourced | low |
| SYS-330 | 02177-03b#s1-4-importing-a-profile-from-an-sd-card | Import softkey (slot 8), or MENU and 'Import Crew Profile': window 'Crew Profile Importing' with 'Import' highlighted; the card is in the top slot of the multi-function display. | std | sourced | low |
| SYS-331 | 02177-03b#s1-4-importing-a-profile-from-an-sd-card | Import of an existing name: 'Overwrite existing profile? OK or CANCEL'; CANCEL returns to the importing window. | std | sourced | low |
| SYS-332 | 02177-03b#s1-4-importing-a-profile-from-an-sd-card | After a successful import ENT, CLR or a push of the FMS knob on 'OK' returns to the setup page, and the imported profile is the active one. | std | sourced | low |
| SYS-333 | 02177-03b#s1-4-exporting-a-profile-to-an-sd-card | Export softkey (slot 9), or MENU and 'Export Crew Profile': window 'Crew Profile Exporting' with 'Export' highlighted and the current profile chosen. | std | sourced | low |
| SYS-334 | 02177-03b#s1-4-importing-a-profile-from-an-sd-card | "DEFAULT PROFILE" is exported as "DEFAULT COPY". | std | sourced | low |
| SYS-335 | 02177-03b#s1-4-exporting-a-profile-to-an-sd-card | Export over an existing file asks 'Overwrite existing profile? OK or CANCEL'; CANCEL returns without exporting. | std | sourced | low |
| SYS-336 | 02177-03b#s1-4-date-time | Date and time (UTC) come from the GPS signals; the time stands in the lower right corner of the flight display. | std | sourced | low |
| SYS-337 | 02177-03b#s1-4-date-time | Time formats: local 12-hr, local 24-hr, UTC. | std | sourced | low |
| SYS-338 | 02177-03b#s1-4-configuring-the-system-time | Local time is UTC plus or minus an offset ±HH:MM; after a local format is chosen the 'Time Offset' field is highlighted. | std | sourced | low |
| SYS-339 | 02177-03b#s1-4-display-units | NAV Angle setting: Magnetic (default) or True; applies to heading, course, bearing, track, desired track and the wind direction of trip planning. | std | sourced | low |
| SYS-340 | 02177-03b#s1-4-display-units | Distance and speed units: Nautical is the default, Metric is printed; the footnote says not configurable. | std | sourced | low |
| SYS-341 | 02177-03b#s1-4-display-units | Altitude and vertical speed units: Feet is the default, Meters is printed; not configurable; the altimeter, vertical speed and VNV altitudes are excluded. | std | sourced | low |
| SYS-342 | 02177-03b#s1-4-display-units | Temperature unit: Celsius (default) or Fahrenheit; applies to the flight display's temperatures and trip planning, not to the engine indications. | std | sourced | low |
| SYS-343 | 02177-03b#s1-4-display-units | Never changed by the distance and speed unit: airspeed indicator, altitude, true airspeed on the flight display, wind vector, traffic map range, CDI scaling, fuel range. | std | sourced | low |
| SYS-344 | 02177-03b#s1-4-display-units | Fuel and fuel flow unit: Gallons, not configurable; the engine indications are excluded. | std | sourced | low |
| SYS-345 | 02177-03b#s1-4-display-units | Weight unit: Pounds (Kilograms printed), not configurable, no affected quantity. | std | sourced | low |
| SYS-346 | 02177-03b#tab-1-7 | Position format: HDDD°MM.MM' (default), HDDD°MM'SS.S", MGRS 1m, MGRS 10m. | std | sourced | low |
| SYS-347 | 02177-03b#s1-4-changing-a-display-unit-setting | Changing a unit: cursor on, large knob to the field, small knob to the unit, ENT; CLR cancels without change. | std | sourced | low |
| SYS-348 | 02177-03b#s1-4-flight-director | Flight director format: Single Cue, not changeable (white). | std | sourced | low |
| SYS-349 | 02177-03b#s1-4-page-navigation | Page Navigation, 'Change On 1st Click' Off: the first click of either FMS knob only shows the page group window. | std | sourced | low |
| SYS-350 | 02177-03b#s1-4-page-navigation | Page Navigation, 'Change On 1st Click' On: the first click shows the window and moves to the next group. | std | sourced | low |
| SYS-351 | 02177-03b#s1-4-page-navigation | Page Navigation, 'Timeout Seconds': the window stays two to ten seconds. | std | sourced | low |
| SYS-352 | 02177-03b#s1-4-audio-alerts | Audio box, Voice: male or female for the voice alerts. | std | sourced | low |
| SYS-353 | 02177-03b#s1-4-system-utilities | 'Aux - Utility' page: generic timer, flight timer, departure time, trip statistics, scheduler. | std | sourced | low |
| SYS-354 | 02177-03b#s1-4-timers | Generic timer: counts up or down from HH:MM:SS. | std | sourced | low |
| SYS-355 | 02177-03b#s1-4-timers | Generic timer counting down: at zero it goes on counting up from zero. | std | sourced | low |
| SYS-356 | 02177-03b#s1-4-timers | Generic timer reset during a countdown before zero: back to the initial value; reset while counting up: to zero. | std | sourced | low |
| SYS-357 | 02177-03b#s1-4-setting-the-generic-timer | Generic timer button: 'Start?', then 'Stop?', then 'Reset?', then 'Start?' with the digits reset; ENT on the highlighted button acts. | std | sourced | low |
| SYS-358 | 02177-03b#s1-4-timers | Flight timer: starts at Pwr-On or In-Air, chosen in the field beside it. | std | sourced | low |
| SYS-359 | 02177-03b#s1-4-resetting-the-flight-timer | Flight timer reset: MENU, 'Reset Flight Timer', ENT. | std | sourced | low |
| SYS-360 | 02177-03b#s1-4-setting-the-departure-timer-starting-criterion | Departure time: recorded at Pwr-On or In-Air, in the system time format. | std | sourced | low |
| SYS-361 | 02177-03b#s1-4-resetting-the-departure-time | Departure time reset: MENU, 'Reset Departure Time', ENT; it then shows the time of the reset. | std | sourced | low |
| SYS-362 | 02177-03b#s1-4-trip-statistics | Odometer and trip odometer count the distance since their last reset, independently of each other. | std | sourced | low |
| SYS-363 | 02177-03b#s1-4-resetting-trip-statistics-indications | MENU 'Reset Trip ODOM/AVG GS': resets trip odometer and average ground speed. | std | sourced | low |
| SYS-364 | 02177-03b#s1-4-resetting-trip-statistics-indications | MENU 'Reset Odometer': resets the odometer only. | std | sourced | low |
| SYS-365 | 02177-03b#s1-4-resetting-trip-statistics-indications | MENU 'Reset Maximum Speed': resets the maximum ground speed only. | std | sourced | low |
| SYS-366 | 02177-03b#s1-4-resetting-trip-statistics-indications | MENU 'Reset All': sets both timers, that of the flight and that of the departure, the odometers and the ground speeds back. | std | sourced | low |
| SYS-367 | 02177-03b#s1-4-entering-a-scheduler-message | Scheduler: four entries visible, each with Message, Type, Time, Remaining. | std | sourced | low |
| SYS-368 | 02177-03b#s1-4-entering-a-scheduler-message | Scheduler type 'Event': message at a date (DD-MMM-YY) and time (HH:MM). | std | sourced | low |
| SYS-369 | 02177-03b#s1-4-entering-a-scheduler-message | Scheduler type 'One-time' (default): message when the timer HHH:MM:SS reaches zero. | std | sourced | low |
| SYS-370 | 02177-03b#s1-4-scheduler | Scheduler type 'Periodic': message each time the timer reaches zero; the timer then restarts from its original value. | std | sourced | low |
| SYS-371 | 02177-03b#s1-4-scheduler | Power cycle: scheduler messages are kept until deleted, their countdown starts again. | std | sourced | low |
| SYS-372 | 02177-03b#s1-4-scheduler | A due scheduler message makes the Alerts softkey a flashing 'Message'; pressing it opens the window ("SCHEDULER 1 - text") and acknowledges; pressing Alerts again closes the window and deletes the message. | std | sourced | low |
| SYS-373 | 02177-03b#s1-4-deleting-a-scheduler-message | Deleting an entry: CLR on the message field clears the text, CLR again restores it, ENT confirms the deletion. | std | sourced | low |
| SYS-374 | 02177-03b#s1-5-g1000-nxi-display-backlighting | MENU on the flight display opens the 'PFD Setup Menu' with 'Auto' highlighted next to 'PFD Display'. | std | sourced | high |
| SYS-375 | 02177-03b#s1-5-g1000-nxi-display-backlighting | PFD Setup Menu rows: PFD Display and MFD Display, each Auto or Manual with a brightness in percent to two decimals; the small knob turns the row name to PFD Key or MFD Key for the key lighting. | std | sourced | high |
| SYS-376 | 02177-03b#s1-5-g1000-nxi-display-backlighting | Manual: after ENT the brightness value is highlighted and set with the FMS knob, ENT confirms. | std | sourced | high |
| SYS-377 | 02177-03b#s1-5-g1000-nxi-display-backlighting | Auto: the brightness follows the dimmer bus control of the display. | std | sourced | high |
| SYS-378 | 02177-03b#s1-5-g1000-nxi-display-backlighting | CLR or MENU removes the PFD Setup Menu. | std | sourced | high |
| SYS-379 | 02177-03b#s1-5-standby-adi-display-backlighting | Standby instrument: brightness by its own photocell and dimmer bus; a brightness offset is set in its menu under Backlight with the arrow buttons or the inner knob and saved with Back. | std | sourced | high |
| SYS-380 | 02177-03a#s2-1-gi-275 | Standby instrument, attitude: blue sky, brown ground, white horizon line as part of the pitch scale; pitch marks every 2.5° up to 20° and every 5° beyond. | std | sourced | high |
| SYS-381 | 02177-03a#s2-1-gi-275 | Standby instrument, roll: the pointer is fixed; inverted white triangle at zero, major marks at 30° and 60°, minor ones at 10° and 20°, inverted hollow triangles at 45°; slip and skid by the trapezoid under the pointer. | std | sourced | high |
| SYS-382 | 02177-03a#fig-2-6 | Standby instrument, two small aircraft symbols on the roll scale, left and right, mark the bank of a standard rate turn at the present true airspeed (figure 2-6). | std | sourced | high |
| SYS-383 | 02177-03a#s2-1-airspeed-indicator-gi-275 | Standby instrument, airspeed tape: major marks every 10 kt, minor ones every 5 kt, from 20 kt; figures only at multiples of 20 kt (02177-03a#fig-2-5, 02177-03a#fig-2-10, 02246-01t#fig-attitude-indicator-rotorcraft; the text, 02246-01t#s2-1-airspeed-indicator, says every 10 kt); the speed stands in a black pointer that turns red at the never-exceed speed. | std | sourced | high |
| SYS-384 | 02177-03a#s2-1-airspeed-indicator-gi-275 | Standby instrument, colour strip on the airspeed tape: flap range, normal range, caution range, never-exceed speed, and a red range at the low end. | std | sourced | high |
| SYS-385 | 02177-03a#s2-1-airspeed-indicator-gi-275 | Standby instrument, airspeed trend: a magenta line to the speed expected in 6 seconds, along the right side of the colour strip and curved like it (02177-03a#fig-2-10). | std | sourced | high |
| SYS-386 | 02177-03a#s2-1-vspeed-references | Standby instrument, speed bugs (glide, Vx, Vy and others by configuration) at their places on the tape; 'All On', 'All Off' or one by one under Options > Airspeeds. | std | sourced | high |
| SYS-387 | 02177-03a#s2-1-adjusting-vspeed-values-on-the-standby-adi | Standby instrument, speed bugs are changed with the knobs or the keypad under ADI Options > Airspeeds; changes are saved at once and go back to the defaults when the unit starts again; 'Restore Defaults' does it at once. | std | sourced | high |
| SYS-388 | 02177-03a#s2-1-altimeter-gi-275 | Standby instrument, altitude tape: major marks every 100 ft, minor ones every 50 ft; figures only at multiples of 200 ft (same figures as SYS-383); the altitude stands in the black pointer. | std | sourced | high |
| SYS-389 | 02177-03a#s2-1-altimeter-gi-275 | Standby instrument, selected altitude of its own, never synchronized with the integrated system: shown above the tape, with a bug that stops at the end of the tape when out of range. | std | sourced | high |
| SYS-390 | 02177-03a#s2-1-changing-the-selected-altitude | Standby instrument, touching the selected altitude and turning the inner knob changes it by 100 ft; touching and holding it takes the present altitude. | std | sourced | high |
| SYS-391 | 02177-03a#s2-1-changing-the-baro-units | Standby instrument, unit of the barometric setting: System > Units, touching 'BARO' goes round inHg, hPa, mb. | std | sourced | high |
| SYS-392 | 02177-03a#s2-1-horizontal-situation-indicator-hsi-gi-275 | Standby instrument, heading at the bottom: letters at the cardinal points, figures every 30°, major marks every 10°, minor ones every 5°; without heading the track by GPS stands instead. | std | sourced | high |
| SYS-393 | 02177-03a#s2-1-synchronizing-the-selected-heading-to-the-current-heading | Standby instrument, selected heading of its own, never synchronized with the integrated system: touch the heading field under the airspeed tape and turn the inner knob; touching and holding the field, or on the HSI page the HDG button, takes the present heading (02246-01t#s2-1-synchronizing-the-selected-heading-to-the-current-heading: the attitude page has the field only). | std | sourced | high |
| SYS-394 | 02177-03a#s2-2-adi-misc-fields | Standby instrument, 'Misc. Field' under ADI Options: true airspeed 'TAS', ground speed 'GS', one air temperature (ISA, OAT or TAT) and wind in a chosen format, each with a switch of its own. | std | sourced | high |
| SYS-395 | 02177-03a#s2-5-adahrs-sources | Standby instrument, when its attitude or air data source is lost, crosses over the instruments, miscompare or no-compare flags; a reversionary sensor in use is named beside the field concerned or at the top. | std | sourced | high |
| SYS-396 | 02177-03a#s2-5-manually-switching-ahrs-or-adc-sensors | Standby instrument, the source is never changed by itself: menu > ADI Options or Options > Sensors > AHRS or ADC > the source. | std | sourced | high |
| SYS-397 | 02177-03a#fig-2-56, 02177-03a#tab-2-5 | Standby instrument, comparator flags 'ALT', 'IAS', 'ATTITUDE': black on yellow when the sensors disagree; black on white when at least one sensor gives no data (figure 2-56, table 2-5; the thin frame is only on the sign printed in the table, not on the screen). The white one goes when its system message has been viewed (02246-01t#s2-3-comparator-annunciations) | std | sourced | high |
| SYS-398 | 02177-03a#fig-2-56 | Standby instrument, places of the flags: 'IAS' above the airspeed pointer, 'ALT' above the altitude pointer, 'ATTITUDE' under the aircraft symbol (figure 2-56). | std | sourced | high |
| SYS-399 | 02177-03a#s2-5-backup-battery | Standby instrument, power lost on the ground: 'External power lost. Shutting down in x' counts down, with 'Stay On' and 'Pwr Off'; after 'Stay On' it is switched off by hand only. | std | sourced | high |
| SYS-400 | 02177-03a#s2-5-backup-battery | Standby instrument, power lost in flight: 'External power lost.', and it goes on working from its battery. | std | sourced | high |
| SYS-401 | 02177-03a#fig-2-57 | Standby instrument, battery page, System > Battery: remaining charge in %, time to full while it charges, minimum backup time, and temperature, voltage and current (figure 2-57). In the figure 97.0 %, 'Fully Charged', 'Minimum Backup Time 75 Minutes', '41.4C, 3.439V, 0.00A' | std | sourced | high |
| SYS-402 | 02177-03a#tab-2-6 | Standby instrument, battery sign, on the attitude page at the upper left, with the menu open at the lower right (02246-01t#fig-battery-power-off-menu): on battery green with 60 minutes or more, yellow between 60 and 15, red under 15; charging with a flash in it; a fault yellow with a cross (table 2-6). | std | sourced | high |
| SYS-403 | 02177-03a#fig-2-58 | Standby instrument, menu 'System' in the order 'Power Off', 'Units', 'Info', 'External LRUs' (figure 2-58). | std | sourced | high |
| SYS-404 | 02177-03a#s2-5-turning-off-the-standby-adi-when-the-backup-battery-is | Standby instrument, switched off under System > Power; switched on again by touching the inner knob (02177-03a#s2-5-turning-on-the-adi-when-the-backup-battery-is-installed). From the battery alone the knob is held 5 to 9 seconds (02246-01t#s1-4-restarting-the-gi-275-running-solely-on-backup-power-no) | std | sourced | high |
| SYS-405 | 02765-04r3#s2-9 | Loss of the communication with the multi-function display puts the flight display into the reversionary mode by itself, also when the other display works. | std | sourced | high |
| SYS-406 | 02765-04r3#s2-9 | The DISPLAY BACKUP button ends the reversionary mode after a delay of 5 seconds; pressed again within it, the 5 seconds start anew. Going into the mode has no delay. | std | sourced | high |
| SYS-407 | 00352-00n#s5-2, 00907-00b#s8-2 | Both integrated avionics units lost: the NAV and COM boxes, the transponder box and the engine indications have red X's, GPS integrity is lost; attitude, heading and air data stay valid. (Generation before; the wiring of the engine unit is the same.) | std | derived | high |
| SYS-408 | 00352-00n#s5-4, 00907-00b#s8-4 | The flight display and the second integrated avionics unit lost together: the remaining display has red X's over all NAV and COM boxes and the engine indications; attitude, heading, air data and outside temperature stay valid. (Generation before.) | std | sourced | high |
| SYS-409 | 00352-00n#s5-2 | One integrated avionics unit lost: only its NAV and COM boxes have a red X and its NAV deviation goes; transponder, engine, attitude, air data and GPS deviation stay. (Generation before.) | std | sourced | high |
| SYS-410 | 02765-04r3#s4-6 | The flight display, the attitude and air data unit, the first integrated avionics unit and the engine unit have two power inputs each; the loss of one changes nothing on the displays. | std | sourced | high |
| SYS-411 | 02765-04r3#s5-1-2 | Without a valid outside air temperature the true airspeed is not available either; the wind goes with it (inference). | std | derived | high |
| SYS-412 | 02246-01t#fig-failure-annunciators-example | Standby instrument: the red X's carry white words 'ATTITUDE FAIL', 'AIRSPD FAIL', 'ALT FAIL', 'HDG FAIL'; the vertical speed has a yellow X. | std | sourced | high |
| SYS-413 | 02177-03b#fig-6-74, 02177-03b#fig-6-64 | Multi-function display, Map Opt level and Inset level: Back in slot 12 returns to the level before. | std | sourced | low |
| SYS-414 | 02177-02a#fig-8-10 | CHRT Opt level: Back in slot 11 returns to the Charts level. | std | sourced | low |
| SYS-415 | 02177-03b#tab-1-4, 02177-02a#fig-8-10 | CHRT Opt level: ROT CCW in slot 1, ROT CW in slot 2. The table has them before All, which is in slot 3; the figure is cut off left of it. | std | derived | low |
| SYS-416 | 02177-03b#tab-1-4, 02177-03b#s5-3-airport-information | Charts level: WX in slot 9, NOTAM in slot 10, as on 'WPT - Airport Information'. Beside the navigation map both places are blank (02177-03b#fig-1-12). | std | derived | low |
| SYS-417 | 00352-00n#fig-2-34 | Engine level: Engine in slot 1, Lean in slot 2, System in slot 3, Back in slot 11; System level: Engine in slot 1, Lean in slot 2, System in slot 3, RST Fuel in slot 7, GAL REM in slot 8, Back in slot 11 to that of Engine. The key of the level shown is highlighted. The figure is of the generation before; nothing newer shows these levels of this aircraft. | std | derived | low |
| SYS-418 | 02177-03b#tab-3-1 | Lean level: Engine in slot 1, Lean in slot 2, System in slot 3, CYL SLCT in slot 7, Assist in slot 8, Back in slot 11, built like that of System (our choice). No original shows this level. | std | assumed | low |
| SYS-419 | 02177-03b#tab-1-4 | GAL REM level: -10 GAL in slot 1, -1 GAL in slot 2, +1 GAL in slot 3, +10 GAL in slot 4, 35 GAL in slot 5, 53 GAL in slot 6, Back in slot 11; on the types 182 and 206 64 GAL in slot 5, 87 GAL in slot 6: the order of the table (our choice). No original shows this level. | std | assumed | low |
| SYS-420 | 02177-03b#tab-1-3 | CAS level: CAS Up in slot 1, CAS Down in slot 2: the order of the table (our choice). No original shows this level. | std | assumed | low |
| SYS-421 | 02177-03b#tab-1-3 | Layout level: Map Off in slot 1, Inset Map in slot 2, HSI Map in slot 3, Inset Trfc in slot 4, HSI Trfc in slot 5: the order of the table (our choice). No original shows this level. | std | assumed | low |
| SYS-422 | 02177-03b#tab-1-3 | PFD Opt level: SVT in slot 1, Wind in slot 2, DME in slot 3, Bearing 1 in slot 4, Bearing 2 in slot 5, ALT Units in slot 6, STD Baro in slot 7: the order of the table (our choice). No original shows this level. | std | assumed | low |
| SYS-423 | 02177-03b#tab-1-3 | ALT Units level: Meters in slot 1, IN in slot 2, HPA in slot 3: the order of the table (our choice). No original shows this level. | std | assumed | low |
| SYS-424 | 02177-03b#fig-1-12, 02177-03b#s1-4-enabling-disabling-split-screen-mode | Charts level: Charts in slot 11, its bar green, ends the split screen; Checklist in slot 12 opens the checklists. | std | sourced | low |
| SYS-431 | 02177-03b#fig-3-18, 02177-03b#fig-1-6 | Top level of the flight display in reversion: Engine in slot 1, CAS in slot 2, Map/HSI in slot 3; the key TFC Map is not there; the others are those of normal operation. | std | sourced | low |
| SYS-432 | 02177-03b#s3-2, 02177-03b#s1-4-pfd-softkeys | In reversion the levels Engine, Lean, System and GAL REM are those of the multi-function display, with Alerts as in all levels of the flight display. | std | derived | low |
| SYS-433 | 02177-03b#s1-4-softkey-function, 02177-03b#tab-1-3, 02177-03b#tab-1-4, 02177-03b#fig-1-7, 02177-03b#fig-1-8, 02177-03b#fig-1-12, 02177-03b#fig-1-14, 02177-03b#fig-2-32, 02177-03b#fig-2-34, 02177-03b#fig-4-21, 02177-03b#fig-5-80, 02177-03b#fig-6-58, 02177-03b#fig-6-64, 02177-03b#fig-6-66, 02177-03b#fig-6-74, 02177-03b#fig-8-1, 02177-02a#fig-8-10 | These softkeys have the annunciator bar of SYS-149. Flight display: Top level TFC Map, OBS; Map/HSI level Traffic, WX LGND, NEXRAD, PRECIP, METAR; Layout level Map Off, Inset Map, HSI Map, Inset Trfc, HSI Trfc; Lightning level LTNG Off, Datalink, STRMSCP; PFD Opt level DME; SVT level Pathways, Terrain, HDG LBL, APT Sign, Wire; Wind level Off, Option 1, Option 2, Option 3; ALT Units level Meters, IN, HPA; XPDR level Standby, On, ALT, VFR. Both displays: Lean level Assist. Navigation map page: Top level Charts; Map Opt level Traffic, STRMSCP, NEXRAD, PRECIP, XM LTNG, DL LTNG, METAR; Inset level Off, VSD; Charts level Info, DP, STAR, APR, WX, Charts; CHRT Opt level All, Header, Plan, Profile, Minimums, Full SCN. Trip planning page: Top level Auto, Manual, FPL, WPTs. Setup pages: Top level Setup 1, Setup 2. GPS status page: Top level GPS1, GPS2, RAIM, SBAS. System status page: Top level LRU, ARFRM, MFD1 DB, PFD1 DB, ANN Test. Active flight plan page: Top level Charts; View level Wide, Narrow, Leg-Leg, CUM. Traffic map page: Top level Operate, Standby. Terrain-SVS page: Top level Inhibit. | std | derived | low |
| SYS-434 | 02177-03b#s1-4-navigating-the-page-menu-window | While a page menu is open MENU does nothing more. The window of the page groups closes when the menu opens, and the menu closes when CLR is held for the navigation map. | std | assumed | low |
| SYS-435 | 02177-03b#fig-5-7, 02177-03b#fig-4-6 | The page menu stands at the right edge of the multi-function display below the title, as high as its options need. Under them stands 'Press the FMS CRSR knob to return to base page', and not under 'No Options'. | std | assumed | low |
| SYS-436 | 02177-03b#fig-1-18 | Two boxes of the 'Aux - Utility' page: 'Timers' with 'Generic', 'Flight' and 'Departure Time'; 'Trip Statistics' with 'Odometer', 'Trip Odometer', 'Trip Average GS' and 'Maximum GS'. Way in NM and speed in KT with one decimal, the departure in hours and minutes with 'UTC'. | std | sourced | low |
| SYS-437 | 02177-03b#s1-4-trip-statistics | While the ground speed is not known, the odometers, the average and the maximum stand still. The average is that of all the time in which it is known, standing among it. | std | assumed | low |
| SYS-438 | 02177-03b#s1-4-timers | Pwr-On is the moment at which a display gets power after both had none. The timers of the flight and the departure begin anew then, and the statistics of the trip go on. | std | assumed | low |
| SYS-439 | 02177-03b#s1-4-timers | In-Air: the timer of the flight counts only in flight, and each lift-off records a new departure. While neither is known the departure shows dashes. | std | assumed | low |
| SYS-440 | 02177-03b#s1-4-setting-the-generic-timer | On this page the cursor begins at the direction of the generic timer. The small knob chooses, ENT confirms, and what was not confirmed is lost with CLR, with the next field, or when the cursor goes. In a time the large knob goes from figure to figure. | std | assumed | low |
| SYS-441 | 02177-03b#fig-1-18 | 'Aux - Utility' page, 'Scheduler' box: right of the other boxes; four messages one below the other, a rule under each; a message has at most 20 characters, dashes where none is entered, those of the first free message in cyan; type 'One Time' at first; time and remaining '___:__:__' until one is set. | std | sourced | medium |
| SYS-442 | 02177-03b#s1-4-entering-a-scheduler-message | Entering a scheduler message: capital letters, figures and blanks; an entry of a day goes by day, month and year, that of a time by hour and minute, both in universal time; a timer begins to run when message and time are both entered, and an event whose time has passed comes at once. A day that no calendar has is not taken. | std | assumed | low |
| SYS-443 | 02177-03b#fig-1-18 | Top level of every page of the multi-function display, slot 12 Checklist: subdued without a checklist. 'Aux - Utility' has nothing in slots 3 to 11 before it. | std | sourced | low |
| SYS-444 | 02177-03b#s3 | Top level of every page of the multi-function display, slot 1 Engine: opens the engine keys as on the navigation map page. | std | assumed | medium |
| SYS-445 | 02177-03b#fig-1-18, 02177-03b#s8-8 | A third box of the 'Aux - Utility' page below 'Trip Statistics': 'Flight Data Logger' with 'Status', at the right 'Logging Data' while data is written to the card and 'No Card' without one. | std | derived | low |
| SYS-446 | 02177-03b#s1-4-system-settings, 02177-03b#s1-4-crew-profiles | What the crew sets on `Aux - System Setup 1` counts for both displays, whichever of them has power, and outlives the loss of both, but for BARO QFE (PFD-278). Whoever runs the deck can keep it for the next start. When something of it cannot be read then, or is a number that the page does not take, message ANN-109 comes and all is as on a new display. | std | assumed | low |
| SYS-447 | 02177-03b#s1-4-configuring-the-system-time | The offset of the local time goes to 14 hours to both sides. A number that cannot be stays in its field with the cursor on it until it is corrected or taken back. | std | assumed | low |
| SYS-448 | 02177-03b#s1-4-display-units, 02177-03b#s2-1-changing-the-navigation-angle-true-magnetic-setting | With the navigation angle True every direction that is shown on either display is turned, and what the crew has selected stays where it is on the earth. The wind is turned like the rest, and so is the course that a message names. Radials stay those of the station. | std | assumed | medium |
| SYS-449 | 02177-03b#s1-4-display-units, 02177-03b#s2-1-changing-the-navigation-angle-true-magnetic-setting | Where the variation is not known, the navigation angle True leaves the directions over the ground and shows the heading, and what is selected by it, as lost; Magnetic leaves these and shows those as lost. | std | assumed | medium |
| SYS-450 | 02177-03b#s1-3-reversionary-mode, 02765-04r3#s2-9 | A display counts as failed when it has less than 9 V, or when it says itself that its screen is dark; one of which nothing is known works. The flight display no longer hears the other one when a fault says that nothing is heard of that. What the crew wants by the DISPLAY BACKUP button counts also while one display is dark, and is forgotten when neither works. In the step in which the mode of a display begins or ends its softkeys and what works a window or a page do nothing; the knobs that both displays have and the radios do. | std | assumed | high |
| SYS-451 | 02177-03b#s1-3-reversionary-mode | When the reversionary mode of the flight display begins or ends, the level of the softkeys, the window and the entry that are open there stay; only the levels of the engine strip close with it. | std | assumed | medium |
| SYS-452 | 02177-03b#s1-3-reversionary-mode, 02177-03b#s3-2 | In reversion the multi-function display shows the flight instruments in place of its pages. It begins with the first level of the softkeys and without a window, whatever is open on the page. When the mode ends the page is there again with its window, cursor and entry; what closes by itself after a time does so meanwhile. What was begun there on the instruments goes with them: a transponder code that has not taken effect by then is not asked for. | std | assumed | medium |
| SYS-453 | 02177-03b#s1-3-system-power-on, 02177-03b#tab-1-1 | The words of the alignment stand while the attitude reference works and has no attitude yet: 'AHRS ALIGN: Remain Stationary' while the aircraft is known to stand on its wheels, 'AHRS ALIGN: Keep Wings Level' otherwise. The attitude has the red X instead when the reference has failed, reports that it has broken, or is not heard. 'CALIBRATE AHRS/MAG' stands as long as a fault of the calibration or of the settings of the reference, of its magnetometer or of the configuration module is reported; not during an alignment, and not over the red X. | std | assumed | high |
| SYS-454 | 02177-03b#fig-1-7, 02177-03b#s1-3-system-status | On the 'Aux - System Status' page this aircraft has the units of SYS-102 without those for options, of the audio panel and of the servos, and behind them 'GTX1', 'MFD1', 'NAV1', 'NAV2' and 'PFD1'; all of them stand by the alphabet of the names that this deck gives them, and each stands there from the first, whether it was heard or not. The green check mark says that the unit is heard, that it does not report a failure of its hardware, that no message calls it inoperative, and that none of these values has failed: pitch, bank and side force; airspeed, altitude and vertical speed; latitude and longitude; whether the transponder is on, and its code; the two frequencies of a radio. For the unit that hears the sensors of the engine it says that those for the speed, the pressure and the temperature of the oil and the fuel flow have not all failed at once; for an integrated avionics unit, that no message calls it inoperative and that one of its two radios has the check mark; for the receiver of the glideslope, that the navigation radio of its number has it and the receiver has not failed; for the magnetometer, that it has not failed and the unit for the attitude, which speaks for it, reports nothing of the kind. A display is this deck itself: it has the check mark as long as nothing tells that its hardware has failed. | std | assumed | medium |
| SYS-455 | 02177-03b#fig-1-7, 02177-03b#s1-3-system-status, 02177-03b#s8-12-viewing-database-information, 02177-03b#s8-13-datalink-troubleshooting | On the 'Aux - System Status' page a push of the FMS knob puts the cursor on the first unit or takes it away; each softkey puts it on the first line of its box; either ring goes from line to line, ENT to the next one, and the list goes with it. The page begins anew each time that it is opened, without a cursor and with the databases of the multi-function display. Without a database the lines of 'Navigation - INTERNAL' have dashes, as has whatever is not told. A database that fails while it tells of itself counts as none. While the day is not known no date is amber. | std | assumed | low |
| SYS-460 | 02177-03b#s1-5-g1000-nxi-display-backlighting | The large FMS knob moves the highlight of the 'PFD Setup Menu' between the names and the choices of its two lines and not beyond them. The small knob sets 'Manual' to the right and 'Auto' to the left. ENT on 'Manual' goes to the intensity and ENT there goes back; elsewhere ENT does nothing. | std | assumed | high |
| SYS-461 | 02177-03b#s1-5-g1000-nxi-display-backlighting | 'Manual' begins with the intensity that the display has at that moment, and what the knob sets counts at once. The small knob changes it by one percent a click, the large one by ten. It stays between 5.00% and 100.00%. | std | assumed | high |
| SYS-462 | 02177-03b#s1-5-g1000-nxi-display-backlighting | The intensity is a share of the most light that the display gives, in linear light: with 50.00% it gives half as much. | std | assumed | high |
| SYS-463 | 02177-03b#s1-5-g1000-nxi-display-backlighting | With 'Auto' a display whose dimmer nobody tells of has 100.00%. | std | assumed | high |
| SYS-464 | 02177-03b#s1-5-g1000-nxi-display-backlighting, 02177-03b#fig-1-20 | The MENU key opens the 'PFD Setup Menu' only while no window stands in the lower right corner; it opens the menu of that otherwise, if it has one. A window that is opened takes the place of the menu, and an unusual attitude takes it away. | std | assumed | high |
| SYS-465 | 02177-03b#s1-5-g1000-nxi-display-backlighting | What is set of the light stays when a display loses its power and with a new flight. When the program begins anew it is 'Auto'. | std | assumed | high |
| SYS-466 | 02177-03b#s1-4-crew-profiles, 02177-03b#s1-4-selecting-an-active-profile | What the crew sets on the setup pages is set for the active profile, 'DEFAULT PROFILE' as well as one of its own. When another one becomes active, the light of the displays, the keeping of new waypoints and the heights above a field stay as they are. | std | assumed | low |
| SYS-467 | 02177-03b#s1-4-creating-a-profile, 02177-03b#s1-4-crew-profile-import-export-messages | A name that is empty, begins with a blank, belongs to another profile or is that of the factory defaults in the list is not taken in the windows 'Create Profile' and 'Rename Profile': they say 'Profile name invalid. Enter a different profile name.', with the cursor on the name, until the knob is turned. | std | assumed | low |
| SYS-468 | 02177-03b#s1-4-deleting-a-profile, 02177-03b#s1-4-selecting-an-active-profile | When the active profile is deleted, 'DEFAULT PROFILE' is active with its settings. | std | assumed | low |
| SYS-469 | 02177-03b#s1-4-creating-a-profile, 02177-03b#s1-4-renaming-a-profile, 02177-03b#s1-4-deleting-a-profile | The windows for a profile: the large knob goes through the lines, or through the letters of a name that is being entered, the small knob chooses a letter or a profile, and ENT confirms and goes on. Something else than 'DEFAULT PROFILE' is there to be renamed and deleted, the active one first, and a new name begins with the one that there is. The settings of a new display are called 'FACTORY DEFAULTS'. CLR takes back what is not confirmed, and without that it closes the window, as does a push of the knob. | std | assumed | low |
| SYS-470 | 02177-03b#s1-4-crew-profiles | The profiles of the crew outlive the power of the displays and a new flight, together with what is set, and the program where the host keeps files for it. When those that were kept make no sense (one without a name, two of one name, more than there is room for), message ANN-109 comes and there is only 'DEFAULT PROFILE' with the settings of a new display. | std | assumed | low |
| SYS-471 | 02177-03b#s1-4-crew-profiles, 02177-03b#fig-1-14 | On both setup pages the cursor comes to the active profile and goes on to 'Create', 'Delete' and 'Rename', of which it leaves out those that are subdued: 'Create' with 25 profiles, and the other two without any. The list has 'DEFAULT PROFILE' first and then those of the crew in the order in which they were made. | std | assumed | low |
| SYS-472 | 02177-03b#s1-3-satellite-signal-status, 02177-03b#fig-1-8 | 'EPU' in nautical miles and 'HFOM' in feet both tell the accuracy over the ground that the receiver gives: the radius within which the place is with 95 %. What the receiver does not tell has lines, as 'VFOM' has where no accuracy of the height is told. | std | assumed | low |
| SYS-473 | 02177-03b#s1-3-sbas-selection-sbas-softkey-selected | The corrections are those of the service of the region: WAAS west of 45° W, EGNOS from there to 45° E, GAGAN from there to 107.5° E, MSAS beyond. While that one is turned off, the place counts as one without corrections, no satellite has the mark of them, and one that sends corrections is not in use. A satellite that sends corrections and is heard counts for the state of the service also while there is no place. | std | assumed | low |
| SYS-474 | 02177-03b#s1-3-gps-satellite-signal-strengths, 02177-03b#fig-1-8 | The bars stand by the numbers of the satellites and closer together when there are more than 15; the page has room for 24, and says '+' and a number for those that are left out. The frame is as high as 60 dB-Hz. | std | assumed | low |
| SYS-475 | 02177-03b#s1-3-gps-receiver-operation, 02177-03b#s1-3-sbas-selection-sbas-softkey-selected | A push of the knob puts the cursor on the first service and takes it away; the large knob moves it, and the small one does nothing. It goes with the page, while the chosen receiver stays as long as the display has power, and the services as long as the deck has. The menu has 'GPS1' and 'GPS2', of which the one that is shown is subdued. | std | assumed | low |
| SYS-476 | 02177-03b#s1-3-receiver-autonomous-integrity-monitoring-raim-prediction | The prediction asks for seven times, 5 min apart, from 15 min before the arrival to 15 min after it. RAIM is available when the receiver vouches at each of them for a place that is at most 0.3 nm off over the ground, the limit of an approach. Where corrections are in use, the bound is that of the corrected place, also when the crew has turned that service off. When the ways of the satellites cannot be told for one of them, there is no result. | std | assumed | high |
| SYS-477 | 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint | The box begins with the present position, and with the time and the date at which it is first opened, in the form of time that the crew has chosen. What the crew has entered stays as long as the display has power, and so does the choice between the two boxes, of which 'SBAS Selection' is the first. Another waypoint, time or date, the present position chosen anew, moving more than 1 NM from where the present position was predicted, or moving a chosen user waypoint takes the result away; deleting a chosen user waypoint clears the field. Changing the time format while the date is unknown converts the entered time alone. While the waypoint, the time or the date lacks, ENT on 'Compute RAIM?' puts the cursor there. The RAIM softkey is subdued where nothing tells the ways of the satellites. | std | assumed | low |
| SYS-478 | 02177-03b#s1-5-g1000-nxi-display-backlighting | With 'Auto' a display has as much of its light as the dimmer of the avionics is turned up, but not less than 5.00%. A dimmer that is turned up less than 10.00% is turned off, and the display has all of its light then, as by day. | std | assumed | high |
| SYS-479 | 02177-03b#s1-4-page-navigation, 02177-03b#s4-2-changing-com-frequency-channel-spacing | With 'Change On 1st Click' On the first click of the large FMS knob goes to the next group and that of the small one to the next page of the group. The settings in the box 'Page Navigation' count as soon as the small knob turns. A frequency between the channels of 25 kHz stays until the crew tunes the radio. | std | assumed | low |
| PFD-001 | 02177-03b#s2 | Items on the flight display: airspeed with ground speed and true airspeed, awareness ranges and speed bugs; attitude with slip/skid; altimeter with trend, setting, selected altitude; vertical deviation, glideslope, glidepath; vertical speed; VNV indications; outside air temperature with its difference from the standard temperature; flight ID; compass card with turn rate, bearing pointers, source, deviation bar, map, DME window (optional); DME tuning window (optional); transponder box; references window; wind. | std | sourced | high |
| PFD-002 | 02177-03b#fig-2-1 | Default flight display: places as in Figure 2-1 (see Figures, geometry list): navigation status box top centre, transponder box, timer and time at the lower right, temperature at the lower left. | std | sourced | high |
| PFD-003 | 02177-03b#fig-2-2 | Additional items as in Figure 2-2: wind box left of the compass card, inset map lower left, bearing windows at both sides below the card, minimum altitude box lower left of the altimeter, VNV target altitude box above the vertical speed scale. | std | sourced | high |
| PFD-004 | 02177-03b#s2-1-attitude-indicator | Blue sky, brown ground and a white horizon line, which belongs to the pitch scale. | std | sourced | high |
| PFD-005 | 02177-03b#s2-1-attitude-indicator, 02177-03b#fig-2-3 | Major pitch marks with figures at both ends every 10°, up to 90°. Below the horizon the figures have no sign (Figure 2-3). | std | sourced | high |
| PFD-006 | 02177-03b#s2-1-attitude-indicator | Pitch marks every 5° from 25° below the horizon to 45° above it. | std | sourced | high |
| PFD-007 | 02177-03b#s2-1-attitude-indicator, 02177-03b#fig-2-3 | Pitch marks every 2.5° between 20° below and 20° above the horizon, shorter than those every 5° (Figure 2-3). | std | sourced | high |
| PFD-008 | 02177-03b#s2-1-attitude-indicator | With synthetic vision on, the pitch scale spans no more than 10° upwards and 7.5° downwards (field from the centre; 14.3 px per degree instead of 6.9). | std | sourced | high |
| PFD-009 | 02177-03b#s2-1-attitude-indicator | Roll scale: inverted white triangle at zero; major marks at 30° and 60°, minor marks at 10°, 20° and 45°, both sides. | std | sourced | high |
| PFD-010 | 02177-03b#fig-2-4 | The roll scale turns with the horizon together with its zero triangle; the white pointer stays at the top centre and shows the bank on the scale (Figure 2-4). | std | sourced | high |
| PFD-011 | 02177-03b#s2-1-attitude-indicator | Slip/skid bar: white bar directly under the pointer; it moves sideways away from the pointer in uncoordinated flight, inside the turn slip, outside the turn skid. | std | sourced | high |
| PFD-012 | 02177-03b#s2-1-attitude-indicator | With stability protection enabled, further marks appear on the roll scale. | std | sourced | high |
| PFD-013 | 02177-03b#s2-1-airspeed-indicator | Airspeed tape with rolling figures: labels and major ticks every 10 kt, minor ticks every 5 kt. | std | sourced | high |
| PFD-014 | 02177-03b#s2-1-airspeed-indicator | Indication starts at 20 kt; 60 kt of tape are visible. | std | sourced | high |
| PFD-015 | 02177-03b#s2-1-airspeed-indicator | Pointer black with white figures; from VNE on red. | std | sourced | high |
| PFD-016 | 02177-03b#s2-1-airspeed-indicator | True airspeed in knots in the right one of the two boxes under the tape ("TAS 131KT"); the left one is PFD-228. | std | sourced | high |
| PFD-017 | 02177-03b#s2-1-airspeed-indicator | Colour strip: solid red low speed range, white flap range, green normal range, amber caution range, red/white barber pole above VNE. | std | sourced | high |
| PFD-018 | 02177-03b#s2-1-airspeed-indicator | Trend vector: vertical magenta line at the right of the colour strip from the pointer tip to the airspeed expected in six seconds. | std | sourced | high |
| PFD-019 | 02177-03b#s2-1-airspeed-indicator | Trend vector crossing VNE turns the airspeed figures amber. | std | sourced | high |
| PFD-020 | 02177-03b#s2-1-airspeed-indicator | No trend vector at constant speed or when data for it is missing. | std | sourced | high |
| PFD-021 | 02177-03b#s2-1-airspeed-indicator | Speed bugs: black flags with cyan letters at the right side of the tape. | std | sourced | high |
| PFD-022 | 02177-03b#s2-1-airspeed-indicator | Below 20 kt the enabled bugs and their values are listed at the bottom of the tape, highest first. | std | sourced | high |
| PFD-023 | 02177-03b#s2-1-airspeed-indicator | Speed bug GLIDE: letter G. | std | sourced | high |
| PFD-024 | 02177-03b#s2-1-airspeed-indicator | Speed bug VR: letter R. | std | sourced | high |
| PFD-025 | 02177-03b#s2-1-airspeed-indicator | Speed bug VX: letter X. | std | sourced | high |
| PFD-026 | 02177-03b#s2-1-airspeed-indicator | Speed bug VY: letter Y. | std | sourced | high |
| PFD-027 | 02177-03b#s2-1-enabling-disabling-or-modifying-individual-vspeed-reference | References window: large knob to the speed value, small knob changes it by 1 kt; a value other than the default has an asterisk beside it. | std | sourced | high |
| PFD-028 | 02177-03b#s2-1-enabling-disabling-or-modifying-individual-vspeed-reference | References window: ENT or the large knob goes to the On/Off field; small knob clockwise On, counter-clockwise Off. | std | sourced | high |
| PFD-029 | 02177-03b#s2-1-airspeed-indicator | CLR or the TMR/REF softkey takes the references window away. | std | sourced | high |
| PFD-030 | 02177-03b#s2-1-enabling-disabling-vspeed-reference-bugs-as-a-group-or | MENU in the references window offers 'All References On', 'All References Off', 'Restore Defaults'. | std | sourced | high |
| PFD-031 | 02177-03b#s2-1-altimeter | Altimeter in feet or meters. | std | sourced | high |
| PFD-032 | 02177-03b#s2-1-altimeter | Altimeter in feet: 600 ft visible, labels and major ticks every 100 ft, minor ticks every 20 ft. | std | sourced | high |
| PFD-033 | 02177-03b#s2-1-altimeter | Altimeter in meters: 180 m visible, labels and major ticks every 50 m, minor ticks every 10 m. | std | sourced | high |
| PFD-034 | 02177-03b#s2-1-altimeter | The altimeter names its unit, 'FEET' or 'METERS', close to its lower end. | std | sourced | high |
| PFD-035 | 02177-03b#s2-1-altimeter | Selected altitude in a box above the altimeter with a bug symbol; a bug at that altitude on the tape, held at the upper or lower edge when outside the range shown. | std | sourced | high |
| PFD-036 | 02177-03b#s2-1-setting-the-selected-altitude | No selected altitude: dashes in the box (Figure 2-33). | std | sourced | high |
| PFD-037 | 02177-03b#s2-1-altimeter | Altitude trend vector: magenta line at the left of the tape to the altitude expected in six seconds; absent at constant altitude or without data. | std | sourced | high |
| PFD-038 | 02177-03b#s2-1-setting-the-selected-altitude | Selected altitude steps: large knob 1000 ft, small knob 100 ft. | std | sourced | high |
| PFD-039 | 02177-03b#s2-1-setting-the-selected-altitude | Selected altitude steps in metric mode: large knob 500 m, small knob 50 m. | std | sourced | high |
| PFD-040 | 02177-03b#s2-1-setting-the-selected-altitude | With a minimum altitude set, that value too can be reached by turning the ALT knob (between the hundreds). | std | sourced | high |
| PFD-041 | 02177-03b#s2-1-setting-the-selected-altitude | Complementary unit overlay: indicated and selected altitude also in the other unit in small boxes ("1524M"), the scale unchanged. | std | sourced | high |
| PFD-042 | 02177-03b#s2-1-enabling-complementary-altitude-units-overlays | Overlay on and off: PFD Opt, ALT Units, Meters. The procedure also names a Feet softkey; the list of the softkeys has none (02177-03b#tab-1-3), and none is shown. | std | sourced | high |
| PFD-043 | 02177-03b#s2-1-altimeter | Altimeter setting under the altimeter in in Hg ("29.92IN") or hPa ("987HPA"), chosen independently of the altitude unit. | std | sourced | high |
| PFD-044 | 02177-03b#s2-1-selecting-standard-barometric-pressure-29-92-in-hg | STD Baro softkey: setting 29.92 in Hg shown as "STD BARO"; the softkeys return to the top level by themselves. | std | sourced | high |
| PFD-045 | 02177-03b#s2-1-enabling-complementary-altitude-units-overlays | A change of the setting shifts the VNV descent path at once (a step in the vertical deviation). | std | sourced | high |
| PFD-046 | 02177-03b#s2-1-enabling-complementary-altitude-units-overlays | A change of the setting in altitude hold makes the airplane climb or descend slowly back to the original indicated altitude. | std | sourced | high |
| PFD-047 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE mode: the altimeter reads zero at the reference point and height above it elsewhere. | std | sourced | high |
| PFD-048 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE armed: 'BARO QFE' On while the setting is STD BARO. QFE active: as soon as the setting leaves STD BARO (or On chosen with another setting). | std | sourced | high |
| PFD-049 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE off: setting changed to STD BARO; then the desired setting can be entered. | std | sourced | high |
| PFD-050 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE active with the origin as reference: QFE altitude constraints for the destination and for arrival or approach waypoints are refused. | std | sourced | high |
| PFD-051 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE active: entering a constraint in MSL or AGL for a departure or enroute waypoint shows a message that it is converted to a QFE value relative to the origin. | std | sourced | high |
| PFD-052 | 02177-03b#s2-1-baro-qfe-altimeter-setting | References 'FMS ORIG' and 'FMS DEST' do not follow later flight plan changes. | std | sourced | high |
| PFD-053 | 02177-03b#s2-1-setting-baro-qfe-while-on-the-ground | 'BARO QFE' box, field REF: 'Manual' (field elevation entered in ELEV), 'FMS ORIG' or 'FMS DEST' (elevation taken from the flight plan and shown); then the On/Off field is highlighted by itself. | std | sourced | high |
| PFD-054 | 02177-03b#s2-1-setting-baro-qfe-while-in-flight | QFE in flight: set STD BARO, choose 'Manual' or 'FMS DEST', On (armed); it becomes active when the setting changes. | std | sourced | high |
| PFD-055 | 02177-03b#s2-1-vertical-speed-indicator-vsi, 02177-03b#fig-2-8 | Vertical speed: fixed scale, labels at 1000 and 2000 fpm, in the other unit at 5 and 10 mps, minor ticks every 500 fpm (2.5 mps), linear. Each label has a long tick; in fpm it reads 1 or 2, below zero too without a sign; zero has no mark (Figure 2-8). | std | sourced | high |
| PFD-056 | 02177-03b#s2-1-vertical-speed-indicator-vsi | The pointer holds figures only while the aircraft climbs or descends faster than 100 fpm (0.5 mps). | std | sourced | high |
| PFD-057 | 02177-03b#s2-1-vertical-speed-indicator-vsi | When the rate passes 2000 fpm (10 mps), the pointer goes no farther than the end of the scale and has the rate written in it. | std | sourced | high |
| PFD-058 | 02177-03b#s2-1-vertical-speed-indicator-vsi | Required vertical speed: magenta chevron on the vertical speed scale, shown once "TOD within 1 minute" has been given. | std | sourced | high |
| PFD-059 | 02177-03b#s2-1-vertical-deviation | Vertical deviation: scale left of the altimeter with a magenta 'V' at the top and a magenta chevron; appears together with "TOD within 1 minute"; removed when the deviation is invalid. | std | sourced | high |
| PFD-060 | 02177-03b#s2-1-vertical-deviation | Glideslope: scale left of the altimeter with a green 'G' and a green diamond. It is there while the active NAV frequency is that of an ILS and selected course and heading lie no more than 107° apart. | std | sourced | high |
| PFD-061 | 02177-03b#s2-1-vertical-deviation | Localizer without glideslope: the diamond gives way to "NO GS". | std | sourced | high |
| PFD-062 | 02177-03b#s2-1-vertical-deviation | The glidepath scale is only available on approaches with vertical guidance while augmentation or barometric guidance is available. | std | sourced | high |
| PFD-063 | 02177-03b#s2-1-vertical-deviation | Glidepath: scale with magenta 'G' and magenta diamond for LNAV+V, L/VNAV, LPV and LP+V, shown as soon as the FAF is the active waypoint and GPS is the source. | std | sourced | high |
| PFD-064 | 02177-03b#s2-1-vertical-deviation | Glidepath full scale (two dots) is angular, with an upper limit of ±492 feet (150 meters). | std | sourced | high |
| PFD-065 | 02177-03b#s2-1-vertical-deviation | Glidepath full scale lower limit ±148 feet (45 meters) for LNAV/VNAV, LNAV+V, LP+V. | std | sourced | high |
| PFD-066 | 02177-03b#s2-1-vertical-deviation | Glidepath full scale lower limit ±49 feet (15 meters) for LPV. | std | sourced | high |
| PFD-067 | 02177-03b#s2-1-vertical-deviation | Approach downgraded past the FAF: the diamond gives way to "NO GP". | std | sourced | high |
| PFD-068 | 02177-03b#fig-2-12 | Preview glidepath: white 'G' and hollow white diamond (Figure 2-12) before the glidepath is the active guidance. | std | sourced | high |
| PFD-069 | 02177-03b#s2-1-vertical-deviation | LNAV/VNAV approach between FAF and MAP: white vertical limit lines outside a window of ±75 feet about the glidepath; their length changes on the way, the window stays ±75 feet. | std | sourced | high |
| PFD-070 | 02177-03b#s2-1-vertical-deviation | Glidepath pointer in the excess area: pointer and limit lines amber. | std | sourced | high |
| PFD-071 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath is used on an LNAV/VNAV approach when augmentation fails or is unavailable before the FAF. | std | sourced | high |
| PFD-072 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath is used outside the augmentation coverage. | std | sourced | high |
| PFD-073 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath is used when augmentation is disabled on the 'Aux - GPS Status' page. | std | sourced | high |
| PFD-074 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath is used when the procedure does not support augmentation guidance. | std | sourced | high |
| PFD-075 | 02177-03b#s2-1-vertical-deviation | The barometric glidepath is temperature-compensated automatically on the final segment; minimums and loaded altitudes are not (entered by hand). | std | sourced | high |
| PFD-076 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath pointer: magenta pentagon; "NO GP" in its place after a downgrade past the FAF. | std | sourced | high |
| PFD-077 | 02177-03b#s2-1-vertical-deviation | Barometric glidepath: letter 'V' instead of 'G' at the top of the scale. | std | sourced | high |
| PFD-078 | 02177-03b#s2-1-vertical-navigation-vnv-indications | With an active VNV plan the target altitude box, the required vertical speed chevron and the deviation scale appear together with the message "TOD within 1 minute" and the voice "Vertical track". | std | sourced | high |
| PFD-079 | 02177-03b#tab-2-2 | More than 1 min before the next TOD because of a plan change: required vertical speed, deviation and target altitude removed. | std | sourced | high |
| PFD-080 | 02177-03b#s2-1-vertical-navigation-vnv-indications | VNV cancelled ('Cncl VNV' softkey on the multi-function display): required vertical speed, deviation and target altitude removed. | std | sourced | high |
| PFD-081 | 02177-03b#tab-2-2 | Distance to the active waypoint cannot be computed (unsupported leg type): required vertical speed, deviation and target altitude removed. | std | sourced | high |
| PFD-082 | 02177-03b#s2-1-vertical-navigation-vnv-indications | Airplane more than 250 feet below the active VNV target altitude: required vertical speed, deviation and target altitude removed. | std | sourced | high |
| PFD-083 | 02177-03b#s2-1-vertical-navigation-vnv-indications | Crosstrack or track angle error beyond the limit: required vertical speed, deviation and target altitude removed. Limits: 10 NM crosstrack (02327-03h#navigation-advisories, 01004-03p#tab-16-1), 90° track angle error (02537-01b#tab-2-2, 02537-02a#tab-2-2); this guide prints none | std | sourced | high |
| PFD-084 | 02177-03b#s2-1-vertical-navigation-vnv-indications | Constrained waypoint not reachable within the largest allowed path angle and vertical speed: required vertical speed and deviation removed, target altitude kept. | std | sourced | high |
| PFD-085 | 02177-03b#s2-1-horizontal-situation-indicator-hsi, 02177-03b#fig-2-1, 02177-03b#fig-2-16 | Compass card turns with the heading up; cardinal letters, figures every 30°, long ticks every 10°, short ticks every 5°. The figures are in tens, 3 for 30° (Figure 2-1). | std | sourced | high |
| PFD-086 | 02177-03b#s2-1-horizontal-situation-indicator-hsi | Two forms: 360° card and 210° map card. The map card and the inset map cannot be shown at the same time. | std | sourced | high |
| PFD-087 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Map card on: Map/HSI, Layout, HSI Map; off: Map Off; two presses of Back return to the top level. | std | sourced | high |
| PFD-088 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Course pointer: single line arrow for GPS, VOR1 and LOC1, double line arrow for VOR2 and LOC2. | std | sourced | high |
| PFD-089 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | To/from indicator turns with the course pointer and is shown while the active station is received. | std | sourced | high |
| PFD-090 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Map card: course pointer, combined to/from and deviation indicator on a separate lateral scale above the heading box; past the station the indicator points to the tail. | std | sourced | high |
| PFD-091 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Map card deviation symbol: arrowhead for GPS, VOR and OBS, diamond for LOC. | std | sourced | high |
| PFD-092 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Heading in figures above the card ("236°"). | std | sourced | high |
| PFD-093 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Current track: magenta diamond on the card. | std | sourced | high |
| PFD-094 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Selected heading: cyan bug on the card and cyan figures in the HDG box at the upper left. | std | sourced | high |
| PFD-095 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Upper right box: DTK in magenta with GPS as source and OBS off. | std | sourced | high |
| PFD-096 | 02177-03b#fig-4-1, 02177-03b#s2-1-course-deviation-indicator-cdi | Upper right box: CRS in green, the colour of the source, with VOR or LOC. | std | derived | high |
| PFD-097 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd, 02177-03b#fig-2-18 | Upper right box: CRS in magenta with GPS and OBS on (so in the text; Figure 2-18 has it in cyan beside a magenta pointer). | std | sourced | high |
| PFD-098 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | The boxes HDG (upper left) and DTK or CRS (upper right) are shown all the time (Figures 2-1 and 2-2). | std | sourced | high |
| PFD-099 | 02177-03b#s2-1-adjusting-the-selected-course | With an approach loaded that is referenced to true north, an alert asks at the right moment for the navigation angle to be changed to True. | std | sourced | high |
| PFD-100 | 02177-03b#s2-1-changing-the-navigation-angle-true-magnetic-setting | Navigation angle True: headings and courses carry the letter T after the degree sign ("180°T"). | std | sourced | high |
| PFD-101 | 02177-03b#s2-1-turn-rate-indicator, 02177-03b#fig-2-20 | Turn rate marks left and right of the lubber line: half standard (9°) and standard rate (18°). | std | sourced | high |
| PFD-102 | 02177-03b#s2-1-turn-rate-indicator | Turn rate trend: magenta arc whose end is the heading expected in six seconds. | std | sourced | high |
| PFD-103 | 02177-03b#s2-1-turn-rate-indicator | Turn rate greater than 4 deg/sec: the arc ends in an arrowhead and no longer predicts anything. | std | sourced | high |
| PFD-104 | 02177-03b#s2-1-bearing-pointers-and-information-windows | Two bearing pointers, cyan: bearing 1 single line, bearing 2 double line. | std | sourced | high |
| PFD-105 | 02177-03b#s2-1-bearing-pointers-and-information-windows | A white ring separates the bearing pointers from the deviation bar; no ring on the map card. | std | sourced | high |
| PFD-106 | 02177-03b#s2-1-bearing-pointers-and-information-windows | A bearing pointer never covers the deviation bar. | std | sourced | high |
| PFD-107 | 02177-03b#s2-1-bearing-pointers-and-information-windows | A bearing window is shown with each pointer: source (NAV, GPS, ADF), pointer icon, identifier (NAV, GPS), GPS distance, frequency (NAV). | std | sourced | high |
| PFD-108 | 02177-03b#s2-1-bearing-pointers-and-information-windows | NAV tuned to an ILS frequency: source and pointer are removed. | std | sourced | high |
| PFD-109 | 02177-03b#s2-1-bearing-pointers-and-information-windows | NAV source: once the station can be received, its identifier takes the place of the frequency. | std | sourced | high |
| PFD-110 | 02177-03b#s2-1-bearing-pointers-and-information-windows | GPS source: the active waypoint's identifier instead of a frequency. | std | sourced | high |
| PFD-111 | 02177-03b#s2-1-bearing-pointers-and-information-windows | No VOR received, or GPS without an active waypoint: pointer removed, dashes in the window. | std | sourced | high |
| PFD-112 | 02177-03b#s2-1-selecting-bearing-display-and-changing-sources | Bearing source order at each press: NAV1, NAV2, GPS, ADF (optional), off. | std | sourced | high |
| PFD-116 | 02177-03b#s2-1-course-deviation-indicator-cdi | Deviation bar moves along the lateral scale (two dots each side); not shown when the deviation is invalid. | std | sourced | high |
| PFD-117 | 02177-03b#s2-1-course-deviation-indicator-cdi | Source colour: magenta for GPS, green for VOR and LOC. | std | sourced | high |
| PFD-118 | 02177-03b#s2-1-course-deviation-indicator-cdi | GPS deviation beyond two dots: the crosstrack error (XTK) is shown under the aircraft symbol. | std | sourced | high |
| PFD-119 | 02177-03b#s2-1-course-deviation-indicator-cdi | VOR and LOC: angular deviation as in a mechanical indicator. | std | sourced | high |
| PFD-120 | 02177-03b#s2-1-changing-navigation-sources | CDI softkey order: GPS, VOR1 or LOC1, VOR2 or LOC2, GPS. | std | sourced | high |
| PFD-121 | 02177-03b#s2-1-changing-navigation-sources | CDI softkey to NAV1 puts the cyan tuning box on the NAV1 standby frequency, to NAV2 on the NAV2 standby frequency. | std | sourced | high |
| PFD-122 | 02177-03b#s2-1-changing-navigation-sources | Automatic change from GPS to LOC needs all of: the active plan has a localizer or ILS approach loaded; the leg to the FAF is active, with less than 15 nm to go and the airplane getting closer; the localizer frequency that is tuned is a valid one; by GPS the airplane is off course by less than 1.2 times full scale. | std | sourced | high |
| PFD-123 | 02177-03b#s2-1-changing-navigation-sources | After the automatic change GPS steering goes on until LOC capture, up to the FAF for an ILS, or until GPS becomes invalid. | std | sourced | high |
| PFD-124 | 02177-03b#s2-1-changing-navigation-sources | Activating vectors-to-final also changes the source to LOC, without GPS steering afterwards. | std | sourced | high |
| PFD-125 | 02177-03b#s2-1-gps-cdi-scaling | Flight phase text beside the aircraft symbol in magenta, amber under cautionary conditions. | std | sourced | high |
| PFD-126 | 02177-03b#s2-1-gps-cdi-scaling | Heading leg active: 'HDG LEG' in magenta under the aircraft symbol. | std | sourced | high |
| PFD-127 | 02177-03b#s2-1-gps-cdi-scaling | GPS CDI, 'Format Allowed': 2.0 nm, 1.0 nm, 0.3 nm or Auto (default); 'System CDI' shows the current scale. | std | sourced | high |
| PFD-128 | 02177-03b#s2-1-gps-cdi-scaling | A chosen scale smaller than the automatic one in the enroute and terminal phases is used, and its value stands in place of the phase text. | std | sourced | high |
| PFD-129 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | The scale choice is cancelled by a push of the FMS knob or CLR. | std | sourced | high |
| PFD-130 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Automatic scale: the departure scale, 0.3 nm, begins with the activation of a departure procedure. | std | sourced | high |
| PFD-131 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Departure to terminal (1.0 nm): next leg not aligned with the runway. | std | sourced | high |
| PFD-132 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Departure to terminal: the next leg has a type other than CA, CD, CF, CI, CR, DF, FA, FC, FD, FM, IF or TF. | std | sourced | high |
| PFD-133 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Departure to terminal: after any departure leg other than CA or FA. | std | sourced | high |
| PFD-134 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | 30 nm away from the departure airport the enroute phase begins; along the next 1.0 nm the scale widens to 2.0 nm. | std | sourced | high |
| PFD-135 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | While a departure procedure is active, its phase ends only at its last waypoint (when that lies beyond 30 nm), with the leg after it, or with a direct-to. | std | sourced | high |
| PFD-136 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Oceanic: nearest airport more than 200 nm away after the departure, approach not begun. | std | sourced | high |
| PFD-137 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | From 31 nm before the destination on, the scale, 2.0 nm until then, narrows to 1.0 nm along 1.0 nm of flight. | std | sourced | high |
| PFD-138 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | First arrival waypoint farther than 31 nm from the destination: the terminal phase begins there, the same change over 1.0 nm. | std | sourced | high |
| PFD-139 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Approach scaling begins within 2.0 nm of the FAF, automatically when the approach is activated or vectors-to-final chosen. | std | sourced | high |
| PFD-140 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Condition for approach scaling with the FAF active: ground track and bearing to the FAF within 45° of the final course. | std | sourced | high |
| PFD-141 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | Condition for approach scaling with a missed approach waypoint active: active leg and preceding missed approach legs aligned with the final course, turn initiation point not passed. | std | sourced | high |
| PFD-142 | 02177-03b#tab-2-3 | Phase text DPRT, full scale 0.3 nm. | std | sourced | high |
| PFD-143 | 02177-03b#tab-2-3 | Phase text TERM, full scale 1.0 nm. | std | sourced | high |
| PFD-144 | 02177-03b#tab-2-3 | Phase text ENR, full scale 2.0 nm. | std | sourced | high |
| PFD-145 | 02177-03b#tab-2-3 | Phase text OCN, full scale 4.0 nm, as in the table; the text of the guide (02177-03b#s2-1-changing-the-selected-gps-cdi-setting) and its Figure 2-26 have 2.0 nm. | std | derived | high |
| PFD-146 | 02177-03b#tab-2-3 | Phase text LNAV: 1.0 nm at first, narrowing to 350 feet. | std | sourced | high |
| PFD-147 | 02177-03b#tab-2-3 | Phase text LNAV+V: 1.0 nm at first, narrowing to 350 feet. | std | sourced | high |
| PFD-148 | 02177-03b#tab-2-3 | Phase text VISUAL: 1.0 nm at first, narrowing to 350 feet. | std | sourced | high |
| PFD-149 | 02177-03b#tab-2-3 | Phase text L/VNAV: 1.0 nm at first, narrowing to a course width, after that 0.3 nm. | std | sourced | high |
| PFD-150 | 02177-03b#tab-2-3 | Phase text LPV: 1.0 nm at first, narrowing to a course width, after that 0.3 nm. | std | sourced | high |
| PFD-151 | 02177-03b#tab-2-3 | Phase text LP+V: 1.0 nm at first, narrowing to a course width, after that 0.3 nm. | std | sourced | high |
| PFD-152 | 02177-03b#tab-2-3 | Phase text LP: 1.0 nm at first, narrowing to a course width, after that 0.3 nm. | std | sourced | high |
| PFD-153 | 02177-03b#tab-2-3 | Phase text MAPR, full scale 0.3 nm. | std | sourced | high |
| PFD-154 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | LNAV, LNAV+V and visual approaches: from the FAF on full scale is 0.3 nm or an angle that the system sets, whichever is less, and narrows to 350 ft at the threshold. | std | sourced | high |
| PFD-155 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | LNAV/VNAV, LPV, LP+V and LP approaches: angle from the course width of the database. | std | sourced | high |
| PFD-156 | 02177-03b#s2-1-gps-cdi-scaling | Missed approach activated: 0.3 nm; back to terminal when the next leg is not aligned with the final path, not one of the listed leg types, or after any missed approach leg other than CA or FA. | std | sourced | high |
| PFD-157 | 02177-03b#s2-1-obs-mode | OBS softkey: OBS mode on with GPS as source; sequencing stops, the active waypoint stays the reference even after passing it. | std | sourced | high |
| PFD-158 | 02177-03b#s2-1-obs-mode | OBS mode: 'OBS' in magenta at the lower right of the aircraft symbol, softkey annunciator green, 'obs 331°' and the arrow to the waypoint in the navigation status box. | std | sourced | high |
| PFD-159 | 02177-03b#s2-1-obs-mode | OBS mode: an extended course line through the active waypoint on the map; the CRS knob turns it, a push sets it to the bearing to the waypoint. | std | sourced | high |
| PFD-160 | 02177-03b#s2-1-obs-mode | OBS mode uses the magnetic variation at the active waypoint, so the bar may move when the mode changes. | std | sourced | high |
| PFD-161 | 02177-03b#s2-1-obs-mode | OBS off: sequencing resumes along the course set in OBS mode; the map keeps the changed line. | std | sourced | high |
| PFD-162 | 02177-03b#s2-1-obs-mode | VNV is inhibited while sequencing is suspended. | std | sourced | high |
| PFD-163 | 02177-03b#s2-1-enabling-disabling-obs-mode-while-navigating-a-gps-flight | At the missed approach point the sequencing of waypoints stops: 'SUSP' comes up right of the aircraft symbol and lower than it, and the OBS softkey reads SUSP with green annunciator. | std | sourced | high |
| PFD-164 | 02177-03b#s2-1-enabling-disabling-obs-mode-while-navigating-a-gps-flight | SUSP softkey: ends the suspension, sequencing goes on, the softkey reads OBS again. | std | sourced | high |
| PFD-165 | 02177-03b#s2-2-using-the-generic-timer | Timer in the references window: time field HH:MM:SS, then Up/Dn, then 'Start?', 'Stop?', 'Reset?' with ENT; counting down it goes on upward after zero. | std | sourced | medium |
| PFD-166 | 02177-03b#s2-2-using-the-generic-timer | The timer window closes with CLR or TMR/REF; the running timer stays visible as "TMR 0:00:00" above the time (Figure 2-1). | std | sourced | medium |
| PFD-167 | 02177-03b#s2-2-temperature-display | Outside air temperature at the lower left in °C or °F according to the setup page; right of it PFD-229 | std | sourced | medium |
| PFD-168 | 02177-03b#s2-2-wind-data | Wind box at the upper left of the compass card, relative to the airplane, in knots. | std | sourced | medium |
| PFD-169 | 02177-03b#s2-2-displaying-wind-data | Wind Option 1: head or tail wind and crosswind arrows with figures. | std | sourced | medium |
| PFD-170 | 02177-03b#s2-2-displaying-wind-data | Wind Option 2: arrow and speed. | std | sourced | medium |
| PFD-171 | 02177-03b#s2-2-displaying-wind-data | Wind Option 3: arrow, direction and speed in figures. | std | sourced | medium |
| PFD-172 | 02177-03b#s2-2-wind-data | Wind chosen but invalid: "NO WIND DATA". | std | sourced | medium |
| PFD-173 | 02177-03b#s2-4-altitude-alerting | Each change of the selected altitude starts the altitude alerter anew. | std | sourced | medium |
| PFD-174 | 02177-03b#s2-4-altitude-alerting | When 1000 feet are left to the selected altitude, a tone sounds; the figures of the selected altitude turn black on cyan and flash for five seconds. | std | sourced | medium |
| PFD-175 | 02177-03b#s2-4-altitude-alerting | Within 200 feet: cyan on black, flashing for five seconds; no tone is named. | std | sourced | medium |
| PFD-176 | 02177-03b#s2-4-altitude-alerting | After the altitude was reached, more than ±200 feet away: an aural tone; amber on black, flashing for five seconds. | std | sourced | medium |
| PFD-177 | 02177-03b#s2-4-baro-transition-alerts | Barometric transition alert, altitude: the altimeter setting flashes when climbing through the transition altitude, from 200 feet below it. | std | sourced | medium |
| PFD-178 | 02177-03b#s2-4-baro-transition-alerts | Barometric transition alert, flight level: the altimeter setting flashes when descending through the transition level, from 200 feet above it. | std | sourced | medium |
| PFD-179 | 02177-03b#s2-4-baro-transition-alerts | The altimeter setting stops flashing once the pilot has changed it. | std | sourced | medium |
| PFD-180 | 02177-03b#s2-4-setting-the-baro-transition-alerts | Transition alerts are set on 'Aux - System Setup 1', 'BARO Transition Alert' box: Altitude On/Off and altitude, Level On/Off and flight level; ENT accepts, CLR returns to the previous value. | std | sourced | medium |
| PFD-181 | 02177-03b#s2-4-baro-qfe-indications | QFE annunciation left of the altimeter: green when active, white when armed (setting still STD BARO). | std | sourced | medium |
| PFD-182 | 02177-03b#s2-4-low-altitude-annunciation | LOW ALT: black on amber, beside the roll scale on its right; it flashes for some seconds and then stands as long as its cause lasts. | std | sourced | medium |
| PFD-183 | 02177-03b#s2-4-low-altitude-annunciation | LOW ALT condition: an augmented GPS approach with vertical guidance whose FAF is the active waypoint, and the airplane 164 feet or more under the altitude that is prescribed there. | std | sourced | medium |
| PFD-184 | 02177-03b#s2-4-low-altitude-annunciation | LOW ALT is not shown while the terrain system works and is not inhibited (its own alerts appear instead). | std | sourced | medium |
| PFD-185 | 02177-03b#s2-4-marker-beacon-annunciations | Marker annunciation left of the altimeter: outer 'O' in cyan. | std | sourced | medium |
| PFD-186 | 02177-03b#s2-4-marker-beacon-annunciations | Marker annunciation: middle 'M' in amber. | std | sourced | medium |
| PFD-187 | 02177-03b#s2-4-marker-beacon-annunciations | Marker annunciation: inner 'I' in white. | std | sourced | medium |
| PFD-188 | 02177-03b#s2-4-minimum-altitude-alerting, 02177-03b#fig-5-79 | Minimum altitude box at the lower left of the altimeter: 'BARO MIN', or 'COMP MIN' for one with TEMP COMP (so in the figure; the text calls that box 'TEMP COMP'), with the altitude; bug on the tape once in range. | std | sourced | medium |
| PFD-189 | 02177-03b#s2-4-minimum-altitude-alerting, 02177-03b#fig-5-79 | Minimums colours: cyan when set; the altitude of one with TEMP COMP magenta (so in the figure; the text has cyan for both). | std | sourced | medium |
| PFD-190 | 02177-03b#s2-4-minimum-altitude-alerting | Minimums colours: bug and text white within 100 feet of the setting. | std | sourced | medium |
| PFD-191 | 02177-03b#s2-4-minimum-altitude-alerting | Minimums colours: bug and text amber once the altitude is reached. | std | sourced | medium |
| PFD-192 | 02177-03b#s2-4-minimum-altitude-alerting | Voice "Minimums Minimums" when the altitude is reached. | std | sourced | medium |
| PFD-193 | 02177-03b#s2-4-minimum-altitude-alerting | There is no minimums alert on the ground, nor before the airplane has once been 150 feet higher than the setting. | std | sourced | medium |
| PFD-194 | 02177-03b#s2-4-minimum-altitude-alerting | Minimums are reset to Off at a power cycle and when another approach is activated. | std | sourced | medium |
| PFD-195 | 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug | References window, MINS field: 'Off' (default), 'BARO', 'TEMP COMP' with the small knob. | std | sourced | medium |
| PFD-196 | 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug | Minimums altitude: any value up to 16,000 feet, beginning with zero. | std | sourced | medium |
| PFD-197 | 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug | TEMP COMP: one more field, for the temperature at the destination, -59°C to 59°C. | std | sourced | medium |
| PFD-198 | 02177-03b#s2-5-abnormal-gps-conditions | GPS LOI at the right of the compass (black on amber): integrity insufficient for the flight phase. | std | sourced | high |
| PFD-199 | 02177-03b#tab-2-4 | GPS INTEG OK at the right of the compass (white): integrity restored; shown for 5 seconds. | std | sourced | high |
| PFD-200 | 02177-03b#tab-2-4 | DR in amber at the lower left of the aircraft symbol: dead reckoning, projected position used for navigation and leg sequencing. | std | sourced | high |
| PFD-201 | 02177-03b#s2-5-abnormal-gps-conditions, 02177-03b#s5-8-dead-reckoning | Dead reckoning with GPS as source: the deviation bar turns amber and is removed after 20 minutes (02177-03b#s5-8-dead-reckoning over 02177-03b#s2-5-abnormal-gps-conditions, as MAP-224). | std | sourced | high |
| PFD-202 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: current track indicator. | std | sourced | high |
| PFD-203 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: wind data. | std | sourced | high |
| PFD-204 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: ground speed. | std | sourced | high |
| PFD-205 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: distances in the bearing windows. | std | sourced | high |
| PFD-206 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: GPS bearing pointers. | std | sourced | high |
| PFD-207 | 02177-03b#s2-5-abnormal-gps-conditions | Dead reckoning, amber: desired track (DTK). | std | sourced | high |
| PFD-208 | 02177-03b#s2-5-unusual-attitudes | Red chevrons pointing to the horizon on the pitch scale from 50° above and from 30° below the horizon. | std | sourced | high |
| PFD-209 | 02177-03b#s2-5-unusual-attitudes | Decluttered view when pitch exceeds +30° or -20° or bank exceeds 65°. | std | sourced | high |
| PFD-210 | 02177-03b#s2-5-unusual-attitudes | Decluttered view keeps altimeter, airspeed, attitude, vertical speed and compass; bearing windows, alerts and annunciation windows may be shown. The window of the alerts is also one of those that close (PFD-227): it closes when the view begins and may be opened again (our reading; the guide does not print it). | std | assumed | high |
| PFD-211 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes, with the softkeys disabled: traffic annunciations. | std | sourced | high |
| PFD-212 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: autopilot annunciations. | std | sourced | high |
| PFD-213 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: inset map. | std | sourced | high |
| PFD-214 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: outside air temperature. | std | sourced | high |
| PFD-215 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: wind. | std | sourced | high |
| PFD-216 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: selected heading box. | std | sourced | high |
| PFD-217 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: selected course box. | std | sourced | high |
| PFD-218 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: transponder status box. | std | sourced | high |
| PFD-219 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: system time. | std | sourced | high |
| PFD-220 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: setup menu of the flight display. | std | sourced | high |
| PFD-221 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: minimum altitude alert box. | std | sourced | high |
| PFD-222 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: vertical deviation, glideslope and glidepath. | std | sourced | high |
| PFD-223 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: altimeter setting. | std | sourced | high |
| PFD-224 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: selected altitude. | std | sourced | high |
| PFD-225 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: VNV target altitude. | std | sourced | high |
| PFD-226 | 02177-03b#s2-5-unusual-attitudes | Decluttered view removes: true airspeed. | std | sourced | high |
| PFD-227 | 02177-03b#s2-5-unusual-attitudes, 02177-03b#fig-2-54 | Decluttered view closes the windows of the lower right corner: references, nearest airports, flight plan, alerts, procedures. Their softkeys are disabled, as the text says, except that of the alerts (our choice; Figure 2-54 shows TMR/REF, Nearest and Message lit). | std | assumed | high |
| PFD-228 | 02177-03a#s2 | Ground speed in knots in a box of its own ('GS 139KT') close at the left of the true airspeed box and as high as it, under the airspeed tape. Always shown. | std | sourced | high |
| PFD-229 | 02177-03a#s2 | Right of the outside air temperature its difference from the standard temperature with sign ('ISA +0°C'). Always shown. | std | sourced | high |
| PFD-230 | 02177-03a#s2 | Flight ID, always shown: a black box at the right edge under the COM frequency box, 'ID' in small letters and the identification in white ('ID NCC1731'). | std | sourced | high |
| PFD-231 | 02177-03b#s2-1-attitude-indicator | Side force not known, but pitch and bank are: no slip/skid bar; pointer, roll scale and the rest of the attitude stay. | std | assumed | high |
| PFD-232 | 02177-03b#fig-2-53 | Nose low without synthetic vision: a band of blue sky stays at the upper edge of the screen when the horizon would leave it, without the white line. | std | assumed | high |
| PFD-233 | 02177-03b#fig-2-53, 02177-03b#s2-5-svt-unusual-attitudes | Nose high without synthetic vision: a band of brown ground stays at the lower edge in the same way, as high as that of the sky. In a bank both turn with the horizon and stay in view at the edge on its side. | std | assumed | medium |
| PFD-234 | 02177-03b#s2-1-airspeed-indicator | Below 20 kt the tape stands at its beginning and the pointer holds three dashes. | std | assumed | medium |
| PFD-235 | 02177-03b#s2-1-vertical-speed-indicator-vsi, 02177-03b#fig-2-8 | The rate in the pointer of the vertical speed goes in steps of 50 fpm (0.1 mps), a descent with a minus sign, a climb without a sign. | std | assumed | medium |
| PFD-236 | 02177-03b#s1-3-system-annunciations | A value for which its counter or pointer has no room is treated as lost: red X over the tape or the scale. Airspeed above 999 kt, altitude above 99,980 ft or below -9,980 ft, vertical speed above 9,950 fpm (99.9 mps) either way. | std | assumed | high |
| PFD-237 | 02177-03b#tab-1-1 | No valid heading: the compass card keeps its ticks and has no letters and figures; no track, no turn rate trend and no lubber line. | std | assumed | high |
| PFD-238 | 02177-03b#fig-1-6, 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Navigation status box: without an active leg its left field is empty, and lines stand in the place of the figures of distance and bearing. The distance has one place behind the point below 100 nm and none from there on, up to 9,999. | std | assumed | medium |
| PFD-239 | 02177-03b#s2-1-enabling-disabling-the-hsi-map-on-the-pfd | Selected heading: whole degrees from 1 to 360, one for each click of the knob; it is 360 at first. While the heading is not known, a push of the knob changes nothing and the bug is not there. | std | assumed | medium |
| PFD-240 | 02177-03b#s2-1-setting-the-selected-altitude | Selected altitude: none at first. The first click is counted from the hundred next to the altitude shown, or from zero when that is not known. It goes from -1000 to 50000 ft. | std | assumed | medium |
| PFD-241 | 02177-03b#s2-4-altitude-alerting | Altitude alerter: the altitude counts as reached within the 200 feet; one that was left stays amber until the aircraft is back within them or another is selected. An approach that is broken off beyond 1000 feet ends without a call. What the aircraft is already near when the altitude is selected has its colour and does not flash. While the altitude is not known the alerter rests, and then starts anew. | std | assumed | high |
| PFD-242 | 02177-03b#s2-1-altimeter | The altitude trend vector is there from 50 fpm on, the smallest rate that the vertical speed has in figures. One that ends beyond the tape is held at its edge. | std | assumed | medium |
| PFD-243 | 02177-03b#fig-3-18, 02177-03b#s2-1-changing-navigation-sources | Navigation source: GPS at first. Each NAV radio has a selected course of its own in whole degrees from 1 to 360, one for each click of the knob, which is 360 at first. A push of the knob needs a VOR that is received on the active frequency and changes nothing with a localizer. With GPS and no flight plan the course is 360 and the phase text ENR, without a deviation bar and a to/from indicator. While the heading is not known the course pointer is not there; the name of the source and the box stay. | std | assumed | medium |
| PFD-244 | 02177-03b#s2-1-course-deviation-indicator-cdi, 02177-03b#fig-2-24, 02177-03b#s7-4-backcourse-mode-bc | VOR: the second dot is 10° beside the course, and the to/from indicator is not there within 1° of a right angle between course and radial. LOC has no to/from indicator, and the beam moves its bar whatever course is selected: with the opposite course selected it stands on the wrong side. The deviation bar stops beyond the second dot, half as far from it as the dots are apart. It stands at its stop while the receiver measures no further, and is not there when that has no side. | std | assumed | medium |
| PFD-245 | 02177-03b#s2-1-vertical-deviation, 02177-03b#fig-2-11 | Glideslope: its scale belongs to the NAV radio that is the source and is not there while the heading is not known. The diamond stops where the ground of the scale ends. It stands there while the receiver measures no further, and gives way to "NO GS" when that has no side. "NO GS" stands in two lines at the middle. | std | assumed | medium |
| PFD-246 | 02177-03b#fig-2-1, 02177-03b#fig-4-1 | A dark band lies above the softkeys from edge to edge, behind the compass; through the compass card the ground is seen and not the band. | std | sourced | medium |
| PFD-247 | 02177-03b#s2-1-bearing-pointers-and-information-windows, 02177-03b#fig-2-21 | Bearing pointers: none at first. The white ring is there with either window, once the heading is known. On the frequency of a localizer the window goes with the pointer. Dashes stand for the bearing without a station, and for the waypoint too with GPS. Without a heading the windows stay. | std | assumed | medium |
| PFD-248 | 02177-03b#fig-2-8, 02177-03b#s2-1-enabling-complementary-altitude-units-overlays | Boxes in the other unit: none at first. Without an altitude the tape is crossed out and has neither; that of the selected altitude needs one that is selected, and its letters stay cyan and do not flash. With a tape in meters they read FT. | std | assumed | medium |
| PFD-249 | 02177-03b#s2-5-unusual-attitudes, 02177-03b#fig-2-54 | Decluttered view: the bug of the selected heading, the course pointer and the name of the source stay, and the band at the foot goes, as in the figure. The keys Map/HSI, TFC Map, PFD Opt, XPDR, TMR/REF and Nearest are disabled, and an open level goes back to the first one. CDI, Ident and the alerts work. The ground speed stays. While neither pitch nor bank is known the view is not decluttered. | std | assumed | medium |
| PFD-250 | 02177-03b#s2-1-airspeed-indicator | The airspeed trend vector is there from 1 kt on. The acceleration behind it is smoothed over a second, and it is there after a second of airspeed. One that ends beyond the tape, or below 20 kt, is held at the edge or at 20 kt. Below 20 kt there is none. | std | assumed | medium |
| PFD-251 | 02177-03b#fig-2-5 | The ranges of the 172S: solid red from 20 to 40 kt, white from 40 to 85, green from 48 to 129, amber from 129 to 163, and the barber pole above. Where white and green lie beside each other the white is at the left. | std | assumed | medium |
| PFD-252 | 02177-03b#s2-1-airspeed-indicator | The stripes of the barber pole move with the tape. From VNE on the airspeed figures are white on the red pointer, also when the trend vector crosses VNE downwards. | std | assumed | medium |
| PFD-253 | 02177-03b#s2-1-airspeed-indicator, 02177-03b#fig-2-7 | The references window is in the lower right corner, where one window is open at a time. It lists GLIDE, VR, Vx and Vy with 'KT', and opens with the cursor on the first speed. What the cursor stands on is black on cyan. The cursor stops at the first and the last field, and a speed goes from 20 kt to VNE. | std | assumed | medium |
| PFD-254 | 02177-03b#s2-1-airspeed-indicator | Defaults of the speed bugs of the 172S: GLIDE 68 kt, VR 55, Vx 62, Vy 74, all on. They are there at first. | std | assumed | low |
| PFD-255 | 02177-03b#s2-1-airspeed-indicator | A speed bug out of the view of the tape is not shown, and without an airspeed there are neither bugs nor their list. The list has the bug of each speed beside its value in cyan. | std | assumed | medium |
| PFD-256 | 02177-03b#s2-5-unusual-attitudes | The usual view comes back when pitch and bank are 2° within the limits of PFD-209: below 28° up, 18° down and 63° of bank. | std | assumed | medium |
| PFD-257 | 02177-03b#s2-2-using-the-generic-timer, 02177-03b#fig-2-1 | The timer at the foot: at zero too, the hours with a second figure from ten on, and not at an unusual attitude, where the time goes. In the window CLR first takes back what is not confirmed. | std | assumed | medium |
| PFD-258 | 02177-03b#s2-1-enabling-disabling-vspeed-reference-bugs-as-a-group-or, 02177-03b#fig-2-7 | The menu of the references window stands in its place in the lower right corner. ENT does what is highlighted and goes back to the window; CLR and a push of the knob go back without a change, and MENU leaves an open menu as it is. 'Restore Defaults' sets the speeds and their switches and leaves the timer. | std | assumed | medium |
| PFD-259 | 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug, 02177-03b#fig-4-28, 02177-03b#fig-2-51 | The MINS line stands below the speeds of the references window; while it is off five lines stand in the place of its altitude. That begins with zero and goes by 10 feet a click; switched off and on it is kept. The 150 feet above it count from the time that the airplane left the ground, also those before the setting or the temperature was entered; an altitude lost for a while does not begin anew. At an altitude above it the colour goes back. | std | assumed | medium |
| PFD-260 | 02177-03b#s2-2-temperature-display, 02177-03b#fig-2-31 | The difference from the standard temperature stands in the next field at the foot and is written like the temperature, in whole degrees. Each of the two is crossed out by itself when it cannot be told, and both go at an unusual attitude. | std | assumed | medium |
| PFD-261 | 02177-03b#s1-4-date-time, 02177-03b#fig-2-1 | The time of day at the foot is universal time while nothing else was chosen. It goes on between the messages of the receiver, stands below an open window too, and has a line for each figure while no receiver tells it. | std | assumed | medium |
| PFD-262 | 02177-03b#s2-2-wind-data, 02177-03b#fig-2-32 | The wind is worked out from heading and true airspeed, and from track and ground speed; its direction is against the same north as the heading, from 1 to 360. At first there is no box. A part or a wind below half a knot is written as zero and has no arrow. With an airspeed of zero no wind is known. | std | assumed | medium |
| PFD-263 | 02177-03b#s4-4-entering-a-flight-id, 02177-03b#fig-4-28 | Flight ID: at first there is none, and seven lines stand in its place. An entry begins at the first letter of the present one; the small knob goes round through blank, A to Z and 0 to 9. What is not confirmed is lost when the window closes or its menu opens. The box of PFD-230 stays at an unusual attitude. | std | assumed | medium |
| PFD-264 | 02177-03b#s2-1-vertical-deviation, 02177-03b#s2-1-changing-navigation-sources | When the active frequency of a NAV radio fails or cannot be told, the navigation source keeps whether that radio was last tuned to a localizer, so LOC1 or LOC2 stays and the glideslope scale shows "NO GS" rather than disappearing. | std | assumed | medium |
| PFD-265 | 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug, 02177-03b#fig-2-51, 02177-03b#fig-5-77, 02177-03b#fig-5-78, 02177-03b#fig-5-79 | A minimum with TEMP COMP is raised for air that is colder at the destination than the standard atmosphere, and never lowered; box, bug and colours go by the raised altitude, and the bug has the colour of the box. The destination is that of the plan, or the last airport in it, with or without points behind it; an airport with which it begins is none where more follows. Its temperature is unknown at first, is entered from 0°C and counts for that airport alone; another one moves the altitude and leaves the alert ready. While airport, elevation or temperature is missing lines stand for the altitude, and nothing is told. | std | assumed | medium |
| PFD-266 | 02177-03b#fig-2-27, 02177-03b#fig-2-28, 02177-03b#tab-2-3 | The scale of an approach goes evenly from 1.0 nm at 2 nm before the FAF to that at the FAF. The angle of an approach without a course width in the database opens by 2° from 350 feet beside the threshold; that of the others begins 1,000 feet behind the far end of the published line and opens to 1.0 nm at most, and behind that end the scale is 0.3 nm. Where the database cannot tell the course width, the scale is that of an approach without one. An approach that has begun goes on while the leg to the FAF is active and the FAF is within 2 nm, also with another course that the crew selects to it, until the crew activates a leg anew. An approach that satellites do not guide has the phase and the scale near an airport. | std | assumed | high |
| PFD-267 | 02177-03b#tab-2-4, 02177-03b#fig-5-83 | In DR the sign beside the aircraft symbol is there whatever the navigation source is, and at an unusual attitude too. The crosstrack distance is amber like the deviation bar and goes with it; the figures of a course that the crew has selected keep their colour. | std | assumed | medium |
| PFD-268 | 02177-03b#s2-4-minimum-altitude-alerting, 02177-03b#s2-4-altitude-alerting | The voice says the minimum altitude once, and again only when the airplane comes down from 150 feet or more above it, or to another altitude that the crew has made of it below the airplane; with TEMP COMP at the altitude that the temperature makes of it, and at once when that lifts it to the airplane. While the crew turns the setting past the altitude of the airplane the voice says nothing. A minimum altitude that is switched on below the airplane is said when the airplane comes down to it the next time. The tones of the selected altitude sound at each passing of their mark, and again only when the airplane has been 50 feet back before; an altitude that was reached and left has none at 1000 feet on the way back. A deck whose simulation stands still, or neither of whose displays works, gives neither. | std | assumed | medium |
| PFD-269 | 02177-03b#s2-4-baro-transition-alerts, 02177-03b#s2-4-setting-the-baro-transition-alerts | The transition alerts are on at first, at 18,000 feet and FL180. Nothing flashes if the altimeter has the wanted kind of setting already. | std | assumed | medium |
| PFD-270 | 02177-03b#s2-4-baro-transition-alerts | A transition that is passed while the altitude is lost is found when that is back. The first altitude that is known is no passage. | std | assumed | medium |
| PFD-271 | 02177-03b#s2-4-baro-transition-alerts | While the altimeter setting flashes its figures go and come and its box stays. | std | assumed | low |
| PFD-272 | 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | The phase becomes OCN only where the database says for certain that no airport is within 200 nm. One that is missing, damaged or without that region says nothing, and the phase stays ENR. | std | assumed | high |
| PFD-273 | 02177-03b#s2-1-gps-cdi-scaling | Over the ocean a chosen scale counts as in the enroute phase. | std | assumed | high |
| PFD-274 | 02177-03b#s2-1-baro-qfe-altimeter-setting, 02177-03b#s2-4-minimum-altitude-alerting, 02177-03b#s2-4-altitude-alerting | While QFE is active the selected altitude and a minimum altitude are heights above the reference point like the altitude that is shown: they are compared with it, and none is converted when QFE goes on or off. What the altimeter shows comes from its setting alone; the elevation is not subtracted from it. | std | assumed | high |
| PFD-275 | 02177-03b#s2-1-baro-qfe-altimeter-setting, 02177-03b#s2-4-setting-the-baro-temp-comp-minimum-altitude-alert-and-bug | While QFE is active the cold air of a minimum with TEMP COMP is reckoned with by the altitude above the sea, which is the height plus the elevation of the reference. | std | assumed | high |
| PFD-276 | 02177-03b#s2-1-baro-qfe-altimeter-setting, 02177-03b#s5-5-qfe-constraints | While QFE is active an altitude at which a leg of the plan ends stays an altitude above the sea: it is compared with the altitude that is shown plus the elevation of the reference, with the flight display dark too. While QFE is armed or off it is compared with what is shown. Where that changes the elevation that is added, the new one counts once it has stood with one setting for 5 seconds, and until then the altitude goes by the setting and the elevation before: the crew turns the setting to the pressure of the field click by click, and only the last click makes a height above it of what is shown. A setting that would mean, with the elevation, a pressure at the sea outside 26.00 to 32.00 inches does not count however long it stands. | std | assumed | high |
| PFD-277 | 02177-03b#s2-1-baro-qfe-altimeter-setting, 02177-03b#s2-4-baro-transition-alerts | While QFE is active the transition altitude stays an altitude above the sea. The transition level goes by the standard pressure. Switching QFE on or off is no climb through either. | std | assumed | high |
| PFD-278 | 02177-03b#s2-1-baro-qfe-altimeter-setting | QFE belongs to the altimeter setting and stays as long as that. Switching it off, or a reference without an elevation, leaves the setting as it is. Both are gone when both displays have lost their power. A new flight and the defaults of the page leave both. | std | assumed | high |
| PFD-279 | 02177-03b#s2-1-setting-baro-qfe-while-on-the-ground | Without an elevation QFE cannot be switched on, and it goes off when the reference changes to one without. Another known elevation is the reference at once; PFD-276 says when the end of a leg goes by it. | std | assumed | high |
| PFD-280 | 02177-03b#s2-1-setting-baro-qfe-while-on-the-ground | An elevation is between 2,000 feet below the sea and 20,000 feet above it. The field takes four figures, so up to 9,999 feet by hand. Another one stays in its field to be corrected. | std | assumed | high |
| PFD-290 | 02177-03b#fig-2-27, 02177-03b#fig-2-28, 02177-03b#s2-1-changing-the-selected-gps-cdi-setting | On an approach the scale narrows by 1.0 nm at most while 1 nm is flown. So one that is joined inside 2 nm before the FAF, or whose leg behind the FAF is activated by hand, comes from 1.0 nm to the scale of its place without a jump. Flown direct to a point behind the FAF, an approach begins 2 nm before that point. Without a FAF the missed approach point takes its place, or the threshold where that comes first, and the approach begins on any track. The scale narrows to the threshold in the path point of the approach, or else, also while the database cannot tell that point, to that of its runway; where the database has neither, the threshold is taken to be at the missed approach point. What the database cannot tell is asked for again after one second. While neither the track nor the heading is known, the place alone moves the scale on. | std | assumed | high |
| PFD-291 | 02177-03b#s2-5-abnormal-gps-conditions, 02177-03b#tab-2-4, 02177-03b#system-messages | GPS LOI stands while the first satellite receiver has no position, or says that it does not vouch for the one it has; one that says nothing of that is believed. The message LOI goes by the same word of the receiver where it has a position. | std | assumed | medium |
| PFD-292 | 02177-03b#s1-3-reversionary-mode | What the crew has selected for the flight instruments is one for both displays: the altimeter setting with its unit, the selected heading, altitude and courses, the source of the navigation, the bearing pointers, the speeds, the minimum altitude, the identification of the flight, the form of the wind and the boxes in the other unit. The knobs of either display that has power turn it. It outlives the loss of one display, and is as at first when a display gets power after both had none. | std | assumed | high |
| PFD-293 | 02177-03b#fig-1-6, 02177-03b#fig-3-18 | In reversion the ground speed stands below the true airspeed, and the outside temperature right of the engine strip with its difference from the standard below it; every other field but the small map has the place of normal operation. | std | sourced | medium |
| PFD-294 | 02177-03b#when-does-turn-anticipation-begin | Where the next leg becomes the active one in the middle of a turn that cuts the corner, the arrow of the course points from the waypoint for one second. | std | assumed | low |
| PFD-295 | 02177-03b#s2-4-low-altitude-annunciation, 02177-03b#fig-2-48 | LOW ALT stands at the right of the roll scale wherever that is turned to, as high as the QFE annunciation, and also at an unusual attitude. The approaches with it are LNAV+V, LNAV/VNAV, LP+V and LPV. The altitude at the FAF is the published one, whatever the crew has entered there; of two the lower, and none of one that is a highest altitude. It is compared with the altitude above the sea by the altimeter, also with QFE. It flashes for 5 seconds, anew each time that its cause comes back. None on the ground, and none without an altitude or a GPS position. | std | assumed | medium |
| PFD-296 | 02765-04r3#fig-7-3, 02765-04r3#fig-9-3, 02177-03b#fig-2-3 | Words, figures and signals have the colours of the screen itself: white, a grey, or one of the pure colours red, yellow, green, cyan and magenta, on a true black. The green bands of the engine and of the airspeed, and the bar of a softkey that is on, are darker greens. The figures of 02177-03b print them all as others. | std | derived | medium |
| PFD-297 | 02177-03b#fig-2-15, 02177-03b#fig-7-15 | The second dot of the vertical deviation is a path 1,000 feet away, the first one 500 feet. The mark stops a little beyond the second dot | std | derived | medium |
| PFD-298 | 02177-03b#s2-1-vertical-navigation-vnv-indications | Once shown, the way down goes only when its top lies more than 70 seconds ahead again, and one of less than 100 feet is not told. The words TOD within 1 minute go when the descent begins. The voice waits while it says something else. A glideslope has the scale beside the altitude to itself | std | assumed | low |
| PFD-299 | 02177-03b#s2-1-changing-navigation-sources, 02177-03b#s4-3-auto-tuning-nav-frequencies-on-approach-activation | The change from GPS to LOC goes to the NAV radio that has the frequency of the localizer of the approach active, and to NAV1 where both have it in that moment; while the database does not tell that frequency, that of any localizer counts. It comes once: a source that the crew chooses after it stays until a leg is activated anew or the approach is loaded anew. Where the crew has that localizer as the source already, it has come too. After vectors-to-final it comes as soon as a radio has the frequency, wherever the airplane is and also without a measured place; an approach that begins with the course to its final fix, as one loaded with vectors, counts as that when it is activated. Otherwise nothing changes without a measured place. The selected course stays as the crew has set it. | std | assumed | high |
| PFD-300 | 02177-03b#s2-1-vertical-deviation | The second dot of the glidepath is a quarter of the angle of the path away, seen from where that comes to the ground, between the limits of PFD-064 to PFD-066. Where the database does not say how high the path leads over the threshold, that is 50 feet. | std | assumed | high |
| PFD-301 | 02177-03b#s5-6-visual-approach, 02177-00b#s2-1-vertical-deviation | A visual approach has the glidepath too, with a full scale of no less than 148 feet: it leads down at 3.0 degrees and 50 feet over the threshold of the runway. | std | assumed | high |
| PFD-302 | 02177-03b#s2-1-vertical-deviation, 02177-03b#fig-2-12, 02177-00b#s2-1-vertical-deviation | The preview of the glidepath is there while the waypoint before the FAF is the active one, and at a place or height that is not known there is none. From the FAF on the glidepath guides until its path has come to the ground or the missed approach is flown; without the FAF it guides to the MAP. It takes the scale over from the way down of the flight plan, and its preview stands on the scale of that, with the letter of what guides. The height is that of the satellites above the sea. A receiver that says that it is not corrected gives no glidepath, and one that says nothing of that is believed. | std | assumed | high |
| PFD-303 | 02177-03b#s2-1-vertical-deviation | Where the database has no path point of the approach, the glidepath leads through the altitude at the MAP with the vertical angle of the leg there. Without both of them NO GP stands in its place. | std | assumed | high |
| PFD-304 | 02177-03b#s2-1-vertical-deviation | Where the paths of the path point and of the last leg lie more than 100 feet apart over the threshold, that of the leg counts if it passes the FAF within 200 feet of the altitude published there. Otherwise there is no glidepath, and none either from a path that passes the FAF more than 200 feet below that altitude; NO GP stands in its place. | std | assumed | high |
| PFD-305 | 02177-00b#s2-1-vertical-deviation | The preview of the glidepath is also shown while the autopilot follows the way down of the flight plan (VPTH) inbound to the FAF, until it captures the glidepath. | std | sourced | medium |
| PFD-306 | 02177-03b#s2-1-vertical-deviation | The height for the barometric glidepath is the altitude by the altimeter, with what lies above the threshold stretched as the air outside is warmer than the standard one, and shrunk as it is colder. Without the temperature or the altitude NO GP stands in its place. | std | derived | high |
| PFD-307 | 02177-03b#s2-1-vertical-deviation | The glidepath descends along the legs of the approach: how high it is over a place goes by the way from there to the threshold as the aircraft flies it, also round a turn or an arc behind the FAF. | std | assumed | high |
| SVT-001 | 02177-03b#s2-3 | Forward view of terrain, runways and obstacles in perspective behind the instruments, from attitude, heading and GPS position. | std | sourced | medium |
| SVT-002 | 02177-03b#s2-3 | The view reaches 29° to the left of the nose and 35.5° to its right. | std | sourced | medium |
| SVT-003 | 02177-03b#s2-3 | Field of view in reversionary mode 21.5° to the left and 35.5° to the right. | std | sourced | medium |
| SVT-004 | 02177-03b#s2-3 | Terrain colours as on the topographic map; large water features are shown. | std | sourced | medium |
| SVT-005 | 02177-03b#s2-3 | Towers and other obstacles over 200 feet above ground from the database are shown. | std | sourced | medium |
| SVT-006 | 02177-03b#s2-3 | Roads, highways, railroads, cities and state boundaries are not shown on the synthetic view, even when the maps show them. | std | sourced | medium |
| SVT-007 | 02177-03b#s2-3 | Grid on the terrain: north-south and east-west lines, true north, one arc-minute apart. | std | sourced | medium |
| SVT-008 | 02177-03b#s2-3 | Loss of any required data, a short loss of GPS included, turns the synthetic view off until the data are back; its softkeys still look usable meanwhile. | std | sourced | medium |
| SVT-009 | 02177-03b#s2-3 | No terrain alerting north of 89° north and south of 89° south. | std | sourced | medium |
| SVT-010 | 02177-03b#s2-3 | Shown on the flight display; on the multi-function display in reversionary mode. | std | sourced | medium |
| SVT-011 | 02177-03b#s2-3-svt-operation | Softkeys PFD Opt, SVT: Pathways (1), Terrain (2), HDG LBL (3), APT Sign (4), Wire (8), Back (11), Alerts (12). | std | sourced | medium |
| SVT-012 | 02177-03b#s2-3-svt-operation | Terrain must be on before any other feature can be turned on; without it Pathways, HDG LBL and APT Sign are subdued. | std | sourced | medium |
| SVT-013 | 02177-03b#s2-3-svt-operation | With terrain on, the other features may be on in any combination. | std | sourced | medium |
| SVT-014 | 02177-03b#s2-3-svt-operation | The last state of Pathways, Terrain, HDG LBL, APT Sign and Wire is kept over a power cycle. | std | sourced | medium |
| SVT-015 | 02177-03b#s2-3-zero-pitch-line | Zero pitch line: white, across the whole display, drawn over the terrain; it need not agree with the terrain horizon. | std | sourced | high |
| SVT-016 | 02177-03b#s2-3-airport-signs | Airport signs appear at about 15 nm without the identifier. | std | sourced | medium |
| SVT-017 | 02177-03b#s2-3-airport-signs | Airport signs carry the identifier from about 8 nm. | std | sourced | medium |
| SVT-018 | 02177-03b#s2-3-airport-signs | Airport signs disappear at about 4.5 nm. | std | sourced | medium |
| SVT-019 | 02177-03b#s2-3-airport-signs | Where the airspeed and altitude tapes stand, no airport sign is drawn. | std | sourced | medium |
| SVT-020 | 02177-03b#s2-3-flight-path-marker | Flight path marker: green ring with wings and fin where the airplane is going, wind included; shown above 30 kt ground speed. | std | sourced | high |
| SVT-021 | 02177-03b#s2-3-flight-path-marker | The flight path marker is shown whenever synthetic terrain is on. | std | sourced | high |
| SVT-022 | 02177-03b#s2-3-horizon-heading | Horizon heading: about 60° of heading on the zero pitch line, a short mark every 10° (4 to 5 px), every 30° a long one (8 to 10 px) with its figure, in step with the compass. | std | sourced | medium |
| SVT-023 | 02177-03b#s2-3-horizon-heading | Where the airspeed and altitude tapes stand, no mark of the horizon heading is drawn. | std | sourced | medium |
| SVT-024 | 02177-03b#s2-3-pathways | Pathway boxes 700 feet wide and 200 feet tall in the enroute, oceanic and terminal phases. | std | sourced | medium |
| SVT-025 | 02177-03b#s2-3-pathways | Pathway boxes on an approach: width 700 feet or half of full scale deviation, whichever is less. | std | sourced | medium |
| SVT-026 | 02177-03b#s2-3-pathways | Pathway boxes on an approach: height 200 feet or half of full scale vertical deviation, whichever is less. | std | sourced | medium |
| SVT-027 | 02177-03b#s2-3-pathways | Pathway altitude: the higher of the selected altitude and the programmed altitude of the active leg. | std | sourced | medium |
| SVT-028 | 02177-03b#s2-3-pathways | Pathway colour magenta: active GPS leg or GPS overlay. | std | sourced | medium |
| SVT-029 | 02177-03b#s2-3-pathways | Pathway colour green: localizer course. | std | sourced | medium |
| SVT-030 | 02177-03b#s2-3-pathways | Pathway colour white: inactive leg of the active plan. | std | sourced | medium |
| SVT-031 | 02177-03b#s2-3-toggling-pathways-depiction | Pathways go away as soon as the selected navigation source has no information to give. | std | sourced | medium |
| SVT-032 | 02177-03b#s2-3-toggling-pathways-depiction | Pathways are not shown beyond the active leg while sequencing is suspended. | std | sourced | medium |
| SVT-033 | 02177-03b#s2-3-toggling-pathways-depiction | Pathways are not shown on a part of a leg that would lead to intercepting it in the wrong direction. | std | sourced | medium |
| SVT-034 | 02177-03b#s2-3-departure-and-enroute | Before the intercept of the active leg the boxes have pointers at each corner toward the active waypoint. | std | sourced | medium |
| SVT-035 | 02177-03b#s2-3-departure-and-enroute | No pathways for a first leg that is a heading-to-altitude leg. | std | sourced | medium |
| SVT-036 | 02177-03b#s2-3-departure-and-enroute | Closer to the leg and its altitude the number of boxes falls to a minimum of four. | std | sourced | medium |
| SVT-037 | 02177-03b#s2-3-descent-and-approach | Climbs are not shown: the boxes stand level at the selected or programmed altitude. | std | sourced | medium |
| SVT-038 | 02177-03b#s2-3-descent-and-approach | A pathway leads downwards only along a programmed descent, and only if the selected altitude is set below the programmed one. | std | sourced | medium |
| SVT-039 | 02177-03b#s2-3-descent-and-approach | Approach with vertical guidance: the pathway is level at the selected altitude until it meets the extended descent path; from there to the MAP it takes the lower of two, the published path or the selected altitude. | std | sourced | medium |
| SVT-040 | 02177-03b#s2-3-descent-and-approach | ILS: magenta at the segment altitudes while GPS is the source, green along localizer and glideslope once LOC is. | std | sourced | medium |
| SVT-041 | 02177-03b#s2-3-descent-and-approach | Segments of VOR, LOC BC and ADF approaches that may be flown by GPS are magenta. | std | sourced | medium |
| SVT-042 | 02177-03b#s2-3-descent-and-approach | Heading legs and VOR final courses have no pathways. | std | sourced | medium |
| SVT-043 | 02177-03b#s2-3-missed-approach | Missed approach: level at the published altitude of the holding point or the selected altitude, whichever is higher. | std | sourced | medium |
| SVT-044 | 02177-03b#s2-3-missed-approach | Missed approach with a first course-to-altitude leg: level at the altitude published for the holding point. | std | sourced | medium |
| SVT-045 | 02177-03b#s2-3-missed-approach | Missed approach leg on a course other than GPS: no pathways for that leg. | std | sourced | medium |
| SVT-046 | 02177-03b#s2-3-missed-approach | Pathways follow each segment of course reversals and holding patterns of a procedure; no turn is shown to a holding point unless a waypoint exists between it and the MAP. | std | sourced | medium |
| SVT-047 | 02177-03b#s2-3-runways | Runways are drawn from the database at the elevation of their thresholds; runways without end points in the database are not drawn. | std | sourced | medium |
| SVT-048 | 02177-03b#s2-3-runways | Runways within 45° of the heading are white, others gray. | std | sourced | medium |
| SVT-049 | 02177-03b#s2-3-runways | The runway of the active approach is brighter and has a white box round it whatever the heading. | std | sourced | medium |
| SVT-050 | 02177-03b#s2-3-runways | Runway numbers and centre lines appear as the airplane comes closer (distance not given). | std | sourced | medium |
| SVT-051 | 02177-03b#s2-3-traffic | Traffic symbols stand at their places and grow as they come closer; symbols and colours as on the maps. | std | sourced | medium |
| SVT-052 | 02177-03b#s2-3-traffic | Traffic no more than 250 feet to the side is left out. | std | sourced | medium |
| SVT-053 | 02177-03b#s2-3-traffic | Traffic of unknown altitude is not shown. | std | sourced | medium |
| SVT-054 | 02177-03b#s2-3-terrain-and-obstacle-alerting | Terrain alert: the place of impact is yellow for a caution and red for a warning, from the forward-looking alerts, with the annunciation on the display. | std | sourced | medium |
| SVT-055 | 02177-03b#s2-3-terrain-and-obstacle-alerting | An alert whose place is outside the field of view shows no shading. | std | sourced | medium |
| SVT-056 | 02177-03b#s2-3-terrain-and-obstacle-alerting | Obstacles: two-dimensional tower or wind turbine symbols with height above ground and distance. | std | sourced | medium |
| SVT-057 | 02177-03b#s2-3-terrain-and-obstacle-alerting | Obstacles are gray until an alert is about them, then yellow or red. | std | sourced | medium |
| SVT-058 | 02177-03b#s2-3-terrain-and-obstacle-alerting | Obstacles more than 1000 feet below the airplane are not shown. | std | sourced | medium |
| SVT-059 | 02177-03b#s2-3-terrain-and-obstacle-alerting | Obstacles may stand behind the instruments. | std | sourced | medium |
| SVT-060 | 02177-03b#s2-3-wireaware-power-line-obstacles | Power lines of the obstacle database are drawn on the synthetic view and on the maps. | std | sourced | medium |
| SVT-061 | 02177-03b#s2-3-toggling-wireaware-depiction, 02177-03b#fig-2-43 | Wire softkey turns the lines on and off; a wire caution colours the line and the place of impact yellow (Figure 2-43). | std | sourced | medium |
| SVT-062 | 02177-03b#s2-3-field-of-view | Navigation map option 'Field of View' (Map Settings, Map group), On or Off: two dashed lines in a V in front of the airplane mark the field of the flight display. | std | sourced | medium |
| SVT-063 | 02177-03b#s2-5 | Without valid attitude or heading synthetic vision is off and the plain blue over brown view is shown. | std | sourced | high |
| SVT-064 | 02177-03b#s2-5-garmin-svt-troubleshooting | Synthetic vision is off without: attitude, heading, GPS position. | std | sourced | high |
| SVT-065 | 02177-03b#s2-5-garmin-svt-troubleshooting | Synthetic vision needs terrain data of 4.9 arc-seconds and obstacle data; it is off when one of them is missing. | std | sourced | high |
| SVT-066 | 02177-03b#s2-5-garmin-svt-troubleshooting | Synthetic vision is off while the terrain system is not available, in test, or failed. | std | sourced | high |
| SVT-067 | 02177-03b#s2-5-garmin-svt-troubleshooting | Synthetic vision is off when the position is outside the terrain database. | std | sourced | high |
| SVT-068 | 02177-03b#s2-5-svt-in-reversionary-mode | After a change to reversionary mode the plain view stands in until the synthetic one is ready, which can last up to 30 seconds. | std | sourced | high |
| SVT-069 | 02177-03b#s2-5-svt-unusual-attitudes | Extreme pitch: a brown or blue bar at the bottom or top edge stands for the earth or the sky. | std | sourced | high |
| SVT-070 | 02177-03b#s2-5-svt-unusual-attitudes | The blue bar is also shown when terrain fills the display. | std | sourced | high |
| EIS-001 | 02177-03b#s3 | On every page of the multi-function display the engine strip stands along the left edge, with engine, fuel and electrical values. | std | sourced | medium |
| EIS-002 | 02177-03b#s3 | The strip is expanded with the Engine softkey (softkey 1 of the multi-function display) to pages with more values and engine assistance. | std | sourced | medium |
| EIS-003 | 02177-03b#s3 | Green band: normal range; amber band: caution; red band: warning; white or no band: outside normal, not yet caution or warning. | std | sourced | medium |
| EIS-004 | 02177-03b#s3 | A value flashes as long as it is in the caution range or in the warning range. | std | sourced | medium |
| EIS-005 | 02177-03b#s3 | Invalid or missing sensor data: red X across that gauge. | std | sourced | medium |
| EIS-006 | 02177-03b#fig-3-3 | Engine page, order from the top: RPM; FFLOW GPH; Oil PRES; Oil TEMP; EGT; VAC, in an aircraft without the electronic standby instrument (EIS-019); Fuel QTY GAL; ENG HRS; Electrical | std | sourced | medium |
| EIS-007 | 02177-03b#fig-3-3 | Engine page has no page title; group words "Fuel QTY GAL" and "Electrical" in white (Figure 3-3). | std | sourced | medium |
| EIS-008 | 02177-03b#s3-1, 172sphus-05#fig-2-3 | Tachometer bands as drawn: white to 2100, green 2100 to 2500, white to 2700, red from 2700 to 3000. | std | derived | medium |
| EIS-009 | 02177-03b#s3-1, 172sphus-05#fig-2-3 | Oil pressure bands as drawn: a red low band, green 50 to 90, a red high band from 115 (Figure 3-3 has no numbers here); the text of the guide names a caution band and the figure has none. | std | derived | medium |
| EIS-010 | 02177-03b#s3-1, 172sphus-05#fig-2-3 | Oil temperature bands as drawn: green 100 to 245, red above 245 (Figure 3-3 has no numbers here). | std | derived | medium |
| EIS-011 | 02177-03b#s3-1 | Fuel quantity bands as drawn: a red low band, amber to about 5, green to 24. | std | derived | medium |
| EIS-012 | 02177-03b#s3-1 | System page, order from the top: RPM; Oil PSI; Oil °F; Fuel Calc group with FFLOW GPH, GAL Used, GAL REM; Fuel QTY GAL; Electrical. | std | sourced | medium |
| EIS-013 | 02177-03b#s3-1, 02177-03b#fig-3-3 | On the system page oil pressure ("72.6") and oil temperature ("170") are in figures at the right of their labels "Oil PSI" and "Oil °F", without a bar. | std | sourced | medium |
| EIS-014 | 02177-03b#s3-1 | Tachometer, label RPM: round gauge with pointer and figures under it; revolutions per minute. | std | sourced | medium |
| EIS-015 | 02177-03b#s3-1, 172sphus-05#fig-2-3 | Fuel flow, label FFLOW GPH: horizontal bar 0 to 20, green 0 to 12, pointer above the bar; gallons per hour. | std | derived | medium |
| EIS-016 | 02177-03b#s3-1 | Oil pressure, label Oil PRES on the engine page and Oil PSI on the system page: pounds per square inch. | std | sourced | medium |
| EIS-017 | 02177-03b#s3-1 | Oil temperature, label Oil TEMP on the engine page and Oil °F on the system page: degrees Fahrenheit. | std | sourced | medium |
| EIS-018 | 02177-03b#s3-1 | Exhaust temperature, label EGT: horizontal scale, pointer with the cylinder's number in it (1 to 4), no band. | std | sourced | medium |
| EIS-020 | 02177-03b#s3-1 | GAL Used on the system page: gallons used, from the fuel flow. | std | sourced | medium |
| EIS-021 | 02177-03b#s3-1 | GAL REM on the system page: gallons remaining by the totalizer. | std | sourced | medium |
| EIS-022 | 02177-03b#s3-1 | Fuel quantity, label Fuel QTY GAL: one bar for both tanks, figures 0 10 20 F, pointer L above and R below. | std | sourced | medium |
| EIS-023 | 02177-03b#s3-1 | Engine hours, label ENG HRS with one decimal ("0001.0"): time the engine has been in service. | std | sourced | medium |
| EIS-024 | 02177-03b#s3-1 | Electrical group: "M Bus E" over "28.0 Volts 28.0" (main bus left, essential bus right). | std | sourced | medium |
| EIS-025 | 02177-03b#fig-3-3 | Electrical group: "M Battery S" over the amperes of both batteries and "Amps" between them, main battery left, standby battery right, with sign and one decimal | std | derived | medium |
| EIS-026 | 02177-03b#s3-1-engine-display | Softkeys level 2 after Engine: Engine, Lean, System; Back returns to the main level. | std | sourced | medium |
| EIS-027 | 02177-03b#s3-1-engine-display | Softkey Engine (level 2): shows the normal engine page. | std | sourced | medium |
| EIS-028 | 02177-03b#tab-3-1 | Softkey Lean: shows the leaning page and its softkeys CYL SLCT and Assist. | std | sourced | medium |
| EIS-029 | 02177-03b#tab-3-1 | Softkey CYL SLCT: selects the next cylinder. | std | sourced | medium |
| EIS-030 | 02177-03b#tab-3-1 | Softkey Assist: turns leaning assistance on and off. | std | sourced | medium |
| EIS-031 | 02177-03b#tab-3-1 | Softkey System: shows the system page and its softkeys RST Fuel and GAL REM. | std | sourced | medium |
| EIS-032 | 02177-03b#s3-1-engine-display | Softkey RST Fuel: sets fuel remaining to zero and fuel used to zero, every time (02177-03b#s3-1-resetting-the-fuel-totalizer; the table of the softkeys says "to default" of the fuel remaining, and the procedure is followed); the pilot then chooses the load | std | sourced | medium |
| EIS-033 | 02177-03b#tab-3-1 | Softkey GAL REM: shows the softkeys of the totalizer. | std | sourced | medium |
| EIS-034 | 02177-03b#tab-3-1 | Softkey -10 GAL: 10 gallons less remaining. | std | sourced | medium |
| EIS-035 | 02177-03b#tab-3-1 | Softkey -1 GAL: 1 gallon less remaining. | std | sourced | medium |
| EIS-036 | 02177-03b#tab-3-1 | Softkey +1 GAL: 1 gallon more remaining. | std | sourced | medium |
| EIS-037 | 02177-03b#tab-3-1 | Softkey +10 GAL: 10 gallons more remaining. | std | sourced | medium |
| EIS-038 | 02177-03b#tab-3-1 | Softkey 35 GAL: remaining set to 35 gallons (tanks to the tabs). | std | sourced | medium |
| EIS-039 | 02177-03b#tab-3-1 | Softkey 53 GAL: remaining set to 53 gallons (tanks full). | std | sourced | medium |
| EIS-040 | 02177-03b#s3-1-electrical | Battery current and bus voltage are shown in figures only, at the foot of the strip. | std | sourced | medium |
| EIS-041 | 02177-03b#s3-1-exhaust-gas-temperature | Leaning page: exhaust temperature of the selected cylinder in figures ("EGT °F 1350") under a graph with one column per cylinder. | std | sourced | medium |
| EIS-042 | 02177-03b#s3-1-cylinder-head-temperature | The number of the selected cylinder is black on cyan. | std | sourced | medium |
| EIS-043 | 02177-03b#s3-1-engine-lean-display | CYL SLCT goes through the cylinders in turn; the number of the selected one is cyan. | std | sourced | medium |
| EIS-044 | 02177-03b#s3-1-accessing-the-eis-lean-display | CYL SLCT is disabled during a caution or warning and while Assist is on. | std | sourced | medium |
| EIS-045 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | Assist on: the cylinder with the hottest exhaust is selected and its temperature shown under the graph. | std | sourced | medium |
| EIS-046 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | Assist: the difference between peak and present temperature (DPEAK) of the selected cylinder stands beside the temperature ("△Peak -35°F"). | std | sourced | medium |
| EIS-047 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | Assist: a cyan line over each column marks its peak once found. | std | sourced | medium |
| EIS-048 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | Assist ends when its softkey is pressed again or another page is chosen; peak lines and DPEAK go, the hottest cylinder is sought again. | std | sourced | medium |
| EIS-049 | 02177-03b#s3-1-fuel-calculations | Fuel used and range come from the displayed fuel remaining and the fuel flow since the last reset; the tank gauges are not used. | std | sourced | medium |
| EIS-050 | 02177-03b#s3-1-fuel-calculations | The range takes heading and wind into account. | std | sourced | medium |
| EIS-051 | 02177-03b#s3-1-resetting-the-fuel-totalizer | Fuel range ring on the map: solid green circle, range until all remaining fuel is used. | std | sourced | medium |
| EIS-052 | 02177-03b#s3-1-resetting-the-fuel-totalizer | Fuel range ring: dashed green circle, range until only the reserve is left. | std | sourced | medium |
| EIS-053 | 02177-03b#s3-1-resetting-the-fuel-totalizer | Fuel range ring: on reserve fuel a solid amber circle. | std | sourced | medium |
| EIS-054 | 02177-03b#s3-1-resetting-the-fuel-totalizer | The ring is shifted by the present calculated wind (toward the tail in a headwind); forecast winds are not used. | std | sourced | medium |
| EIS-055 | 02177-03b#s3-1-resetting-the-fuel-totalizer | Three maps draw the ring: that of the navigation map page, that of the data link weather page and the inset map. | std | sourced | medium |
| EIS-056 | 02177-03b#s3-1-enabling-disabling-the-fuel-range-ring-and-selecting-a | Map Settings, Map group, 'Fuel Range (RSV)': On or Off and the reserve time. | std | sourced | medium |
| EIS-057 | 02177-03b#s3-1-enabling-disabling-the-fuel-range-ring-and-selecting-a | Reserve time from 00:00 to 23:59 (hours:minutes), closed with ENT. | std | sourced | medium |
| EIS-058 | 02177-03b#s3-1-oil-pressure-and-temperature-gauges | Oil pressure pointer in the amber band: caution issued. | std | sourced | medium |
| EIS-059 | 02177-03b#s3-1-oil-pressure-and-temperature-gauges | Oil pressure or oil temperature pointer in the red band: warning issued. | std | sourced | medium |
| EIS-060 | 02177-03b#s3-1-fuel-quantity | Low fuel quantity in a tank: caution or warning issued. | std | sourced | medium |
| EIS-061 | 02177-03b#s3-2 | Reversionary mode: the engine strip stands at the left side of the remaining display beside the flight instruments, identical to the normal one, with its softkey Engine. | std | sourced | medium |
| EIS-062 | 02177-03b#fig-3-3 | The tachometer runs from '0' to '3000' revolutions per minute; both stand under its ends. | std | sourced | medium |
| EIS-063 | 02177-03b#fig-3-3, 172sphus-05#fig-2-3 | Oil pressure: the scale runs from 0 to 120 pounds per square inch; the red low band ends at 20; the red high band begins at 115 (Figure 3-3 has no numbers here). | std | assumed | medium |
| EIS-064 | 02177-03b#fig-3-3 | Oil temperature: the scale runs from 75 to 250 degrees Fahrenheit (Figure 3-3 has no numbers here). | std | assumed | medium |
| EIS-065 | 02177-03b#fig-3-3 | Fuel quantity: the scale runs from 0 to 29.5 gallons, where the figure has 'F' and no number; the red low band ends at 1. | std | derived | medium |
| EIS-067 | 02177-03b#fig-3-3 | Exhaust temperature: the scale runs from 1250 to 1650 degrees Fahrenheit, in eight parts (Figure 3-3 has the eight parts and no numbers). | std | assumed | medium |
| EIS-068 | 02177-03b#s3-1-fuel-calculations | GAL REM is in whole gallons; a part of one is left out. | std | assumed | medium |
| EIS-069 | 02177-03b#s3-1-fuel-calculations | What remains by the totalizer is never less than 0 and never more than 53 gallons. | std | assumed | medium |
| EIS-070 | 02177-03b#s3-1-fuel-calculations | While the fuel flow is not known, GAL Used and GAL REM are crossed out. | std | assumed | medium |
| EIS-071 | 02177-03b#s3-1-fuel-calculations | The totalizer goes on when its display has no power. With every start of the program both figures begin at 0. | std | assumed | medium |
| EIS-072 | 02177-03b#s1-4-softkey-function | When the softkeys go back by themselves the strip keeps its page. Only a press changes the page: Engine, Lean, System, or Back to the level of Engine and from it. While Assist runs, Engine pressed on the first level leaves the page, so that its key can be reached again. | std | assumed | medium |
| EIS-073 | 02177-03b#s3-1-cylinder-head-temperature | Leaning page: under the graph of the exhausts stands one of the cylinder heads with the same cylinder selected: 'CHT °F 350'. | std | sourced | medium |
| EIS-074 | 02177-03b#s3-1-accessing-the-eis-lean-display | The leaning page has the tachometer, the fuel flow in figures, both graphs, the gauge of the tanks and the electrical group, in this order from the top. | std | assumed | medium |
| EIS-075 | 02177-03b#s3-1-exhaust-gas-temperature, 02177-03b#s3-1-cylinder-head-temperature | The columns run from 1250 to 1650 degrees Fahrenheit for the exhausts and from 200 to 500 for the heads. Each part of a column stands for 25 degrees and is there once they are reached. | std | assumed | medium |
| EIS-076 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | The peak of an exhaust is its highest temperature since Assist was turned on, or since a new flight has begun. It is found once the exhaust is 10 degrees Fahrenheit colder, and then goes up with a higher one. Without a peak of the selected cylinder there is no '△Peak'. | std | assumed | medium |
| EIS-077 | 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht | Until a cylinder is chosen the hottest one is selected. CYL SLCT goes on from the selected one, and from 4 to 1. The cylinder that Assist selects stays until Assist ends. | std | assumed | medium |
| EIS-078 | 02177-03b#s3-1-accessing-the-eis-lean-display | The caution or warning that disables CYL SLCT is a value of the engine strip in an amber or red band. | std | assumed | medium |
| EIS-079 | 02177-03b#s3-2 | There is one engine strip for both displays: its page, the selected cylinder and the peaks of Assist are the same wherever it is shown, outlive the loss of one display, and are as at first when a display gets power after both had none. A softkey that does something on a page of the strip does nothing while the strip has another one. | std | assumed | medium |
| CNS-001 | 02177-03b#s4-1 | Radios and transponder are worked with the knobs and softkeys of both displays; receiver and microphone selection on the audio panel. | std | sourced | medium |
| CNS-002 | 02177-03b#s4-1 | Built into the audio panel are an intercom for both pilots and the passengers, the receiver for marker beacons and a recorder, which holds 2.5 minutes at most of what the selected COM radio receives. | std | sourced | medium |
| CNS-003 | 02177-03b#s4-1 | When no audio is received the noise of the radios is reduced further. | std | sourced | medium |
| CNS-004 | 02177-03b#s4-1 | Transponder box left of the system time: code, mode, reply status. | std | sourced | medium |
| CNS-005 | 02177-03b#s4-1-pfd-controls-and-frequency-display | NAV VOL/ID knob: volume of the NAV radio; push: station identifier audio on and off. | std | sourced | medium |
| CNS-006 | 02177-03b#s4-1-pfd-controls-and-frequency-display | NAV transfer key: exchanges active and standby frequency of the NAV radio in the tuning box. | std | sourced | medium |
| CNS-007 | 02177-03b#s4-1-pfd-controls-and-frequency-display | NAV knob: large MHz, small kHz of the standby frequency; push: tuning box and arrow to the other NAV radio. | std | sourced | medium |
| CNS-008 | 02177-03b#s4-1-pfd-controls-and-frequency-display | NAV box: standby and active frequencies, volume, station identifier; the frequency of the radio used for navigation is green. | std | sourced | medium |
| CNS-009 | 02177-03b#s4-1-pfd-controls-and-frequency-display | COM box: standby and active frequencies, volume; the active frequency of the radio selected for transmitting is green. | std | sourced | medium |
| CNS-010 | 02177-03b#s4-1-pfd-controls-and-frequency-display | Name of the facility of the active COM frequency below the COM box when available; '+' beside it when more than one facility nearby uses the frequency (the closest is shown). | std | sourced | medium |
| CNS-011 | 02177-03b#s4-1-pfd-controls-and-frequency-display | COM knob: large MHz, small kHz of the standby frequency; push: tuning box and arrow to the other COM radio. | std | sourced | medium |
| CNS-012 | 02177-03b#s4-1-pfd-controls-and-frequency-display | COM transfer key: exchanges active and standby frequency; held for two seconds: 121.500 MHz in the active field. | std | sourced | medium |
| CNS-013 | 02177-03b#s4-1-pfd-controls-and-frequency-display | COM VOL/SQ knob: volume; push: automatic squelch on and off. | std | sourced | medium |
| CNS-015 | 02177-03b#s4-1-pfd-controls-and-frequency-display | FMS knob of the flight display: transponder codes, DME modes and tuning entries; push: cursor on and off; large knob moves the cursor, small knob changes the character. | std | sourced | medium |
| CNS-016 | 02177-03b#s4-1-pfd-controls-and-frequency-display | Transponder box: shows code and mode, and whether the transponder replies or identifies. | std | sourced | medium |
| CNS-017 | 02177-03b#s4-1-audio-panel-controls | A lamp in each audio panel key is lit while its function is on. | std | sourced | medium |
| CNS-018 | 02177-03b#s4-1-audio-panel-controls | COM1 MIC: transmitter 1 selected, and its receiver with it. | std | sourced | medium |
| CNS-019 | 02177-03b#s4-1-audio-panel-controls | COM2 MIC: transmitter 2 selected, and its receiver with it. | std | sourced | medium |
| CNS-020 | 02177-03b#s4-1-audio-panel-controls | While transmitting the lamp of the MIC key flashes. | std | sourced | medium |
| CNS-021 | 02177-03b#s4-1-audio-panel-controls | COM1 key: audio of COM receiver 1 heard or not. | std | sourced | medium |
| CNS-022 | 02177-03b#s4-1-audio-panel-controls | COM2 key: audio of COM receiver 2 heard or not. | std | sourced | medium |
| CNS-023 | 02177-03b#s4-1-audio-panel-controls | AUX MIC and AUX keys: present, not used in this airplane. | std | sourced | medium |
| CNS-026 | 02177-03b#s4-1-audio-panel-controls | NAV1 key: audio of NAV receiver 1. | std | sourced | medium |
| CNS-027 | 02177-03b#s4-1-audio-panel-controls | NAV2 key: audio of NAV receiver 2. | std | sourced | medium |
| CNS-028 | 02177-03b#s4-1-audio-panel-controls | PILOT ICS key: pilot intercom position on or off; held: recording to a wireless device on or off. | std | sourced | medium |
| CNS-029 | 02177-03b#s4-1-audio-panel-controls | COPLT ICS key: copilot intercom position on or off. | std | sourced | medium |
| CNS-030 | 02177-03b#s4-1-audio-panel-controls | PASS ICS key: passenger intercom position on or off. | std | sourced | medium |
| CNS-032 | 02177-03b#s4-1-audio-panel-controls | MUS1 key: music 1; lamp off, white (wired), blue (wireless) in turn. | std | sourced | medium |
| CNS-033 | 02177-03b#s4-1-audio-panel-controls | MUS2 key: music 2; lamp off, white (wired), blue (wireless) in turn. | std | sourced | medium |
| CNS-034 | 02177-03b#s4-1-audio-panel-controls | The wireless source can belong to one of TEL, MUS1 and MUS2 at a time; the others then go only between off and white. | std | sourced | medium |
| CNS-035 | 02177-03b#s4-1-audio-panel-controls | SPKR/PA key: cabin speaker; held for 2 seconds: passenger address on, the lamp right of the key lit, flashing while transmitting. | std | sourced | medium |
| CNS-036 | 02177-03b#s4-1-audio-panel-controls | MKR/MUTE key: marker audio selected, muted for the marker being received, selected again with the next one. | std | sourced | medium |
| CNS-037 | 02177-03b#s4-1-audio-panel-controls | HI SENS key: high marker sensitivity; pressed again: low. | std | sourced | medium |
| CNS-038 | 02177-03b#s4-1-audio-panel-controls | PLAY key: plays the last recorded block; pressed while playing: the block before it, and so on. | std | sourced | medium |
| CNS-039 | 02177-03b#s4-1-audio-panel-controls | Playback stops when a transmission is received or the push-to-talk key is pressed. | std | sourced | medium |
| CNS-040 | 02177-03b#s4-1-audio-panel-controls | MAN SQ key: manual squelch of the intercom; push of the VOL/SQ knob then lights SQ and the knob sets the squelch. | std | sourced | medium |
| CNS-041 | 02177-03b#s4-1-audio-panel-controls | Level bar above the knob: volume or squelch of the selected source relative to full scale (8 segments in the picture). | std | sourced | medium |
| CNS-042 | 02177-03b#s4-1-audio-panel-controls | Small knob of the audio panel: volume or squelch of the source whose lamp flashes (white or blue). | std | sourced | medium |
| CNS-043 | 02177-03b#s4-1-audio-panel-controls | Push of the small knob with no volume cursor: distribution mode for non-flight audio; with a cursor: the first push ends the cursor, the second starts the mode. | std | sourced | medium |
| CNS-044 | 02177-03b#s4-1-audio-panel-controls | Small knob held for two seconds: discoverable for wireless pairing, the wireless lamp flashing blue, for 60 seconds or until paired; then solid blue and the voice "Bluetooth paired". | std | sourced | medium |
| CNS-045 | 02177-03b#s4-1-audio-panel-controls | Large knob (CRSR): moves the flashing lamp to the source wanted. | std | sourced | medium |
| CNS-046 | 02177-03b#s4-1-audio-panel-controls | Wireless lamp: flashing blue discoverable, solid blue connected. | std | sourced | medium |
| CNS-047 | 02177-03b#s4-1-audio-panel-controls | DISPLAY BACKUP button (red, round): reversionary mode of both displays by hand. | std | sourced | medium |
| CNS-048 | 02177-03b#s4-2-com-tuning-boxes | At power-up the last frequencies and the selected COM radio are restored. | std | sourced | medium |
| CNS-049 | 02177-03b#s4-2-com-tuning-boxes | COM box: active frequencies at the left, standby at the right, radio 1 above radio 2. | std | sourced | medium |
| CNS-050 | 02177-03b#s4-2-com-tuning-boxes | Active COM frequency green: that radio is selected on the audio panel for transmitting; both white: none is selected. | std | sourced | medium |
| CNS-051 | 02177-03b#s4-2-com-tuning-boxes | Transfer arrow stands in the row of the radio in the tuning box and moves with it. | std | sourced | medium |
| CNS-052 | 02177-03b#s4-2-com-tuning-boxes | Standby frequencies: white for the one the tuning box is on, gray for the other. | std | sourced | medium |
| CNS-053 | 02177-03b#s4-2-com-tuning-boxes | Cyan tuning box moves between COM1 and COM2 with a push of the COM knob (the guide says NAV knob in one place). | std | sourced | medium |
| CNS-054 | 02177-03b#s4-2-com-tuning-boxes | SQ in the place of the arrow: automatic squelch off, noise always heard. | std | sourced | medium |
| CNS-055 | 02177-03b#s4-2-com-tuning-boxes | White TX in the place of the arrow while transmitting. | std | sourced | medium |
| CNS-056 | 02177-03b#s4-2-com-tuning-boxes | White RX in the place of the arrow while receiving. | std | sourced | medium |
| CNS-057 | 02177-03b#s4-2-com-tuning-boxes | COM with 25-kHz spacing: 760 channels, the lowest 118.000 MHz, the highest 136.975 MHz. | std | sourced | medium |
| CNS-058 | 02177-03b#s4-2-com-tuning-boxes | COM with 8.33-kHz spacing: 3040 channels, the 25-kHz names included, the lowest 118.000 MHz, the highest 136.990 MHz. | std | sourced | medium |
| CNS-059 | 02177-03b#s4-2-com-tuning-boxes | COM volume 0 to 100 % with the knob, clockwise louder; the value stands in place of the standby frequencies ("35% VOL") and stays two seconds after the last change. | std | sourced | medium |
| CNS-060 | 02177-03b#s4-2-auto-tuning-a-com-frequency-for-a-nearby-airport-from-the | A frequency from the nearest airports window of the flight display can be taken over into the radio. | std | sourced | medium |
| CNS-061 | 02177-03b#s4-2-auto-tuning-the-com-frequency | Frequencies can be loaded from 'WPT - Airport Information'. | std | sourced | medium |
| CNS-062 | 02177-03b#s4-2-auto-tuning-the-com-frequency | Frequencies can be loaded from 'NRST - Nearest Airports'. | std | sourced | medium |
| CNS-063 | 02177-03b#s4-2-auto-tuning-the-com-frequency | Frequencies can be loaded from 'NRST - Nearest Frequencies'. | std | sourced | medium |
| CNS-064 | 02177-03b#s4-2-auto-tuning-the-com-frequency | Frequencies can be loaded from 'NRST - Nearest Airspaces'. | std | sourced | medium |
| CNS-065 | 02177-03b#s4-2-auto-tuning-a-com-frequency-for-a-nearby-airport-from-the | 'Nearest Airports' window (softkey Nearest): the 25 nearest airports with identifier and COM frequencies; FMS knob to a frequency, ENT loads it into the COM standby field. | std | sourced | medium |
| CNS-066 | 02177-03b#s4-2-auto-tuning-a-com-frequency-from-the-nrst-and-wpt-pages | Multi-function display: cursor on a frequency, ENT opens 'Load Frequency' with COM1 or COM2, active or standby; FMS knob chooses, ENT loads. | std | sourced | medium |
| CNS-067 | 02177-03b#s4-2-auto-tuning-a-com-frequency-from-the-nrst-and-wpt-pages | The same by MENU: page menu, entry for the frequency window, ENT, frequency, ENT, 'Load Frequency'. | std | sourced | medium |
| CNS-068 | 02177-03b#fig-4-6 | Page menu entries of the nearest airports, frequencies and airspaces pages place the cursor in one window of the page (Figure 4-6). | std | sourced | medium |
| CNS-069 | 02177-03b#s4-2-auto-tuning-a-com-frequency-from-the-nrst-and-wpt-pages | 'WPT - Airport Information', softkey Info 1: windows Airport, Runways, Frequencies; ENT on a frequency opens 'Load Frequency'. | std | sourced | medium |
| CNS-070 | 02177-03b#s4-2-quick-tuning-and-activating-121-500-mhz | COM transfer key held for two seconds: 121.500 MHz goes into the active field of the radio with the transfer arrow; the microphone key decides which radio transmits. | std | sourced | medium |
| CNS-071 | 02177-03b#s4-2-changing-com-frequency-channel-spacing | Channel spacing on 'Aux - System Setup 1', box 'COM Configuration', field 'Channel Spacing': 25.0 kHz or 8.33 kHz with the small knob, ENT. | std | sourced | medium |
| CNS-072 | 02177-03b#s4-2-changing-com-frequency-channel-spacing | The softkeys have no labels as long as that box is selected. | std | sourced | medium |
| CNS-073 | 02177-03b#s4-3-nav-tuning-boxes | NAV box: standby frequencies at the left, active at the right, radio 1 above radio 2; standby in the tuning box white, the other gray. | std | sourced | medium |
| CNS-074 | 02177-03b#s4-3-nav-tuning-boxes | Active NAV frequency green: radio selected with the CDI softkey; both white: GPS is the source. | std | sourced | medium |
| CNS-075 | 02177-03b#s4-3-nav-tuning-boxes | White ID in the place of the arrow: identifier audio on for that radio. | std | sourced | medium |
| CNS-076 | 02177-03b#s4-3-nav-tuning-boxes | The push of the VOL/ID knob acts only on the radio in the tuning box; both radios need two changes of the box. | std | sourced | medium |
| CNS-077 | 02177-03b#s4-3-nav-tuning-boxes | Decoded station identifier beside the active frequency. | std | sourced | medium |
| CNS-078 | 02177-03b#s4-3-nav-tuning-boxes | NAV volume 0 to 100 %; for two seconds after the last change it stands where the standby frequencies are ("VOL 42%"). | std | sourced | medium |
| CNS-079 | 02177-03b#s4-3-nav-radio-selection-and-activation | CDI softkey: NAV1, NAV2, GPS, NAV1, in turn; the standby frequency of the chosen radio gets the tuning box and arrow, its active frequency turns green. | std | sourced | medium |
| CNS-080 | 02177-03b#s4-3-nav-radio-selection-and-activation | Back at GPS: both active NAV frequencies white, the tuning box stays on the last radio. | std | sourced | medium |
| CNS-081 | 02177-03b#s4-3-nav-radio-selection-and-activation | NAV1, NAV2, ADF and DME keys of the audio panel work independently; any number may be on. | std | sourced | medium |
| CNS-082 | 02177-03b#s4-3-auto-tuning-a-nav-frequency-from-the-mfd | NAV frequencies can be loaded from: airport information, VOR information, nearest airports, nearest VOR, nearest frequencies (FSS, WX), nearest airspaces. | std | sourced | medium |
| CNS-083 | 02177-03b#s4-3-auto-tuning-a-nav-frequency-from-the-mfd | Enroute, a chosen NAV frequency goes into the standby field. | std | sourced | medium |
| CNS-084 | 02177-03b#s4-3-auto-tuning-a-nav-frequency-from-the-wpt-and-nrst-pages | Softkey FREQ of the nearest VOR and nearest airports pages: the cursor goes to the frequency, and ENT opens 'Load Frequency' with NAV1 or NAV2, active or standby. | std | sourced | medium |
| CNS-085 | 02177-03b#fig-4-12 | Page menu entries of the nearest airports, VOR, frequencies and airspaces pages place the cursor in one window of the page (Figure 4-12). | std | sourced | medium |
| CNS-086 | 02177-03b#s4-3-auto-tuning-a-nav-frequency-from-the-wpt-and-nrst-pages | Nearest VOR page: softkeys VOR and FREQ place the cursor in the list or on the frequency. | std | sourced | medium |
| CNS-087 | 02177-03b#tab-4-1 | VOR or ILS/LOC approach loaded, source NAV1 or NAV2: approach frequency into the standby field of the source radio and into the active field of the other radio. | std | sourced | medium |
| CNS-088 | 02177-03b#tab-4-1 | VOR or ILS/LOC approach activated, source NAV1 or NAV2: approach frequency into the active field of NAV1 and NAV2, the former active frequencies into standby. | std | sourced | medium |
| CNS-089 | 02177-03b#tab-4-1 | VOR or ILS/LOC approach loaded or activated, source GPS: approach frequency into the active field of NAV1 and NAV2, the former active frequencies into standby. | std | sourced | medium |
| CNS-090 | 02177-03b#tab-4-1 | Source GPS and the approach frequency already in standby: that radio exchanges standby and active. | std | sourced | medium |
| CNS-091 | 02177-03b#s4-3-auto-tuning-nav-frequencies-on-approach-activation | ILS/LOC approach activated with GPS as source: LOC becomes the source when the aircraft meets the final course no more than 15 nm from the FAF. | std | sourced | medium |
| CNS-092 | 02177-03b#s4-3-marker-beacon-receiver | Marker annunciations do not depend on marker audio and cannot be turned off. | std | sourced | medium |
| CNS-093 | 02177-03b#s4-3-marker-beacon-receiver | Marker audio has the states selected, muted, deselected. | std | sourced | medium |
| CNS-094 | 02177-03b#s4-3-marker-beacon-receiver | MKR/MUTE pressed while a marker is received: audio muted until the next marker, lamp lit, annunciation unaffected. | std | sourced | medium |
| CNS-095 | 02177-03b#s4-3-marker-beacon-receiver | MKR/MUTE pressed while a marker is received and muted: audio deselected, lamp out. | std | sourced | medium |
| CNS-096 | 02177-03b#s4-3-marker-beacon-receiver | HI SENS lit: earlier indication; dark: narrower reception over the station. | std | sourced | medium |
| CNS-117 | 02177-03b#s4-4 | Transponder answers modes A, C and S; mode S capabilities: data link level 2, surveillance identifier, flight identification, altitude, airborne state, enhanced surveillance, short and extended squitter. | std | sourced | medium |
| CNS-118 | 02177-03b#s4-4 | By extended squitter the transponder tells who it is, its position by GPS, and its altitude, both barometric and by GPS. | std | sourced | medium |
| CNS-119 | 02177-03b#s4-4-transponder-controls | Softkey XPDR: Standby (3), On (4), ALT (5), VFR (7), Code (8), Ident (9), Back (11), Alerts (12). | std | sourced | medium |
| CNS-120 | 02177-03b#s4-4-transponder-controls | Softkey Code: 0 to 7 (slots 1 to 8), Ident (9), BKSP (10), Back (11), Alerts (12). | std | sourced | medium |
| CNS-121 | 02177-03b#s4-4-transponder-controls | BKSP: the cursor goes back by one digit; pressed again, by one more. | std | sourced | medium |
| CNS-122 | 02177-03b#s4-4-transponder-controls | Back during code selection: to mode selection; Back during mode selection: to the top level. | std | sourced | medium |
| CNS-123 | 02177-03b#s4-4-transponder-controls | A code is completed with the softkeys or with the FMS knob, not with both. | std | sourced | medium |
| CNS-124 | 02177-03b#s4-4-transponder-controls | Ident in mode or code selection: sends the identification and returns to the top level. | std | sourced | medium |
| CNS-125 | 02177-03b#s4-4-transponder-controls | 45 seconds without an action on the transponder: back to the top level. | std | sourced | medium |
| CNS-126 | 02177-03b#s4-4-standby-mode-manual | Standby: powered, codes can be entered, no replies and no squitters; code and STBY white. | std | sourced | medium |
| CNS-127 | 02177-03b#s4-4-standby-mode-manual | Standby: ident is refused. | std | sourced | medium |
| CNS-128 | 02177-03b#s4-4-manual-on-mode | On: replies and squitters without altitude; code and On green in the air, white on the ground. | std | sourced | medium |
| CNS-129 | 02177-03b#s4-4-manual-on-mode | On the ground (On or ALT) the transponder leaves all-call interrogations unanswered, those of mode A, of mode C and of mode S. | std | sourced | medium |
| CNS-130 | 02177-03b#s4-4-altitude-mode | ALT: replies and squitters with pressure altitude; code and ALT green in the air, white on the ground. | std | sourced | medium |
| CNS-131 | 02177-03b#s4-4-reply-status | White R in the reply field, for a moment, at each reply to an interrogation. | std | sourced | medium |
| CNS-132 | 02177-03b#s4-4-vfr-code | VFR softkey: preset code 1200 at once; pressed again: the former code. | std | sourced | medium |
| CNS-133 | 02177-03b#s4-4-entering-a-transponder-code-with-softkeys | Code by softkeys: more than 10 seconds between two digits cancels the entry and restores the former code. | std | sourced | medium |
| CNS-134 | 02177-03b#s4-4-entering-a-transponder-code-with-softkeys | Code by softkeys: it takes effect when five seconds have gone by since the fourth digit. | std | sourced | medium |
| CNS-135 | 02177-03b#s4-4-entering-a-transponder-code-with-the-pfd-fms-knob | Code by the FMS knob: small knob the first two digits, large knob to the next field, small knob the last two, ENT completes. | std | sourced | medium |
| CNS-136 | 02177-03b#s4-4-entering-a-transponder-code-with-the-pfd-fms-knob | Code by the FMS knob: CLR or a push of the small knob before completion restores the former code. | std | sourced | medium |
| CNS-137 | 02177-03b#s4-4-entering-a-transponder-code-with-the-pfd-fms-knob | Code by the FMS knob: active 10 seconds after the entry is finished, without ENT. | std | sourced | medium |
| CNS-138 | 02177-03b#s4-4-ident-function | Ident: green 'Ident' in the mode field for 18 seconds. | std | sourced | medium |
| CNS-139 | 02177-03b#s4-4-ident-function | The Ident softkey is on every level of the transponder softkeys and on the top level. | std | sourced | medium |
| CNS-140 | 02177-03b#s4-4-flight-id-reporting | Flight ID is entered in the references window: small knob characters, large knob to the field, ENT completes; at most seven characters. It is also always shown on the flight display (PFD-230) | std | sourced | medium |
| CNS-141 | 02177-03b#s4-4-flight-id-reporting | Flight ID: a space is removed when the entry is completed. | std | sourced | medium |
| CNS-142 | 02177-03b#s4-4-entering-a-flight-id | Flight ID: CLR restores the former one; the FMS knob counter-clockwise moves the cursor back one place per detent. | std | sourced | medium |
| CNS-143 | 02177-03b#s4-5-power-application | Power-up: all lamps of the audio panel lit for about two seconds (self-test). | std | sourced | low |
| CNS-144 | 02177-03b#s4-5-power-application | After the self-test the former settings return, except speaker and intercom, which are always on. | std | sourced | low |
| CNS-145 | 02177-03b#s4-5-mono-stereo-headsets | A mono headset hears the left channel only, in both ears. | std | sourced | low |
| CNS-146 | 02177-03b#s4-5-3d-audio | 3D audio with one COM: heard at 12 o'clock. | std | sourced | low |
| CNS-147 | 02177-03b#s4-5-3d-audio | 3D audio with both COMs: COM1 at 11 o'clock, COM2 at 1 o'clock. | std | sourced | low |
| CNS-148 | 02177-03b#s4-5-3d-audio | 3D audio only for COM audio of the pilot and copilot; alerts, side-tones and intercom are equal in both ears. | std | sourced | low |
| CNS-149 | 02177-03b#s4-5-3d-audio | 3D audio turned on: voice "3D audio left" in the left ear, then "3D audio right" in the right ear. | std | sourced | low |
| CNS-150 | 02177-03b#s4-5-enabling-disabling-3d-audio | 'Aux - System Setup 2', box 'Audio Configuration': Pilot 3D Audio, Copilot 3D Audio, Off or On. | std | sourced | low |
| CNS-151 | 02177-03b#s4-5-swapping-left-right-audio | 'Audio Configuration': Pilot L-R Swap, Copilot L-R Swap, Off or On. | std | sourced | low |
| CNS-152 | 02177-03b#s4-5-speaker | Speaker audio is muted while transmitting. | std | sourced | low |
| CNS-153 | 02177-03b#s4-5-speaker | Switching the speaker off does not silence the alerts of the autopilot, of the traffic system and for altitude; it sounds them all the same. | std | sourced | low |
| CNS-154 | 02177-03b#s4-5-passenger-address-pa-mode | Passenger address on: every selected COM microphone inactive and all COM frequencies white; they return when it is turned off. | std | sourced | low |
| CNS-155 | 02177-03b#s4-5-intercom | Intercom lamps white; blue when connected wirelessly to a recording device. | std | sourced | low |
| CNS-156 | 02177-03b#s4-5-intercom | No intercom key ever cuts a pilot, left or right, off from the aircraft audio that is selected. | std | sourced | low |
| CNS-157 | 02177-03b#s4-5-intercom | Every active intercom position hears aircraft audio. | std | sourced | low |
| CNS-158 | 02177-03b#s4-5-intercom | Active intercom positions hear each other. | std | sourced | low |
| CNS-159 | 02177-03b#s4-5-intercom | Passengers always hear each other. | std | sourced | low |
| CNS-160 | 02177-03b#s4-5-intercom | Anything not named in these rules is not heard at that position. | std | sourced | low |
| CNS-161 | 02177-03b#s4-5-intercom | Intercom none lit, or only PILOT, or only COPLT: pilot and copilot hear radios and alerts; passengers hear passengers only. | std | sourced | low |
| CNS-162 | 02177-03b#s4-5-intercom | Intercom only PASS lit: pilot and copilot hear radios and alerts; passengers hear radios, alerts, passengers. | std | sourced | low |
| CNS-163 | 02177-03b#s4-5-intercom | Intercom PILOT and COPLT lit: they hear radios, alerts and each other; passengers hear passengers only. | std | sourced | low |
| CNS-164 | 02177-03b#s4-5-intercom | Intercom COPLT and PASS lit: pilot hears radios and alerts; copilot also passengers; passengers radios, alerts, copilot, passengers. | std | sourced | low |
| CNS-165 | 02177-03b#s4-5-intercom | Intercom PILOT and PASS lit: pilot hears radios, alerts, passengers; copilot radios and alerts; passengers radios, alerts, pilot, passengers. | std | sourced | low |
| CNS-166 | 02177-03b#s4-5-intercom | Intercom all lit: everyone hears radios, alerts and all others. | std | sourced | low |
| CNS-167 | 02177-03b#s4-5-intercom-volume-and-squelch | Audio panel cursor: the large knob starts and moves it (flashing lamp); after a few seconds without input it ends, and it starts at PILOT ICS each time. | std | sourced | low |
| CNS-168 | 02177-03b#s4-5-intercom-volume-and-squelch | Audio panel cursor: a push of the small knob ends it. | std | sourced | low |
| CNS-169 | 02177-03b#s4-5-intercom-volume-and-squelch | SQ lit: the small knob sets the squelch; VOL lit: the volume. MAN SQ on for manual, off for automatic squelch. | std | sourced | low |
| CNS-170 | 02177-03b#s4-5-pairing-a-bluetooth-device-with-the-audio-panel | Voice "Bluetooth discoverable" when the panel becomes discoverable, voice "Bluetooth paired" when paired. | std | sourced | low |
| CNS-171 | 02177-03b#s4-5-bluetooth-setup | A wireless device once paired connects by itself later. | std | sourced | low |
| CNS-172 | 02177-03b#s4-5-assigning-an-audio-source-to-the-bluetooth-device | The assignment of the wireless source to TEL, MUS1 or MUS2 stays through interruptions of the connection. | std | sourced | low |
| CNS-173 | 02177-03b#s4-5-assigning-an-audio-source-to-the-bluetooth-device | Wireless and wired audio have separate volumes and distributions. | std | sourced | low |
| CNS-174 | 02177-03b#s4-5-additional-bluetooth-control-functions | Wireless recording device connected: PILOT ICS lamp blue, all that the pilot hears is recorded. | std | sourced | low |
| CNS-175 | 02177-03b#s4-5-enabling-disabling-automatic-reconnect-of-a-paired-device | 'Aux - Connext Setup' page, box 'Paired Devices' with the columns Name, Status ('N/A' in the picture), Auto Reconnect; 'Enabled' or 'Disabled' is chosen with the small knob. | std | sourced | low |
| CNS-176 | 02177-03b#s4-5-removing-a-paired-device | 'Aux - Connext Setup' page: softkey Remove opens the window 'Are you sure you want to remove the selected device? The device will have to be manually paired to use again.' with 'Yes' (highlighted) or 'No'; ENT on 'Yes' removes the device. | std | sourced | low |
| CNS-177 | 02177-03b#s4-5-blue-select-mode | Distribution mode: the source chosen (TEL, MUS1 or MUS2) flashes blue, the intercom lamps of the positions that receive it are solid blue; the intercom keys add and remove positions. | std | sourced | low |
| CNS-178 | 02177-03b#s4-5-blue-select-mode | Distribution mode: the source is chosen with its key or with the large knob. | std | sourced | low |
| CNS-179 | 02177-03b#s4-5-blue-select-mode | Distribution mode ends with any other key, a push of the small knob, or after about ten seconds without input. | std | sourced | low |
| CNS-180 | 02177-03b#s4-5-clearance-recorder-and-player | Recorder: keeps up to 2.5 minutes in separate blocks and then overwrites the oldest. | std | sourced | low |
| CNS-181 | 02177-03b#s4-5-clearance-recorder-and-player | PLAY lamp lit while playing; playback also ends at the end of the recording. | std | sourced | low |
| CNS-182 | 02177-03b#s4-5-clearance-recorder-and-player | Power off clears the recordings. | std | sourced | low |
| CNS-183 | 02177-03b#s4-5-telephone-and-entertainment-inputs | Two stereo music inputs (3.5 mm jacks); they cannot be turned off altogether. | std | sourced | low |
| CNS-184 | 02177-03b#s4-5-music-input, 02177-02a#s4-5-music-input-1 | Non-flight audio is distributed by the distribution mode without regard to the intercom keys (the sentence that isolation affects music 1 is about an older audio panel). | std | sourced | low |
| CNS-185 | 02177-03b#s4-5-music-input-muting | Music is muted by radio and marker audio and returns gradually within one-half to four seconds. | std | sourced | low |
| CNS-186 | 02177-03b#s4-5-telephone-and-music-input-muting-enable-disable | Telephone and music are always muted during alerts. | std | sourced | low |
| CNS-188 | 02177-03b#s4-6-setting-the-audio-panel-during-preflight | Preflight: MAN SQ lit, squelch open, intercom keys lit, cursor to each source and level set, MAN SQ off. | std | sourced | medium |
| CNS-189 | 02177-03b#s4-7-audio-panel-fail-safe-operation | Audio panel failed: pilot's headset and microphone connected directly to COM1. | std | sourced | medium |
| CNS-190 | 02177-03b#s4-7-stuck-microphone | Push-to-talk stuck: transmission ends after 35 seconds; message on the flight display ("COM1 PTT - COM1 push-to-talk key is stuck."). | std | sourced | medium |
| CNS-191 | 02177-03b#s4-7-stuck-microphone | Push-to-talk stuck: the lamp of the MIC key flashes as long as the key is stuck. | std | sourced | medium |
| CNS-192 | 02177-03b#s4-7-stuck-microphone | With MIC1 and MIC2 both selected (split COM) the lamp over the stuck key flashes. | std | sourced | medium |
| CNS-193 | 02177-03b#s4-7-com-tuning-failure | COM tuning failure: 121.500 MHz tuned by itself in the radio that failed. | std | sourced | medium |
| CNS-194 | 02177-03b#s4-7-com-tuning-failure | COM tuning failure: depending on the failure a red X over the frequency. | std | sourced | medium |
| CNS-195 | 02177-03b#s4-7-transponder-failure, 02177-03b#fig-4-38 | Transponder failed: red X over the transponder box with 'XPDR FAIL' in it, as in SYS-092; system message 'XPDR1 FAIL'. The figure of the guide prints the digit in the box too. | std | sourced | medium |
| CNS-196 | 02177-03b#s4-7-reversionary-mode | DISPLAY BACKUP button selects reversionary mode. | std | sourced | medium |
| CNS-197 | 02177-03b#s4-4-entering-a-transponder-code-with-softkeys | Code by softkeys: leaving the digit keys before the fourth digit cancels the entry and restores the former code; after the fourth it goes on to its five seconds (our choice). | std | assumed | medium |
| CNS-198 | 02177-03b#s4-2-com-tuning-boxes | COM tuning box sign precedence: TX takes precedence over RX, and RX takes precedence over SQ (our choice). | std | assumed | medium |
| CNS-199 | 02177-03b#s4-4 | When the transponder reports switched off or running a self-test, the box shows `OFF` or `TEST` in white (not `XPDR FAIL`) and keeps mode, `VFR`, and code keys ready while `Ident` stays unavailable (our choice). | std | assumed | medium |
| CNS-200 | 02177-03b#s4-2-quick-tuning-and-activating-121-500-mhz, 02177-03b#s4-7-com-tuning-failure | When only one of a radio's active or standby frequencies cannot be told, only that frequency field is crossed out while the known frequency stays visible, and holding the COM transfer key for two seconds still tunes 121.500 MHz when the radio is reachable (our choice). | std | assumed | medium |
| CNS-201 | 02177-03b#s4-4-entering-a-transponder-code-with-the-pfd-fms-knob, 02177-03b#s4-4-transponder-controls | Code by the FMS knob: the first turn begins with the two digits that the code has there, the other two are missing until the cursor comes to them and then begin so too; after 77 comes 00. More than 10 seconds without a turn cancel a code that lacks digits; leaving the digit keys does the same to it, and a whole one goes on. While the knob enters a code its cursor stands on two digits, and the digit keys and BKSP are subdued; it does not change a code begun with them. The knob works the code from the key Code on until a window is opened, and again once no window is open. | std | assumed | medium |
| CNS-202 | 02177-03b#s4-1-pfd-controls-and-frequency-display, 02177-03b#fig-4-1 | The name of the facility is that of the radio selected for transmitting: the identifier of the airport and its service on that frequency. An airport is near up to 50 nautical miles away; the database is asked again when the aircraft has gone 1 nautical mile, or 1 second after it could not be read. While it is not known which radio transmits, where the aircraft is or what the database has, there is no name. | std | assumed | medium |
| CNS-203 | 02177-03b#s4-2-com-tuning-boxes, 02177-03b#s4-3-nav-tuning-boxes | A click of a volume knob is one percent. The knob and its push work on the radio in the tuning box. The volume is shown whenever the knob is turned, also where it can go no further. Volume, squelch and identifier are asked of the radio like a frequency: what was asked for is shown at once, and for a second at most when the radio does not say that it has done it. What a radio does not tell of itself is not asked of it. | std | assumed | medium |
| CNS-204 | 02177-03b#tab-4-1, 02177-03b#s4-3-auto-tuning-nav-frequencies-on-approach-activation | The radios are tuned for an approach once, in the step in which it comes into the active flight plan or is activated, with vectors to the final course too. The frequency is that of the localizer or the VOR by which its final course is flown. An approach that comes with a stored flight plan counts as loaded; one that is loaded into a stored flight plan tunes nothing until that is flown. Nothing is tuned for an approach by satellites, by an NDB or by sight, nor where the database does not tell the frequency, and a radio that cannot be reached then is not tuned later. | std | assumed | medium |
| CNS-205 | 02177-02a#s4-5-split-com-mode | Split COM: COM1 MIC and COM2 MIC pressed together give the pilot COM1 and the copilot COM2 for transmitting; the lamps of both keys are lit, and each flashes with the push-to-talk key of its pilot. Either of the two keys pressed alone ends it. | std | sourced | medium |
| CNS-206 | 02177-03b#s4-1-audio-panel-controls, 02177-02a#s4-5-split-com-mode | A receiver that came with its MIC key goes with it when the other MIC key is pressed; one that the crew selected with the COM key stays. Two MIC keys are pressed together when one is pressed while the other is still held; one that is pressed alone afterwards selects its own radio. Where the simulator has an audio panel of its own, what that says anew of the radio selected for transmitting counts like a MIC key, and what it only repeats does not (our choice). | std | assumed | medium |
| CNS-207 | 02177-03b#s4-1-audio-panel-controls, 02177-03b#s4-5-passenger-address-pa-mode | SPKR/PA and PILOT ICS do what a press does when they are let go within two seconds, and what holding them does after two seconds, without the other; held again for so long they end it. While the passenger address is on the lamps of the MIC keys are dark, and a MIC key chooses the radio for afterwards (our choice). | std | assumed | medium |
| CNS-208 | 02177-03b#s4-5-intercom-volume-and-squelch, 02177-03b#s4-6-setting-the-audio-panel-during-preflight, 02177-02a#s4-5-intercom-volume-and-squelch, 02177-02a#s4-5-adjusting-speaker-volume | The cursor of the audio panel goes from PILOT ICS over COPLT ICS, PASS ICS, SPKR, MKR, COM1, COM2, NAV1, NAV2, TEL and MUS1 to MUS2 and around, whether their lamps are lit or not. The first click only brings it, and it goes five seconds after the last turn of either ring. Without it the small knob works on PILOT ICS. A click is five percent. The volumes of COM and NAV are those that the displays show, and the knob does not reach that of a radio whose display is dark (our choice). | std | assumed | low |
| CNS-209 | 02177-03b#s4-1-audio-panel-controls, 02177-03b#s4-5-intercom-volume-and-squelch | With MAN SQ lit and no cursor each push of the small knob changes between VOL and SQ, and the distribution mode needs MAN SQ dark. With SQ lit the small knob sets the one squelch of the intercom, whatever is marked; at nothing it is open. MAN SQ pressed again brings VOL back, and what was set is kept (our choice). | std | assumed | low |
| CNS-210 | 02177-03b#s4-5-blue-select-mode, 02177-02a#s4-5-blue-select-mode | The distribution mode begins with TEL, and the large knob goes from TEL over MUS1 to MUS2 and around. The small knob sets the volume of the source. A source is chosen there without being turned on. The key that ends the mode does its own work too (our choice). | std | assumed | low |
| CNS-211 | 02177-03b#s4-5-power-application, 02177-03b#s4-7-audio-panel-fail-safe-operation | The audio panel works without the displays. It does not work with less than 9 V or when it reports that it has failed; one of whose supply nothing is known works. While it does not work its lamps are dark, its keys do nothing, and only the pilot can transmit, on COM1. When it works again the choices of the crew and the volumes are there again; the speaker and the intercom are on, the passenger address is off, and the recordings are gone. At the very first COM1 MIC, COM1, the speaker and the intercom are on, each volume is at one half, and all places hear TEL, MUS1 and MUS2 (our choice). | std | assumed | medium |
| CNS-212 | 02177-03b#s4-5-clearance-recorder-and-player | A block of the recorder is what the radio selected for transmitting receives without a break. There are 64 blocks at most. The oldest one loses its beginning first. PLAY pressed while the oldest one plays begins that anew. It stops playing too when only a radio says that it transmits. When the clock of the simulator is set the recordings go (our choice). | std | assumed | low |
| CNS-213 | 02177-03b#s4-1-audio-panel-controls | What flashes on the audio panel is lit for half a second and dark for half a second. Each begun eighth of the full scale lights a segment of the level bar (our choice). | std | assumed | low |
| CNS-214 | 02177-03b#s4-1-audio-panel-controls, 02177-03b#s4-7-stuck-microphone | The push-to-talk key of either pilot works on the radio of the MIC key that is lit. The 35 seconds after which the radio stops count from the press, and the lamp flashes on after them (our choice). | std | assumed | medium |
| CNS-215 | 02177-03b#s4-1-audio-panel-controls | The lit lamp of a MIC key also flashes while its radio says that it transmits, when nobody tells of a push-to-talk key (our choice). | std | assumed | low |
| CNS-216 | 02177-03b#s4-5-3d-audio, 02177-03b#s4-5-speaker, 02177-03b#s4-5-passenger-address-pa-mode | With 3D audio a COM that comes from one side is half as loud in the ear of the other side. The speaker sounds the alerts of the autopilot, of the traffic system and for altitude at full level also while somebody transmits, and it is quiet for everything else for as long as a radio transmits or the crew talks to the passengers; it has their voice at full level then, also with SPKR dark, and nobody has it in the headsets but over the intercom. Who transmits hears the own voice at the volume of the own ICS. A recording is heard where the radios are. The speaker has neither TEL nor music (our choice). | std | assumed | low |
| CNS-217 | 02177-03b#s4-5-intercom | Whether the copilot hears the radios and the alerts while COPLT ICS is dark, and whether the passengers hear the alerts with the radios, is a value of the aircraft (our choice). In this one both do. | std | derived | low |
| CNS-218 | 02177-03b#s4-1-pfd-controls-and-frequency-display, 02177-02a#s4-5-split-com-mode, 02177-03b#s4-5-passenger-address-pa-mode | With split COM the facility named is that of COM1, on which the pilot talks. While the crew talks to the passengers no facility is named (our choice). | std | assumed | low |
| CNS-219 | 02177-02a#s4-5-split-com-mode | With split COM the active frequencies of COM1 and COM2 are both green. | std | sourced | medium |
| CNS-220 | 02177-03b#s4-7-audio-panel-fail-safe-operation | While the audio panel does not work the active frequency of COM1 is green (our choice). | std | assumed | low |
| CNS-221 | 02177-03b#s4-2-com-tuning-boxes | 'TX' is there while a push-to-talk key works on a radio that does not tell whether it transmits (our choice). | std | assumed | low |
| CNS-222 | 02177-03b#s4-7-stuck-microphone | The message of a stuck push-to-talk key comes when its radio stops, or would stop if the other pilot did not talk on it too. It also comes for a radio whose display is dark, which goes on transmitting. The 35 seconds count for the key of each pilot by itself, and go on when the crew chooses the other radio meanwhile. For a radio that transmits while nobody tells of such a key they count from when it began (our choice). | std | assumed | medium |
| MAP-001 | 02177-03b#s5-1 | A navigation mode annunciation tells which sensor gives the course data (for example GPS, VOR) and, for GPS, the phase of the flight plan. Phases: Departure `DPRT`, Terminal `TERM`, Enroute `ENR`, Oceanic `OCN`, RNAV approach `LNAV`, `LNAV+V`, `L/VNAV`, `LP`, `LP+V`, `LPV`, visual approach `VISUAL`, missed approach `MAPR` | std | sourced | medium |
| MAP-002 | 02177-03b#s5-1 | The PFD can show a small version of the navigation map in one of two places: the Inset Map or the HSI Map; either is called the PFD Map | std | sourced | medium |
| MAP-003 | 02177-03b#s5-1 | The Inset Map stands at the bottom left of the PFD, in reversionary mode at the bottom right | std | sourced | medium |
| MAP-004 | 02177-03b#s5-1 | The HSI Map is drawn in the centre of the HSI | std | sourced | medium |
| MAP-005 | 02177-03b#s5-1 | PFD softkeys: `Map/HSI`, then `Layout`, then `Inset Map` or `HSI Map` shows the PFD Map in that place | std | sourced | medium |
| MAP-006 | 02177-03b#s5-1 | PFD softkeys: `Map/HSI`, `Layout`, `Map Off` removes the PFD Map | std | sourced | medium |
| MAP-007 | 02177-03b#s5-1 | The page `Map - Navigation Map` shows airspaces, airways, airports, VORs, borders, lakes, highways and cities, the height of the ground as shading, and weather, traffic and terrain hazards | std | sourced | medium |
| MAP-008 | 02177-03b#s5-1 | The amount of data on the PFD Map is reduced with `Map/HSI`, then `Detail`; on the MFD map with the `Detail` softkey | std | sourced | medium |
| MAP-009 | 02177-03b#s5-1 | The map has three orientations with the labels `NORTH UP`, `TRK UP`, `HDG UP` | std | sourced | medium |
| MAP-010 | 02177-03b#s5-1 | An aircraft icon stands on the map at the calculated present position | std | sourced | medium |
| MAP-011 | 02177-03b#s5-1 | Of the legs of the flight plan the active one is magenta, the others are white | std | sourced | medium |
| MAP-012 | 02177-03b#s5-1 | The map has 28 ranges; the smallest is 250 feet, the largest 1000 nm | std | sourced | medium |
| MAP-013 | 02177-03b#s5-1 | The range counts from the aircraft icon as far as the range ring, which is about halfway to the top edge of the map. It is written on the upper left part of the ring | std | sourced | medium |
| MAP-014 | 02177-03b#s5-1 | On any map, joystick counter-clockwise zooms in (-, range smaller), clockwise zooms out (+, range larger); one click is one range step | std | sourced | medium |
| MAP-015 | 02177-03b#s5-1 | At the bottom right of the PFD open the windows `Direct To`, `Flight Plan`, `Procedures` and `Nearest Airports` | std | sourced | medium |
| MAP-016 | 02177-03b#s5-1 | Only one of these windows is shown at a time in that PFD corner: `Direct To`, `Flight Plan`, `Procedures`, `Nearest Airports`, `References` | std | sourced | medium |
| MAP-017 | 02177-03b#s5-1 | The PFD shows on the HSI the navigation mode and a current track indicator (magenta diamond on the compass rose), with either map layout | std | sourced | medium |
| MAP-018 | 02177-03b#s5-1 | With the HSI Map on, the CDI is a horizontal bar in a box above the rose, with the source (`GPS`) at its left and the phase (`TERM`) at its right | std | sourced | medium |
| MAP-019 | 02177-03b#s5-1 | PFD Inset Map: x 0..240, y 483..711, grey frame, ring centre x 120, y 596, radius 90 px; orientation box and range box at its upper left | std | sourced | medium |
| MAP-020 | 02177-03b#s5-1 | PFD windows: x 719..1023, y 491..711, light grey rounded frame, title cyan and centred with a white rule beneath | std | sourced | medium |
| MAP-021 | 02177-03b#s5-1 | The navigation map shows: navigation data bar and page title at the top centre, orientation label at the upper left, range on the ring, active leg, aircraft icon, aviation, geographic, topographic and hazard data | std | sourced | medium |
| MAP-022 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Navigation status box, top centre of the PFD: two fields. Left: the active leg (one waypoint for a direct-to, `FROM symbol TO` for a leg) or a flight plan annunciation | std | sourced | medium |
| MAP-023 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | A turn annunciation in the left field has the form `Turn right to 021˚ in 8 seconds` | std | sourced | medium |
| MAP-024 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Right field of the status box: how far away (`DIS`) and in which direction (`BRG`) the next waypoint is, or a flight plan annunciation such as `TOD within 1 minute` | std | sourced | medium |
| MAP-025 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, active leg: a magenta arrow to the right, about 25 x 11 px, between the two waypoints | std | sourced | medium |
| MAP-026 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, direct-to: a magenta letter D with an arrow through it to the right, about 23 x 15 px | std | sourced | medium |
| MAP-027 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, right procedure turn (27 x 11 px): magenta line with a small square for the fix near its left end; from the middle a loop goes up to the right and comes back to the line; the loop is above the line | std | assumed | medium |
| MAP-028 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, left procedure turn: the same with the loop below the line | std | assumed | medium |
| MAP-029 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, right holding pattern (27 x 11 px): magenta racetrack below its line; the line runs a little beyond both ends; the square for the fix is on the line near the right end | std | assumed | medium |
| MAP-030 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, left holding pattern: the same with the racetrack above the line | std | assumed | medium |
| MAP-031 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, vector to final: the letters `vtf` in magenta | std | sourced | medium |
| MAP-032 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, right DME arc or radius-to-fix leg (22 x 12 px): thick magenta arrow that goes up, to the right and down | std | assumed | medium |
| MAP-033 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Status box symbol, left DME arc or radius-to-fix leg: thick magenta arrow that goes down, to the right and up | std | assumed | medium |
| MAP-034 | 02177-03b#s5-1, 02177-03b#fig-4-1, 02177-03b#fig-5-83 | Layout of the full navigation map on the 1024 x 768 display: engine strip x 0..151; map x 152..1023, y 56..738; softkey bar y 738..768 with 12 keys, the first 87 px wide and the others 85; radio boxes at both sides of the title box x 250..772, y 0..55 | std | derived | medium |
| MAP-035 | 02177-03b#s5-1 | Range ring on the full map: white circle, 2 px, centre x 587, y 393, radius 174 px; the aircraft is in its centre | std | sourced | medium |
| MAP-036 | 02177-03b#s5-1 | Range box: white rounded frame, 2 px, dark ground, cyan figure with smaller unit (`25NM`), about 49 x 23 px, centre x 458, y 269, on the ring | std | sourced | medium |
| MAP-037 | 02177-03b#s5-1 | Orientation box: cyan letters in a grey rounded frame at the upper left of the map, x 152..239, y 57..73; below it a light grey north arrow with `N`, about 36 x 42 px, centre x 177, y 100 | std | sourced | medium |
| MAP-038 | 02177-03b#s5-1 | Title of the page: cyan, centred in the title box at y 41; data fields above it at y 15 with light grey labels and magenta values, smaller units | std | sourced | medium |
| MAP-039 | 02177-03b#s5-1 | Pages with a column of boxes at the right have the map at x 152..740 with the ring centre x 446; flight plan pages have the map at x 152..590 with the ring centre x 373; radius 174 px in both | std | sourced | medium |
| MAP-040 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | The navigation data bar at the top of the MFD has four data fields, each with one item of the list; default from left to right `GS`, `DTK`, `TRK`, `ETE` | std | sourced | medium |
| MAP-041 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `BRG` bearing | std | sourced | medium |
| MAP-042 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `DEST` identifier of the destination airport | std | sourced | medium |
| MAP-043 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `DIS` distance | std | sourced | medium |
| MAP-044 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `DTG` distance to go to the destination | std | sourced | medium |
| MAP-045 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `DTK` desired track | std | sourced | medium |
| MAP-046 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `END` endurance | std | sourced | medium |
| MAP-047 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `ENR` estimated time enroute to the final destination | std | sourced | medium |
| MAP-048 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `ESA` enroute safe altitude | std | sourced | medium |
| MAP-049 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `ETA` estimated time of arrival | std | sourced | medium |
| MAP-050 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `ETE` estimated time enroute | std | sourced | medium |
| MAP-051 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `FLT` flight timer | std | sourced | medium |
| MAP-052 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `FOB` fuel on board | std | sourced | medium |
| MAP-053 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `FOD` fuel over destination | std | sourced | medium |
| MAP-054 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `GS` groundspeed | std | sourced | medium |
| MAP-055 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `ISA` temperature at standard pressure | std | sourced | medium |
| MAP-056 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `MSA` minimum safe altitude | std | sourced | medium |
| MAP-057 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `TAS` true airspeed | std | sourced | medium |
| MAP-058 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `TKE` track angle error | std | sourced | medium |
| MAP-059 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `TRK` track | std | sourced | medium |
| MAP-060 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `VSR` vertical speed required | std | sourced | medium |
| MAP-061 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Data bar item `XTK` cross-track error | std | sourced | medium |
| MAP-062 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | `MSA` is the highest grid minimum off-route altitude inside a 10 mile square around the aircraft, aligned to the cardinal directions; it stays 1,000 ft clear of the ground, and in the U.S. 2,000 ft where the terrain is designated as mountainous | std | sourced | medium |
| MAP-063 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar | Without grid altitude data in the database there is no `MSA` value | std | sourced | medium |
| MAP-064 | 02177-03b#s5-1-changing-a-field-in-the-mfd-navigation-data-bar | The fields are changed on the page `Aux - System Setup 1`, box `MFD Data Bar Fields`: push the FMS knob for a flashing cursor, large knob chooses the field number, small knob opens and scrolls the list, `ENT` accepts | std | sourced | medium |
| MAP-065 | 02177-03b#s5-1-changing-a-field-in-the-mfd-navigation-data-bar | Softkey `Defaults` on that page puts the default back into every field | std | sourced | medium |
| MAP-066 | 02177-03b#s5-2 | Most maps can show: airports, navaids, user waypoints, airspaces, airways, land data with names; map range; wind; orientation; icons of enabled features; aircraft icon; obstacles; map pointer information; fuel range ring; flight plan legs; track vector; terrain; topographic scale | std | sourced | medium |
| MAP-067 | 02177-03b#s5-2 | The map rules of this section hold for: all `Map` pages, all `WPT` pages, `Aux - Trip Planning`, all `FPL` pages, all `NRST` pages, the `Direct To` window, the PFD maps and the procedure loading pages | std | sourced | medium |
| MAP-068 | 02177-03b#s5-2-map-orientation | The map tells its orientation at the top left | std | sourced | medium |
| MAP-069 | 02177-03b#s5-2-map-orientation | Orientation `North up` (label `NORTH UP`): top of the map is north; this is the default | std | sourced | medium |
| MAP-070 | 02177-03b#s5-2-map-orientation | Orientation `Track up` (label `TRK UP`): top of the map is the current ground track | std | sourced | medium |
| MAP-071 | 02177-03b#s5-2-map-orientation | Orientation `Heading up` (label `HDG UP`): top of the map is the current heading | std | sourced | medium |
| MAP-072 | 02177-03b#s5-2-map-orientation | Setting `North Up Above`: the map turns to north up by itself when its range reaches the chosen range | std | sourced | medium |
| MAP-073 | 02177-03b#s5-2-map-orientation | While panning, or while looking at legs of the active plan, in an orientation other than north up, the map shows neither the orientation nor the wind | std | sourced | medium |
| MAP-074 | 02177-03b#s5-2-changing-the-orientation-for-map-displays | `MENU` on the navigation map opens the page menu with the cursor flashing on `Map Settings` | std | sourced | medium |
| MAP-075 | 02177-03b#s5-2-changing-the-orientation-for-map-displays | Page menu of the navigation map, in order: `Map Settings`; `Declutter (Current Detail All)`; `Measure Bearing/Distance`; `Clear Stormscope® Lightning`; `Chart Mode On`; `Show VSD`. Below: `Press the FMS CRSR knob to return to base page` | std | sourced | medium |
| MAP-077 | 02177-03b#s5-2-changing-the-orientation-for-map-displays, 02177-03b#fig-5-8 | `ENT` on `Map Settings` opens the window `Map Settings` at the right side of the MFD, with a `Group` box on top and below it the fields of the group. Footer: `Press FMS Knob To Return` | std | sourced | medium |
| MAP-078 | 02177-03b#s5-2-map-orientation | Fields of the `Map` group, in order: `Orientation`; `North Up Above` on/off + range; `Terrain Display` off/kind + range; `Topo Scale`; `Point Obstacle` on/off + range; `Wire Obstacle` on/off + range; `Auto Zoom` on/off + displays; `Max Look FWD`; `Min Look FWD`; `Time Out`; `Track Vector` on/off + time; `Select ALT Arc`; `Wind Vector`; `Fuel Range (RSV)` on/off + time; `Field of View` | std | sourced | medium |
| MAP-079 | 02177-03b#s5-2-map-orientation | Values seen in the `Map` group: `North up`; `North Up Above` Off 1000NM; `Terrain Display` Off 1000NM; `Topo Scale` Off; obstacles Off 10NM; `Auto Zoom` Off All; 30min; 5min; 0min; `Track Vector` Off 60 sec; arc Off; wind Off; `Fuel Range (RSV)` Off 0+45; `Field of View` Off | std | sourced | medium |
| MAP-080 | 02177-03b#s5-2-changing-the-orientation-for-map-displays | Order of keys to change the orientation: `MENU`, `ENT`, choose group `Map`, `ENT`, small knob to the value, `ENT`, push the knob to go back to the map | std | sourced | medium |
| MAP-081 | 02177-03b#s5-2-map-orientation, 02177-03b#fig-8-1 | Softkeys on `Map - Navigation Map`: `Map Opt` 3, `Detail` 10 with its value after the label, `Charts` 11, `Checklist` 12 | std | sourced | medium |
| MAP-082 | 02177-03b#s5-2-map-orientation | Softkey look: white label; a key that is on has a green bar under the label, a key that is off a grey bar; a key without function now is dark grey | std | sourced | medium |
| MAP-083 | 02177-03b#s5-2-map-orientation | Menu and settings windows open at the right side of the MFD, about x 730..1021, grey ground (#474B4A), light frame, group boxes with a thin rounded line and the title set in the line; cursor: cyan block (#9AD7DA) with black letters | std | sourced | medium |
| MAP-084 | 02177-03b#s5-2-map-orientation | A field with more values shows a green triangle on the side where the small knob finds more, a grey one where not | std | sourced | medium |
| MAP-085 | 02177-03b#s5-2-enabling-disabling-north-up-above-and-selecting-the-minimum | `North Up Above` is set in two steps: `On`/`Off`, `ENT` moves the cursor to the range field, small knob chooses the range, `ENT` | std | sourced | medium |
| MAP-086 | 02177-03b#s5-2-auto-zoom | With auto zoom on, the word `AUTO` stands over the range in the range box | std | sourced | medium |
| MAP-087 | 02177-03b#s5-2-auto-zoom | Auto zoom sets the smallest range that shows the active waypoint clearly | std | sourced | medium |
| MAP-088 | 02177-03b#s5-2-auto-zoom | Turning the joystick sets auto zoom aside. It comes back with a new active waypoint, with a terrain or traffic alert, at takeoff, or when the time-out runs out | std | sourced | medium |
| MAP-089 | 02177-03b#s5-2-auto-zoom | As long as the map pointer is out, auto zoom rests | std | sourced | medium |
| MAP-090 | 02177-03b#s5-2-auto-zoom | On a terrain caution or warning all maps go to the smallest range that shows the possible impact areas | std | sourced | medium |
| MAP-091 | 02177-03b#s5-2-auto-zoom | On a new traffic advisory every map that shows traffic advisories goes to the smallest range that shows the advisory | std | sourced | medium |
| MAP-092 | 02177-03b#s5-2-auto-zoom | When the terrain or traffic alert ends, the map goes back to the auto zoom range for the active waypoint | std | sourced | medium |
| MAP-093 | 02177-03b#s5-2-auto-zoom | Auto zoom is switched on and off separately for the PFD and the MFD: values `MFD`, `PFD`, `All` | std | sourced | medium |
| MAP-094 | 02177-03b#s5-2-auto-zoom | `Max Look FWD` and `Min Look FWD` limit the range of auto zoom by the distance the aircraft covers in that time at its ground speed | std | sourced | medium |
| MAP-095 | 02177-03b#s5-2-auto-zoom | `Max Look FWD` is 0 to 999 minutes; 0 means the longest range, 1000 nm | std | sourced | medium |
| MAP-096 | 02177-03b#s5-2-auto-zoom | `Min Look FWD` is 0 to 99 minutes; 0 means 1.5 nm | std | sourced | medium |
| MAP-097 | 02177-03b#s5-2-auto-zoom | `Time Out` is 0 to 99 minutes: how long a manual range stays; 0 means that the manual range never times out | std | sourced | medium |
| MAP-098 | 02177-03b#s5-2-auto-zoom | Order of the auto zoom fields: on/off, displays, `Max Look FWD`, `Min Look FWD`, `Time Out`; `ENT` moves to the next | std | sourced | medium |
| MAP-099 | 02177-03b#s5-2-map-panning | Pushing the joystick starts panning: a flashing map pointer comes up | std | sourced | medium |
| MAP-100 | 02177-03b#s5-2-map-panning | Panning can: show parts outside the range, highlight and select places, show data of an airport, navaid or user waypoint, designate places for the flight plan, create user waypoints, measure, and show obstacle, airspace and airway data | std | sourced | medium |
| MAP-101 | 02177-03b#s5-2-map-panning | While panning, a box at the top of the map gives latitude and longitude of the pointer, bearing and distance from the aircraft, and ground elevation: labels `DIS`, `BRG`, `ELEV` | std | sourced | medium |
| MAP-102 | 02177-03b#s5-2-map-panning | After about 60 seconds without pointer movement the map goes back to the aircraft position and the pointer goes away | std | sourced | medium |
| MAP-103 | 02177-03b#s5-2-map-panning | An object under the pointer has its name highlighted, also a name that the map had left out, and its data is displayed | std | sourced | medium |
| MAP-104 | 02177-03b#s5-2-map-panning | Moving the joystick moves the pointer; the map moves when the pointer goes past its edge; a second push of the joystick removes the pointer and centres the map on the aircraft | std | sourced | medium |
| MAP-105 | 02177-03b#s5-2-reviewing-information-for-an-airport-navaid-or-user-waypoint | `ENT` with the pointer on a waypoint opens the information page of the waypoint; `Go Back` softkey, `CLR` or `ENT` returns to the navigation map | std | sourced | medium |
| MAP-106 | 02177-03b#s5-2-reviewing-information-for-an-airport-navaid-or-user-waypoint | An airspace boundary under the pointer is highlighted, and a box beside the pointer gives name, class, ceiling and floor in feet MSL | std | sourced | medium |
| MAP-107 | 02177-03b#s5-2-reviewing-information-for-a-special-use-or-controlled | `ENT` with the pointer on open ground inside an airspace opens an options menu with `Review Airspaces` highlighted; `ENT` opens the window `Information` for the airspace; FMS knob, `CLR` or `ENT` closes it | std | sourced | medium |
| MAP-108 | 02177-03b#s5-2-measuring-bearing-and-distance-between-any-two-points | `Measure Bearing/Distance` is in the page menu of the navigation map and of the IFR/VFR chart map pages only | std | sourced | medium |
| MAP-109 | 02177-03b#s5-2-measuring-bearing-and-distance | Measuring starts with the measure pointer at the aircraft position. The joystick moves it; a dashed line joins the start point and the pointer | std | sourced | medium |
| MAP-110 | 02177-03b#s5-2-measuring-bearing-and-distance | While measuring, a window along the top edge of the map tells of the pointer: latitude/longitude, bearing, distance and elevation | std | sourced | medium |
| MAP-111 | 02177-03b#s5-2-measuring-bearing-and-distance-between-any-two-points | `ENT` while measuring moves the start point to the pointer | std | sourced | medium |
| MAP-112 | 02177-03b#s5-2-measuring-bearing-and-distance-between-any-two-points | Measuring ends with a push of the joystick, or with `Stop Measuring` in the page menu and `ENT` | std | sourced | medium |
| MAP-113 | 02177-03b#s5-2-topography | All maps can show topographic colours by land elevation, as on a sectional chart | std | sourced | medium |
| MAP-114 | 02177-03b#s5-2-topography | The topographic range is the longest map range at which topographic colours are shown | std | sourced | medium |
| MAP-115 | 02177-03b#s5-2-topography | Without topographic data the navigation data stands on a black background (sampled dark grey, about #262A2D) | std | sourced | medium |
| MAP-116 | 02177-03b#s5-2-topography | Topographic colours can also be shown in the vertical situation inset at the bottom of the navigation map | std | sourced | medium |
| MAP-117 | 02177-03b#s5-2-topography | The PFD Inset Map and the HSI Map have the same topographic choice, separate from the MFD | std | sourced | medium |
| MAP-118 | 02177-03b#s5-2-topography | Topographic scale, at the lower right of the navigation map: a colour ladder with elevations, `ELEVATION`, `MAX` and `MIN` with the highest and lowest elevation on the map in feet | std | sourced | medium |
| MAP-119 | 02177-03b#s5-2-topography | Topographic colours: on the map a continuous ramp, not flat bands; each step of the scale shows the colour of its upper limit, linear between the heights. From the scale, top to bottom: above 27000 #C2C8CA; 10500 to 27000 #8F9598; 8000 to 10500 #934325; 6000 to 8000 #94502B; 3000 to 6000 #9B6532; 2000 to 3000 #C58E4A; 500 to 2000 #CBAA50; -500 to 500 #576B32; below -500 #96B64E (feet; the maker's newer pictures show #4A9892 on the glass below sea level) | std | derived | medium |
| MAP-120 | 02177-03b#s5-2-displaying-removing-topographic-data-on-mfd-map-displays | MFD: `Map Opt` softkey, then `TER` softkey: each press goes to the next value; `Topo` shows topographic data, `Off` removes it. The value stands on the softkey | std | sourced | medium |
| MAP-121 | 02177-03b#s5-2-displaying-removing-topographic-data-on-mfd-map-displays | The same choice is in `Map Settings`, group `Map`, field `Terrain Display` with `Topo` and `Off` (relative terrain: see the hazard part) | std | sourced | medium |
| MAP-122 | 02177-03b#s5-2-displaying-removing-topographic-data-on-the-pfd-map | PFD: `Map/HSI`, then `TER` until `Topo` or `Off` | std | sourced | medium |
| MAP-123 | 02177-03b#s5-2-selecting-a-topographical-data-range-terrain-display | `Terrain Display` range: 1 nm to 1000 nm, from a list opened with the small FMS knob | std | sourced | medium |
| MAP-124 | 02177-03b#s5-2-displaying-removing-the-topographic-scale-topo-scale | `Topo Scale` is `On` or `Off` in the group `Map` | std | sourced | medium |
| MAP-125 | 02177-03b#s5-2-map-display-symbols | Every type of symbol can be switched on or off, and the longest range at which it is drawn can be set. That range is compared with the range of the ring, not with the distance from the aircraft | std | sourced | medium |
| MAP-126 | 02177-03b#s5-2-land-symbols | Land group, `User Waypoint`: orange square with dark rim, about 12 px; default 25 nm, maximum 1000 nm | std | sourced | medium |
| MAP-127 | 02177-03b#s5-2-land-symbols | Land group, `Highways and Roads`: roads are grey lines, about 2 px, in the same shade as low altitude airways | std | sourced | medium |
| MAP-128 | 02177-03b#s5-2-land-symbols | Interstate Highway (Freeway): shield blue with grey head; default 50 nm, maximum 400 nm | std | sourced | medium |
| MAP-129 | 02177-03b#s5-2-land-symbols | International Highway (Freeway): grey rectangle with dark inner line and white rim; default 50 nm, maximum 400 nm | std | sourced | medium |
| MAP-130 | 02177-03b#s5-2-land-symbols | US Highway (National Highway): grey shield; default 15 nm, maximum 150 nm | std | sourced | medium |
| MAP-131 | 02177-03b#s5-2-land-symbols | State Highway (Local Highway): grey oval; default 2.5 nm, maximum 100 nm | std | sourced | medium |
| MAP-132 | 02177-03b#s5-2-land-symbols | Local Road: no route sign (N/A); default 4 nm, maximum 25 nm | std | sourced | medium |
| MAP-133 | 02177-03b#s5-2-land-symbols | Railroad: grey line with short cross ticks every 10 px or so; default 7.5 nm, maximum 25 nm | std | sourced | medium |
| MAP-134 | 02177-03b#s5-2-land-symbols | Large City (> 200,000): grey disc, 13 px (19 in the legend, which is enlarged); default 100 nm, maximum 1000 nm | std | sourced | medium |
| MAP-135 | 02177-03b#tab-5-2 | Medium City (> 50,000): grey disc, 9 px (13 in the legend); default 50 nm, maximum 400 nm | std | sourced | medium |
| MAP-136 | 02177-03b#tab-5-2 | Small City (> 5,000): grey disc, 7 px (9 to 10 in the legend); default 25 nm, maximum 100 nm | std | sourced | medium |
| MAP-137 | 02177-03b#tab-5-2 | State/Province boundary: thin white line; default 400 nm, maximum 1000 nm | std | sourced | medium |
| MAP-138 | 02177-03b#tab-5-2 | River/Lake: solid blue; default 75 nm, maximum 100 nm | std | sourced | medium |
| MAP-139 | 02177-03b#s5-2-land-symbols | Latitude/Longitude (`LAT/LON`): thin blue lines with the value in blue, form `N 39°10.00'`; default 1 nm, maximum 1000 nm | std | sourced | medium |
| MAP-140 | 02177-03b#tab-5-3 | Large Airport (longest runway ≥ 8100 ft): default 100 nm, maximum 1000 nm | std | sourced | medium |
| MAP-141 | 02177-03b#tab-5-3 | Medium Airport (longest runway shorter than 8100 ft and not shorter than 5000 ft; with a control tower also one shorter than 5000 ft): default 50 nm, maximum 400 nm | std | sourced | medium |
| MAP-142 | 02177-03b#tab-5-3 | Small Airport (longest runway < 5000 ft without control tower): default 25 nm, maximum 150 nm | std | sourced | medium |
| MAP-143 | 02177-03b#s5-2-aviation-symbols | Airport symbols of the table, on the map discs of 16 px (02177-03b#fig-5-83): magenta (#9D4389) and blue (#3E7EC8), each with a runway line, and both again with four short bars at the top, bottom, left and right (23 px in all). Blue: with control tower; magenta: without. The four bars: services available (02246-01t#fig-map-symbols-airports, 02246-01t#fig-map-symbols-airports-2) | std | sourced | medium |
| MAP-144 | 02177-03b#s5-2-map-display-symbols, 02177-03b#fig-5-27, 02177-03b#fig-5-29, 02177-03b#fig-5-83 | Further airport symbols of the table: magenta disc with a white `R`, `H` or `?`; magenta ring whose middle is transparent, so that the map shows in it, with and without the four bars. The ring is an airport without a control tower that has no paved runway, however long its runways are, with bars one that has services. One of which the database does not say what its runways are made of has the disc. An airport has the same sign on the maps, on its page and in the lists | std | derived | medium |
| MAP-145 | 02177-03b#tab-5-3 | Taxiways of the taxi diagram (setting `SafeTaxi`): default 1.5 nm, maximum 5 nm | std | sourced | medium |
| MAP-146 | 02177-03b#tab-5-3 | Runway Extension: dashed line from each runway end; default 7.5 nm, maximum 150 nm | std | sourced | medium |
| MAP-147 | 02177-03b#s5-2-aviation-symbols | Intersection (`INT`): cyan triangle with dark rim, about 13 x 7 px; default 25 nm, maximum 40 nm | std | sourced | medium |
| MAP-148 | 02177-03b#tab-5-3 | Non-directional Beacon (`NDB`): magenta dotted rings about a cross, 17 px; default 25 nm, maximum 50 nm | std | sourced | medium |
| MAP-149 | 02177-03b#s5-2-aviation-symbols | VOR (VOR, VOR/DME, DME, VORTAC, TACAN): five cyan symbols, 9 to 10 px (hexagon; hexagon in square; square; hexagon with three arms; the arms alone); default 50 nm, maximum 250 nm | std | sourced | medium |
| MAP-150 | 02177-03b#s5-2-map-display-symbols | VOR Compass Rose: `On`/`Off` only, no range; thin teal circle that belongs to the map and grows with its scale, radius 2.5 NM (measured at two ranges, about 43 and 29 px), ticks toward the middle and a line to magnetic north | std | sourced | medium |
| MAP-151 | 02177-03b#tab-5-3 | Visual Reporting Point (`VRP`): orange triangle in a dashed orange ring, 17 px; default 25 nm, maximum 40 nm | std | sourced | medium |
| MAP-152 | 02177-03b#tab-5-3 | Temporary Flight Restriction (`TFR`): yellow ring with a smaller ring inside; default 250 nm, maximum 1000 nm | std | sourced | medium |
| MAP-153 | 02177-03b#s5-2-aviation-symbols | VNAV Constraints: a callout with white rounded frame pointing to the waypoint, altitude in cyan with the bars of its constraint; default 1000 nm, maximum 1000 nm | std | sourced | medium |
| MAP-154 | 02177-03b#tab-5-3 | VNAV Constraints normally show manually modified constraints; the value `Show All` also shows auto-designated and published ones | std | sourced | medium |
| MAP-155 | 02177-03b#s5-2-airspace-symbols | Class B altitude label: ceiling over floor in hundreds of feet, blue, line between (`80` over `30`) | std | sourced | medium |
| MAP-156 | 02177-03b#s5-2-airspace-symbols | Class C altitude label: ceiling over floor, magenta, `SFC` for the surface (`53` over `SFC`) | std | sourced | medium |
| MAP-157 | 02177-03b#s5-2-airspace-symbols | Class D altitude label: ceiling alone in four blue corner brackets (`36`) | std | sourced | medium |
| MAP-158 | 02177-03b#s5-2-airspace-symbols | Place and range of the altitude labels are chosen by the system for the best display and least clutter | std | sourced | medium |
| MAP-159 | 02177-03b#s5-2-airspace-symbols | `CL B/TMA/AWY`: default 50 nm, maximum 150 nm | std | sourced | medium |
| MAP-160 | 02177-03b#s5-2-airspace-symbols | Class B: solid blue line, 2 px (about #487CBF) | std | sourced | medium |
| MAP-161 | 02177-03b#s5-2-airspace-symbols | Terminal manoeuvring area (outside the U.S.): solid blue line, 2 px, as class B | std | sourced | medium |
| MAP-162 | 02177-03b#s5-2-airspace-symbols | Airway as controlled airspace (outside the U.S.): solid magenta line, 2 px | std | sourced | medium |
| MAP-163 | 02177-03b#s5-2-airspace-symbols | `CL C/CTA`: default 50 nm, maximum 100 nm | std | sourced | medium |
| MAP-164 | 02177-03b#s5-2-airspace-symbols | Class C: solid magenta line, 2 px | std | sourced | medium |
| MAP-165 | 02177-03b#s5-2-airspace-symbols | Control area (outside the U.S.): solid blue line, 2 px | std | sourced | medium |
| MAP-166 | 02177-03b#s5-2-airspace-symbols | `CL A/D`: default 10 nm, maximum 100 nm | std | sourced | medium |
| MAP-167 | 02177-03b#s5-2-airspace-symbols | Terminal radar service area, controlled traffic region (outside the U.S.) and class A (outside the U.S.): solid magenta line, 2 px | std | sourced | medium |
| MAP-168 | 02177-03b#s5-2-airspace-symbols | Class D: dashed blue line, 1 px, dash 4 px, gap 4 px | std | sourced | medium |
| MAP-169 | 02177-03b#s5-2-airspace-symbols | Aerodrome traffic zone (outside the U.S.): solid blue line, 2 px | std | sourced | medium |
| MAP-170 | 02177-03b#s5-2-airspace-symbols | Traffic information zone (outside the U.S.): darker blue line, 2 px, with ticks to the inside every 4 px | std | sourced | medium |
| MAP-171 | 02177-03b#s5-2-airspace-symbols | `Restricted` (restricted and prohibited areas): blue line, 2 px, with ticks to the inside every 4 px; default 50 nm, maximum 100 nm | std | sourced | medium |
| MAP-172 | 02177-03b#s5-2-airspace-symbols | `MOA (Military)`: magenta line with ticks to the inside; default 50 nm, maximum 250 nm | std | sourced | medium |
| MAP-173 | 02177-03b#tab-5-4 | `Other`: default 50 nm, maximum 250 nm, for the six rows that follow | std | sourced | medium |
| MAP-174 | 02177-03b#s5-2-map-display-symbols | ADIZ: magenta line with two rows of dots inside | std | sourced | medium |
| MAP-175 | 02177-03b#s5-2-map-display-symbols | Alert area: magenta line with ticks | std | sourced | medium |
| MAP-176 | 02177-03b#s5-2-airspace-symbols | Class E (outside the U.S.): solid magenta line | std | sourced | medium |
| MAP-177 | 02177-03b#s5-2-airspace-symbols | Class G (outside the U.S.): dashed blue line | std | sourced | medium |
| MAP-178 | 02177-03b#s5-2-map-display-symbols | Temporary (outside the U.S.): solid blue line | std | sourced | medium |
| MAP-179 | 02177-03b#tab-5-4 | Danger, warning, unknown, special rules and training areas: blue line with ticks | std | sourced | medium |
| MAP-180 | 02177-03b#s5-2-airway-symbols | Low altitude airways are grey, in the shade of the roads | std | sourced | medium |
| MAP-181 | 02177-03b#s5-2-airway-symbols | High altitude airways are green | std | sourced | medium |
| MAP-182 | 02177-03b#s5-2-airway-symbols | With both kinds shown, high altitude airways are drawn over low altitude airways | std | sourced | medium |
| MAP-183 | 02177-03b#s5-2-airway-symbols | When airways are shown, their waypoints (VORs, NDBs, intersections) are shown too | std | sourced | medium |
| MAP-184 | 02177-03b#s5-2-airway-symbols | Airway names stand on the line in a light grey box with dark letters. `V` and `T` routes are low, `J` and `Q` routes are high | std | sourced | medium |
| MAP-185 | 02177-03b#s5-2-airway-symbols | Airway group, `Low ALT Airways` (V and T routes): on/off + range; default 50 nm, maximum 100 nm | std | sourced | medium |
| MAP-186 | 02177-03b#s5-2-airway-symbols | Airway group, `High ALT Airways` (J and Q routes): on/off + range; default 50 nm, maximum 100 nm | std | sourced | medium |
| MAP-187 | 02177-03b#s5-2-setting-up-the-land-aviation-airspace-or-airways-group-items | `Map Settings` has the groups `Map`, `Land`, `Aviation`, `Airspace`, `Airways` (and the groups of weather and traffic from other parts) | std | sourced | medium |
| MAP-188 | 02177-03b#s5-2-symbol-setup | `Runway Extension` draws the dashed lines only for the airports in the flight plan and only at or below the chosen range | std | sourced | medium |
| MAP-189 | 02177-03b#s5-2-symbol-setup | The HSI Map shows no intersections, cities, roads or latitude/longitude lines | std | sourced | medium |
| MAP-190 | 02177-03b#s5-2-setting-up-the-land-aviation-airspace-or-airways-group-items | In a group: large FMS knob to the field, small knob for the value, `ENT` accepts and moves to the next field, push of the knob goes back to the map | std | sourced | medium |
| MAP-191 | 02177-03b#fig-5-37 | Group `Airspace`, in order: `Smart Airspace`, `Airspace ALT LBL`, `CL B/TMA/AWY`, `CL C/CTA`, `CL A/D`, `Restricted`, `MOA (Military)`, `Other` | std | sourced | medium |
| MAP-192 | 02177-03b#s5-2-displaying-and-removing-airspace-altitude-labels | `Airspace ALT LBL` `On`/`Off` shows or removes the altitude labels | std | sourced | medium |
| MAP-193 | 02177-03b#s5-2-displaying-removing-airways | `Map Opt`, then `AWY`: the presses go `AWY On` (both), `AWY LO` (low only), `AWY HI` (high only), `AWY Off` | std | sourced | medium |
| MAP-194 | 02177-03b#s5-2-selecting-an-airway-range-low-alt-airways-or-high-alt | Airway range is chosen from a list in the group `Airways`; airways are drawn only at or below it | std | sourced | medium |
| MAP-195 | 02177-03b#s5-2-map-declutter | Declutter has four levels; the level stands on the `Detail` softkey (`All`, `3`, `2`, `1`) and beside the item `Declutter` in the page menu | std | sourced | medium |
| MAP-196 | 02177-03b#tab-5-6 | Removed at `Detail 1` only: data link radar precipitation, data link lightning, graphical METARs, airports, taxi diagram, runway labels, TFRs, restricted areas, MOA (Military) | std | sourced | medium |
| MAP-197 | 02177-03b#tab-5-6 | Removed at `Detail 2` and `Detail 1`: latitude/longitude grid, user waypoints and VRPs, class B/TMA/AWY, class C/CTA, class A/D, other airspaces/ADIZ, obstacles | std | sourced | medium |
| MAP-198 | 02177-03b#tab-5-6 | Removed at `Detail 2` and `Detail 1`: navaids and intersections, except those that define an airway that is shown | std | sourced | medium |
| MAP-199 | 02177-03b#tab-5-6 | Removed at `Detail 3`, `Detail 2` and `Detail 1`: cities, roads, railroads, state/province boundaries | std | sourced | medium |
| MAP-200 | 02177-03b#s5-2-map-declutter | Each press of `Detail` removes one more level of data; after the last level all data is back | std | sourced | medium |
| MAP-201 | 02177-03b#s5-2-decluttering-the-mfd-map-display | `ENT` on `Declutter` in the page menu applies the next level and goes back to the map | std | sourced | medium |
| MAP-202 | 02177-03b#s5-2-decluttering-the-pfd-map | PFD: `Map/HSI`, `Detail` steps the PFD Map; its level is separate from the MFD | std | sourced | medium |
| MAP-203 | 02177-03b#s5-2-additional-map-display-items | ARTCC or FSS frequency symbol: a radio mast in grey and black, about 20 x 27 px; shown when the nearest frequencies function is used | std | sourced | medium |
| MAP-204 | 02177-03b#s5-2-map-display-symbols | Map pointer symbol: white arrow with black rim, tip at the upper left, about 22 px | std | sourced | medium |
| MAP-205 | 02177-03b#s5-2-map-display-symbols | Measuring pointer symbol: the same arrow with a black box below it and the letters `SEL REF` in white | std | sourced | medium |
| MAP-206 | 02177-03b#s5-2-map-display-symbols | No-heading aircraft icon: a grey disc with a dark centre, about 37 px; replaces the icon when the position is valid and the heading is not | std | sourced | medium |
| MAP-207 | 02177-03b#tab-5-7 | Dead reckoning icon: without a valid GPS solution the aircraft icon has the letters `DR` over it in amber | std | sourced | medium |
| MAP-208 | 02177-03b#s5-2-track-vector | Track vector: solid cyan line from the aircraft to the predicted place | std | sourced | medium |
| MAP-209 | 02177-03b#s5-2-track-vector | Track vector times: 30 sec, 60 sec (default), 2 min, 5 min, 10 min, 20 min | std | sourced | medium |
| MAP-210 | 02177-03b#s5-2-track-vector | Set to 30 or 60 seconds, the track vector bends with a turn, through 90 degrees at most; set to 2, 5, 10 or 20 minutes it is always straight | std | sourced | medium |
| MAP-211 | 02177-03b#s5-2-selected-altitude-intercept-arc | Selected altitude intercept arc: cyan arc across the track where the aircraft will reach the selected altitude, only while it climbs or descends | std | sourced | medium |
| MAP-212 | 02177-03b#s5-2-wind-vector-on-mfd | Wind vector, upper right of the MFD map: a box with a white arrow in the direction the wind moves to, and the speed in `KT`; shown for wind of 1 kt or more | std | sourced | medium |
| MAP-213 | 02177-03b#s5-2-wind-vector-on-mfd | No wind vector until the aircraft moves, and none on the waypoint information pages | std | sourced | medium |
| MAP-214 | 02177-03b#s5-2-fuel-range-ring | Fuel range ring: a dashed green circle at the distance at which only the reserve fuel is left | std | sourced | medium |
| MAP-215 | 02177-03b#s5-2-fuel-range-ring | Fuel range ring: a solid green circle at the distance of the total endurance | std | sourced | medium |
| MAP-216 | 02177-03b#s5-2-fuel-range-ring | When only reserve fuel is left, the range is a solid amber circle | std | sourced | medium |
| MAP-217 | 02177-03b#s5-2-fuel-range-ring | The reserve time is the time field of `Fuel Range (RSV)`; the figure shows 0+45 | std | sourced | medium |
| MAP-218 | 02177-03b#s5-2-fuel-range-ring | The time to reserve fuel stands at the dashed ring in the form `02h 47m`, green | std | sourced | medium |
| MAP-219 | 02177-03b#s5-2-field-of-view-svt | `Field of View`: two dashed lines in a V ahead of the aircraft symbol at the sides of the synthetic view; only with synthetic vision | std | sourced | medium |
| MAP-220 | 02177-03b#s5-8-dead-reckoning | Dead reckoning (DR) works only in the enroute and oceanic phases. In any other phase, once the GPS solution is invalid, the map says `NO GPS POSITION` and GPS is not used any more | std | sourced | medium |
| MAP-221 | 02177-03b#s5-8-dead-reckoning | In DR the position is worked out from the last known position with airspeed and heading | std | sourced | medium |
| MAP-222 | 02177-03b#s5-8-dead-reckoning | DR sign on the PFD: an amber `DR` on the HSI, left of the aircraft symbol and lower than it | std | sourced | medium |
| MAP-223 | 02177-03b#s5-8-dead-reckoning | DR sign on maps: `DR` in amber over the aircraft symbol | std | sourced | medium |
| MAP-224 | 02177-03b#s5-8-dead-reckoning | In DR the deviation bar of the CDI turns amber, and after 20 minutes it goes | std | sourced | medium |
| MAP-225 | 02177-03b#s5-8-dead-reckoning | The autopilot stays coupled in DR as long as there is lateral deviation (20 min) | std | sourced | medium |
| MAP-226 | 02177-03b#s5-8-dead-reckoning | With DR the PFD shows the alert `GPS NAV LOST`; in the figure `GPS NAV LOST - Loss of GPS navigation. GPS fail.` | std | sourced | medium |
| MAP-227 | 02177-03b#s5-8-dead-reckoning | Normal navigation comes back by itself with a valid GPS solution | std | sourced | medium |
| MAP-228 | 02177-03b#s5-8-dead-reckoning | In DR all data that depends on GPS is amber | std | sourced | medium |
| MAP-229 | 02177-03b#s5-8-dead-reckoning | In DR bearings and distances on the `NRST` and `WPT` pages are amber | std | sourced | medium |
| MAP-230 | 02177-03b#s5-8-dead-reckoning | In DR the VSD shows `VSD Not Available` | std | sourced | medium |
| MAP-231 | 02177-03b#s5-8-dead-reckoning | In DR airspace alerts go on with less accuracy | std | sourced | medium |
| MAP-232 | 02177-03b#s5-8-dead-reckoning | In DR synthetic vision and terrain alerting are off; the terrain alerting of the synthetic vision shows `TER N/A` on the PFD (box and amber read from the TAWS-B sign in the figure) | std | sourced | medium |
| MAP-233 | 02177-03b#s5-8-dead-reckoning | Vertical navigation is off in DR (said in 02177-03b#s7-4-vertical-navigation-modes) | std | sourced | medium |
| MAP-234 | 02177-03b#s5-8-dead-reckoning | Amber in the DR figure: distance and bearing in the status box, ground speed, desired track, phase `ENR`, deviation bar, distance of the bearing pointer, current track indicator, values of the MFD data bar. The course pointer stays magenta; `GPS LOI` stands in black on amber at the HSI | std | sourced | medium |
| MAP-236 | 02177-03b#s5-8-dead-reckoning | In DR the heading and the true airspeed are corrected by the wind that was known last; without one the air counts as calm, and no wind is shown. While the heading or the airspeed cannot be told, the place goes straight on with the last track and ground speed. Directions are from the magnetic north of the reckoned place. | std | assumed | medium |
| MAP-237 | 02177-03b#s5-8-dead-reckoning, 02177-03b#tab-2-4 | DR begins only on an active leg and from a position that was measured, and it ends where the enroute phase does. From then on there is no position until one is measured. A new flight has none from the one before. | std | assumed | medium |
| MAP-238 | 02177-03b#s5-8-dead-reckoning, 02177-03b#tab-2-4 | In DR a command of the flight plan that begins where the aircraft is takes the reckoned position. | std | assumed | medium |
| MAP-239 | 02177-03b#s5-8-dead-reckoning | The 20 minutes of DR count from the last measured position and go by the time that passes, also when a clock is set. | std | assumed | medium |
| MAP-240 | 02177-03b#s5-8-dead-reckoning | In DR the distance of the active leg is amber in the list of the flight plan on both displays, and so is the way to a waypoint in the window for its name on the MFD and in that for a direct course on both. The courses in the list are not, nor is that of a direct course that began at a reckoned position. | std | assumed | medium |
| MAP-241 | 02177-03b#s5-8-dead-reckoning | No waypoint is made at a reckoned position, and the odometer and the trip counters stand still without a measured one. | std | assumed | medium |
| MAP-242 | 02177-03b#s5-8-dead-reckoning, 02177-03b#system-messages | The message `GPS NAV LOST` stands in DR also where the receiver works and has no position, and with a receiver that has failed whether DR works or not. Where the receiver works, `LOSS OF GPS NAVIGATION` stands in its place where DR does not work, and from the end of DR on while there is still no position. The first one stays beside the second until it was read. | std | assumed | medium |
| MAP-243 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar, 02177-03b#s5-1-changing-a-field-in-the-mfd-navigation-data-bar | In the data bar `BRG`, `DIS`, `ETE` and `ETA` go to the waypoint of the active leg, and `XTK` is the distance alone, without a side; `DTG`, `ENR` and `FOD` go to the end of the plan, and there is nothing while the whole way to it is not known. `ETA` is the time of day in the format of the setup page. `ISA` is the difference to the standard temperature. `TKE` is the angle from the desired track to the track, with `R` when the track is to the right and `L` when it is to the left. `FOB` and `END` go by the totalizer; the gallons are whole ones, rounded down, and `FOD` is below zero when the fuel does not last to the end. `ESA`, `MSA` and `VSR` show dashes while nothing tells them. In DR only what goes by the position is amber. The list of the setup page has the items in the order of their names, eight at a time under the field with a scroll bar, dark on cyan where the choice stands, and it ends at the first and the last. | std | assumed | medium |
| MAP-244 | 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar, 02177-03b#when-does-turn-anticipation-begin | The status box has one place for the words about the next leg: `Turn right to` or `Turn left to` where it turns by 5 degrees or more, `Next HDG` where it is flown by a heading, else `Next DTK`. They are white and stand in the place of the active leg, before the words of the arrival, from 10 seconds before the turn begins, at the present ground speed, until its middle, where the next leg becomes the active one. They flash as other figures do. The turn begins where the aircraft leaves the line of the active leg: at the waypoint itself where the corner is not cut. There are no words while the plan does not go on by itself, for a leg that an altitude or the crew ends, and before a hold or a procedure turn. | std | assumed | medium |
| MAP-260 | 02177-03b#s5-2-map-range, 02177-03b#fig-8-1, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s5-2-map-orientation | The 28 ranges are 250, 400, 500, 750, 1000, 1500 and 2500 feet, and 0.5, 0.75, 1, 1.5, 2.5, 4, 5, 7.5, 10, 15, 25, 40, 50, 75, 100, 150, 250, 400, 500, 750 and 1000 nautical miles. The knob stops at both ends | std | derived | medium |
| MAP-261 | 02177-03b#s5-2-map-orientation | While the direction that is to be at the top is not known, north is up and the label says `NORTH UP`. For the heading that is so also without the magnetic variation, as everything on the map goes by true north | std | assumed | medium |
| MAP-262 | 02177-03b#s5-2-map-range, 02177-03b#s5-2-decluttering-the-pfd-map | A map begins with a range of 25 nautical miles and all details. What is chosen for a map lasts for as long as one of the displays has power; the settings that are made for all maps outlast that | std | assumed | medium |
| MAP-263 | 02177-03b#s5-1, 02177-03b#s5-2-decluttering-the-pfd-map | All pages of the multi-function display have one range and one level of detail, and the map of the flight display has its own of each, also where that is shown in reversion. On a page without a map the range knob does nothing | std | assumed | medium |
| MAP-264 | 02177-03b#s5-5, 02177-03b#tab-5-10 | The maps have room for 200 lines and turns and for 100 waypoints of the flight plan. What does not fit is left out from the end of the plan, and an amber line at the foot of the map says `FLIGHT PLAN NOT SHOWN TO ITS END` | std | assumed | medium |
| MAP-265 | 02177-03b#tab-5-10 | On the map the turn at the end of the active leg is drawn as it is going to be flown, and the turns behind it for the present speed and wind, but for 90 knots at least | std | assumed | medium |
| MAP-266 | 02177-03b#s5-8-dead-reckoning, 02177-03b#s5-1 | While no position is known, neither measured nor reckoned, a map shows neither an aircraft nor the plan, the ground, the range ring or a direction, but `NO GPS POSITION` in amber in its middle. The old position is not shown | std | assumed | medium |
| MAP-267 | 02177-03b#s5-2-changing-the-orientation-for-map-displays, 02177-03b#fig-5-8 | In the window `Map Settings` the large knob goes from the group through its fields and stops at both ends, and `ENT` goes on to the next field. What is chosen and not confirmed is lost when the cursor goes to another field, with `CLR` and when the window closes. The window closes with a push of the knob, and with the keys that open another window or page | std | assumed | medium |
| MAP-268 | 02177-03b#tab-5-10, 02177-03b#s5-5 | Behind a leg that the crew ends, a map shows only what lies at a known place: a leg that begins wherever the aircraft is then has its waypoint on the map and no line, and one with a course of its own has that course and no way onto it | std | assumed | medium |
| MAP-269 | 02177-03b#tab-5-5, 02177-03b#s5-2-displaying-removing-airways | Until the crew sets it otherwise, the symbols of the groups `Land` and `Aviation` are on but for the intersections (MAP-290), and the airways are off, so that the first press of `AWY` switches both kinds on | std | assumed | medium |
| MAP-270 | 02177-03b#s5-2-map-display-symbols | A map has room for 200 airports, 80 radio navaids, 300 intersections and visual points together, 60 user waypoints, and 150 legs of low and as many of high airways. Where there are more, large airports go before medium ones and those before small ones, and otherwise what is nearer to the middle of the map goes before what is farther away. What has no room is left out, and amber words at the foot of the map say `NOT ALL SYMBOLS SHOWN`; the aircraft and the flight plan stay whatever becomes of the symbols. The database is asked anew when the range changes and when the map has moved by a quarter of it, for one kind in a step for both maps together | std | assumed | medium |
| MAP-271 | 02177-03b#fig-5-17, 02177-03b#fig-5-83 | The name of a symbol stands above it in light grey, where it covers no other name and no label of the flight plan; the names of airports are written before those of navaids, and those before intersections. Intersections have names at ranges up to 7.5 nm. A point of the flight plan has its symbol and its label once | std | assumed | medium |
| MAP-272 | 02177-03b#tab-5-3 | The letter in the disc of an airport: `R` for one that is private, `H` for a heliport, `?` for one of whose runways the database says nothing | std | assumed | medium |
| MAP-273 | 02177-03b#s5-2-map-display-symbols | While the database cannot be read, the symbols that come from it are not on the map, amber words at its foot say so, and it is asked again every 10 seconds. The ring, the aircraft, the flight plan and the waypoints of the crew stay. Without a database, or where it covers nothing, there are no symbols and no words | std | assumed | medium |
| MAP-274 | 02177-03b#s5-2-map-display-symbols | The line of a compass rose leads to magnetic north as it is where the aircraft is, and is not there while nobody knows that | std | assumed | medium |
| MAP-275 | 02177-03b#s5-3-airport-information, 02177-03b#s5-2-map-orientation, 02177-03b#fig-5-30 | A map whose middle is not the aircraft has north at the top, whatever is set for the maps, and says `NORTH UP`. One that is about the aircraft has the direction that is set, on every page | std | assumed | medium |
| MAP-276 | 02177-03b#fig-5-25, 02177-03b#fig-5-29, 02177-03b#fig-5-30, 02177-03b#fig-5-31 | The pages of an airport, an intersection, a VOR, an NDB, a VRP or a user waypoint have it in the middle of the ring, with a small grey cross, on a dark disc with a light rim and with its name above; while none is chosen the map is about the aircraft. The `NRST` pages have the aircraft in the middle and the waypoint with the arrow on such a disc | std | assumed | medium |
| MAP-277 | 02177-03b#fig-5-66, 02177-03b#fig-5-68, 02177-03b#s5-6-viewing-available-procedures-at-an-airport, 02177-03b#s5-5-selection-and-modification-methods | The pages with stored flight plans and with procedures show what is highlighted in the place of the active flight plan, in white, with the middle of its waypoints in the middle of the ring; the missed approach only if the crew has set that. While the database cannot tell the way of a procedure its airport is in the middle, nothing is drawn of another one, and it is asked again after 10 seconds. While nothing is highlighted the map is about the aircraft | std | assumed | medium |
| MAP-278 | 02177-03b#s5-8-dead-reckoning, 02177-03b#s5-3-airport-information | While no position is known, a map whose middle is not the aircraft stays, without an aircraft, and amber words at its foot say `NO GPS POSITION` | std | assumed | medium |
| MAP-279 | 02177-03b#fig-2-1, 02177-03b#s5-1, 02177-03b#s5-2-decluttering-the-pfd-map | The flight display begins without a map, and keeps the place that the crew has chosen for it as long as one of the displays has power. Without a map its range knob and the softkey for the detail do nothing | std | assumed | medium |
| MAP-280 | 02177-03b#s5-1, 02177-03b#fig-5-2, 02177-03b#s5-2-map-orientation | In the card of the compass the heading is at the top of the map, whatever is set for the maps. While the heading or the magnetic variation is not known there is nothing of the map but its range, and a disc for the aircraft | std | assumed | medium |
| MAP-281 | 02177-03b#s5-1 | Whatever becomes of the map of the flight display, of its database or of what lies on it, the instruments, the alerts and the flight plan stay as they are | std | assumed | medium |
| MAP-282 | 02177-03b#fig-2-17, 02177-03b#fig-5-2, 02177-03b#fig-5-15 | The map in the compass fills a card with its middle at x 460, y 640 and a radius of 174 px. The aircraft stands 12 px below that middle, and the range is as far from it as the rim from the middle. Lines end at the rim; a symbol or a name that would go over it is not there, and an airway has no sign where it ends at an intersection | std | assumed | medium |
| MAP-283 | 02177-03b#fig-2-17, 02177-03b#s2-1-course-deviation-indicator-cdi | On the card with a map `OBS`, `SUSP` and `DR` stand beside the aircraft, and `HDG LEG` and the cross-track distance below it, as on the whole card | std | assumed | medium |
| MAP-284 | 02177-03b#fig-3-18, 02177-03b#s5-1 | In reversion the inset map has the field of the windows at the lower right, x 717..1023, y 490..711, with the middle of its ring at x 870, y 601. A window that opens there stands in its place, and the time that runs there lies over it, below the words for what the map lacks | std | assumed | medium |
| MAP-285 | 02177-03b#s2-1-bearing-pointers-and-information-windows, 02177-03b#fig-2-17 | On the card with a map the bearing pointers are as far from the rim as on the whole card | std | assumed | medium |
| MAP-286 | 02177-03b#s2-1-turn-rate-indicator, 02177-03b#fig-2-17 | On the card with a map the turn rate has its marks at 9 and 18 degrees and its arc ends at the heading expected in six seconds, as on the whole card | std | assumed | medium |
| MAP-287 | 02177-03b#s5-1, 02177-03b#s5-2-topography | Where nobody draws the ground of the inset map it is dark beneath it, and the sky and the ground of the attitude are not seen through it | std | assumed | medium |
| MAP-288 | 02177-03b#fig-5-1, 02177-03b#fig-5-69 | The end of a leg that is no waypoint has a label on the map like those of the waypoints: the altitude at which the leg ends with `FT` behind it, or `MANSEQ` where the crew ends it | std | sourced | medium |
| MAP-289 | 02177-03b#s5-2-map-range, 02177-03b#s5-2-topography | A map is one of Mercator, as the ground beneath it, and its scale is that of its middle, where the ring is the range. Farther away it is that of the place: at 1000 nm and 60 degrees of latitude what is as far away as the range stands at 1.4 radii of the ring towards the pole and at 0.8 towards the equator. The maps end at 85 degrees of latitude. No symbol and no waypoint beyond that is on them, and lines end there; a map whose middle is beyond it is not there, and `NO MAP NEAR THE POLES` stands in its place in amber | std | assumed | medium |
| MAP-290 | 02177-03b#fig-5-29, 02177-03b#fig-5-32, 02177-03b#fig-5-83 | Until the crew switches them on, the only intersections on a map are those of the flight plan and those at which the leg of an airway ends | std | derived | medium |
| MAP-291 | 02177-03b#tab-5-10, 02177-03b#tab-2-2 | A map shows `TOD` on the line of the flight plan where the way down begins if the aircraft keeps its altitude, as long as that is ahead, and `BOD` where it ends: at the waypoint with the altitude, or so far before it as the crew has said for a direct course. Neither is there while the crew cannot be led down. Where a label of the plan or the other word stands the sign has no word | std | assumed | medium |
| MAP-292 | 02177-03b#tab-5-3, 02177-03b#fig-5-58 | The altitude of a point stands up to the left of it for as long as the point is ahead. It is white if no way leads down to it, as in the list of the plan, and crossed out if it cannot be flown. Until the crew switches `Show All` on there are only those that it has given. No altitude covers another one or a label of the plan: that of the active leg has its place first, and then what is reached earlier | std | assumed | medium |
| MAP-293 | 02177-03b#s5-2-selecting-an-airway-range-low-alt-airways-or-high-alt, 02177-03b#s8-1, 02177-03b#fig-8-3 | In the window `Map Settings` the group, the orientation and each range are chosen from a list, which opens at the field with the first click of the small knob and chooses the next value with it. Both knobs go through the list and stop at its ends. `ENT` takes the value, `CLR` closes the list and leaves what is set. A list of ranges goes from 1 nm to the largest range that can be set there, and has a bar beside it if it has more than 8 | std | derived | medium |
| MAP-294 | 02177-03b#fig-5-8, 02177-03b#fig-5-37, 02177-03b#fig-8-3, 02177-03b#tab-5-2, 02177-03b#fig-8-2 | A setting of something that the maps do not show stands in its place in the window `Map Settings`, subdued, with `Off` and the figure of its default, and the cursor passes over it. In the list of the groups `Weather`, `Traffic` and `VSD` stand so behind the others. In the page menu of the navigation map the options for equipment, charts or a view that the deck does not have are subdued too | std | assumed | medium |
| MAP-295 | 02177-03b#s1-4-crew-profiles, 02177-03b#s5-2-changing-the-orientation-for-map-displays | What is set in the window `Map Settings` is kept for the crew profile that is active, and another profile has settings of its own | std | assumed | medium |
| MAP-296 | 02177-03b#s5-2-changing-the-orientation-for-map-displays | The cursor flashes in the page menu of every page of the multi-function display as it does on the pages | std | assumed | medium |
| MAP-297 | 02177-03b#s5-2-map-orientation | The crew looks at the legs of the active plan while the cursor of a display stands on a waypoint or an altitude in its list of that plan. Only the map of that display then keeps back which way is up, and it stays where it is | std | assumed | medium |
| MAP-298 | 02177-03b#fig-5-2, 02177-03b#fig-2-17 | On a map on which something else than north is up only the places turn: names, labels, plates and letters stand upright, and as far from their symbols as with north up | std | derived | medium |
| MAP-299 | 02177-03b#tab-5-3, 02177-03b#tab-5-6, 02177-03b#s5-2-symbol-setup | The runway extensions are off until the crew switches them on, and no level of detail takes them away. Each begins at the end of its runway, where that begins to be flown, and is 10 nm long. The airports are those at which the plan begins and ends and those between, up to 16 of them, with up to 160 lines together. When there are more, or the database fails, the note for the symbols says so | std | assumed | medium |
| MAP-300 | 02177-03b#s5-2-auto-zoom, 02177-03b#fig-5-9 | A map with auto zoom takes the smallest range at which the active waypoint is on the ring or within it, and never one below 1.5 nm. It goes to a smaller one when there is a twentieth to spare. The shortest look forward goes before the longest. The range that is turned by hand begins from the one that is there, and holds until another leg is active, the aircraft takes off or the time is up, which begins anew with each turn. Without a place, an end of the active leg or a ground speed that it needs the range stays as it is. `AUTO` stands in the box only while the map has chosen the range, on every page with a map. Alerts of terrain and traffic change no range | std | assumed | medium |
| MAP-301 | 02177-03b#s5-2-track-vector, 02177-03b#s5-2-selected-altitude-intercept-arc, 02177-03b#s5-2-wind-vector-on-mfd, 02177-03b#s5-2-fuel-range-ring | The track vector, the altitude arc, the wind and the fuel range ring go by the place, the track and the ground speed, measured or reckoned, and are not there without them nor below one knot. Without the rate of turn there is no track vector of 30 or 60 seconds. The arc is there from 100 feet a minute on and lies straight ahead on the track, also in a turn | std | assumed | medium |
| MAP-302 | 02177-03b#s5-2-fuel-range-ring, 02177-03b#s3-1-resetting-the-fuel-totalizer, 02177-03b#s5-2-wind-vector-on-mfd | The fuel range ring is as large as the way through the air at the present true airspeed, and the wind carries its middle along. It is not there without the airspeed, the heading, the fuel flow or fuel, nor where it would lie farther away than 5000 nautical miles. A reserve above 23:59 becomes 23:59. The time to the reserve stands at the uppermost place of the inner ring that is seen on the map. The wind is on every map of the pages but those of a waypoint, and the track vector and the arc are on every map | std | assumed | medium |
| WPT-001 | 02177-03b#s5-3 | Frequencies are tuned from the `WPT` pages, the `NRST` pages and the PFD window `Nearest Airports` | std | sourced | low |
| WPT-002 | 02177-03b#s5-3 | A waypoint is chosen by identifier, by facility name or by city; while characters are entered, the display shows the waypoints of the database that match so far | std | sourced | low |
| WPT-003 | 02177-03b#s5-3 | The direct-to key on any `WPT` page starts a direct-to to the selected waypoint | std | sourced | low |
| WPT-004 | 02177-03b#s5-3 | Window `Waypoint Information` (MFD): box `Ident, Facility, City` with identifier, type symbol, facility name, city; box `Map` with the waypoint; box `Location` with bearing, distance, region, latitude/longitude | std | sourced | low |
| WPT-005 | 02177-03b#s5-3 | `Waypoint Information` shows at its foot `Press "ENT" to accept` | std | sourced | low |
| WPT-006 | 02177-03b#s5-3 | For an identifier with duplicates the foot reads `Press "ENT" for duplicates`; `ENT` opens the window `Duplicate Waypoints` | std | sourced | low |
| WPT-007 | 02177-03b#s5-3 | `Duplicate Waypoints`: box `Waypoint`, box `Duplicates` with type, symbol and region of each, box `Information`; foot `Press "ENT" to select duplicate or "CLR" to cancel` | std | sourced | low |
| WPT-008 | 02177-03b#s5-3 | For a facility name or city with duplicates, the small FMS knob steps through the further entries during selection | std | sourced | low |
| WPT-009 | 02177-03b#s5-3-airport-information | The map on `WPT - Airport Information` is always north up; this cannot be changed | std | sourced | low |
| WPT-010 | 02177-03b#s5-3-airport-information | `WPT - Airport Information` is the first page of the `WPT` group | std | sourced | low |
| WPT-011 | 02177-03b#s5-3-airport-information | Once the engine has been started, the page opens with the airport where the aircraft is | std | sourced | low |
| WPT-012 | 02177-03b#s5-3-airport-information | With a flight plan loaded the page shows the destination airport; with several airports in the plan, the airport that is the active waypoint | std | sourced | low |
| WPT-013 | 02177-03b#s5-3-airport-information | The page has a map and three boxes `Airport`, `Runways`, `Frequencies` in a column at the right | std | sourced | low |
| WPT-014 | 02177-03b#s5-3-airport-information | Box `Airport`: identifier with symbol and usage; facility; city; region and elevation; latitude/longitude; fuel available; time zone (`UTC-6`) | std | sourced | low |
| WPT-015 | 02177-03b#s5-3-airport-information | Box `Runways`: designation (`01-19`) with arrows for more, length x width in feet, surface, lighting | std | sourced | low |
| WPT-016 | 02177-03b#s5-3-airport-information | Box `Frequencies`: name, info sign, availability, frequency; each frequency in a rounded frame; scrolls | std | sourced | low |
| WPT-017 | 02177-03b#s5-3-airport-information | Softkey `Info`: 1 shows `WPT - Airport Information`, 2 shows `WPT - Airport Directory`; the number stands on the softkey | std | sourced | low |
| WPT-018 | 02177-03b#s5-3-airport-information | Usage type is one of `Public`, `Military`, `Private`, `Heliport` | std | sourced | low |
| WPT-019 | 02177-03b#s5-3-airport-information | Runway surface is one of `Hard`, `Turf`, `Sealed`, `Gravel`, `Dirt`, `Soft`, `Unknown`, `Water` | std | sourced | low |
| WPT-020 | 02177-03b#s5-3-airport-information | Runway lighting is one of `No Lights`, `Part Time`, `Full Time`, `Unknown`, or the frequency of pilot-controlled lighting | std | sourced | low |
| WPT-021 | 02177-03b#s5-3-airport-information | How a frequency can be used: `TX` for sending only, `RX` for receiving only, `PT` during a part of the time, `i` with more information | std | sourced | low |
| WPT-022 | 02177-03b#tab-5-8 | Names of communication frequencies: `Approach`, `Arrival`, `ASOS`, `ATIS`, `AWOS`, `Center`, `Class B`, `Class C`, `Clearance`, `Control`, `CTA`, `Departure`, `FSS`, `Gate`, `Ground`, `Helicopter`, `Multicom`, `Other`, `Pre-Taxi`, `Radar`, `Ramp`, `Terminal`, `TMA`, `Tower`, `TRSA`, `Unicom` | std | sourced | low |
| WPT-023 | 02177-03b#s5-3-airport-information | Additional information can go with: `Approach`, `Arrival`, `Class B`, `Class C`, `CTA`, `Departure`, `Terminal`, `TMA`, `TRSA` | std | sourced | low |
| WPT-024 | 02177-03b#tab-5-8 | Names of navigation frequencies: `ILS`, `LOC` | std | sourced | low |
| WPT-025 | 02177-03b#s5-3-airport-information | Softkeys `DP`, `STAR`, `APR` on the page open loading of a departure, arrival or approach of the airport shown | std | sourced | low |
| WPT-026 | 02177-03b#s5-3-airport-information | Softkey `WX` shows METAR and TAF for the airport | std | sourced | low |
| WPT-027 | 02177-03b#s5-3-airport-information | `WPT - Airport Information` softkeys in the figure: `Map Opt` 3, `Chart` 4, `Info` 5, `DP` 6, `STAR` 7, `APR` 8, `WX` 9, `NOTAM` 10 (subdued without data), `Checklist` 12 | std | sourced | low |
| WPT-030 | 02177-03b#s5-3-selecting-an-airport-for-review-by-identifier-facility-name | Choosing an airport: push the FMS knob on the `Info` 1 page, enter identifier, facility or city in the box `Airport`, `ENT`, push the knob | std | sourced | low |
| WPT-031 | 02177-03b#s5-3-selecting-a-runway | Choosing a runway: cursor to the runway designator in the box `Runways` with the large knob, small knob steps the runways | std | sourced | low |
| WPT-032 | 02177-03b#s5-3-viewing-a-destination-airport | Page menu item `View Destination Airport` shows the destination airport | std | sourced | low |
| WPT-033 | 02177-03b#s5-3-nearest-airport | PFD softkey `Nearest` opens the window `Nearest Airports`: up to 25 airports, three at one time, then a scroll bar | std | sourced | low |
| WPT-034 | 02177-03b#s5-3-nearest-airport | With no airport the window says `None Within 200nm` | std | sourced | low |
| WPT-035 | 02177-03b#s5-3-nearest-airport | Entry of the PFD list: line 1 identifier (cyan), symbol, bearing, distance, best approach; line 2 name of the frequency, frequency (cyan), `RWY` and length of the longest runway | std | sourced | low |
| WPT-036 | 02177-03b#s5-3-airports | Best approach in the entry is a short name (`ILS`, `RNA`, `VFR` when there is none) | std | sourced | low |
| WPT-037 | 02177-03b#s5-3-nearest-airport | `ENT` on an entry of the PFD list opens the PFD window `Airport Information`; `ENT` again (cursor on `BACK`) returns with the cursor on the next airport; so further presses go through all airports | std | sourced | low |
| WPT-038 | 02177-03b#s5-3-nearest-airport | PFD window `Airport Information`: identifier, symbol, city; facility; usage, UTC offset, elevation; region; fuel; latitude; longitude; `BACK` | std | sourced | low |
| WPT-039 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | `CLR` in `Airport Information` goes back to the list; `CLR` or `Nearest` in the list closes it | std | sourced | low |
| WPT-040 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | `NRST - Nearest Airports` is the first page of the `NRST` group | std | sourced | low |
| WPT-041 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | The selected airport has a white arrow in the list, and a dashed white line runs on the map from the aircraft to it | std | sourced | low |
| WPT-042 | 02177-03b#s5-3-nearest-airport | The selected airport stays in the list until another is selected, even when it is no longer among the nearest | std | sourced | low |
| WPT-043 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | The page has a map and five boxes: `Nearest Airports`, `Information`, `Runways`, `Frequencies`, `Approaches`; each list scrolls | std | sourced | low |
| WPT-044 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | A box without items holds a text that says so | std | sourced | low |
| WPT-045 | 02177-03b#s5-3-nearest-airport | Box `Nearest Airports`: identifier, symbol, bearing, distance. Box `Information`: facility, city, elevation. Box `Runways`: designation, surface, length x width. Box `Approaches`: names of the approaches | std | sourced | low |
| WPT-046 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | Softkeys `APT`, `RNWY`, `FREQ`, `APR` put the cursor in the box of that name; `LD APR` is available only while an approach is highlighted | std | sourced | low |
| WPT-047 | 02177-03b#s5-3-viewing-runway-information-for-a-specific-airport | Page menu items `Select Airport Window` and `Select Runway Window` do the same as the softkeys | std | sourced | low |
| WPT-048 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-mfd | With the cursor in the list, `ENT` or the FMS knob goes on to the airport after it | std | sourced | low |
| WPT-049 | 02177-03b#s5-3-viewing-runway-information-for-a-specific-airport | The nearest airports are filtered by minimum runway length and surface; defaults 3000 feet (914 meters) and `Hard Only` | std | sourced | low |
| WPT-050 | 02177-03b#s5-3-selecting-nearest-airport-surface-and-minimum-runway-length | `Aux - System Setup 1`, box `Nearest Airport`: `Runway Surface` with `Any`, `Hard Only`, `Hard/ Soft`, `Water` | std | sourced | low |
| WPT-051 | 02177-03b#s5-3-selecting-nearest-airport-surface-and-minimum-runway-length | Box `Nearest Airport`: `Minimum Length` 0 to 25,000 feet | std | sourced | low |
| WPT-052 | 02177-03b#s5-3-waypoint-information | The page of an intersection, a VOR, an NDB, a VRP or a user waypoint shows it on a map, with its identifier and where it lies | std | sourced | low |
| WPT-053 | 02177-03b#s5-3-waypoint-information | An intersection page also shows the nearest VOR, which need not be the VOR that defines the intersection | std | sourced | low |
| WPT-054 | 02177-03b#s5-3-waypoint-information | VOR and NDB pages also show the frequency and the nearest airport | std | sourced | low |
| WPT-055 | 02177-03b#s5-3-waypoint-information | The user waypoint page also shows the reference type, the temporary state, the comment and a list of user waypoints | std | sourced | low |
| WPT-056 | 02177-03b#s5-3-waypoint-information | The VOR page can also show and tune ILS frequencies | std | sourced | low |
| WPT-057 | 02177-03b#s5-3-waypoint-information | A VOR with TACAN is listed `VOR-TACAN`; a VOR with DME only `VOR-DME` | std | sourced | low |
| WPT-058 | 02177-03b#s5-3-waypoint-information | VOR class: `Low Altitude`, `High Altitude`, `Terminal` | std | sourced | low |
| WPT-059 | 02177-03b#s5-3-waypoint-information | Up to 1,000 user waypoints | std | sourced | low |
| WPT-060 | 02177-03b#s5-3-waypoint-information | User waypoints can be made from every map except the PFD Inset Map, `Aux - Trip Planning` and the procedure pages, at the place of the pointer | std | sourced | low |
| WPT-061 | 02177-03b#s5-3-waypoint-information | User waypoints can be made on `WPT - User WPT Information` from bearing and distance of one waypoint, bearings of two waypoints, or latitude and longitude | std | sourced | low |
| WPT-062 | 02177-03b#s5-3-waypoint-information | The name and the place of a stored user waypoint can be changed, and it can be removed | std | sourced | low |
| WPT-063 | 02177-03b#s5-3-waypoint-information | Temporary user waypoints do not outlast a power down | std | sourced | low |
| WPT-064 | 02177-03b#s5-3-waypoint-information | Intersection page: box with identifier, region, latitude/longitude; box of the nearest VOR with identifier, symbol, radial and distance to the VOR | std | sourced | low |
| WPT-065 | 02177-03b#s5-3-waypoint-information | NDB page: identifier, symbol, facility, nearest city; type, region, latitude/longitude; frequency; nearest airport with identifier, symbol, bearing, distance | std | sourced | low |
| WPT-066 | 02177-03b#s5-3-waypoint-information | VOR page: identifier, symbol, facility, nearest city; class and magnetic variation, region, latitude/longitude; frequency; nearest airport with identifier, symbol, bearing, distance | std | sourced | low |
| WPT-067 | 02177-03b#s5-3-waypoint-information | VRP page: identifier, symbol, name; country, bearing and distance from the aircraft, latitude/longitude | std | sourced | low |
| WPT-068 | 02177-03b#s5-3-waypoint-information | User waypoint page: identifier, `Temporary` box, `Waypoint Type`; comment; reference waypoints with radials and distance, or region and latitude/longitude; list with identifier and comment | std | sourced | low |
| WPT-069 | 02177-03b#s5-3-viewing-waypoint-information | On these pages: push the knob for the cursor, enter identifier, facility or city, `ENT`, push the knob | std | sourced | low |
| WPT-070 | 02177-03b#s5-3-nearest-waypoints | Nearest pages list up to 25 waypoints within 200 nm with bearing and distance; a white arrow marks the one shown on the map and in the lower boxes | std | sourced | low |
| WPT-071 | 02177-03b#s5-3-nearest-waypoints, 02177-03b#fig-5-32 | `NRST - Nearest Intersections` (the caption and the text have the singular): boxes `Nearest INT`, `Information`, `Reference VOR` | std | sourced | low |
| WPT-072 | 02177-03b#s5-3-nearest-waypoints | `NRST - Nearest NDB`: boxes `Nearest NDB`, `Information`, `Frequency`; `Information` says `Compass Locator` for a locator at the outer (LOM) or middle (LMM) marker | std | sourced | low |
| WPT-073 | 02177-03b#s5-3-nearest-waypoints | `NRST - Nearest VOR`: boxes `Nearest VOR`, `Information`, `Frequency`; softkey `FREQ` leads to the frequency, which can be loaded | std | sourced | low |
| WPT-074 | 02177-03b#s5-3-nearest-waypoints | `NRST - Nearest VRP`: boxes `Nearest VRP`, `Information` with name, country, latitude/longitude | std | sourced | low |
| WPT-075 | 02177-03b#s5-3-nearest-waypoints | `NRST - Nearest User WPTS`: boxes `Nearest User`, `Information` (comment, latitude/longitude), `Reference Waypoints` (a navaid with radial and DME of the waypoint) | std | sourced | low |
| WPT-076 | 02177-03b#s5-3-nearest-waypoints | An empty list says in words that no waypoint is near, and the information and frequency fields have dashes | std | sourced | low |
| WPT-077 | 02177-03b#s5-3-nearest-waypoints | Row of a nearest list: arrow for the shown one, identifier cyan, symbol, bearing with degree sign, distance in tenths with small `NM`; 12 rows in sight, 30 px pitch, sorted by distance | std | sourced | low |
| WPT-078 | 02177-03b#s5-3-nearest-waypoints | Symbols in these lists: NDB purple dotted ring, locator purple eye-shaped sign, VOR cyan sign of its kind, VRP orange triangle in a dashed ring, user waypoint small orange square | std | sourced | low |
| WPT-079 | 02177-03b#s5-3-nearest-waypoints | Box `Information` of a VOR, line by line: facility, city, class with magnetic variation (`Low Altitude`, `5°E`), latitude, longitude | std | sourced | low |
| WPT-080 | 02177-03b#s5-3-nearest-waypoints | Box `Information` of an NDB: facility, city, type (`Compass Locator (LOM)`), latitude, longitude. Box `Frequency`: `521.0` without a frame | std | sourced | low |
| WPT-081 | 02177-03b#s5-3-nearest-waypoints | The VOR frequency (`117.80`) stands in a rounded frame as a frequency that can be loaded | std | sourced | low |
| WPT-082 | 02177-03b#s5-3-nearest-waypoints | Box `Reference Waypoints` of a user waypoint: identifier, below it radial in tenths of a degree and distance in tenths (`053.4°`, `9.3NM`), then the second one, dashes when there is none | std | sourced | low |
| WPT-083 | 02177-03b#s5-3-viewing-nearest-non-airport-waypoints | On the nearest VOR page the softkey `VOR`, or page menu `Select VOR Window`, puts the cursor in the list | std | sourced | low |
| WPT-084 | 02177-03b#s5-3-user-waypoints | A new user waypoint from a `WPT` or `FPL` page starts at the present position of the aircraft | std | sourced | low |
| WPT-085 | 02177-03b#s5-3-user-waypoints | The field `Temporary` is a box with a green check mark when set | std | sourced | low |
| WPT-086 | 02177-03b#s5-3-user-waypoints | The default for new waypoints (`Normal` or `Temporary`) is set in the window `Waypoint Setup` | std | sourced | low |
| WPT-087 | 02177-03b#s5-3-user-waypoints | Reference types: `RAD/DIS`, `RAD/RAD`, `LAT/LON`; a new waypoint starts with `RAD/DIS` | std | sourced | low |
| WPT-088 | 02177-03b#fig-5-34 | The system writes a comment from the reference waypoint, bearing and distance (figure 5-34: `MCI183 / 26`) | std | sourced | low |
| WPT-089 | 02177-03b#s5-3-user-waypoints | A comment has at most 25 characters | std | sourced | low |
| WPT-090 | 02177-03b#s5-3-creating-a-user-waypoint | Way 1: joystick, pan, `ENT`: the system gives a name and opens `WPT - User WPT Information` with the position; the name can be changed | std | sourced | low |
| WPT-091 | 02177-03b#s5-3-creating-a-user-waypoint | When the pointer is inside an airspace, `ENT` opens a menu with `Create User Waypoint` | std | sourced | low |
| WPT-092 | 02177-03b#s5-3-creating-a-user-waypoint | Way 2: softkey `New`, or page menu `Create New User Waypoint`, then the name and `ENT` | std | sourced | low |
| WPT-093 | 02177-03b#s5-3-creating-a-user-waypoint | Way 3: enter an unknown name in the box `User Waypoint` and `ENT`: `Are you sure you want to create the new user waypoint AAAAAA?` with `Yes` highlighted | std | sourced | low |
| WPT-094 | 02177-03b#s5-3-creating-a-user-waypoint | Way 4: enter an unknown name while adding a waypoint to a flight plan: `AAAAA does not exist. Create User Waypoint?` with `Yes` highlighted | std | sourced | low |
| WPT-095 | 02177-03b#s5-3-creating-a-user-waypoint | In way 4 the new waypoint goes directly before (above) the highlighted waypoint of the plan | std | sourced | low |
| WPT-096 | 02177-03b#s5-3-creating-a-user-waypoint | `ENT` on the field `Temporary` switches the check mark | std | sourced | low |
| WPT-097 | 02177-03b#s5-3-creating-a-user-waypoint | `RAD/RAD` takes two waypoint identifiers and two radials, `RAD/DIS` one identifier, radial and distance, both in the box `Reference Waypoints`; `LAT/LON` is entered in the box `Information` | std | sourced | low |
| WPT-098 | 02177-03b#s5-3-creating-a-user-waypoint | When started from a flight plan, `Load WPT to FPL` and `ENT` put the finished waypoint in the plan | std | sourced | low |
| WPT-099 | 02177-03b#s5-3-editing-a-user-waypoint-comment-or-location | Changing: name in the box `User Waypoint` or choice in `User Waypoint List`, then the field, `ENT` | std | sourced | low |
| WPT-100 | 02177-03b#s5-3-changing-the-user-waypoint-storage-duration-default-setting | Page menu item `Waypoint Setup` sets `Normal` or `Temporary` | std | sourced | low |
| WPT-101 | 02177-03b#s5-3-deleting-a-single-user-waypoint | Deleting one: softkey `Delete`, `CLR`, or page menu `Delete User Waypoint`; a confirmation window opens with `Yes` highlighted; `ENT` | std | sourced | low |
| WPT-102 | 02177-03b#s5-3-deleting-all-user-waypoints | Page menu item `Delete All User Waypoints`, `ENT` twice | std | sourced | low |
| WPT-103 | 02177-03b#s5-3-user-waypoints | `Delete All User Waypoints` is not available in flight | std | sourced | low |
| WPT-104 | 02177-03b#s5-3-creating-a-user-waypoint | Confirming creation of a user waypoint when 1,000 waypoints are already stored or a waypoint with that identifier already exists reports the failure in a notice dismissed by ENT or CLR. | std | assumed | low |
| WPT-105 | 02177-03b#s5-3-creating-a-user-waypoint | An identifier for which the database cannot be read is not taken as one that is not there: a flight plan offers no new user waypoint for it, and the window says that the database cannot be read and that no waypoint is created, until `ENT` or `CLR`. | std | assumed | medium |
| WPT-106 | 02177-03b#s5-3-viewing-waypoint-information | A waypoint that the crew has chosen on a page of the `WPT` group stays on it when the page is left; on the page of an airport it stays until the flight plan has another airport for that page; without power it is forgotten | std | assumed | low |
| WPT-107 | 02177-03b#s5-3-waypoint-information | What the database does not have of a waypoint is shown as not known, with lines or the word `Unknown`, and never as a value | std | assumed | medium |
| WPT-108 | 02177-03b#s5-3-nearest-waypoints | While nobody knows where the aircraft is, a list of the nearest waypoints says `NO GPS POSITION`, and while the database cannot be read it says so; an empty one says `None in Database` where the database does not vouch for having all that is there; one from which the database has left out a waypoint is marked `INCOMPLETE`, as a waypoint that is nearer may be missing | std | assumed | medium |
| WPT-109 | 02177-03b#s5-3-nearest-airport | A nearest airport may be a private one and is no heliport; its line has the frequency of the tower, else the one that all share (`CTAF`, `Multicom`, `Unicom`), else the first on which a crew can talk; its best approach is the first there is of `ILS`, `RNA`, `LOC`, `VOR`, `NDB`, and dashes stand there in place of `VFR` where the database may lack one | std | assumed | low |
| WPT-110 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | In the window `Nearest Airports` both rings go from the identifier to the frequency of an airport and on to the next airport, and stay at the last; a frequency goes into the standby field of the radio with the tuning box; the window opens with the nearest airport each time, and until the crew uses a knob or `ENT` the cursor stands at the one that is the nearest now | std | assumed | low |
| WPT-111 | 02177-03b#fig-5-29 | Top level of the nearest airports page: `APT` in slot 5, `RNWY` in slot 6, `FREQ` in slot 7, `APR` in slot 8, `LD APR` in slot 10 | std | sourced | low |
| WPT-112 | 02177-03b#fig-4-12 | Top level of the nearest VOR page: `VOR` in slot 5, `FREQ` in slot 6 | std | sourced | low |
| WPT-113 | 02177-03b#fig-4-6, 02177-03b#fig-4-12 | Page menu of `NRST - Nearest Airports`: `Select Airport Window`, `Select Runway Window`, `Select Frequency Window`, `Select Approach Window`, `Load Approach`, `Charts`. Page menu of `NRST - Nearest VOR`: `Select VOR Window`, `Select Frequency Window` | std | sourced | low |
| WPT-114 | 02177-03b#s5-3-nearest-waypoints | A page of the `NRST` group begins with the nearest waypoint and without a cursor each time it is opened. The cursor goes only into a box with a choice: `Runways` with two or more, `Frequencies` and `Approaches` with one or more. In `Runways` the small ring alone chooses | std | assumed | low |
| WPT-115 | 02177-03b#s5-3-nearest-waypoints | The box `Reference VOR` of an intersection has the nearest VOR of the database within 200 nm. The lines of `Reference Waypoints` of a user waypoint have the waypoints from which it was told, and for one that was told from none the first has that nearest VOR; a line without a waypoint has dashes | std | assumed | low |
| WPT-116 | 02177-03b#s5-3-viewing-information-for-a-nearest-airport-on-the-pfd | The words in a box without items: `No Runways Listed`, `No Frequencies Listed`, `No Approaches Listed`; `No Approach Data` where the database does not tell of approaches, or has none and may lack some, and the words of an unreadable database where an entry cannot be read | std | assumed | medium |
| WPT-117 | 02177-03b#s5-3-nearest-airport, 02177-03b#s5-3-selecting-nearest-airport-surface-and-minimum-runway-length | The surface and the length of the box `Nearest Airport` also hold for the window `Nearest Airports` on the PFD and for the list `NRST` of the submenu. A length above 25,000 feet is not taken and stays in the field to be corrected. An airport that is selected on the page or in the window stays in the list when it no longer fits, until another one is selected or the page or the window is left. | std | assumed | low |
| WPT-118 | 02177-03b#s5-3-user-waypoints | A new user waypoint is told by radial and distance from the nearest VOR of the database within 200 nm, also when it is made in a flight plan. Where there is none, or magnetic north there is not known, its reference has dashes, and it is where the aircraft is | std | assumed | low |
| WPT-119 | 02177-03b#s5-3-creating-a-user-waypoint, 02177-03b#s5-3-editing-a-user-waypoint-comment-or-location | In the fields of a reference `ENT` takes over what is entered and goes on to the next field. The place is changed as soon as the fields give one; until then the waypoint stays where it is, and what was entered is dropped when the cursor leaves these fields and the comment, which lies between them. A radial goes to 360.0 degrees and a distance to 999.9 nm, and what is beyond stays in the field to be corrected. A field that is confirmed without a change moves nothing | std | assumed | low |
| WPT-120 | 02177-03b#s5-3-user-waypoints | A user waypoint keeps its place and its reference when the waypoint from which it was told is no longer in the database, or was one of the crew and is deleted, moved or renamed | std | assumed | low |
| WPT-121 | 02177-03b#s5-3-creating-a-user-waypoint | Two radials that do not cross, cross at less than one degree or cross more than 999.9 nm from one of their waypoints make no place. A notice says so until `ENT` or `CLR`, the waypoint stays where it is, and the radials stay to be corrected | std | assumed | medium |
| WPT-122 | 02177-03b#s5-3-creating-a-user-waypoint | With `LAT/LON` the side of the earth is entered first and then the figures, in the format of the setting. A latitude ends at 90 degrees and a longitude at 180, and what is beyond stays in the field to be corrected | std | assumed | low |
| WPT-123 | 02177-03b#s5-3-creating-a-user-waypoint | A reference waypoint is looked for in the window in which a waypoint of a flight plan is, by identifier, facility or city or in the lists, and of several with one name the crew chooses. Its radial and its distance are first those of the place that the waypoint has. An identifier that nobody has is not accepted | std | assumed | low |
| WPT-124 | 02177-03b#s5-3-creating-a-user-waypoint | A user waypoint cannot be told from itself, from one that the database may have and cannot read, or from one where magnetic north is not known. A notice says so until `ENT` or `CLR`, and what was there stays | std | assumed | medium |
| WPT-125 | 02177-03b#s5-3-creating-a-user-waypoint | The radials of a reference count from the magnetic north at the waypoint from which they lead, whichever north the displays go by | std | assumed | medium |
| WPT-126 | 02177-03b#fig-5-34 | The comment that the system writes has the identifier, the radial in three figures and the distance in whole nautical miles (`MCI183 / 26`), with `RAD/RAD` both identifiers and radials (`MCI183 / STJ095`), and nothing with `LAT/LON` or without a reference waypoint. It is written again whenever the reference changes, until the crew has written another one | std | assumed | low |
| WPT-127 | 02177-03b#s5-3-editing-a-user-waypoint-comment-or-location | The comment of a user waypoint is written letter by letter as the name of a flight plan is, from letters, figures, blank and `/`; `ENT` takes it over, and `CLR` or a push of the knob drops it | std | assumed | low |
| WPT-128 | 02177-00b#fig-5-40 | Softkeys on `WPT - User WPT Information`: `Map Opt` 3, `New` 5, `Delete` 8, `Rename` 9, `Hide LST` 10, `Checklist` 12 | std | sourced | low |
| WPT-129 | 02177-00b#s5-3-renaming-user-waypoints | Another name: softkey `Rename`, or page menu `Rename User Waypoint`, then the new name and `ENT`: `Do you want to rename the user waypoint AAAAAA to BBBBBB?` with `Yes` highlighted, `ENT` | std | sourced | low |
| WPT-130 | 02177-00b#s5-3-changing-the-location-of-an-existing-waypoint-to-the-aircraft-present-position | Page menu item `Use Present Position`, `ENT`: the waypoint is where the aircraft is | std | sourced | low |
| WPT-131 | 02177-00b#s5-3-resetting-the-comment-field-to-the-system-generated-comment | Page menu item `Auto Comment`, `ENT`: the comment that the system writes from the reference is there again | std | sourced | low |
| WPT-132 | 02177-00b#fig-5-40 | `Hide LST` puts the box `User Waypoint List` away, and the cursor does not go there; the softkey has the label `Show LST` then and brings it back. The box stays away on other pages too, until the power goes | std | assumed | low |
| WPT-133 | 02177-00b#fig-5-40 | Under the list, `Used Waypoints` with how many there are and how many there can be (`1 / 1000`) | std | sourced | low |
| WPT-134 | 02177-00b#s5-3-renaming-user-waypoints, 02177-00b#s5-3-changing-the-location-of-an-existing-waypoint-to-the-aircraft-present-position | The entry of another name begins with the one that is there; a name that another user waypoint has is refused with the notice of WPT-104. At the present position a waypoint is told from the nearest VOR as a new one is, and one with `LAT/LON` stays so. An item is not available without a waypoint, `Use Present Position` also without a position of the aircraft, and `Auto Comment` also where the reference has nothing to write | std | assumed | low |
| WPT-135 | 02177-03b#s5-3-editing-a-user-waypoint-comment-or-location, 02177-00b#s5-3-renaming-user-waypoints | A user waypoint in the active flight plan, or one that is flown to, is neither moved nor renamed. A notice says so until `ENT` or `CLR`, and the waypoint and the flight plan stay as they are. Its comment can be changed, and from what it is told as long as it stays in its place | std | assumed | medium |
| WPT-136 | 02177-03b#s5-3-changing-the-user-waypoint-storage-duration-default-setting | What is chosen in the window `Waypoint Setup` holds from `ENT` on, and the window stays; a push of the knob or `CLR` closes it. It holds for every new user waypoint, also for one that is made in a flight plan on either display, and changes none that is there. It is kept with the other settings of the crew, and `Restore Page Defaults` does not change it | std | assumed | low |
| WPT-137 | 02177-03b#s5-3-user-waypoints, 02177-03b#s5-3-creating-a-user-waypoint | A name that a user waypoint has in the active flight plan, or one that is flown to, is given to no other waypoint, also while the crew has deleted that one; and none is made while the position of the aircraft is not known. A notice says so until `ENT` or `CLR` | std | assumed | medium |
| WPT-138 | 02177-03b#s5-3-creating-a-user-waypoint, 02177-03b#s5-3-editing-a-user-waypoint-comment-or-location | Where the reference of the waypoint does not have the field any more on which the cursor stands, as after `CLR` or after a change of its kind that is not carried out, the cursor goes to the kind of the reference | std | assumed | low |
| ASP-001 | 02177-03b#s5-4 | The map shows class B, TMA and the airways around a TMA, class C, CTA, class A, class D, restricted (prohibited), MOA (Military) and other airspaces of the navigation database | std | sourced | low |
| ASP-002 | 02177-03b#s5-4 | Altitude labels stand beside the boundary of class B, C and D | std | sourced | low |
| ASP-003 | 02177-03b#s5-4-setting-airspace-alerts | Box `Airspace Alerts` on `Aux - System Setup 1` switches the airspace messages on or off for each kind of airspace | std | sourced | low |
| ASP-004 | 02177-03b#s5-4-setting-airspace-alerts | These switches change only the system messages, not the list on `NRST - Nearest Airspaces` and not the boundaries on the map | std | sourced | low |
| ASP-005 | 02177-03b#tab-5-9 | Message `INSIDE ARSPC - Inside airspace.`: the aircraft is inside the airspace | std | sourced | low |
| ASP-006 | 02177-03b#s5-4-setting-airspace-alerts | Message `ARSPC AHEAD - Airspace ahead - less than 10 minutes.`: on its present track the aircraft enters the airspace within 10 minutes | std | sourced | low |
| ASP-007 | 02177-03b#tab-5-9 | Message `ARSPC NEAR - Airspace near and ahead.`: special use airspace lies ahead and not far away | std | sourced | low |
| ASP-008 | 02177-03b#tab-5-9 | Message `ARSPC NEAR - Airspace near - less than 2 nm.`: special use airspace begins no more than 2 nm away | std | sourced | low |
| ASP-009 | 02177-03b#s5-4-setting-airspace-alerts | The messages appear on the PFD | std | sourced | low |
| ASP-010 | 02177-03b#s5-4-setting-airspace-alerts | `Altitude Buffer` widens the vertical range of an airspace above and below: nearer than the buffer and projected to enter gives a message, farther gives none | std | sourced | low |
| ASP-011 | 02177-03b#s5-4-setting-airspace-alerts | `Altitude Buffer` default is 200 feet | std | sourced | low |
| ASP-012 | 02177-03b#s5-4-setting-airspace-alerts | `Altitude Buffer` is entered in the box `Airspace Alerts`; small knob clockwise turns an alert On, counterclockwise Off | std | sourced | low |
| ASP-013 | 02177-03b#s5-4-viewing-nearest-airspace-information | `NRST - Nearest Airspaces` has a map and four boxes `Airspace Alerts`, `Airspace, Agency`, `Vertical Limits`, `Frequencies` | std | sourced | low |
| ASP-014 | 02177-03b#s5-4-viewing-nearest-airspace-information | Softkeys `Alerts` and `FREQ` put the cursor in that box; `FREQ` is enabled only when the selected airspace has a frequency | std | sourced | low |
| ASP-015 | 02177-03b#s5-4-viewing-nearest-airspace-information | An entry of `Airspace Alerts` has the name, the proximity (`Ahead`, `Inside`, `Ahead < 2nm`, `Within 2nm`; the figure writes `AHEAD`, `INSIDE`, `AHEAD < 2nm`) and, for the two `Ahead` kinds only, the time to the entry in hh:mm:ss | std | sourced | low |
| ASP-016 | 02177-03b#s5-4-viewing-nearest-airspace-information | An entry without a time shows dashes `__:__:__` | std | sourced | low |
| ASP-017 | 02177-03b#s5-4-viewing-nearest-airspace-information | Box `Airspace, Agency`: type of airspace and controlling agency | std | sourced | low |
| ASP-018 | 02177-03b#s5-4-viewing-nearest-airspace-information | Box `Vertical Limits`: ceiling (`3600FT msl`) and floor (`Surface`) | std | sourced | low |
| ASP-019 | 02177-03b#s5-4-viewing-nearest-airspace-information | Box `Frequencies`: type, availability or info sign, frequency; it can be loaded | std | sourced | low |
| ASP-020 | 02177-03b#s5-4-viewing-nearest-airspace-information | The map of the page draws the selected airspace heavier than the others, with a white box holding its name, class and limits in black | std | sourced | low |
| ASP-021 | 02177-03b#s5-4-selecting-and-viewing-an-airspace-alert-with-its-associated | The cursor goes to `Airspace Alerts` by softkey `Alerts`, push of the knob, or page menu `Select Alerts Window` | std | sourced | low |
| ASP-022 | 02177-03b#s5-4-smart-airspace | Smart airspace: a boundary is drawn normally while no more than 1100 feet lie between the altitude of the aircraft and the vertical limits of the airspace, otherwise subdued | std | sourced | low |
| ASP-023 | 02177-03b#s5-4-smart-airspace | Smart airspace does not look at the lateral position | std | sourced | low |
| ASP-024 | 02177-03b#s5-4-turning-smart-airspace-on-or-off | `Smart Airspace` is `On`/`Off` in the group `Airspace` of `Map Settings` | std | sourced | low |
| ASP-025 | 02177-03b#s5-4-setting-airspace-alerts, 02177-03b#tab-5-4 | To the switch `CL B/TMA/AWY` belong class B and the airways that are airspaces, to `CL C/CTA` class C, to `CL A/D` class A, class D, radar service areas and the traffic zones of airports, to `Restricted` also prohibited areas, to `MOA (Military)` the military areas alone, to `Other` all others. Of class E there is no message, and it is not on the list | std | assumed | low |
| ASP-026 | 02177-03b#s5-4-setting-airspace-alerts | A limit above the ground counts from the ground beneath the aircraft, or from that for which the database has worked it out where nobody knows the other, and a flight level by standard pressure. A limit or an altitude that nobody can tell keeps no airspace off the list and no message back | std | assumed | medium |
| ASP-027 | 02177-03b#fig-5-36 | Top level of the nearest airspaces page: `Map Opt` in slot 3, `Alerts` in slot 7, `FREQ` in slot 8. Its page menu: `Select Alerts Window`, `Select Frequency Window` | std | derived | low |
| ASP-028 | 02177-03b#fig-5-36 | The list `Airspace Alerts` begins with the airspaces in which the aircraft is, then come those ahead that are close by, the others ahead and those close by, each by the time to the entry and then by the way to the edge. In a hole of an airspace the aircraft is not inside it | std | assumed | low |
| ASP-029 | 02177-03b#s5-4-viewing-nearest-airspace-information | The list has up to 24 airspaces and is worked out anew every second and when the crew changes a setting for it. The page says when some may be missing. In place of an empty list it says whether there is none, the database has none or cannot be read, or the position is unknown | std | assumed | low |
| ASP-030 | 02177-03b#tab-5-9 | A message about airspaces comes 3 seconds after its cause and goes with that. It comes anew when another airspace lies so. When the crew switches a kind on, those of that kind are news | std | assumed | medium |
| ASP-031 | 02177-03b#s5-4-selecting-and-viewing-an-airspace-alert-with-its-associated | The page begins with the first airspace. The one at which the cursor has been stays selected when others come before it, and the first one is selected when it is no longer there. `ENT` goes on to the next one | std | assumed | low |
| FPL-001 | 02177-03b#s5-5 | A flight plan is built from single waypoints, airways, departures, arrivals and approaches, on the MFD or the PFD | std | sourced | medium |
| FPL-002 | 02177-03b#s5-5 | An active direct-to is shown in the box `Active Flight Plan` above the list | std | sourced | medium |
| FPL-003 | 02177-03b#tab-5-10 | Map symbol, course leg now flown: magenta line, 5 px | std | sourced | medium |
| FPL-004 | 02177-03b#tab-5-10 | Map symbol, course leg still ahead in the phase that is being flown: white line, 5 px | std | sourced | medium |
| FPL-005 | 02177-03b#tab-5-10 | Map symbol, course leg already flown, or future leg outside the current phase: thin white line, 3 px, greyer | std | sourced | medium |
| FPL-006 | 02177-03b#s5-5 | Phases that set the line width: departure, enroute, arrival, approach, missed approach | std | sourced | medium |
| FPL-007 | 02177-03b#s5-5 | Map symbol, heading leg now flown: magenta arrowheads along the path, 14 x 7 px, one each 32 px | std | sourced | medium |
| FPL-008 | 02177-03b#s5-5 | Map symbol, future heading leg: white arrowheads, 14 x 7 px, one each 32 px | std | sourced | medium |
| FPL-009 | 02177-03b#s5-5 | Map symbol, roll steering path now flown: magenta arrowheads close together, one each 16 px | std | sourced | medium |
| FPL-010 | 02177-03b#s5-5 | Map symbol, roll steering path of the next leg: white arrowheads close together, one each 16 px | std | sourced | medium |
| FPL-011 | 02177-03b#tab-5-10 | Map symbol, roll steering path beyond the next leg: white squares, 3 px, one each 7 px | std | sourced | medium |
| FPL-012 | 02177-03b#tab-5-10 | Roll steering paths join legs that do not meet (holding), some parts of a procedure turn, parallel track parts, and follow some fly-over waypoints | std | sourced | medium |
| FPL-013 | 02177-03b#tab-5-10 | Map symbol, turn anticipation arc: a thin arc from the active leg (magenta) to the next leg (white) for a fly-by waypoint; its lead depends on groundspeed | std | sourced | medium |
| FPL-014 | 02177-03b#s5-5 | Map symbol, fly-over waypoint: teal disc with a cross in a ring, 15 px | std | sourced | medium |
| FPL-015 | 02177-03b#s5-5 | Map symbol, along track waypoint: small square with orange-brown rim and dark middle, 9 px | std | sourced | medium |
| FPL-016 | 02177-03b#s5-5 | Map symbol, flight path fix: white disc with dark middle, 8 px, at the end of the leg; it stands for a fix that ends by hand, at an altitude, or at a distance or radial while flying a heading | std | sourced | medium |
| FPL-017 | 02177-03b#tab-5-10 | Map symbol, top of descent and bottom of descent: white ring, 11 px, on the path with the white label `TOD` or `BOD` | std | sourced | medium |
| FPL-018 | 02177-03b#s5-5 | Map symbol, parallel track waypoint: white disc with dark middle, 8 px; its label has `-p` after the identifier (`TOP-p`) | std | sourced | medium |
| FPL-019 | 02177-03b#s5-5 | The label of the active waypoint is magenta on dark with a white frame; the other waypoints of the plan have black letters on a white plate | std | sourced | medium |
| FPL-020 | 02177-03b#s5-5 | Turn anticipation is worked out for a bank of 15°, up to 30° is possible; pilot cues begin 10 seconds before the turn, flash and count down (said in 02177-03b#when-does-turn-anticipation-begin) | std | sourced | medium |
| FPL-021 | 02177-03b#s5-5-direct-to-navigation | The direct-to key opens the window `Direct To` on the display where it is pressed | std | sourced | medium |
| FPL-022 | 02177-03b#s5-5-direct-to-navigation | A direct-to, once activated, draws a course to the waypoint from where the aircraft is; guidance goes on until another direct-to or a plan takes its place or it is cancelled | std | sourced | medium |
| FPL-023 | 02177-03b#s5-5-direct-to-navigation | MFD window `Direct To`: box `Ident, Facility, City`; box `VNV` with altitude and along track offset; box `Map`; box `Location` with bearing and distance; box `Course`; buttons `Activate?` and `Hold?` | std | sourced | medium |
| FPL-024 | 02177-03b#s5-5-direct-to-navigation | PFD window `Direct To`: identifier, symbol, city; facility; `ALT` and `Offset`; `BRG`, `DIS`; `CRS`; `Activate?` and `Hold?` | std | sourced | medium |
| FPL-025 | 02177-03b#s5-5-direct-to-navigation | Any waypoint of the database or of the active plan can be the direct-to waypoint | std | sourced | medium |
| FPL-026 | 02177-03b#s5-5-direct-to-navigation | From any page but the `WPT` pages the window starts with the active waypoint of the plan, or a blank field without a plan | std | sourced | medium |
| FPL-027 | 02177-03b#s5-5-direct-to-navigation | From a `WPT` page the window starts with the waypoint of the page | std | sourced | medium |
| FPL-028 | 02177-03b#s5-5-direct-to-navigation | The course is the great circle to the waypoint, or a course typed in `Course` (MFD) or `CRS` (PFD) | std | sourced | medium |
| FPL-029 | 02177-03b#s5-5-entering-a-waypoint-identifier-facility-name-or-city-as-a | Small knob clockwise starts entry of an identifier; counter-clockwise opens the waypoint submenu; `CLR` closes the submenu | std | sourced | medium |
| FPL-030 | 02177-03b#s5-5-entering-a-waypoint-identifier-facility-name-or-city-as-a | Large knob moves to facility or city, where a name can be entered; further turns of the small knob step through duplicates | std | sourced | medium |
| FPL-031 | 02177-03b#s5-5-direct-to-navigation | First `ENT` accepts the waypoint and highlights `Activate?`; second `ENT` activates | std | sourced | medium |
| FPL-032 | 02177-03b#s5-5-selecting-an-active-flight-plan-waypoint-as-a-direct-to | With the cursor on a waypoint in the flight plan (page or window), the direct-to key opens the window with that waypoint | std | sourced | medium |
| FPL-033 | 02177-03b#s5-5-selecting-a-nearest-recent-or-user-waypoint-as-a-direct-to | The submenu lists flight plan, nearest, recent and user waypoints; small knob clockwise changes the list, large knob the waypoint, `ENT` takes it | std | sourced | medium |
| FPL-034 | 02177-03b#s5-5-direct-to-navigation | The direct-to key works with the selected waypoint of any page or window, also the nearest airports | std | sourced | medium |
| FPL-035 | 02177-03b#s5-5-selecting-a-manual-direct-to-course | A manual course: large knob to `CRS` or `Course`, small knob for the value, `ENT`, `ENT` | std | sourced | medium |
| FPL-036 | 02177-03b#s5-5-direct-to-navigation | Direct-to key, `ENT`, `ENT` sets the course again from the present position | std | sourced | medium |
| FPL-037 | 02177-03b#s5-5-selecting-a-waypoint-as-a-direct-to-destination-using-the | The direct-to key with the map pointer active takes the place of the pointer. Not on the traffic and terrain pages | std | sourced | medium |
| FPL-038 | 02177-03b#s5-5-reselecting-the-direct-course-from-the-current-position | Where the pointer is on no airport, navaid or user waypoint, a temporary waypoint `MAPWPT` is made there | std | sourced | medium |
| FPL-039 | 02177-03b#s5-5-cancelling-a-direct-to | Cancelling: direct-to key, `MENU`, `Cancel Direct-To NAV`, `ENT`. With a plan still active the system goes on along its closest leg | std | sourced | medium |
| FPL-040 | 02177-03b#s5-5-cancelling-a-direct-to | A direct-to with an altitude makes a vertical path from the present altitude to that altitude at the waypoint, or at the offset distance before it | std | sourced | medium |
| FPL-041 | 02177-03b#s5-5-selection-and-modification-methods | Plans are made and changed on `FPL - Active Flight Plan` (MFD, active), in the window `Flight Plan` (PFD, active) and on `FPL - Flight Plan Catalog` (MFD, stored) | std | sourced | medium |
| FPL-042 | 02177-03b#s5-5-selection-and-modification-methods | The cursor is a solid cyan rectangle, or magenta on the active leg, with dark letters; a push of the FMS knob switches it on and off | std | sourced | medium |
| FPL-043 | 02177-03b#s5-5-selection-and-modification-methods | Insertion point indicator: a small cyan triangle at the left edge between two rows, where a new entry will go | std | sourced | medium |
| FPL-044 | 02177-03b#s5-5-selection-and-modification-methods | PFD window `Flight Plan`: comment at the top (`KMKC / KCOS`), columns waypoint, `DTK`, `DIS`, airway headers; 5 rows and a scroll bar | std | sourced | medium |
| FPL-045 | 02177-03b#s5-5-selection-and-modification-methods | The PFD window needs no push of the FMS knob: its cursor is always on | std | sourced | medium |
| FPL-046 | 02177-03b#s5-5-selection-and-modification-methods | MFD page list: comment, procedure header, waypoint, airway header, columns `DTK`, `DIS`, `ALT` | std | sourced | medium |
| FPL-047 | 02177-03b#s5-5-selection-and-modification-methods | The active leg has a magenta arrow with bracket at the left from the start to the end waypoint, and its row is magenta | std | sourced | medium |
| FPL-048 | 02177-03b#s5-5-selection-and-modification-methods | Box `Active VNV Profile` below the list: active vertical waypoint with altitude, time to top of descent, vertical speed target, flight path angle, vertical speed required, vertical deviation | std | sourced | medium |
| FPL-049 | 02177-03b#s5-5-selection-and-modification-methods | The list has three fixed headers `Origin`, `Enroute`, `Destination`; empty ones hold a blank line for the entry | std | sourced | medium |
| FPL-050 | 02177-03b#s5-5-selection-and-modification-methods | Softkeys on `FPL - Active Flight Plan`: `Map Opt` 3, `New WPT` 4, `View` 5, `VNV Prof` 6, `ENBL VNV` or `Cncl VNV` 7, `VNV` with the direct-to sign 8, `ATK OFS` 9, `ACT Leg` 10, `Charts` 11, `Checklist` 12 | std | sourced | medium |
| FPL-051 | 02177-03b#s5-5-selection-and-modification-methods | List of the active plan: title and comment line on top, headers `DTK`, `DIS`, `ALT` in grey, white rule, rows of 34 px, 10 rows in sight, scroll bar at the right | std | sourced | medium |
| FPL-052 | 02177-03b#s5-5-selection-and-modification-methods, 02177-03b#fig-5-69 | Header rows of the list: `Origin - KMKC - RW01`, `Departure - ...`, `Enroute`, `Airway - V4.SLN`, `Arrival - ...`, approach name, `Destination - KCOS - RW35R`, or without an airport and a runway `Destination - ____ - RW__`, in cyan; waypoints are indented and cyan, the active one magenta | std | sourced | medium |
| FPL-053 | 02177-03b#s5-5-selection-and-modification-methods | Suffixes after a waypoint in white: `iaf`, `faf`, `map`, `mahp` | std | sourced | medium |
| FPL-054 | 02177-03b#s5-5-selection-and-modification-methods | Below `Active VNV Profile` a box `Selected Waypoint Weather` for the highlighted waypoint; small coloured flags beside waypoints with a weather report (the colours belong to the weather part) | std | sourced | medium |
| FPL-055 | 02177-03b#s5-5-selection-and-modification-methods | Foot of the flight plan pages: `Press the "FPL" key to view the previous page` | std | sourced | medium |
| FPL-056 | 02177-03b#s5-5-selection-and-modification-methods | `FPL - Flight Plan Catalog`: boxes `Flight Plan Catalog` (numbers used and empty), `Flight Plan List` (number and comment) and `Flight Plan Info` | std | sourced | medium |
| FPL-057 | 02177-03b#s5-5-selection-and-modification-methods | `Flight Plan Info`: departure, destination, total distance, enroute safe altitude of the selected plan, which is drawn on the map | std | sourced | medium |
| FPL-058 | 02177-03b#s5-5-selection-and-modification-methods | The autopilot can follow every leg type laterally (navigation or approach mode) | std | sourced | medium |
| FPL-059 | 02177-03b#s5-5-selection-and-modification-methods | There is no course deviation on heading legs (VA, VD, VI, VM, VR) | std | sourced | medium |
| FPL-060 | 02177-03b#s5-5-flight-plan-views | Views of the page: distance leg by leg or cumulative; narrow or wide | std | sourced | medium |
| FPL-061 | 02177-03b#s5-5-flight-plan-views | The wide view adds `Fuel REM`, `ETE`, `ETA`, `BRG` | std | sourced | medium |
| FPL-062 | 02177-03b#s5-5-changing-the-flight-plan-view | Softkey `View` leads to `Wide` 5, `Narrow` 6, `Leg-Leg` 8, `CUM` 9, `Back` 11; `Back` returns to the first row of softkeys | std | sourced | medium |
| FPL-063 | 02177-03b#s5-5-flight-plan-display | Softkeys on `FPL - Flight Plan Catalog`: `Map Opt` 3, `New` 4, `Activate` 5, `Invert` 6, `Edit` 7, `Copy` 8, `Delete` 9, `Import` 10, `Export` 11, `Checklist` 12 | std | sourced | medium |
| FPL-064 | 02177-03b#s5-5-split-screen | Softkey `Charts` on the page replaces the flight plan map by a chart pane beside the flight plan pane (split screen) | std | sourced | medium |
| FPL-065 | 02177-03b#s5-5-split-screen | Title in split screen: `FPL - Chart + Active Flight Plan` | std | sourced | medium |
| FPL-066 | 02177-03b#s5-5-split-screen | Split screen, narrow view: the two panes stand side by side; wide view: one above the other | std | sourced | medium |
| FPL-067 | 02177-03b#s5-5-split-screen | The flight plan map can be shown inside the plan pane: in the narrow view below the list, in place of `Active VNV Profile`; in the wide view at the right of the list, in place of the added columns | std | sourced | medium |
| FPL-068 | 02177-03b#s5-5-split-screen | On the border between two panes stands a small box for the joystick: `Pane` with a cross of arrows (push to the side: other pane), `Push Pan`, `Hold Narrow` in the wide view and `Hold Wide` in the narrow view | std | sourced | medium |
| FPL-069 | 02177-03b#s5-5-split-screen | If the chart fills the screen, `CHRT Opt`, then `Full SCN` gives the split screen. The chart pane is active first, with a cyan border | std | sourced | medium |
| FPL-070 | 02177-03b#s5-5-enabling-disabling-split-screen-mode-from-the-fpl-active | Softkey `SYNC` (text: Sync) shows the chart that belongs to the active leg | std | sourced | medium |
| FPL-071 | 02177-03b#s5-5-split-screen | A second press of `Charts` ends the split screen | std | sourced | medium |
| FPL-072 | 02177-03b#s5-5-split-screen | The joystick selects the active pane; `MENU` then belongs to that pane | std | sourced | medium |
| FPL-073 | 02177-03b#s5-5-displaying-the-flight-plan-map-on-the-fpl-active-flight-plan | Page menu items in split screen: `Show Flight Plan Map` / `Hide Flight Plan Map` | std | sourced | medium |
| FPL-074 | 02177-03b#s5-5-changing-the-flight-plan-map-orientation-in-split-screen | Page menu item `FPL Map Orientation to (Track Up, HDG Up, North Up)`: `ENT` steps through the orientations of that map alone | std | sourced | medium |
| FPL-075 | 02177-03b#s5-5-creating-a-basic-flight-plan | One plan at a time is active; activating another overwrites it | std | sourced | medium |
| FPL-076 | 02177-03b#s5-5-creating-a-basic-flight-plan | Auto-designation finds the origin airport and writes it in `Origin` and in the line below, with the runway field `RW` empty | std | sourced | medium |
| FPL-077 | 02177-03b#s5-5-creating-a-basic-flight-plan | The line below `Origin` is the first point of the plan. With a runway in the `RW` field the first point is that runway | std | sourced | medium |
| FPL-078 | 02177-03b#s5-5-enabling-disabling-split-screen-mode-from-the-fpl-active | Softkeys with an active chart pane: `CHRT Opt` 3, `SYNC` 4, `Info` 5, `DP` 6, `STAR` 7, `APR` 8, `Charts` 11, `Checklist` 12 | std | sourced | medium |
| FPL-079 | 02177-03b#s5-5-creating-a-basic-flight-plan | Auto-designation happens between 15 and 60 seconds after power-up, if: position known, on the ground, nearest airport within 200 NM, plan empty | std | sourced | medium |
| FPL-080 | 02177-03b#s5-5-creating-a-basic-flight-plan | If the pilot enters the origin or any leg first, nothing is inserted. The logic runs only once | std | sourced | medium |
| FPL-081 | 02177-03b#s5-5-creating-a-basic-flight-plan | Another airport entered in the first point changes the origin to it and asks for the departure runway | std | sourced | medium |
| FPL-082 | 02177-03b#s5-5-creating-a-basic-flight-plan | Origin and first point are the same unless a departure is loaded and a manual leg is put at its start. A loaded departure locks the origin | std | sourced | medium |
| FPL-083 | 02177-03b#s5-5-creating-a-flight-plan | Making a stored plan: `FPL` key, page `FPL - Flight Plan Catalog`, then softkey `New`, or `ENT` without the cursor or on an empty list field, or page menu `Create New Flight Plan`; a blank plan opens at the first empty place | std | sourced | medium |
| FPL-084 | 02177-03b#s5-5-creating-a-flight-plan | Entering an airport at `Origin` or `Destination` opens the window `Set Runway` with the field `Runway` highlighted; small knob, `ENT`, `ENT` adds airport and runway | std | sourced | medium |
| FPL-085 | 02177-03b#s5-5 | Changes to the active plan have effect at once | std | sourced | medium |
| FPL-086 | 02177-03b#s5-5-flight-plan-waypoints | A plan has at most 100 waypoints, those of airways and procedures included | std | sourced | medium |
| FPL-087 | 02177-03b#s5-5-flight-plan-waypoints | Above 100: `Flight plan is full. Remove unnecessary waypoints.` and the new waypoints are not added | std | sourced | medium |
| FPL-088 | 02177-03b#s5-5-adding-waypoints | A new waypoint is put before the highlighted one | std | sourced | medium |
| FPL-089 | 02177-03b#s5-5-adding-waypoints | A waypoint added by hand after a `MANSEQ` leg leaves a lateral gap; time, fuel and distance beyond it do not count the gap | std | sourced | medium |
| FPL-090 | 02177-03b#s5-5-adding-waypoints | If the PFD changes the active plan while the MFD page is being edited, the MFD shows the window `Flight Plan Modified By Other User`; `ENT` returns to the page with the accepted changes | std | sourced | medium |
| FPL-091 | 02177-03b#s5-5-adding-waypoints | Waypoint submenu lists: `Airway` (only for a waypoint of an airway), `Flight Plan`, `Nearest`, `Recent`, `User` | std | sourced | medium |
| FPL-092 | 02177-03b#s5-5-adding-waypoints | Submenu look: small window, header in a cyan bar with green triangles for further lists, 4 rows, scroll bar | std | sourced | medium |
| FPL-093 | 02177-03b#s5-5-adding-waypoints | Opening a stored plan: highlight it and softkey `Edit`, or `ENT` and choose `Edit`, or page menu `Edit Flight Plan`; the page `FPL - Stored Flight Plan` opens | std | sourced | medium |
| FPL-094 | 02177-03b#s5-5-adding-a-waypoint-to-a-flight-plan | In a plan the small knob clockwise opens a blank `Waypoint Information`, counter-clockwise opens it with the submenu | std | sourced | medium |
| FPL-095 | 02177-03b#s5-5-creating-and-adding-user-waypoints-to-a-flight-plan-using | With the pointer on the flight plan map, softkey `LD WPT` or page menu `Load Waypoint` makes a user waypoint `MAPxxx` with the next free number and puts it in the plan | std | sourced | medium |
| FPL-096 | 02177-03b#s5-5-removing-waypoints | Some waypoints of the final approach segment (FAF, MAP) cannot be removed alone: window `Invalid flight plan modification` | std | sourced | medium |
| FPL-097 | 02177-03b#s5-5-removing-waypoints | Removing the waypoint to which the active leg leads makes an off-route direct-to to that same waypoint and activates it | std | sourced | medium |
| FPL-098 | 02177-03b#s5-5-removing-an-individual-waypoint-from-a-flight-plan | Removing: `CLR` on the waypoint opens `Remove XXXXX?` with `OK` highlighted; `ENT` removes; `CLR` or `Cancel` with `ENT` does not | std | sourced | medium |
| FPL-099 | 02177-03b#s5-5-fly-over-waypoints | Waypoints of the enroute segment can be fly-by or fly-over | std | sourced | medium |
| FPL-100 | 02177-03b#s5-5-fly-over-waypoints | If the geometry does not allow a fly-by, the system makes the waypoint fly-over by itself; that waypoint does not get the fly-over symbol | std | sourced | medium |
| FPL-101 | 02177-03b#s5-5-fly-over-waypoints | After a fly-over waypoint a roll steering path may be drawn until it meets the course of the next leg | std | sourced | medium |
| FPL-102 | 02177-03b#s5-5-fly-over-waypoints | A waypoint made fly-over by the pilot has the fly-over symbol on the map and in the list before the `DTK` column | std | sourced | medium |
| FPL-103 | 02177-03b#s5-5-designating-a-fly-over-waypoint | Page menu `Set Fly-Over Waypoint`: window `Set <waypoint> to be a fly-over waypoint?` with `OK` highlighted, `Cancel` or `CLR` refuses | std | sourced | medium |
| FPL-104 | 02177-03b#s5-5-designating-a-fly-over-waypoint | Page menu `Set Fly-By Waypoint`: window `Set <waypoint> to be a fly-by waypoint?`, same keys | std | sourced | medium |
| FPL-105 | 02177-03b#s5-5-flight-plan-airways | Airways can be put in and taken out, collapsed and expanded | std | sourced | medium |
| FPL-106 | 02177-03b#s5-5-flight-plan-airways | After a database update each airway is loaded again from entry waypoint, airway and exit waypoint | std | sourced | medium |
| FPL-107 | 02177-03b#s5-5-flight-plan-airways | That update fails if airway, entry or exit is missing, if entry or exit no longer fits the airway or its direction, or if the plan would be too long. Then the waypoints become ordinary waypoints and an alert is given | std | sourced | medium |
| FPL-108 | 02177-03b#s5-5-adding-airways | An airway can be added only behind a waypoint that lies on it and is already in the plan, outside any arrival or approach | std | sourced | medium |
| FPL-109 | 02177-03b#s5-5-flight-plan-airways | The system proposes an airway from the selected waypoint and the rest of the plan | std | sourced | medium |
| FPL-110 | 02177-03b#s5-5-flight-plan-airways | Page `FPL - Select Airway`: map with a preview of the airway at the left; boxes `Entry`, `Airway`, `Exit`, `Sequence` at the right; button `Load?` | std | sourced | medium |
| FPL-111 | 02177-03b#s5-5-adding-an-airway-to-a-flight-plan | MFD: cursor below the entry waypoint, small knob one click clockwise, softkey `LD AIRWY`; or page menu `Load Airway` (MFD and PFD). Both are available only with a valid entry waypoint | std | sourced | medium |
| FPL-112 | 02177-03b#s5-5-adding-an-airway-to-a-flight-plan | The airway list has low altitude airways first, then those for all altitudes, then high altitude airways | std | sourced | medium |
| FPL-113 | 02177-03b#s5-5-adding-an-airway-to-a-flight-plan | After the airway the exit is chosen from the list of exits; `ENT` highlights `Load?`; `ENT` inserts the airway and returns to the plan | std | sourced | medium |
| FPL-114 | 02177-03b#s5-5-adding-an-airway-to-a-flight-plan | Only allowed directions of an airway can be inserted. One-way hours of U.S. airways are not in the database: both directions are allowed | std | sourced | medium |
| FPL-115 | 02177-03b#s5-5-adding-an-airway-to-a-flight-plan | Inverting a plan turns the airway round and removes its header | std | sourced | medium |
| FPL-116 | 02177-03b#s5-5-removing-an-entire-airway-from-a-flight-plan | `CLR` on an airway header: `Remove <airway name> from flight plan?` with `OK` highlighted; `Cancel` or `CLR` refuses | std | sourced | medium |
| FPL-117 | 02177-03b#s5-5-collapsing-airways | A collapsed airway shows `(collapsed)` in its header | std | sourced | medium |
| FPL-118 | 02177-03b#s5-5-collapsing-airways | The exit waypoint of a collapsed airway shows the sums for `DIS` and `ETE` of all hidden legs; its `DTK` is not shown | std | sourced | medium |
| FPL-119 | 02177-03b#s5-5-collapsing-airways | The waypoints From, To and Next are always visible: an airway that has the To or the Next waypoint is expanded by itself | std | sourced | medium |
| FPL-120 | 02177-03b#s5-5-collapsing-airways | Loading an airway expands all airways | std | sourced | medium |
| FPL-121 | 02177-03b#s5-5-collapsing-expanding-the-airways-in-a-flight-plan | Page menu `Collapse Airways` / `Expand Airways` works on all airways of the plan | std | sourced | medium |
| FPL-122 | 02177-03b#s5-5-flight-plan-operations | The system goes from leg to leg by itself, except after legs that end by hand (FM, HM, VM) | std | sourced | medium |
| FPL-123 | 02177-03b#s5-5-activating-a-flight-plan-leg | Any leg after the active leg can be made the active leg | std | sourced | medium |
| FPL-124 | 02177-03b#s5-5-activating-a-flight-plan-leg-activating-a-flight-plan-leg | Softkey `ACT Leg` (MFD) or page menu `Activate Leg`: window with `Activate?` highlighted; `ENT` activates, `CLR` or `Cancel` with `ENT` does not | std | sourced | medium |
| FPL-125 | 02177-03b#s5-5-along-track-offsets | Along track offset: a new waypoint on the path of the plan at a distance from a waypoint, 1 to 999 nm in steps of 1 nm; negative before, positive after the waypoint | std | sourced | medium |
| FPL-126 | 02177-03b#s5-5-along-track-offsets | Several offset waypoints are allowed | std | sourced | medium |
| FPL-127 | 02177-03b#s5-5-along-track-offsets | The offset stays shorter than the leg on its side of the waypoint, be it the one before or the one after; for the active waypoint, shorter than the distance to go | std | sourced | medium |
| FPL-128 | 02177-03b#s5-5-along-track-offsets | No offset on a leg of indeterminate length, and none at or after the final approach fix | std | sourced | medium |
| FPL-129 | 02177-03b#s5-5-along-track-offsets | An offset cannot be changed: the waypoint must be removed and made again | std | sourced | medium |
| FPL-130 | 02177-03b#s5-5-along-track-offsets, 02177-03b#fig-5-60 | The offset waypoint has the name of its waypoint and the distance (`-12`) in the list, and the distance alone on the map, in light letters without a plate | std | sourced | medium |
| FPL-131 | 02177-03b#s5-5-entering-an-along-track-offset-distance | Softkey `ATK OFS` (MFD) or page menu `Create ATK Offset Waypoint`, then the distance, `ENT` | std | sourced | medium |
| FPL-132 | 02177-03b#s5-5-removing-an-along-track-offset-distance | `CLR` on an offset waypoint: window `Remove VNAV along-track waypoint` with `OK` highlighted; `Cancel` or `CLR` refuses | std | sourced | medium |
| FPL-133 | 02177-03b#s5-5-entering-a-vnv-altitude-and-along-track-offset-for-the | Direct-to with altitude and offset: altitude in `VNV` (MFD) or `ALT` (PFD), `ENT`, for an airport `MSL` or `AGL`, then the offset distance, `ENT`, `Activate?`, `ENT` | std | sourced | medium |
| FPL-134 | 02177-03b#s5-5-closest-point-of-fpl | Page menu `Closest Point Of FPL`: asks for a reference waypoint, finds the point of the plan nearest to it, shows how that point bears (`BRG`) and how far it is (`DIS`), and makes a user waypoint there | std | sourced | medium |
| FPL-135 | 02177-03b#s5-5-determining-the-closest-point-along-the-flight-plan-to-a | That user waypoint is named after the reference waypoint's identifier | std | sourced | medium |
| FPL-136 | 02177-03b#s5-5-parallel-track | Parallel track: a course beside that of the plan, on its left or right, 1 to 50 nm away | std | sourced | medium |
| FPL-137 | 02177-03b#s5-5-parallel-track | With parallel track on, the maps draw the parallel course, and waypoint names get a lower case `p` after the identifier (`TIFTO-p`); the original track is grey | std | sourced | medium |
| FPL-138 | 02177-03b#s5-5-parallel-track | Parallel track holds from the present position to the first leg that does not allow it; guidance goes back to the original track at the start of that leg | std | sourced | medium |
| FPL-139 | 02177-03b#s5-5-parallel-track | If direction and distance are not allowed, the activation prompt is shown but disabled | std | sourced | medium |
| FPL-140 | 02177-03b#s5-5-parallel-track | Refused with an active approach leg: `Parallel Track Unavailable Approach Leg Active` | std | sourced | medium |
| FPL-141 | 02177-03b#s5-5-parallel-track | Refused when the geometry is unreasonable, such as a turn of more than 120 degrees: `Parallel Track Unavailable Invalid Route Geometry` | std | sourced | medium |
| FPL-142 | 02177-03b#s5-5-parallel-track | Refused unless the active leg is a TF or a DF: `Parallel Track Unavailable Not Allowed for Active Leg` | std | sourced | medium |
| FPL-143 | 02177-03b#s5-5-parallel-track | Refused during a direct-to to the selected waypoint, with no leg left after the given leg, and with OBS mode active | std | sourced | medium |
| FPL-144 | 02177-03b#s5-5-parallel-track | Cancelled by: a direct-to; a hold at the present position; a course change of more than 120 degrees or overlapping parallel tracks; no legs left; OBS mode | std | sourced | medium |
| FPL-145 | 02177-03b#s5-5-parallel-track | With a hold at a waypoint the parallel track lasts until the aircraft has to turn towards it. If the hold is taken out before that, the parallel track comes back; once the hold is flown, it does not | std | sourced | medium |
| FPL-146 | 02177-03b#s5-5-parallel-track | Vertical navigation is not available while parallel track is active | std | sourced | medium |
| FPL-147 | 02177-03b#s5-5-activating-parallel-track | Page menu `Parallel Track`: window `Parallel Track` with `Direction` (`LEFT`, `RIGHT`), `Distance` (1-50 nm), `Activate Parallel Track?`; FMS knob or `CLR` leaves it | std | sourced | medium |
| FPL-148 | 02177-03b#s5-5-parallel-track | With parallel track active the same item opens the window with `Cancel Parallel Track?` highlighted | std | sourced | medium |
| FPL-149 | 02177-03b#s5-5-user-defined-holding-patterns | Three places can have a hold: a waypoint of the active plan, the place where the aircraft is, and the waypoint of a direct-to | std | sourced | medium |
| FPL-150 | 02177-03b#s5-5-user-defined-holding-patterns | Window `Hold at`: place; `Course`; `Inbound`/`Outbound`; leg by `Time` or `Distance` with its length; `Turn Direction` `Right`/`Left`; map of the hold; `EFC Time`; button `Load?` or `Activate?` | std | sourced | medium |
| FPL-151 | 02177-03b#s5-5-user-defined-holding-patterns | Values seen in the window: inbound, time, 1:00, right turns; the field for EFC is empty (`__:__`) | std | sourced | medium |
| FPL-152 | 02177-03b#s5-5-user-defined-holding-patterns | Map in the window: the inbound leg is solid, the rest of the racetrack dotted | std | sourced | medium |
| FPL-153 | 02177-03b#s5-5-user-defined-holding-patterns, 02177-03b#fig-1-10 | Page menu of `FPL - Active Flight Plan` as in the figure, in order: `Activate Leg`, `Show Flight Plan Map`, `Load Airway`, `Collapse Airways`, `Hold At Waypoint`, `Hold At Present Position`, `Create ATK Offset Waypoint`, `VNV` direct-to, `Select VNV Profile Window`, `Cancel VNV`, `Delete Flight Plan`, `Store Flight Plan`, `Invert Flight Plan`, `Temperature Compensation`, `Create New User Waypoint`, `Remove Departure`, `Remove Arrival`, `Remove Approach`; the bar beside it shows that more follow, which no figure has | std | sourced | medium |
| FPL-154 | 02177-03b#s5-5-user-defined-holding-patterns | Items of that menu that cannot be used now are grey and are passed over by the cursor | std | sourced | medium |
| FPL-155 | 02177-03b#s5-5-user-defined-holding-patterns | Window `Direct To`: `Hold?` stands at the lower right beside `Activate?`; it opens the window `Hold at` for that waypoint | std | sourced | medium |
| FPL-156 | 02177-03b#s5-5-user-defined-holding-patterns | The first line of `Hold at` says on which side the hold lies and of what: `Hold East of` with the identifier at the right; it follows course, turn and direction | std | sourced | medium |
| FPL-157 | 02177-03b#s5-5-user-defined-holding-patterns | The button of `Hold at` is `Load?` for a waypoint of the plan and `Activate?` for a direct-to and for the present position | std | sourced | medium |
| FPL-158 | 02177-03b#s5-5-creating-a-user-defined-hold-at-a-flight-plan-waypoint | Page menu `Hold At Waypoint`: fields in the order course, inbound/outbound, time/distance, length, turn, EFC time, `Load?`; `ENT` goes to the next | std | sourced | medium |
| FPL-159 | 02177-03b#s5-5-creating-a-user-defined-hold-at-the-aircraft-present | Page menu `Hold At Present Position`: same fields; `Activate?` makes an off-route direct-to hold waypoint at the present position and starts the hold | std | sourced | medium |
| FPL-160 | 02177-03b#s5-5-user-defined-holding-patterns | When the time in `EFC Time` has passed, the message `HOLD EXPIRED - Holding EFC time expired.` comes (text in 02177-03b#system-messages) | std | sourced | medium |
| FPL-161 | 02177-03b#s5-5-creating-a-user-defined-hold-at-a-direct-to-waypoint | Direct-to with `Hold?`: same fields; `Activate?` starts the direct-to with the hold at its end | std | sourced | medium |
| FPL-162 | 02177-03b#s5-5-creating-a-user-defined-hold-at-a-direct-to-waypoint | If that waypoint is in the active plan, a row `HOLD` is put into the plan; if not, an off-route direct-to hold is made | std | sourced | medium |
| FPL-163 | 02177-03b#s5-5-exiting-a-user-defined-hold-inserted-into-the-active-flight | Softkey `SUSP` during a hold: the aircraft is led round to the inbound course and sequencing starts again | std | sourced | medium |
| FPL-164 | 02177-03b#s5-5-removing-a-user-defined-hold-from-a-flight-plan | `CLR` on the row `HOLD`: `Remove Holding Pattern?`, `OK` or `Cancel`, `ENT` | std | sourced | medium |
| FPL-165 | 02177-03b#s5-5-removing-a-user-defined-hold-at-an-off-route-direct-to | An off-route hold is removed with direct-to key, `MENU`, `Cancel Direct-To NAV`, `ENT` | std | sourced | medium |
| FPL-166 | 02177-03b#s5-5-arrival-alerts | Box `Arrival Alert` on `Aux - System Setup 1`: `On`/`Off` and a distance up to 99.9 units to the final destination (direct-to waypoint or last waypoint of the plan) | std | sourced | medium |
| FPL-167 | 02177-03b#s5-5-arrival-alerts | With the alert on and the distance reached: `Arrival at waypoint` in the navigation status box and `WPT ARRIVAL - Arriving at waypoint - [xxxx]` on the PFD | std | sourced | medium |
| FPL-168 | 02177-03b#s5-5-arrival-alerts | With the alert off: only `Arriving at waypoint` in the status box, about ten seconds before the destination | std | sourced | medium |
| FPL-169 | 02177-03b#s5-5-importing-and-exporting-flight-plans | Plans can be stored, copied, inverted, deleted, named (comment), imported and exported | std | sourced | medium |
| FPL-170 | 02177-03b#s5-5-importing-and-exporting-flight-plans | Import and export go by SD card, or over a wireless link to a mobile device | std | sourced | medium |
| FPL-171 | 02177-03b#s5-5-importing-and-exporting-flight-plans | A plan sent by the mobile device is pending: it can be ignored, previewed, stored or activated | std | sourced | medium |
| FPL-172 | 02177-03b#s5-5-importing-and-exporting-flight-plans | A pending plan opens a pop-up at the lower right of the MFD (`1 PENDING FLIGHT PLAN`, `Press "ENT" to preview`, `Press "CLR" to ignore`), and the annunciation `Connext` appears at the right of the page title | std | sourced | medium |
| FPL-173 | 02177-03b#s5-5-ignoring-a-flight-plan-transfer-from-a-wireless-connection | `CLR` or softkey `Ignore` removes the pop-up; the plan stays in the catalog as pending | std | sourced | medium |
| FPL-174 | 02177-03b#s5-5-previewing-a-flight-plan-transfer-from-a-wireless-connection | `ENT`, softkey `Preview` or page menu `Preview Flight Plan` opens the page `FPL - Preview Flight Plan` | std | sourced | medium |
| FPL-175 | 02177-03b#s5-5-importing-and-exporting-flight-plans | The pop-up of a pending plan has the round light blue sign of the wireless link above its text; `1 PENDING FLIGHT PLAN` in white on a dark field, the two key hints smaller below it | std | sourced | medium |
| FPL-176 | 02177-03b#s5-5-storing-a-pending-flight-plan | On the preview page softkey `Store`, button `Store?` or page menu `Store Flight Plan` stores it and removes the annunciation | std | sourced | medium |
| FPL-177 | 02177-03b#s5-5-activating-a-pending-flight-plan | On the preview page softkey `Activate`, button `Activate?` or page menu `Activate Flight Plan`: `Activate Flight Plan?` with `OK` highlighted; it becomes the active plan and leaves the catalog | std | sourced | medium |
| FPL-178 | 02177-03b#s5-5-deleting-a-pending-flight-plan | Deleting a pending plan: softkey `Delete`, `CLR` or page menu `Delete Flight Plan`: `Delete Flight Plan XX?`, `OK` or `Cancel` | std | sourced | medium |
| FPL-179 | 02177-03b#s5-5-deleting-all-pending-flight-plans | Page menu `Delete All Pending`: `Delete all pending flight plans?`, `OK` or `Cancel` | std | sourced | medium |
| FPL-180 | 02177-03b#s5-5-importing-a-flight-plan-from-an-sd-card | An SD card with a flight plan goes into the upper of the two slots of the MFD | std | sourced | medium |
| FPL-181 | 02177-03b#s5-5-importing-a-flight-plan-from-an-sd-card | Softkey `Import` or page menu `Import Flight Plan` with an empty place highlighted: list of the plans on the card; `ENT` starts, `ENT` confirms | std | sourced | medium |
| FPL-182 | 02177-03b#s5-5-importing-a-flight-plan-from-an-sd-card | With a used place highlighted: `Overwrite existing flight plan? OK or Cancel` first | std | sourced | medium |
| FPL-183 | 02177-03b#s5-5-importing-a-flight-plan-from-an-sd-card | An imported waypoint with the name of a stored one but another position is renamed by adding characters to its name | std | sourced | medium |
| FPL-184 | 02177-03b#s5-5-exporting-a-flight-plan-to-an-sd-card | Softkey `Export` or page menu `Export Flight Plan`: the file name can be changed; `ENT` starts, `ENT` confirms | std | sourced | medium |
| FPL-185 | 02177-03b#s5-5-exporting-a-flight-plan-to-an-sd-card | The exported plan has no procedures and no airways | std | sourced | medium |
| FPL-186 | 02177-03b#tab-5-15 | Message `Flight plan successfully imported.`: the file was stored as a stored plan | std | sourced | medium |
| FPL-187 | 02177-03b#tab-5-15 | Message `File contained user waypoints only. User waypoints imported successfully. No stored flight plan data was modified.`: the file has waypoints only; they were stored | std | sourced | medium |
| FPL-188 | 02177-03b#tab-5-15 | Message `No flight plan files found to import.`: no plan on the card | std | sourced | medium |
| FPL-189 | 02177-03b#tab-5-15 | Message `Flight plan import failed.`: the data was not imported | std | sourced | medium |
| FPL-190 | 02177-03b#tab-5-15 | Message `Flight plan partially imported.`: some waypoints had errors; a partial stored plan exists | std | sourced | medium |
| FPL-191 | 02177-03b#tab-5-15 | Message `File contained user waypoints only.`: waypoints only, and one or more did not import | std | sourced | medium |
| FPL-192 | 02177-03b#tab-5-15 | Message `Too many points. Flight plan truncated.`: more waypoints than the system holds; as many as possible were imported | std | sourced | medium |
| FPL-193 | 02177-03b#tab-5-15 | Message `Some waypoints not loaded. Waypoints locked.`: the navigation database lacks some of the waypoints; the plan has to be edited, or it cannot be activated | std | sourced | medium |
| FPL-194 | 02177-03b#tab-5-15 | Message `User waypoint database full. Not all loaded.`: not all user waypoints fit; those of the plan that are missing are locked and the plan must be edited first | std | sourced | medium |
| FPL-195 | 02177-03b#tab-5-15 | Message `One or more user waypoints renamed.`: names were in use | std | sourced | medium |
| FPL-196 | 02177-03b#tab-5-15 | Message `Flight plan contains invalid waypoint(s)`: waypoints invalid or locked; the plan can be deleted, or edited before use | std | sourced | medium |
| FPL-197 | 02177-03b#s5-5-exporting-a-flight-plan-to-an-sd-card | Message `Flight plan successfully exported.` | std | sourced | medium |
| FPL-198 | 02177-03b#s5-5-exporting-a-flight-plan-to-an-sd-card | Message `Flight plan export failed.`: too little room or card removed | std | sourced | medium |
| FPL-199 | 02177-03b#s5-5-inverting-the-active-flight-plan | Page menu `Invert Flight Plan`: `Invert active flight plan?`; `ENT` inverts and activates; `CLR` or `Cancel` refuses | std | sourced | medium |
| FPL-200 | 02177-03b#s5-5-inverting-the-active-flight-plan | Page `FPL - Flight Plan Catalog` marks a pending plan with `Pending` at the right of its row | std | sourced | medium |
| FPL-201 | 02177-03b#s5-5-inverting-and-activating-a-stored-flight-plan-on-the-mfd | Catalog: softkey `Invert` or page menu `Invert & Activate FPL?`: `Invert and activate stored flight plan?`, `OK` highlighted | std | sourced | medium |
| FPL-202 | 02177-03b#s5-5-deleting-the-active-flight-plan | Activating another plan replaces the active one; switching the system off erases it (see retention) | std | sourced | medium |
| FPL-203 | 02177-03b#s5-5-deleting-the-active-flight-plan-deleting-the-active-flight-plan | Page menu `Delete Flight Plan`: `Delete all waypoints in flight plan?`, `OK` highlighted; navigation by the system stops | std | sourced | medium |
| FPL-204 | 02177-03b#s5-5-active-flight-plan-retention | Retention: at power-up the last active plan comes back if the aircraft is on the ground at the origin airport | std | sourced | medium |
| FPL-205 | 02177-03b#s5-5-active-flight-plan-retention | The plan is dropped if its last change is more than 12 hours old, or if the aircraft is anywhere but on the ground within 5 nm of the origin airport | std | sourced | medium |
| FPL-206 | 02177-03b#s5-5-stored-flight-plan-functions | The memory holds 99 plans at most, each with 100 waypoints at most | std | sourced | medium |
| FPL-207 | 02177-03b#s5-5-stored-flight-plan-functions | With a full memory an imported plan overwrites the last plan of the catalog | std | sourced | medium |
| FPL-208 | 02177-03b#s5-5-stored-flight-plan-functions | Activating a stored plan replaces the active plan; the stored plan is not changed, nor is it by `Invert` | std | sourced | medium |
| FPL-209 | 02177-03b#s5-5-stored-flight-plan-functions | After a database change the procedures of stored plans are updated by themselves if they were not modified | std | sourced | medium |
| FPL-210 | 02177-03b#s5-5-stored-flight-plan-functions | A procedure that is no longer in the database is taken out of the stored plans, and an alert says that stored plans need editing | std | sourced | medium |
| FPL-211 | 02177-03b#s5-5-stored-flight-plan-functions | Page `FPL - Stored Flight Plan`: place in memory, comment, procedure, waypoint and airway names, `DTK`, `DIS`, altitude | std | sourced | medium |
| FPL-212 | 02177-03b#s5-5-viewing-information-about-a-stored-flight-plan | The catalog is one click of the small FMS knob after `FPL - Active Flight Plan` | std | sourced | medium |
| FPL-213 | 02177-03b#s5-5-storing-a-flight-plan | Page menu `Store Flight Plan`: confirmation with `OK` highlighted; the plan goes to the next free place | std | sourced | medium |
| FPL-214 | 02177-03b#s5-5-storing-a-flight-plan | Softkeys on `FPL - Stored Flight Plan`: `Map Opt` 3, `New WPT` 4, `LD DP` 6, `LD STAR` 7, `LD APR` 8, `Activate` 10, `Checklist` 12 | std | sourced | medium |
| FPL-215 | 02177-03b#s5-5-activating-a-stored-flight-plan-on-the-mfd | Catalog: softkey `Activate`, `ENT` or page menu `Activate Flight Plan`: `Activate stored flight plan?`, `OK` highlighted, `Cancel` or `CLR` refuses | std | sourced | medium |
| FPL-216 | 02177-03b#s5-5-copying-a-stored-flight-plan-to-another-flight-plan-memory | Catalog: softkey `Copy` or page menu `Copy Flight Plan`: `Copy to flight plan XX?`, `OK` highlighted | std | sourced | medium |
| FPL-217 | 02177-03b#s5-5-deleting-a-stored-flight-plan | Catalog: softkey `Delete`, `CLR` or page menu `Delete Flight Plan`: `Delete flight plan XX?`, `OK` highlighted | std | sourced | medium |
| FPL-218 | 02177-03b#s5-5-stored-flight-plan-functions | Page menu `Delete All`: `Delete all flight plans?`, `OK` highlighted; not available in flight | std | sourced | medium |
| FPL-219 | 02177-03b#s5-5-changing-a-flight-plan-comment-name | The comment (name) of a plan is edited in its field at the top of the list, on the PFD and the MFD | std | sourced | medium |
| FPL-220 | 02177-03b#s5-5-inverting-the-active-flight-plan | After `Invert Flight Plan` the leg becomes active that leads to the last waypoint before the one that was active, whichever way the aircraft was flying; while none was active it is the first leg. A waypoint that has left the plan, as procedures are left out, does not count, nor does the new origin. The leg begins at the waypoint before it, so legs that are over are passed. Where no such waypoint is left, the flight goes on direct to the one that was active. OBS mode at a waypoint of the plan ends first. A direct course to a point outside the plan goes on. | std | assumed | medium |
| FPL-221 | 02177-03b#s5-5-adding-waypoints | The second waypoint that is entered by hand into the active flight plan makes the leg between the two active, if none is active. Later ones leave the active leg as it is. | std | assumed | medium |
| FPL-222 | 02177-03b#s5-5-direct-to-navigation | The direct-to key, pressed while the window `Direct To` is open, closes it and changes nothing. | std | assumed | low |
| FPL-223 | 02177-03b#s5-5-selecting-a-manual-direct-to-course, 02177-03b#fig-5-38 | A course for the direct-to counts from the magnetic north at the waypoint. It begins with the great circle from the aircraft as that arrives there, which is what is shown, and is entered figure by figure. 000 is north, as 360 is. Figures above 360 are no course: `ENT` does not accept them, and they go as the cursor leaves them. A course goes when another waypoint is entered. | std | assumed | medium |
| FPL-224 | 02177-03b#s5-5-adding-waypoints | The list `Recent` of the waypoint submenu has the 20 waypoints that the crew has put into the flight plan or flown to direct last, the last one first and each once. One of the crew stands there as it is now, and no longer once it is deleted. The list stays through a new flight and without power. | std | assumed | low |
| FPL-225 | 02177-03b#s5-5-adding-waypoints | The submenu opens on an entry without letters and on a whole identifier, with the cursor on the name of its list and no waypoint highlighted. In a name that is begun the small knob goes through the letters in both directions. The lists stop at the first and at the last. The large knob goes from the name of the list to its first waypoint, stops at the last and goes back to the name; another list begins at its name. `ENT` takes nothing on the name. In the window of a direct course the push of the knob leaves it open. When it closes, the flight plan keeps the empty entry, and the direct-to what was in its window. | std | assumed | low |
| FPL-226 | 02177-03b#s5-5-adding-waypoints | The list `Nearest` has 25 airports at most, not farther than 200 NM from where the aircraft was when the submenu was opened, so that they keep their places while the crew chooses. The highlight stays with its waypoint when the other display moves that in a list. One that is no longer in the list when `ENT` is pressed is not taken: the list is shown as it is then, with the cursor on its name. | std | assumed | medium |
| FPL-227 | 02177-03b#s5-5-selecting-a-nearest-recent-or-user-waypoint-as-a-direct-to | The list `Flight Plan` has the points of the active flight plan in their order, with both ends, while one of its legs is flown, and none otherwise. | std | assumed | low |
| FPL-228 | 02177-03b#s5-5-adding-waypoints | The submenu stands in the window of the waypoint, whose identifier stays in sight, and has the only cursor of the display while it is open. | std | assumed | low |
| FPL-229 | 02177-03b#s5-5-arrival-alerts | The final destination is the waypoint at the end of the active plan, or before a missed approach that of the landing, and the waypoint of a direct-to when that lies outside the plan. The distance to it is the way along the plan. The alert is there when it is as short as set, once for each destination and again when it was longer meanwhile; while the position is not known nothing changes. With the alert on, the status box has its words, in white, for 10 seconds in the place of the active leg; with the alert off, while the time at the present ground speed is 10 seconds or less. At first the alert is on, at 1.0 nautical mile. | std | assumed | medium |
| FPL-230 | 02177-03b#s5-5-selection-and-modification-methods, 02177-03b#s5-5-changing-the-flight-plan-view | Top level of the active flight plan page: `Map Opt` in slot 3, `New WPT` in slot 4, `View` in slot 5, `VNV Prof` in slot 6, `ENBL VNV` in slot 7, `VNV` in slot 8 with the direct-to sign behind it, `ATK OFS` in slot 9, `ACT Leg` in slot 10, `Charts` in slot 11; `View` level: `Wide` in slot 5, `Narrow` in slot 6, `Leg-Leg` in slot 8, `CUM` in slot 9, `Back` in slot 11 | std | sourced | medium |
| FPL-231 | 02177-03b#s5-5-flight-plan-views, 02177-03b#s5-5-split-screen | At first the active flight plan page is narrow and has the distances leg by leg; what is chosen stays until the display loses its power. The cumulative distance of a point is the length of the plan from its beginning to that point, wherever the aircraft is; with a gap in the way it is dashes. A point behind the aircraft has no distance. The wide view takes the whole width of the page, with the added columns behind the altitude. For the active leg and those behind it: `Fuel REM` the fuel by the totalizer that is left at the point with the present flow and ground speed, whole gallons, and how long it lasts from there, with 0 and dashes where there is not enough; `ETE` the time for that leg alone, in either view; `ETA` the time of day at the point; `BRG` the direction from the aircraft to the point. Without an active leg all points but the first have them. What is not known is dashes. What goes by the place is amber while that is reckoned. | std | assumed | medium |
| FPL-232 | 02177-03b#fig-5-43, 02177-03b#s5-5-viewing-information-about-a-stored-flight-plan | The list of the stored flight plans has a line for each of the 99 places, twelve at a time, with a bar beside it. A plan has its comment there, up to 25 characters; without one it has its departure and its destination, and where it has no such airport its first and its last waypoint. An empty place has lines. Pushing the FMS knob brings the cursor and takes it away; either ring moves it from line to line and stops at the first and at the last place. What the box `Flight Plan Info` does not know has lines. | std | assumed | medium |
| FPL-233 | 02177-03b#s5-5-storing-a-flight-plan | `Store Flight Plan` asks `Store flight plan?`. While all 99 places have a plan nothing is stored or replaced, and the window says `Flight plan memory is full.` and `Delete unnecessary flight plans.` until `ENT` or `CLR`, on the multi-function display also until a push of the knob. Both displays do so. | std | assumed | medium |
| FPL-234 | 02177-03b#s5-5-activating-a-stored-flight-plan-on-the-mfd, 02177-03b#s5-5-inverting-and-activating-a-stored-flight-plan-on-the-mfd | A stored flight plan that is activated, inverted or not, is flown along its first leg, that between its first two waypoints; legs that are over are passed. One with a single waypoint has no active leg. A direct course and the temperature at the destination go with the plan that was active before. The page stays open. | std | assumed | medium |
| FPL-235 | 02177-03b#fig-5-66, 02177-03b#s5-5-creating-a-flight-plan, 02177-03b#s5-5-adding-waypoints, 02177-03b#s5-5-removing-an-individual-waypoint-from-a-flight-plan | On the page `FPL - Stored Flight Plan` the cursor stands on the number of the plan at first; the large ring takes it to the name, to the list and back. A push of the knob takes the cursor away with whatever is not confirmed, and the next push leads back to the catalog; a ring brings the cursor back and works as from the number. `New WPT` opens an entry at the cursor; from the number, from the name and without a cursor the waypoint goes before the first one. A blank plan takes a place with its first waypoint and cannot be activated before, and a plan that loses its last one gives its place back. Every change is stored as soon as it is confirmed. Of the answers to `Activate stored flight plan?` after `ENT`, `Edit` stands behind `OK` and `Cancel`. | std | assumed | medium |
| FPL-236 | 02177-03b#s5-5-changing-a-flight-plan-comment-name | The comment of a flight plan has up to 25 letters, figures and blanks. The large ring reaches it above the list; there the small ring opens it with what is written already and chooses the letter, the large ring goes from letter to letter, and `ENT` accepts it. `CLR` or the menu drops what is not accepted, and on the multi-function display a push of the knob does too. An empty comment gives the plan its name back. It goes with the plan when that is stored, copied or activated, and goes with the active plan when that is deleted. | std | assumed | medium |
| FPL-237 | 02177-03b#s5-5-adding-waypoints | Once the multi-function display has changed the active flight plan while something is entered or asked in the window `Flight Plan` of the flight display, that is lost and `Flight Plan Modified By Other User` stands there until `ENT` or `CLR`. Nor does `ENT` confirm what was entered or asked on the page with the active flight plan before the flight display changed the plan. The window for a direct course and the questions about a stored flight plan stay: what they do is what they say, whichever plan is active by then. | std | assumed | medium |
| FPL-245 | 02177-03b#s5-5-entering-an-along-track-offset-distance | The option and `ATK OFS` open a window over the plan with the name of the waypoint at the cursor and the entry of a sign and three figures, which begins as `-000`: the large knob goes among its places and the small one changes them. Without a distance `ENT` does nothing. The cursor stays on the waypoint from which was measured. `CLR` and the FMS knob take the entry back, and a change of the plan on the other display does | std | assumed | low |
| FPL-246 | 02177-03b#s5-5-entering-an-along-track-offset-distance | `ATK OFS` and the option are subdued where the plan has room neither a mile before the waypoint nor a mile behind it, and on an offset waypoint itself. A distance that the plan does not allow is refused with `Invalid flight plan modification` | std | assumed | low |
| FPL-247 | 02177-03b#fig-5-60 | In the list the distance stands behind the name with its sign and a small unit, `ICT -12NM`, and the ground of the cursor reaches to the end of the unit | std | sourced | low |
| FPL-248 | 02177-03b#system-messages, 02177-03b#s5-5-stored-flight-plan-functions | A stored flight plan has its user waypoints where they are when it is opened or activated, each found by its name, even where another one has been given that name since. One whose name is no longer there, or that was moved while a point lies at a distance along the way to it or from it, stays where it was stored; the plan can be opened then and not be activated until that waypoint is taken out, and a notice says so in both cases | std | assumed | medium |
| FPL-249 | 02177-03b#s5-5-stored-flight-plan-functions, 02177-03b#system-messages | Whoever runs the deck can keep the stored flight plans for the next start. Each comes back at its number. One that cannot be read then is lost alone, and message ANN-109 comes | std | assumed | medium |
| FPL-250 | 02177-03b#s5-5-active-flight-plan-retention | The plan of FPL-204 uses the departure airport or, without one, its first waypoint if that is an airport. It comes back with its first leg active, without retuning the NAV radios, with the altitudes of the crew on the enroute legs (procedure legs come back as published), its procedures as the database has them and the waypoints of the crew where they are now; without one of these it is dropped. Until the position, the contact with the ground and the database are known it waits, and it ends when the crew begins another plan meanwhile. Whoever runs the deck can keep it for the next start, and a computer clock set back treats it as new | std | assumed | medium |
| VNV-001 | 02177-03b#s5-5-direct-to-navigation | Vertical navigation uses barometric altitude, not GPS altitude, and serves cruise and descent | std | sourced | medium |
| VNV-002 | 02177-03b#s5-5-flight-plan-waypoint-constraints | A VNV direct-to to the FAF, an FPA set by hand for the FAF, or an altitude set by hand at the FAF switches the Transition to Approach (TTA) off | std | sourced | medium |
| VNV-003 | 02177-03b#s5-5-altitude-constraints | Altitude constraints come from the navigation database or from the pilot and belong to a waypoint of the plan | std | sourced | medium |
| VNV-004 | 02177-03b#s5-5-altitude-constraints | A published BETWEEN restriction is shown in white as AT-or-ABOVE with its lower altitude | std | sourced | medium |
| VNV-005 | 02177-03b#s5-5-altitude-constraints | Loading a procedure designates its altitude constraints by itself; designated altitudes are cyan | std | sourced | medium |
| VNV-006 | 02177-03b#s5-5-altitude-constraints | An altitude is designated by hand: cursor to the altitude, small knob, `ENT`. Only altitudes that can be used for guidance can be reached by the cursor; the others are white | std | sourced | medium |
| VNV-007 | 02177-03b#s5-5-altitude-constraints | A designated altitude is always crossed AT, whatever the published kind | std | sourced | medium |
| VNV-008 | 02177-03b#s5-5-altitude-constraints | Designated altitudes are shown without bars above or below | std | sourced | medium |
| VNV-009 | 02177-03b#s5-5-altitude-constraints | The FAF altitude can be changed, above or below the published one, if the FAF can be used for vertical guidance | std | sourced | medium |
| VNV-010 | 02177-03b#s5-5-altitude-constraints | Before every designated altitude the system works out advisory altitudes; they are white and not designated | std | sourced | medium |
| VNV-011 | 02177-03b#s5-5-altitude-constraints | `CLR` on a designated altitude takes the designation away: the altitude turns white and is not used | std | sourced | medium |
| VNV-012 | 02177-03b#s5-5-altitude-constraints | Advisory altitudes are worked out again after every designation, change or removal | std | sourced | medium |
| VNV-013 | 02177-03b#s5-5-altitude-constraints | An altitude is entered as flight level, feet MSL or feet AGL; AGL only for airports | std | sourced | medium |
| VNV-014 | 02177-03b#s5-5-altitude-constraints | Guidance is given only for valid descent constraints that are designated | std | sourced | medium |
| VNV-015 | 02177-03b#s5-5-altitude-constraints | A crossed-out altitude is invalid because of aircraft limits or its order in the plan | std | sourced | medium |
| VNV-016 | 02177-03b#s5-5-altitude-constraints | If a constraint is removed and the database has one, the published altitude comes back in white; a changed published altitude can be put back | std | sourced | medium |
| VNV-017 | 02177-03b#s5-5-altitude-constraints | Look of AT or ABOVE: a line below the altitude (`5000FT`) | std | sourced | medium |
| VNV-018 | 02177-03b#s5-5-altitude-constraints | Look of AT or BELOW: a line above the altitude (`3000FT`) | std | sourced | medium |
| VNV-019 | 02177-03b#s5-5-altitude-constraints | Look of AT: lines above and below the altitude (`2300FT`) | std | sourced | medium |
| VNV-020 | 02177-03b#s5-5-altitude-constraints | Temperature compensated altitude: a small white snowflake, 18 px, beside the altitude | std | sourced | medium |
| VNV-021 | 02177-03b#s5-5-altitude-constraints | White without lines: advisory altitude estimated by the system | std | sourced | medium |
| VNV-022 | 02177-03b#tab-5-11 | White with lines: altitude of the database, for reference, not designated | std | sourced | medium |
| VNV-023 | 02177-03b#s5-5-altitude-constraints | Cyan: designated; a light blue pencil sign after the altitude: changed by hand | std | sourced | medium |
| VNV-024 | 02177-03b#s5-5-altitude-constraints | Cyan crossed by two thin lines from corner to corner: cannot be used | std | sourced | medium |
| VNV-025 | 02177-03b#s5-5-entering-designating-or-modifying-an-altitude-constraint | Entry of a flight level: on the first character, the small knob turned counter-clockwise from 0 or clockwise from 9 changes the field to `FL`; then three digits | std | sourced | medium |
| VNV-026 | 02177-03b#s5-5-entering-designating-or-modifying-an-altitude-constraint | For an airport without a runway `ENT` offers `MSL` or `AGL`; small knob chooses, `ENT` accepts | std | sourced | medium |
| VNV-027 | 02177-03b#s5-5-removing-undesignating-an-altitude-constraint | `CLR` on an altitude: `Remove VNV altitude?`; `OK` and `ENT` | std | sourced | medium |
| VNV-028 | 02177-03b#s5-5-reverting-a-manually-entered-altitude-constraint-back-to-the | `CLR` on an altitude changed by hand: `Remove or Revert to published VNV altitude of nnnnnFT?`; `Revert` and `ENT` puts the published altitude back | std | sourced | medium |
| VNV-029 | 02177-03b#s5-5-qfe-constraints | With Baro QFE on, all QNH altitudes of the plan are shown as height above the reference airfield in brackets | std | sourced | medium |
| VNV-030 | 02177-03b#s5-5-qfe-constraints | With Baro QFE on, flight levels stay `FLXXX`, white or cyan, without brackets | std | sourced | medium |
| VNV-031 | 02177-03b#s5-5-qfe-constraints | With QFE active and a flight level constraint coming next, the system gives a system message and inhibits VNAV guidance; it goes on when QFE is off or the constraint is passed | std | sourced | medium |
| VNV-032 | 02177-03b#s5-5-qfe-constraints | The QFE references `FMS ORIG` and `FMS DEST` do not follow later changes of the plan | std | sourced | medium |
| VNV-033 | 02177-03b#s5-5-entering-or-modifying-a-baro-qfe-altitude-constraint | Entry with QFE: changing an altitude shows the MSL value in the field, a new one starts with `00000FT`; after `ENT` the small knob highlights `QFE`, `ENT` accepts; shown in brackets | std | sourced | medium |
| VNV-034 | 02177-03b#s5-5-flight-plan-vertical-navigation | Vertical path guidance and altitude constraints work for leg types AF, CD, CF, CI, CR, DF, FC, FD, PI, RF, TF | std | sourced | medium |
| VNV-035 | 02177-03b#s5-5-flight-plan-vertical-navigation | Altitude constraints are not kept in stored flight plans | std | sourced | medium |
| VNV-036 | 02177-03b#s5-5-flight-plan-vertical-navigation | The vertical path is a line between two waypoints with altitudes, or an angle from a waypoint with altitude; deviation is linear | std | sourced | medium |
| VNV-037 | 02177-03b#s5-5-flight-plan-vertical-navigation | Softkey `ENBL VNV` on `FPL - Active Flight Plan` enables vertical navigation; its label turns to `Cncl VNV` | std | sourced | medium |
| VNV-038 | 02177-03b#s5-5-flight-plan-vertical-navigation | Cancelling makes `V DEV`, `VS REQ` and the time to TOD/BOD invalid, and removes the vertical deviation and the required vertical speed indicators from the PFD | std | sourced | medium |
| VNV-039 | 02177-03b#s5-5-flight-plan-vertical-navigation | With vertical navigation off, the fields of the box `Active VNV Profile` are dashes; it stays off until enabled by hand | std | sourced | medium |
| VNV-040 | 02177-03b#s5-5-flight-plan-vertical-navigation | In reversionary mode a direct-to waypoint is the only one for which vertical guidance can be switched on | std | sourced | medium |
| VNV-041 | 02177-03b#s5-5-flight-plan-vertical-navigation | Vertical guidance can be flown by hand or by the coupled autopilot | std | sourced | medium |
| VNV-042 | 02177-03b#s5-5-flight-plan-vertical-navigation | VNV does not work as long as the sequencing of waypoints is suspended | std | sourced | medium |
| VNV-043 | 02177-03b#s5-5-flight-plan-vertical-navigation | Enabling VNV again after an inhibit can give a steep angle and a wrong picture in the vertical situation display | std | sourced | medium |
| VNV-044 | 02177-03b#s5-5-enabling-and-disabling-vnv-guidance | Page menu items `Enable VNV` and `Cancel VNV` do the same as the softkey | std | sourced | medium |
| VNV-045 | 02177-03b#s5-5-enabling-and-disabling-vnv-guidance | Guidance begins with the waypoint in the box `Active VNV Profile`. Unless another is chosen, that is the first in the plan whose altitude counts for vertical navigation | std | sourced | medium |
| VNV-046 | 02177-03b#s5-5-active-vnav-profile | Fields of the box `Active VNV Profile`: active vertical waypoint with altitude; `TOD` (or `BOD`) time; `VS TGT`; `FPA`; `VS REQ`; `V DEV` | std | sourced | medium |
| VNV-047 | 02177-03b#s5-5-active-vnav-profile | `VS TGT` and `FPA` can be entered; a change of one changes the profile | std | sourced | medium |
| VNV-048 | 02177-03b#s5-5-active-vnav-profile | Default flight path angle is -2.5 degrees | std | sourced | medium |
| VNV-049 | 02177-03b#s5-5-modifying-the-vs-tgt-and-fpa | Softkey `VNV Prof`, or page menu `Select VNV Profile Window`, puts the cursor in the box | std | sourced | medium |
| VNV-050 | 02177-03b#s5-5-vertical-situation-display-vsd | The vertical situation display (VSD) stands at the bottom of the page `Map - Navigation Map` | std | sourced | medium |
| VNV-051 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD content by mode: terrain and obstacles, selected altitude, vertical track vector, and from the active plan its waypoints, constraints, VNAV profile, TOD/BOD and destination runway | std | sourced | medium |
| VNV-052 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD horizontal range in track mode: the range of the map | std | sourced | medium |
| VNV-053 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD horizontal range in flight plan mode: the smaller of twice the map range and the smallest range that shows all of the plan that is left | std | sourced | medium |
| VNV-054 | 02177-03b#s5-5-vertical-situation-display-vsd | The altitude range of the VSD follows the map range in a constant ratio between a least and a greatest limit, and stays at the greatest above that | std | sourced | medium |
| VNV-055 | 02177-03b#s5-5-vertical-situation-display-vsd | The aircraft symbol is at the left side of the VSD: near the top in descent, at the bottom on the ground and in climb, in the middle in cruise or when the phase is not known | std | sourced | medium |
| VNV-056 | 02177-03b#s5-5-vertical-situation-display-vsd | When labels of two waypoints overlap, one is left out and its dashed line is darker grey. The one that stays: first the current To waypoint, then one with an altitude constraint, then the one nearer the aircraft | std | sourced | medium |
| VNV-057 | 02177-03b#s5-5-vertical-situation-display-vsd | Terrain and obstacles are drawn when the aircraft is low enough for them to be in view; terrain is grey when terrain is `Off` | std | sourced | medium |
| VNV-058 | 02177-03b#s5-5-vertical-situation-display-vsd | The terrain outline is the highest terrain within a set width along the plan (or track), from the aircraft to the end of the range or of the plan | std | sourced | medium |
| VNV-059 | 02177-03b#s5-5-vertical-situation-display-vsd | The constraint value stands under the waypoint label in the same colour and form as on the flight plan page | std | sourced | medium |
| VNV-060 | 02177-03b#s5-5-vertical-situation-display-vsd | Every constraint has an icon on the vertical path | std | sourced | medium |
| VNV-061 | 02177-03b#s5-5-vertical-situation-display-vsd | Legs without vertical path (holds, heading legs) have no VNV descent, and the VSD draws no profile for them | std | sourced | medium |
| VNV-062 | 02177-03b#s5-5-vertical-situation-display-vsd | A change of the vertical path less than one minute before sequencing may show the TOD in a wrong place on the VSD; guidance and autopilot are not affected | std | sourced | medium |
| VNV-063 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD picture: mode label at the upper left (white); selected altitude in cyan with its bug; waypoint labels in rounded frames at the top with a dashed vertical line; altitude scale at the left; range marks at the bottom | std | sourced | medium |
| VNV-064 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD path: magenta to the active waypoint, white after it; TOD is a ring with the label `TOD` | std | sourced | medium |
| VNV-065 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD constraint icon: cyan for a designated altitude, white for a published one; the tip of the icon is at the altitude | std | sourced | medium |
| VNV-066 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD shows the approach glidepath and the destination runway | std | sourced | medium |
| VNV-067 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD mode `Auto`, annunciation `AUTO FPL`: active plan available and aircraft inside the swath; shows terrain and obstacles along the plan, vertical track vector, selected altitude, plan data | std | sourced | medium |
| VNV-068 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD mode `Auto`, annunciation `AUTO TRK`: aircraft outside the swath, or no active plan; shows terrain and obstacles along the track, vertical track vector, selected altitude | std | sourced | medium |
| VNV-069 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD mode `Flight Plan` (softkey `FPL`), annunciation `FPL`: as `AUTO FPL`, whatever the swath; without a plan only the message `Flight Plan Not Available` | std | sourced | medium |
| VNV-070 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD mode `Track` (softkey `TRK`), annunciation `TRK`: as `AUTO TRK`, always | std | sourced | medium |
| VNV-071 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD size: the bottom 265 px of the map, full map width (x 150..1023, y 473..738), white line on top; the range ring above it shrinks to about 104 px radius and its centre moves to the middle of the part that is left | std | sourced | medium |
| VNV-072 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD altitude scale: white line at x 224, figures right-aligned left of it (10 px high) with a tick each 200 ft at 2.5 and 4 nm, 1000 ft at 10 nm, 2000 ft at 30 nm, 5000 ft at 50 nm, and a short one between, faint grey lines across; 5000 ft = 58 px in the figure | std | sourced | medium |
| VNV-073 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD selected altitude: value in cyan at the upper left (14 px high) with its bug, the same bug on the scale and a dashed line across at the altitude | std | sourced | medium |
| VNV-074 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD swath in approach and departure: 0.6 nm wide | std | sourced | medium |
| VNV-075 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD swath in terminal: 2.0 nm wide | std | sourced | medium |
| VNV-076 | 02177-03b#s5-5-vertical-situation-display-vsd | VSD swath in enroute and oceanic: 4.0 nm wide | std | sourced | medium |
| VNV-077 | 02177-03b#s5-5-vsd-messages | VSD message `Loading…`: new data after a change of range, of full/half size, or after switching on | std | sourced | medium |
| VNV-078 | 02177-03b#s5-5-vsd-messages | VSD message `Flight Plan Not Available`: flight plan mode and no plan with at least one leg | std | sourced | medium |
| VNV-079 | 02177-03b#s5-5-vsd-messages | VSD message `Flight Plan mode unavailable because aircraft off course and active leg over 200 NM`: flight plan mode, active leg longer than 200 nm, and aircraft outside the swath, all together | std | sourced | medium |
| VNV-080 | 02177-03b#s5-5-vsd-messages | VSD message `Aircraft Beyond Active Leg`: flight plan mode, and the aircraft, projected on the plan, has the whole active leg behind it | std | sourced | medium |
| VNV-081 | 02177-03b#s5-5-vsd-messages | VSD message `VSD Not Available`: any of: no valid terrain database; no GPS MSL altitude; no barometric altitude; neither track nor heading; no GPS position; map range less than 1 nm | std | sourced | medium |
| VNV-082 | 02177-03b#s5-5-vsd-messages | VSD message `VSD Data is old, disable and enable VSD`: no new data for 2 seconds or more; goes away when data comes again | std | sourced | medium |
| VNV-083 | 02177-03b#s5-5-vsd-messages | Several VSD messages can be shown together | std | sourced | medium |
| VNV-084 | 02177-03b#s5-5-enabling-and-changing-settings-for-the-vertical-situation | Softkeys on the map page: `Map Opt`, `Inset`, then `VSD` or `Off` | std | sourced | medium |
| VNV-085 | 02177-03b#s5-5-enabling-and-changing-settings-for-the-vertical-situation | Softkey `VSD Mode` steps through `Auto`, `FPL`, `TRK` | std | sourced | medium |
| VNV-086 | 02177-03b#s5-5-enabling-and-changing-settings-for-the-vertical-situation | Page menu `Show VSD` / `Hide VSD` does the same | std | sourced | medium |
| VNV-087 | 02177-03b#s5-5-enabling-and-changing-settings-for-the-vertical-situation | `Map Settings` has a group `VSD` with the field `Mode`: `On`/`Off` and `Auto`, `FPL`, `TRK` | std | sourced | medium |
| VNV-088 | 02177-03b#s5-5-vertical-navigation-direct-to | A VNV direct-to is possible to every waypoint of the active plan with a designated altitude: softkey `VNV` with the direct-to sign on `FPL - Active Flight Plan`, or page menu `VNV Direct-To` | std | sourced | medium |
| VNV-089 | 02177-03b#s5-5-vertical-navigation-direct-to | VNV direct-to: the lateral plan is flown on; the altitude change begins at once and is spread along the plan from the present position to that waypoint | std | sourced | medium |
| VNV-090 | 02177-03b#s5-5-vertical-navigation-direct-to | A direct-to with altitude (direct-to key) leaves out the waypoints between; a TOD is worked out from the default flight path angle and the descent begins there | std | sourced | medium |
| VNV-091 | 02177-03b#s5-5-vertical-navigation-direct-to | Activating a direct-to to a waypoint of the plan removes all VNV altitudes before it and keeps those after it | std | sourced | medium |
| VNV-092 | 02177-03b#s5-5-activating-a-vertical-navigation-direct-to | If the highlighted waypoint has no designated altitude, the VNV direct-to takes the first waypoint of the plan that has one | std | sourced | medium |
| VNV-093 | 02177-03b#s5-5-activating-a-vertical-navigation-direct-to | Confirmation window: `Activate vertical Direct-to to: NNNNNFT at XXXXXX?`; `ENT` activates | std | sourced | medium |
| VNV-094 | 02177-03b#s5-5-removing-a-vnv-altitude-constraint | Direct-to key, `MENU`, `Clear Vertical Constraints` highlighted, `ENT` removes a VNV altitude of the direct-to | std | sourced | medium |
| VNV-095 | 02177-03b#fig-5-41 | Vertical navigation is on when the displays get power, and it stays as the crew has set it when the other display goes dark | std | assumed | low |
| VNV-096 | 02177-03b#tab-2-2, 02177-03b#system-messages | No path is steeper than 6° or needs a descent of more than 4,000 feet a minute at the present ground speed. An altitude can no longer be reached from more than 250 feet above the steepest path to it, and it can again once the aircraft is back on that path | std | assumed | medium |
| VNV-097 | 02177-03b#s5-5-altitude-constraints | The published altitudes of an arrival, and of an approach up to its FAF, lead down by themselves; those of a departure and of a missed approach do not. One that the crew has entered counts in every part of the plan but behind the FAF. Of two altitudes the lower one is the target | std | assumed | medium |
| VNV-098 | 02177-03b#s5-5-enabling-and-disabling-vnv-guidance | With vertical navigation cancelled, a path angle, a vertical speed and a vertical direct-to that the crew has chosen are forgotten; the altitudes in the plan stay | std | assumed | low |
| VNV-099 | 02177-03b#s5-5-altitude-constraints, 02177-03b#fig-5-57 | The altitude that is worked out for a point is that of the path down to the next altitude that counts, and never more than the higher one of the present and the selected altitude. It stays in the list while vertical navigation is cancelled, and is told in tens of feet | std | assumed | low |
| VNV-100 | 02177-03b#s5-5-active-vnav-profile, 02177-03b#fig-5-57 | The box has the altitude, the angle and the speed of the path as long as there is a way down. The time is there only while the aircraft follows its plan, and the required vertical speed and the deviation only while the flight display shows them | std | assumed | low |
| VNV-101 | 02177-03b#s5-5-entering-designating-or-modifying-an-altitude-constraint | On the page of the active plan the large knob goes from a waypoint to its altitude, where one can be entered, and then to the next waypoint. After `ENT` the cursor stays on the altitude | std | assumed | low |
| VNV-102 | 02177-03b#s5-5-entering-designating-or-modifying-an-altitude-constraint | The first click of the small knob on an altitude shows it as five figures, or five noughts without one, with the cursor on the first; further clicks change that. A change between feet and a flight level begins with noughts | std | assumed | low |
| VNV-103 | 02177-03b#s5-5-altitude-constraints | If the aircraft passes the waypoint while its altitude is entered or taken away, the entry closes and nothing is changed | std | assumed | low |
| VNV-104 | 02177-03b#s5-5-modifying-the-vs-tgt-and-fpa | In the `Active VNV Profile` box the cursor comes on `VS TGT`; the large knob goes between it and `FPA`. Each click of the small knob changes `VS TGT` by 100 feet per minute or `FPA` by 0.1 degree, to the right towards the greater number with its sign, and counts at once; none leads beyond the limits of a path | std | assumed | low |
| VNV-105 | 02177-03b#fig-5-57 | `VNV Prof` and `VNV` with the direct-to sign, and the options of the menu, are subdued while vertical navigation is cancelled, and `VNV Prof` also while there is no path whose angle could be changed. With the path, with another page and with work in the list the cursor goes from the box | std | assumed | low |
| VNV-106 | 02177-03b#s5-5-activating-a-vertical-navigation-direct-to | A VNV direct-to is offered only while the aircraft can go down from where it is to that altitude, within the limits of a path; if that ends before `ENT`, nothing changes | std | assumed | medium |
| VNV-107 | 02177-03b#s5-5-entering-a-vnv-altitude-and-along-track-offset-for-the | The altitude field of the window `Direct To` shows what counts at the waypoint: the altitude of the plan, or that of the direct course that is flown, with its offset. The course goes first where it leads to a point outside of the plan. A waypoint of the plan is that of the plan also when it was entered by its name or taken from a list: the active one or the next ahead, if there are several. The first click of the small knob opens an entry with what is there, the large knob goes among its figures and not beyond them, and `CLR` takes the entry back before it closes the window. Another waypoint begins without both. A point behind the final fix and one of a missed approach take no altitude | std | assumed | medium |
| VNV-108 | 02177-03b#s5-5-removing-a-vnv-altitude-constraint | The menu of the window `Direct To` has `Clear Vertical Constraints` above `Cancel Direct-To NAV`, each only while there is what it can take away, and the first of those is highlighted. It takes away the altitude that the window shows. Clearing closes the menu and leaves the window and the course | std | assumed | low |
| VNV-109 | 02177-03b#s5-5-entering-a-vnv-altitude-and-along-track-offset-for-the | The offset of a direct-to is a distance before the waypoint in whole nautical miles from 1 to 999, less than the distance to the waypoint, written `-5NM` and `+0NM` without one. It is entered only where there is an altitude. A distance that is too great is not accepted. Another altitude for the waypoint, given in the list of the plan, takes the offset away | std | assumed | medium |
| VNV-110 | 02177-03b#s5-5-activating-a-vertical-navigation-direct-to, 02177-03b#s5-5-modifying-the-vs-tgt-and-fpa | A direct-to that is activated ends a VNV direct-to, and a path angle or a vertical speed that the crew has chosen: the usual path leads down. A VNV direct-to ends too when another altitude counts at its waypoint, and does not come back once the way down leads elsewhere. An angle or a speed that the crew chooses during it changes nothing of that, and stays when it ends by another altitude | std | assumed | medium |
| VNV-111 | 02177-03b#tab-2-2, 02177-03b#system-messages | That there is no vertical navigation because of the crosstrack or the track angle error is told only where a path would be shown without that error | std | assumed | low |
| VNV-112 | 02177-03b#tab-2-2, 02177-03b#s7-4-vertical-navigation-modes | The flight plan leads down also while the course on the display is that of a radio | std | assumed | medium |
| PRC-001 | 02177-03b#s5-6 | Departures, arrivals and approaches are in the database and are loaded with the `PROC` key | std | sourced | medium |
| PRC-002 | 02177-03b#s5-6 | Some approaches may be in the chart database only: they can be viewed, not flown with guidance | std | sourced | medium |
| PRC-003 | 02177-03b#s5-6 | No waypoint has to be in the plan before a procedure is loaded | std | sourced | medium |
| PRC-004 | 02177-03b#s5-6 | If origin and destination are in the plan, the loading page starts with the fitting airport | std | sourced | medium |
| PRC-005 | 02177-03b#s5-6 | Only one procedure of each kind (DP, STAR, APPR) is in a plan | std | sourced | medium |
| PRC-006 | 02177-03b#s5-6 | Loading puts a header line with the name of the procedure and its waypoints in the plan; the enroute part goes on being flown | std | sourced | medium |
| PRC-007 | 02177-03b#s5-6 | A leg that ends at an altitude has the altitude as its name, form `6368ft`; it ends when that altitude is exceeded | std | sourced | medium |
| PRC-008 | 02177-03b#s5-6 | A heading leg has `hdg` before its course: `hdg 008°` | std | sourced | medium |
| PRC-009 | 02177-03b#s5-6 | A leg that the pilot must end by hand is named `MANSEQ` | std | sourced | medium |
| PRC-010 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | Softkeys `DP`, `STAR`, `APR` on `WPT - Airport Information` open `WPT - Departure Information`, `WPT - Arrival Information`, `WPT - Approach Information` with the same airport | std | sourced | medium |
| PRC-011 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | On these pages the highlighted procedure, runway and transition are previewed on the map; `ENT` goes on to the next box | std | sourced | medium |
| PRC-012 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | The preview draws the chosen procedure thick and white, the other transitions thin and grey | std | sourced | medium |
| PRC-013 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | Softkey `Info 1` returns to the airport page | std | sourced | medium |
| PRC-014 | 02177-03b#s5-6-departures | A new departure replaces a loaded one | std | sourced | medium |
| PRC-015 | 02177-03b#s5-6-departures | A departure is defined by the departure, the transition and the runway | std | sourced | medium |
| PRC-016 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | `PROC` key on the MFD: window `Procedures` with box `Options`: `Activate Vector-to-Final`, `Activate Approach`, `Activate Missed Approach`, `Select Approach`, `Select Arrival`, `Select Departure`; those that cannot be used are subdued | std | sourced | medium |
| PRC-017 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | Below it box `Loaded` with `Approach:`, `Arrival:`, `Departure:` and the loaded names, or dashes; foot `Press the "PROC" key to view the previous page` | std | sourced | medium |
| PRC-018 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport | `PROC` key on the PFD: window `Procedures` with the same six items | std | sourced | medium |
| PRC-019 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the | Page `PROC - Departure Loading`: map with preview; boxes `Airport`, `Departure`, `Runway`, `Transition`, `Sequence`; `Load?` | std | sourced | medium |
| PRC-020 | 02177-03b#s5-6-departures | Softkeys `DP`, `STAR`, `APR` on the loading pages change to the page of that kind; `Go Back` leaves | std | sourced | medium |
| PRC-021 | 02177-03b#s5-6-departures | Order for a departure: airport, departure, runway, transition, `Load?`; each with `ENT`; a box without choice is passed over | std | sourced | medium |
| PRC-022 | 02177-03b#s5-6-departures | Softkeys on the loading pages: `DP` 6, `STAR` 7, `APR` 8, `Go Back` 11, `Checklist` 12; while a list of choices is open the row is blank | std | sourced | medium |
| PRC-023 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-from-the-wpt | On `WPT - Departure Information` the page menu has `Load Departure` | std | sourced | medium |
| PRC-024 | 02177-03b#s5-6-loading-a-departure-procedure-into-a-stored-flight-plan | On `FPL - Stored Flight Plan` softkeys `LD DP`, `LD STAR`, `LD APR`, or page menu `Load Departure`, `Load Arrival`, `Load Approach`, load into the stored plan | std | sourced | medium |
| PRC-025 | 02177-03b#s5-6-removing-a-departure-procedure-from-a-flight-plan | Removing: page menu `Remove Departure`, or `CLR` on its header; a confirmation names the procedure; `OK` highlighted | std | sourced | medium |
| PRC-026 | 02177-03b#s5-6-arrivals | A new arrival replaces a loaded one; an arrival is defined by the arrival, the transition and the runway | std | sourced | medium |
| PRC-027 | 02177-03b#s5-6-arrivals | Page `PROC - Arrival Loading`: boxes `Airport`, `Arrival`, `Transition`, `Runway`, `Sequence`; order airport, arrival, transition, runway, `Load?` | std | sourced | medium |
| PRC-028 | 02177-03b#s5-6-loading-an-arrival-into-the-active-flight-plan-from-the-wpt | On `WPT - Arrival Information` the page menu has `Load Arrival` | std | sourced | medium |
| PRC-029 | 02177-03b#s5-6-removing-an-arrival-procedure-from-a-flight-plan | Removing: page menu `Remove Arrival`, or `CLR` on its header; same confirmation | std | sourced | medium |
| PRC-030 | 02177-03b#s5-6-approaches | Approaches: GPS, navaid and visual. One approach in a plan; a new one replaces the loaded one | std | sourced | medium |
| PRC-031 | 02177-03b#s5-6-instrument-approach | Baro-VNAV on an approach corrects its glidepath by the outside air temperature by itself; compensation values of the pilot have no effect on it | std | sourced | medium |
| PRC-032 | 02177-03b#s5-6-instrument-approach | Direct-to the FAF with an intercept angle of more than 45 degrees suspends the sequencing (`SUSP`) | std | sourced | medium |
| PRC-033 | 02177-03b#s5-6-instrument-approach | Vectors to final draws an extended centre line; there is no guidance to the final approach course | std | sourced | medium |
| PRC-034 | 02177-03b#s5-6-published-approaches-using-gps | A name with `gps` after the navaid (`VORgps 17L`) is an overlay approach: flown by the navaid or by GPS | std | sourced | medium |
| PRC-035 | 02177-03b#s5-6-published-approaches-using-gps | `+V` after an approach level means advisory vertical guidance | std | sourced | medium |
| PRC-036 | 02177-03b#s5-6-published-approaches-using-gps | Approaches in the list have their best level after the name (`RNAVgps Y 35R LPV`) | std | sourced | medium |
| PRC-037 | 02177-03b#s5-6-instrument-approach, 02177-03b#s5-6-loading-and-activating-an-approach | Order of the approach list in the figures: ILS first (by runway), then RNAV (`Y` 17L, `Y` 17R, 31, `Y` 35L, `Y` 35R), then NDB (02177-03b#fig-5-74); after RNAV come `VOR/DME`, `VOR` and `VORgps`, by runway among themselves (02177-03b#fig-5-72) | std | sourced | medium |
| PRC-038 | 02177-03b#s5-6-published-approaches-using-gps | Before an approach with vertical guidance from SBAS is selected, the integrity from SBAS has to be valid for 30 seconds | std | sourced | medium |
| PRC-039 | 02177-03b#s5-6-published-approaches-using-gps | HSI annunciation `LNAV`: approach to the published MDA | std | sourced | medium |
| PRC-040 | 02177-03b#s5-6-published-approaches-using-gps | HSI annunciation `LP`: approach to the published MDA | std | sourced | medium |
| PRC-041 | 02177-03b#tab-5-16 | HSI annunciation `LNAV+V`: the vertical guidance is advisory and leads to the published MDA | std | sourced | medium |
| PRC-042 | 02177-03b#tab-5-16 | HSI annunciation `LP+V`: the vertical guidance is advisory and leads to the published MDA | std | sourced | medium |
| PRC-043 | 02177-03b#tab-5-16 | HSI annunciation `L/VNAV`: the vertical guidance is approved and leads to the published DA | std | sourced | medium |
| PRC-044 | 02177-03b#tab-5-16 | HSI annunciation `LPV`: the vertical guidance is approved and leads to the published DA | std | sourced | medium |
| PRC-045 | 02177-03b#s5-6-published-approaches-using-gps | The level stands in magenta on the HSI at the right of the source | std | sourced | medium |
| PRC-046 | 02177-03b#tab-5-17 | Sources, LNAV: lateral GPS, vertical none | std | sourced | medium |
| PRC-047 | 02177-03b#tab-5-17 | Sources, LNAV+V: lateral GPS, vertical GPS (advisory only) | std | sourced | medium |
| PRC-048 | 02177-03b#tab-5-17 | Sources, LNAV/VNAV: lateral GPS, vertical GPS with SBAS, or Baro VNAV | std | sourced | medium |
| PRC-049 | 02177-03b#tab-5-17 | Sources, LP: lateral GPS with SBAS, vertical none | std | sourced | medium |
| PRC-050 | 02177-03b#tab-5-17 | Sources, LP+V: lateral GPS with SBAS, vertical GPS with SBAS (advisory only) | std | sourced | medium |
| PRC-051 | 02177-03b#tab-5-17 | Sources, LPV: lateral GPS with SBAS, vertical GPS with SBAS | std | sourced | medium |
| PRC-052 | 02177-03b#s5-6-published-approaches-using-gps | Without SBAS the system gives Baro VNAV | std | sourced | medium |
| PRC-053 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LNAV, any time: approach goes on; nothing to do; no downgrade | std | sourced | medium |
| PRC-054 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LNAV+V before the FAF: level in amber, VDI shows `NO GP`, system message; acknowledging the message shows the Baro VNAV glidepath; no downgrade | std | sourced | medium |
| PRC-055 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LNAV+V at or after the FAF: downgraded level in magenta (`LNAV`), VDI shows `NO GP`; nothing to do | std | sourced | medium |
| PRC-056 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LNAV/VNAV before the FAF: level in amber, VDI shows `NO GP`, system message; acknowledging shows the Baro VNAV glidepath; no downgrade | std | sourced | medium |
| PRC-057 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LNAV/VNAV at or after the FAF: downgraded level in magenta (`LNAV`), VDI shows `NO GP`; nothing to do | std | sourced | medium |
| PRC-058 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP more than 1 min before the FAF: level in amber; nothing to do | std | sourced | medium |
| PRC-059 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP within 1 min before the FAF: downgraded level in magenta (`LNAV`), CDI removed, system message; acknowledging shows the CDI again with LNAV | std | sourced | medium |
| PRC-060 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP at or after the FAF: CDI removed, system message; acknowledging `ABORT APR` shows the CDI again; no downgrade | std | sourced | medium |
| PRC-061 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP+V more than 1 min before the FAF: level in amber, VDI shows `NO GP`; nothing to do | std | sourced | medium |
| PRC-062 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP+V within 1 min before the FAF: downgraded level in magenta (`LNAV`), CDI removed, VDI shows `NO GP`, system message; acknowledging shows the CDI again with LNAV | std | sourced | medium |
| PRC-063 | 02177-03b#s5-6-published-approaches-using-gps | SBAS lost on LP+V at or after the FAF: CDI removed, VDI shows `NO GP`, system message `ABORT APR` to acknowledge; no downgrade | std | sourced | medium |
| PRC-064 | 02177-03b#tab-5-18 | SBAS lost on LPV more than 1 min before the FAF: level in amber; nothing to do | std | sourced | medium |
| PRC-065 | 02177-03b#tab-5-18 | SBAS lost on LPV within 1 min before the FAF: downgraded level in amber (`LNAV/VNAV`), VDI shows `NO GP`, system message; acknowledging shows the Baro VNAV glidepath | std | sourced | medium |
| PRC-066 | 02177-03b#tab-5-18 | SBAS lost on LPV at or after the FAF: downgraded level in magenta (`LNAV`), VDI shows `NO GP`; nothing to do | std | sourced | medium |
| PRC-067 | 02177-03b#s5-6-published-approaches-using-gps | The downgrade is the best level the approach publishes minimums for; without one the approach should be aborted | std | sourced | medium |
| PRC-068 | 02177-03b#s5-6-published-approaches-using-gps | GPS integrity too low on the final segment: level in amber, `GPS LOI` on the PFD, system message `LOSS OF GPS NAVIGATION` | std | sourced | medium |
| PRC-069 | 02177-03b#s5-6-published-approaches-using-gps | The same at or after the FAF: also `ABORT APR`, CDI bar removed; it comes back when the message is acknowledged | std | sourced | medium |
| PRC-070 | 02177-03b#s5-6-published-approaches-using-gps | GPS position lost on the final segment: level in amber, `GPS LOI`, `LOSS OF GPS NAVIGATION`; at or after the FAF also `ABORT APR`; the CDI bar is removed and cannot be brought back without a position | std | sourced | medium |
| PRC-071 | 02177-03b#s5-6-visual-approach | Visual approach: path worked out by the system from runway position and course of the database | std | sourced | medium |
| PRC-072 | 02177-03b#s5-6-visual-approach | A visual approach has two transitions: `STRAIGHT` and `VECTORS` | std | sourced | medium |
| PRC-073 | 02177-03b#s5-6-visual-approach | Waypoints of a visual approach: `STRGHT` (initial fix), `FINAL` (final approach fix), `RWxx` (missed approach point) | std | sourced | medium |
| PRC-074 | 02177-03b#s5-6-visual-approach | Choosing a visual approach shows `Obstacle clearance is not provided for visual approaches`; it must be acknowledged with `OK` before the approach is loaded; `Cancel` refuses | std | sourced | medium |
| PRC-075 | 02177-03b#s5-6-loading-and-activating-an-approach | `Load?` adds the approach at the end of the plan and does not fly it; `Activate?` adds it and at once gives guidance to its first waypoint | std | sourced | medium |
| PRC-076 | 02177-03b#s5-6-loading-and-activating-an-approach | `Activate Vector-to-Final` activates the course that leads in to the FAF | std | sourced | medium |
| PRC-077 | 02177-03b#s5-6-loading-and-activating-an-approach | Choosing an approach that is flown by a navaid only shows `NOT APPROVED FOR GPS - GPS guidance is for monitoring only. Load approach?` with `Yes` highlighted | std | sourced | medium |
| PRC-078 | 02177-03b#s5-6-loading-and-activating-an-approach | Without an arrival in the plan, loading an approach makes the destination airport a fly-over waypoint, followed by the approach | std | sourced | medium |
| PRC-079 | 02177-03b#s5-6-loading-and-activating-an-approach | Page `PROC - Approach Loading`: boxes `Airport`, `Approach Channel` (channel, ID), `Approach`, `Transition`, `Minimums`, `Primary Frequency`, `Sequence`; `Load?` or `Activate?` | std | sourced | medium |
| PRC-080 | 02177-03b#s5-6-loading-an-approach-into-the-active-flight-plan-using-the | An approach can be chosen by its channel number: `Channel`, `ENT` selects airport and approach | std | sourced | medium |
| PRC-081 | 02177-03b#s5-6-loading-an-approach-into-the-active-flight-plan-using-the | Minimums on the loading page: `Off`, `BARO`, `TEMP COMP`, then the altitude; with `TEMP COMP` the temperature reported at the destination; `ENT` passes over | std | sourced | medium |
| PRC-082 | 02177-03b#s5-6-loading-an-approach-into-the-active-flight-plan-from-the | From `NRST - Nearest Airports`: softkey `APR` or page menu `Select Approach Window`, choose the approach, softkey `LD APR` or page menu `Load Approach`; the loading page opens at `Transition` | std | sourced | medium |
| PRC-083 | 02177-03b#s5-6-loading-and-activating-an-approach | Into a stored plan an approach is only loaded, without minimums and without `Activate?` | std | sourced | medium |
| PRC-084 | 02177-03b#s5-6-activating-a-previously-loaded-approach | With an approach loaded, `PROC` opens with `Activate Approach` highlighted; `ENT` activates it | std | sourced | medium |
| PRC-085 | 02177-03b#s5-6-loading-and-activating-an-approach-using-the-menu-key | Page menu of the approach loading page: `Load & Activate Approach` highlighted | std | sourced | medium |
| PRC-086 | 02177-03b#s5-6-removing-an-approach-from-the-active-or-stored-flight-plan | Removing: page menu `Remove Approach`, or `CLR` on its header; a confirmation names it; `OK` highlighted | std | sourced | medium |
| PRC-087 | 02177-03b#s5-6-missed-approach | With the missed approach active, `MAPR` stands on the HSI beside the CDI | std | sourced | medium |
| PRC-088 | 02177-03b#s5-6-missed-approach | Missed approach activated before the MAP: sequencing goes on along the approach and into the missed approach | std | sourced | medium |
| PRC-089 | 02177-03b#s5-6-missed-approach | If the missed approach has not been activated, `SUSP` comes on as the aircraft passes the MAP and goes when one activates the missed approach or ends `SUSP` | std | sourced | medium |
| PRC-090 | 02177-03b#s5-6-missed-approach | The altitude right after the MAP is a course-to-altitude leg along the runway centre line, whether published or not: below the altitude a course on the runway heading until it is reached, then direct-to the next published waypoint | std | sourced | medium |
| PRC-091 | 02177-03b#s5-6-missed-approach | Above that altitude at the MAP: at once direct-to the published fix | std | sourced | medium |
| PRC-092 | 02177-03b#s5-6-activating-a-missed-approach-in-the-active-flight-plan | The missed approach starts with the go-around button, with softkey `SUSP` on the PFD after the MAP, or with `Activate Missed Approach` in `Procedures` | std | sourced | medium |
| PRC-093 | 02177-03b#s5-6-activating-a-missed-approach-in-the-active-flight-plan | `Activate Missed Approach` can be chosen only after the leg to the FAF has become active and with GPS as the navigation source | std | sourced | medium |
| PRC-094 | 02177-03b#s5-6-transition-to-approach-function | Transition to Approach (TTA): on a Baro-VNAV descent to the FAF the path between the waypoint before the FAF and the FAF is adjusted so that the glidepath is captured without a step; time and place of the BOD may change | std | sourced | medium |
| PRC-095 | 02177-03b#s5-6-temperature-compensation-for-approach-altitudes | Temperature compensation of approach altitudes is worked out only after the pilot enables it and enters the temperature at the destination; compensated altitudes have a snowflake | std | sourced | medium |
| PRC-096 | 02177-03b#s5-6-temperature-compensation-for-approach-altitudes | Compensation enabled by hand switches the TTA function off | std | sourced | medium |
| PRC-097 | 02177-03b#s5-6-manually-setting-temperature-compensation-for-approach | Page menu `Temperature Compensation`: window `Temperature Compensation` with `Temperature at <airport>`, the FAF with its altitude, `Compensated ALT` (worked out while the temperature is turned), `Activate Compensation?` | std | sourced | medium |
| PRC-098 | 02177-03b#s5-6-cancelling-temperature-compensation-setting-for-approach | With compensation on, the same window has `Cancel Compensation?` | std | sourced | medium |
| PRC-099 | 02177-03b#s5-6-cancelling-temperature-compensation-setting-for-approach | Compensation of approach altitudes and of the minimums are switched separately: neither changes the other | std | sourced | medium |
| PRC-100 | 02177-03b#s5-6-cancelling-temperature-compensation-setting-for-approach | One temperature of the destination serves both | std | sourced | medium |
| PRC-101 | 02177-03b#s5-6-cancelling-temperature-compensation-setting-for-approach | Values in the figures for a check, airport KCOS at -25°C: FAF 8100FT becomes 8315FT; altitude leg 6600FT becomes 6646FT; missed approach waypoint 9000FT becomes 9318FT. The waypoint before the FAF with the FAF altitude is raised with it | std | sourced | medium |
| PRC-102 | 02177-03b#s5-6-entering-a-temperature-compensated-minimum-into-an-approach | Compensated minimums: on the approach loading page `Minimums` `TEMP COMP`, altitude, `TEMP AT <destination airport>`; after `Load?` or `Activate?` the PFD shows `COMP MIN` with the altitude in magenta | std | sourced | medium |
| PRC-103 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport, 02177-03b#s5-6-activating-a-previously-loaded-approach | The window `Procedures` opens on the first option that can be used where no approach is loaded. Its key pressed again closes it on either display, and so does `CLR`. On the PFD it stands at the lower right in the place of the other windows; on the MFD the row of softkeys is blank while it is open. | std | assumed | medium |
| PRC-104 | 02177-03b#s5-6-activating-a-previously-loaded-approach, 02177-03b#activated | `Activate Approach` leads straight from where the aircraft is to the first waypoint of the approach; one that begins with a course to the FAF, as after vectors, is flown along that course. The question whether to discontinue the current approach is answered with `Yes`, which is highlighted, or `No`. It goes unanswered when the other display has changed the plan meanwhile, and the crew is told so. | std | assumed | medium |
| PRC-105 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-loading-and-activating-an-approach | After a procedure is loaded the display shows the active flight plan in the place of the loading page: the MFD its page `FPL - Active Flight Plan`, the PFD its window. | std | assumed | medium |
| PRC-106 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-arrivals, 02177-03b#s5-6-loading-and-activating-an-approach | In the list of the active flight plan the header line of a departure stands in the place of the line `Origin`, above the runway from which it leads. Behind an arrival or an approach the line `Destination` stands last, with the runway of the approach, as `RW35R`, and without a leg of its own. | std | derived | medium |
| PRC-107 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the | While a list is open on a loading page, what is highlighted stands in the boxes at once, with the first runway and the first transition that belong to it, and its legs in `Sequence`. Ten lines of a list are in sight, and a bar shows that there are more. `CLR` or a push of the knob closes the list and keeps what was highlighted; `CLR` without a list leaves the page. | std | assumed | medium |
| PRC-108 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-loading-and-activating-an-approach | On the PFD a procedure is chosen in a window at the lower right, `Departure Loading`, `Arrival Loading` or `Approach Loading`, with the airport and the boxes of the page as lines and the same buttons, questions and page menu. The frequency is not in it. The line `Sequence` has the number of the legs, and they stand over the window while the cursor is on that line. | std | assumed | low |
| PRC-109 | 02177-03b#s5-6-visual-approach | The final fix `FINAL` of a visual approach lies 1.0 nm before the threshold and the initial fix `STRGHT` 2.5 nm before that, both on the extended centre line of the runway. `STRGHT` has no `iaf` behind it. | std | derived | medium |
| PRC-110 | 02177-03b#s5-6-loading-and-activating-an-approach, 02177-03b#s5-6-instrument-approach | In the list of the transitions of an approach `VECTORS` stands first, then those of the database by their names; of a visual approach `STRAIGHT` stands first. Two procedures that have title, kind and runway in common are both in the list with that title, and the legs in `Sequence` tell them apart. | std | assumed | low |
| PRC-111 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#why-are-there-not-any-approaches-available-for-a-flight-plan | What cannot be loaded is told over the page, and the plan stays as it was: `Navigation database cannot be read.`, `Navigation database has changed.` with what there is now behind it, also where only the guidance or the frequency of the approach is another one, and a procedure that is too long. A procedure of which a leg cannot be read is not loaded in part. `ENT` or `CLR` closes the message. | std | assumed | low |
| PRC-112 | 02177-03b#s5-6-loading-an-approach-into-the-active-flight-plan-using-the, 02177-03b#s2-4-minimum-altitude-alerting | A minimum altitude and a temperature that are set on the loading page are shown with the approach alone that was chosen there, and count once `Load?` or `Activate?` has loaded that; without them those in force stay. A minimum altitude that is set on the PFD belongs to the approach of the plan, or without one to the first that is flown. It goes back to `Off` as soon as another approach is flown, whether the crew activates that or the aircraft comes to it by itself. | std | assumed | medium |
| PRC-113 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-arrivals, 02177-03b#s5-6-loading-and-activating-an-approach | A departure makes its airport and its runway where the plan begins. An arrival or an approach of another airport than that where the plan ends makes that its end; of the same airport it leaves the end as it is. While the plan has an approach at one airport an arrival at another one is not loaded, nor the other way round: `Approach is at another airport. Remove approach first.`, or the same of the arrival. | std | assumed | low |
| PRC-114 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-arrivals, 02177-03b#s5-6-loading-and-activating-an-approach | After a procedure is loaded the cursor stands in the list of the flight plan: on the header line of that procedure, or on the active leg where that is one of its own. The whole width of a header line is lit under the cursor. | std | derived | medium |
| PRC-115 | 02177-03b#s5-6-removing-a-departure-procedure-from-a-flight-plan, 02177-03b#s5-6-removing-an-arrival-procedure-from-a-flight-plan, 02177-03b#s5-6-removing-an-approach-from-the-active-or-stored-flight-plan | The confirmation for the removal of a procedure reads `Remove <procedure> from flight plan?` with the answers `OK` and `Cancel`. `Cancel` with `ENT`, or `CLR`, leaves the plan and the cursor as they are. When the line of the cursor has gone with the procedure, it stands on the active leg, or without one on the first line. The question goes unanswered when the other display has changed the plan meanwhile, and the crew is told so. | std | assumed | medium |
| PRC-116 | 02177-03b#s5-5-adding-waypoints, 02177-03b#s5-6-arrivals | A waypoint that is entered with the cursor on the header line of a procedure is put before the first waypoint of that procedure, and is not one of its own. | std | assumed | low |
| PRC-117 | 02177-03b#s5-5-stored-flight-plan-functions, 02177-03b#arrival-be-stored | The procedures of a stored plan come from the navigation database whenever it is opened or flown: their legs, their titles, their runways, and how an approach guides. While that cannot be read, a plan with procedures is neither opened nor flown and stays stored as it is: `Navigation database cannot be read.` A plan with a procedure that the database does not have any more is not flown: `Procedure is no longer available. Edit stored flight plan.` When it is opened the procedure goes out of it, and the display says so. A plan that has no room for all legs that its procedures have now is neither opened nor flown: `Procedures no longer fit in flight plan. Create a new flight plan.` Until then the way along either plan is not told, in the list of the stored plans and on the page for trip planning, and neither is one with a gap. What is told there follows the database within a second. | std | assumed | low |
| PRC-118 | 02177-03b#s5-6-viewing-available-procedures-at-an-airport, 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-from-the-wpt, 02177-03b#s5-6-loading-an-arrival-into-the-active-flight-plan-from-the-wpt | The pages `WPT - Departure Information`, `WPT - Arrival Information` and `WPT - Approach Information` have the boxes of the loading pages and no buttons. They open without a cursor and with the first procedure of the airport. An airport that is entered on one of them is that of the others and of `WPT - Airport Information` too. A push of the knob takes the cursor and what is not confirmed. Another window over the page, or another page, ends what was chosen; the airport stays. While the database cannot be read the page says so, and the menu loads nothing. | std | assumed | low |
| PRC-119 | 02177-03b#fig-5-69, 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the | A departure that is loaded into an active flight plan without a leg makes the leg behind its runway active. While the plan has no airport where it ends, it is called by its last waypoint. A departure that is loaded into a plan with legs leaves what is flown as it is. | std | assumed | medium |
| PRC-120 | 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the, 02177-03b#s5-6-loading-and-activating-an-approach | The large ring leads to the legs in `Sequence` too, over which `ENT` passes where something can be loaded. There the small ring goes from leg to leg, and those in sight move no further than that needs: four of an approach, and seven of a departure or an arrival. While the database cannot be read, or has other legs, no others come into sight. | std | assumed | low |
| PRC-121 | 02177-03b#s5-6-loading-and-activating-an-approach | When `Load?` puts another approach in the place of the one that is flown, and that has not got the active waypoint, there is a direct course to that waypoint until the crew activates another leg or the approach. | std | assumed | low |
| PRC-122 | 02177-03b#tab-5-18 | What the satellites do not give any more, the place or SBAS, is lost for the approach when that has been gone for three seconds, whatever becomes of the other meanwhile. An approach without a FAF is behind it on all of the leg to the MAP, and only from the leg to the FAF as far as the MAP is anything lost at all. | std | assumed | medium |
| PRC-123 | 02177-03b#tab-5-18 | Before the FAF the approach is flown as published again as soon as the satellites give all of it. One that was downgraded stays so, and one that has to be given up too, until the crew activates a leg or the approach, and behind the FAF the barometric glidepath leads on to the end. | std | assumed | medium |
| PRC-124 | 02177-03b#tab-5-18 | A crew that has not read at the FAF that SBAS is lost on LNAV+V, LNAV/VNAV or LPV goes on with LNAV, also when SBAS is back by then. When SBAS is back before the FAF, an APR ADVISORY that nobody has read goes again. Reading APR DWNGRADE behind the FAF brings no glidepath, and APR ADVISORY, which has one coming, goes at the FAF. | std | assumed | medium |
| PRC-125 | 02177-03b#tab-5-18 | The level stays amber while the barometric glidepath guides, and also when ABORT APR has been read. | std | assumed | medium |
| PRC-126 | 02177-03b#tab-5-18 | Without SBAS an LPV approach shows NO GP more than 1 min before the FAF too, and a visual approach shows it everywhere under its own name. | std | assumed | medium |
| TRP-001 | 02177-03b#s5-7 | Page `Aux - Trip Planning`: statistics for a plan or a leg, from automatic or manual data | std | sourced | low |
| TRP-002 | 02177-03b#s5-7 | The page shows: page mode (`Automatic`/`Manual`), plan number and leg, the two waypoints, a small map of them, box `Input Data`, boxes `Trip Stats`, `Fuel Stats`, `Other Stats` | std | sourced | low |
| TRP-003 | 02177-03b#s5-7 | `Input Data` has eight fields: `Departure Time` (local), `Ground Speed`, `Fuel Flow`, `Fuel on Board`, `Calibrated Airspeed`, `Indicated Altitude`, `Barometric Pressure`, `Total Air Temperature` | std | sourced | low |
| TRP-004 | 02177-03b#s5-7 | `Departure Time` is the current time in automatic mode | std | sourced | low |
| TRP-005 | 02177-03b#s5-7 | `Calibrated Airspeed` comes from the air data system, else from GPS ground speed | std | sourced | low |
| TRP-006 | 02177-03b#s5-7 | `Indicated Altitude` is the barometric altitude, else GPS altitude | std | sourced | low |
| TRP-007 | 02177-03b#s5-7-trip-statistics | Stored plan (01-99) with `CUM`: from its first to its last waypoint | std | sourced | low |
| TRP-008 | 02177-03b#s5-7-trip-statistics | Stored plan with a leg number: from the start to the end of the leg | std | sourced | low |
| TRP-009 | 02177-03b#s5-7-trip-statistics | Active plan (00) with `REM`: from the present position to the end of the plan | std | sourced | low |
| TRP-010 | 02177-03b#s5-7 | Active plan with a leg number: from the present position to the end of the leg | std | sourced | low |
| TRP-011 | 02177-03b#s5-7-fuel-statistics | Waypoint mode: two waypoints chosen by hand; with an active plan they start as the ends of the active leg | std | sourced | low |
| TRP-012 | 02177-03b#s5-7 | Of a leg of the active plan that has been flown some statistics are dashes: the course, and those for which the way to its end counts | std | assumed | low |
| TRP-013 | 02177-03b#s5-7-trip-statistics | `Desired Track`: `nnn°`; dashes unless a single leg is selected | std | sourced | low |
| TRP-014 | 02177-03b#s5-7-trip-statistics | `Distance`: in tenths as far as 99.9, above that in whole units, 9999 at most | std | sourced | low |
| TRP-015 | 02177-03b#s5-7-trip-statistics | `ETE`: hours+minutes; under one hour minutes:seconds | std | sourced | low |
| TRP-016 | 02177-03b#s5-7-trip-statistics | `ETA`: hours:minutes, local time at the destination | std | sourced | low |
| TRP-017 | 02177-03b#s5-7-trip-statistics | `ETA` in waypoint mode: departure time + ETE | std | sourced | low |
| TRP-018 | 02177-03b#s5-7-trip-statistics | `ETA` for a stored plan: departure time + ETE of all legs up to and with the selected leg; for the whole plan as for its last leg | std | sourced | low |
| TRP-019 | 02177-03b#s5-7-trip-statistics | `ETA` for the active plan: current time + ETE from the current leg up to and with the selected leg | std | sourced | low |
| TRP-020 | 02177-03b#s5-7-trip-statistics | `ESA`: enroute safe altitude, `nnnnnFT` | std | sourced | low |
| TRP-021 | 02177-03b#s5-7-trip-statistics | `Sunrise`, `Sunset`: hours:minutes, time at the destination | std | sourced | low |
| TRP-022 | 02177-03b#s5-7-fuel-statistics | `Efficiency` = ground speed / fuel flow (figure: `14.000NM/GAL`) | std | sourced | low |
| TRP-023 | 02177-03b#s5-7-fuel-statistics | `Total Endurance` = fuel on board / fuel flow, hours+minutes | std | sourced | low |
| TRP-024 | 02177-03b#s5-7-fuel-statistics | `Fuel Required` = time to go x fuel flow | std | sourced | low |
| TRP-025 | 02177-03b#s5-7-fuel-statistics | `Remaining Fuel` = fuel on board - fuel required | std | sourced | low |
| TRP-026 | 02177-03b#s5-7-fuel-statistics, 02177-02a#s5-9-fuel-statistics | `Remaining Endurance` = `Total Endurance` - time to the end of the leg, hours+minutes (02177-02a; the formula in 02177-03b refers to itself) | std | sourced | low |
| TRP-027 | 02177-03b#s5-7-fuel-statistics, 02177-02a#s5-9-fuel-statistics | `Total Range` = `Total Endurance` x ground speed (02177-02a; 02177-03b names the remaining endurance, which would not be the total) | std | sourced | low |
| TRP-028 | 02177-03b#s5-7-fuel-statistics | Of a leg of the active plan that has been flown some fuel statistics are dashes: those for which the way to its end counts | std | assumed | low |
| TRP-029 | 02177-03b#s5-7-other-statistics | `Density Altitude` and `True Airspeed` from the sensors or the manual inputs | std | sourced | low |
| TRP-030 | 02177-03b#s5-7-other-statistics | Automatic mode: only plan, leg or waypoints can be edited | std | sourced | low |
| TRP-031 | 02177-03b#s5-7-other-statistics | Manual mode: the eight input fields are entered by the pilot, with plan and leg | std | sourced | low |
| TRP-032 | 02177-03b#s5-7-other-statistics | Softkeys: `Map Opt` 3, `Auto` 5, `Manual` 6, `FPL` 8, `WPTs` 9, `Checklist` 12; the active mode has the green bar | std | sourced | low |
| TRP-033 | 02177-03b#s5-7-selecting-automatic-or-manual-page-mode | Page menu: `Auto Mode`, `Manual Mode`, `Flight Plan Mode`, `Waypoints Mode` | std | sourced | low |
| TRP-034 | 02177-03b#s5-7-selecting-a-flight-plan-and-leg-for-trip-statistics | Plan mode: cursor to `FPL` for the plan number, large knob to `CUM`/`REM`, small knob for a leg; the map follows the choice | std | sourced | low |
| TRP-035 | 02177-03b#s5-7-other-statistics | In waypoint mode the fields `FPL` and `LEG` are grey and cannot be used | std | sourced | low |
| TRP-036 | 02177-03b#s5-7-selecting-flight-plan-or-waypoint-mode | For the active plan the first waypoint reads `P.POS` | std | sourced | low |
| TRP-037 | 02177-03b#s5-7-selecting-waypoints-for-waypoint-mode | Waypoint mode: softkey `WPTs` puts the cursor in the first waypoint field; `ENT` goes to the second; then the figures appear | std | sourced | low |
| TRP-038 | 02177-03b#s5-7-selecting-waypoints-for-waypoint-mode | Page menu `Set WPT to Present Position` puts the present position in the field | std | sourced | low |
| TRP-039 | 02177-03b#s5-7-entering-manual-data-for-trip-statistics-calculations | Manual mode: each entry with `ENT` works the figures out again and moves to the next field | std | sourced | low |
| TRP-040 | 02177-03b#s5-7 | What the crew has chosen on the page and entered in the manual mode stays while the display has power, also while another page is open. An entry that is not confirmed goes with `CLR`, with a push of the FMS knob, with a window over the page and with the page. A manual value that nobody has entered has dashes; what is worked out with it has dashes too. | std | assumed | low |
| TRP-041 | 02177-03b#s5-7-entering-manual-data-for-trip-statistics-calculations | The first click of the small ring begins an entry with what stands in the field, or with noughts, and counts already; the ring changes the figure at the cursor, and the large ring goes from figure to figure. A time that no clock shows and a setting that no altimeter has are not taken: they stay to be corrected. With the 12-hour clock the time is entered in 24-hour figures. Units are those of the setup and of the altimeter. | std | assumed | low |
| TRP-042 | 02177-03b#s5-7-selecting-a-flight-plan-and-leg-for-trip-statistics | The small ring goes over the numbers of the stored flight plans that are there, from the active plan 00 on, and stops at the last one; another plan is shown whole at first. The missed approach is no part of a whole plan until it is flown. A plan that has been deleted since, and a leg that is no longer there, have dashes. | std | assumed | low |
| TRP-043 | 02177-03b#s5-7-selecting-waypoints-for-waypoint-mode, 02177-03b#s5-7-trip-statistics | In waypoint mode an end that is the present position follows the aircraft. An active leg that begins at no waypoint gives the present position for its beginning. Ends of which the crew has chosen none are those of the leg that is active when the crew goes to this mode. What the crew has chosen stays when the next leg becomes active, and when the page goes to the flight plan mode and back. | std | assumed | low |
| TRP-044 | 02177-03b#fig-5-80, 02177-03b#s5-7-fuel-statistics | What the sensors say is white on the page, and what the crew can change is cyan. When the fuel is not enough for the way `Remaining Fuel` is 0 and `Remaining Endurance` has dashes. For a leg in the middle of a stored plan `Fuel Required`, `Remaining Fuel` and `Remaining Endurance` count the legs before it, as `ETA` does. While the position is only reckoned, each figure that goes by the place or the speed of the aircraft is in the colour of a caution. The course of a leg of a plan is not. A distance above 9999 and a time of 100 hours and more have dashes. An altimeter that is set to standard pressure has `STD`. | std | assumed | low |
| WXR-001 | 02177-03b#s6 | The system can take weather from up to three data link sources, each present only if its receiver is installed: satellite radio (page title and labels "XM"), satellite telephone ("CNXT"), ground broadcast ("FIS-B"). A source that is not installed appears neither in a page title, nor in a menu, nor on a softkey | std | sourced | low |
| WXR-002 | 02177-03b#s6-1 | Ground broadcast weather is received on 978 MHz, by line of sight to ground stations, in the United States, below 24,000 feet MSL; out of reach of a station nothing new arrives and what was received only ages | std | sourced | low |
| WXR-003 | 02177-03b#s6-1 | The ground broadcast repeats in a cycle of approximately ten minutes; after the first contact with a station the products arrive one after the other and not all are present at once | std | sourced | low |
| WXR-004 | 02177-03b#s6-1 | Ground broadcast weather needs no subscription and no activation; it arrives without any action of the pilot | std | sourced | low |
| WXR-015 | 02177-03b#s6-1-obtaining-the-lru-serial-numbers-and-system-id | The 'Aux - System Status' page shows the "System ID" number in its airframe box | std | sourced | low |
| WXR-021 | 02177-03b#s6-1-weather-product-age | Each weather product that can lie on a map has a product age: the time in minutes from when the provider compiled the product to now; not the age of the observations inside it | std | sourced | low |
| WXR-022 | 02177-03b#s6-1-weather-product-age | A product age less than half of the expiration time is shown in white | std | sourced | low |
| WXR-023 | 02177-03b#s6-1-weather-product-age | From half of the expiration time until expiry the product age is shown in yellow (the text says amber; the figures have the yellow of the other yellow words) | std | sourced | low |
| WXR-024 | 02177-03b#s6-1-weather-product-age | At its expiration time a product is removed from all displays and white dashes stand in place of its age | std | sourced | low |
| WXR-025 | 02177-03b#s6-1-weather-product-age | A product of which nothing has been received yet shows "N/A" in place of the age (after power-up, or in an outage) | std | sourced | low |
| WXR-026 | 02177-03b#s6-1-weather-product-age | On MFD maps the ages of the shown products appear by themselves; they cannot be switched off | std | sourced | low |
| WXR-027 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | On PFD maps the pilot switches the ages on and off: Map/HSI softkey, "WX LGND" softkey; "Back" returns to the top-level softkeys. One of the two procedures goes through Layout; the list and the figure of the softkeys have the key on the Map/HSI level (02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66) | std | sourced | low |
| WXR-048 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast NEXRAD Composite (US): expires after 30 minutes; symbol a green-yellow-red precipitation patch | std | sourced | low |
| WXR-049 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast NEXRAD Composite (Regional): expires after 30 minutes; symbol a precipitation patch inside a white ticked circle | std | sourced | low |
| WXR-050 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast METARs: expire after 90 minutes; symbol a wind sock | std | sourced | low |
| WXR-051 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast Pilot Weather Report (PIREP): expires after 90 minutes; symbol a blue square before a yellow one | std | sourced | low |
| WXR-052 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast Winds Aloft: expire after 90 minutes; symbol a white wind barb with a dot | std | sourced | low |
| WXR-053 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Broadcast SIGMETs/AIRMETs: expire after 60 minutes; symbol "SIGM" over "AIRM" | std | sourced | low |
| WXR-054 | 02177-03b#tab-6-2 | Broadcast No Radar Coverage: expires after 30 minutes; no symbol | std | sourced | low |
| WXR-055 | 02177-03b#tab-6-2 | Broadcast Terminal Aerodrome Forecast (TAF): expires after 60 minutes; no symbol | std | sourced | low |
| WXR-056 | 02177-03b#tab-6-2 | Broadcast Temporary Flight Restriction (TFR): expires after 60 minutes; symbol the word "TFR" | std | sourced | low |
| WXR-057 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | The broadcast rate of a product is not its rate of renewal: a repeated transmission without new data leaves the product age running | std | sourced | low |
| WXR-067 | 02177-03b#s6-1-weather-data-link-page | The Weather Data Link page is a page of the Map page group and the map that can show the most weather products | std | sourced | low |
| WXR-068 | 02177-03b#s6-1-weather-data-link-page | The page title names the selected source: 'Map - Weather Data Link (XM)', 'Map - Weather Data Link (CNXT)' or 'Map - Weather Data Link (FIS-B)' | std | sourced | low |
| WXR-069 | 02177-03b#s6-1-displaying-data-link-weather-products | The source is chosen on this page for the whole system: all map overlays and their softkeys follow it | std | sourced | low |
| WXR-070 | 02177-03b#s6-1-displaying-data-link-weather-products | Upper right of the page: for each product that is on, its symbol (it says the product is on), the region where one applies ("US", "CN") and its age, e.g. "4m" | std | sourced | low |
| WXR-071 | 02177-03b#s6-1-viewing-the-weather-data-link-page-and-changing-the-data | Change of source: MENU key, FMS knob to 'Display XM Weather', 'Display Connext Weather' or 'Display FIS-B Weather' (only installed sources other than the shown one), ENT key | std | sourced | low |
| WXR-073 | 02177-03b#s6-1-viewing-the-weather-data-link-page-and-changing-the-data | The softkeys of the page, and the weather softkeys of all other maps, are those of the selected source | std | sourced | low |
| WXR-135 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "NXRD" (broadcast, level 1, key 3): each press goes to the next NEXRAD mode Off, US, REG, All and then Off again; the key carries the present mode | std | sourced | low |
| WXR-136 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | NXRD "Off": no NEXRAD is shown | std | sourced | low |
| WXR-137 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | NXRD "US": shows the NEXRAD data of the Continental US (CONUS) | std | sourced | low |
| WXR-138 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | NXRD "REG": shows the regional NEXRAD data | std | sourced | low |
| WXR-139 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | NXRD "All": shows regional NEXRAD where available and CONUS NEXRAD in the other areas | std | sourced | low |
| WXR-140 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "SIG/AIR" (broadcast, level 1, key 8): switches the SIGMET/AIRMET overlay on and off | std | sourced | low |
| WXR-141 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "METAR" (broadcast, level 1, key 9): switches the METAR overlay on and off | std | sourced | low |
| WXR-142 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Legend" (broadcast, level 1, key 10): legends window on and off; it can be pressed only when at least one weather product is on, otherwise its label is subdued | std | derived | low |
| WXR-143 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "More WX" (broadcast, level 1, key 11): shows the second level "Wind, PIREPs, Back" | std | derived | low |
| WXR-144 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Wind" (broadcast, level 2): shows the third level "PREV, Off, altitudes, Next, Legend, Back" for the winds aloft | std | sourced | low |
| WXR-145 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "PREV" (broadcast, Wind level 3): previous set of altitudes | std | sourced | low |
| WXR-146 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Off" (broadcast, Wind level 3): winds aloft off | std | sourced | low |
| WXR-147 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Wind level 3 altitude softkeys (broadcast): from the surface (SFC) in steps of 3,000 feet, to 42,000 feet (the description says "through 15,000 feet"; the operating steps and the figures go on to 42,000) | std | sourced | low |
| WXR-148 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Next" (broadcast, Wind level 3): next set of altitudes | std | sourced | low |
| WXR-149 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Legend" (broadcast, Wind level 3): legends window on and off; only with a product on | std | derived | low |
| WXR-150 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Back" (broadcast, Wind level 3): returns to the second level | std | sourced | low |
| WXR-151 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "PIREPs" (broadcast, level 2): switches the pilot report overlay on and off | std | sourced | low |
| WXR-152 | 02177-03b#s6-1-weather-data-link-fis-b-page-softkeys | Softkey "Back" (broadcast, level 2): returns to the first level | std | sourced | low |
| WXR-153 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The legends window shows a legend for each product that is on, and only for those | std | sourced | low |
| WXR-154 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The legends window opens with the Legend softkey, or with MENU, 'Weather Legend', ENT | std | sourced | low |
| WXR-155 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | Turning the FMS knob scrolls the legends when there are more than fit in the window | std | sourced | low |
| WXR-156 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The legends window closes with the Legend softkey, the ENT key, the CLR key or a push of the FMS knob | std | sourced | low |
| WXR-157 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The map pointer on the Weather Data Link page gives more information on: echo tops, cloud tops, cell movement, SIGMETs, AIRMETs, METARs, county warnings, TFRs, AIREPs, PIREPs | std | sourced | low |
| WXR-158 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | Pushing the joystick starts panning with the map pointer; turning it changes the range; a change of range while panning centres the map on the pointer | std | sourced | low |
| WXR-160 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The feature under the pointer is picked out with a gray disc behind it (about 30 px across) | std | sourced | low |
| WXR-161 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | While panning, a box at the upper left of the map gives the pointer's position: "DIS 229NM", "BRG 014°", latitude and longitude, "ELEV 531FT" | std | sourced | low |
| WXR-162 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | With a product that has a full text (such as a METAR or a TFR) under the map pointer, the ENT key opens a window with the full text; the FMS knob push or the CLR key closes it | std | sourced | low |
| WXR-163 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The page menu of the Weather Data Link page can switch each weather product on and off, as an alternative to the softkeys | std | sourced | low |
| WXR-164 | 02177-03b#s6-1-customizing-the-weather-data-link-page | For each weather product a maximum map range is set; when the map range is increased beyond it the product is removed from the map | std | sourced | low |
| WXR-166 | 02177-03b#s6-1-customizing-the-weather-data-link-page | 'Weather Setup' window: MENU, FMS knob to 'Weather Setup', ENT | std | sourced | low |
| WXR-167 | 02177-03b#s6-1-customizing-the-weather-data-link-page | In 'Weather Setup' the small FMS knob selects 'Product Group 1' or 'Product Group 2', then ENT | std | sourced | low |
| WXR-168 | 02177-03b#s6-1-setting-up-and-customizing-the-weather-data-link-page | In a group the large FMS knob or the ENT key goes through the products; the small FMS knob turns through the options of a product (On/Off, ranges); ENT takes the option | std | sourced | low |
| WXR-169 | 02177-03b#s6-1-setting-up-and-customizing-the-weather-data-link-page | Pushing the FMS knob or CLR leaves 'Weather Setup' with the changed settings in effect | std | sourced | low |
| WXR-170 | 02177-03b#s6-1-customizing-the-weather-data-link-page | 'Product Group 2' exists only for the satellite radio and the satellite telephone source; with the broadcast source there is only 'Product Group 1' | std | sourced | low |
| WXR-171 | 02177-03b#s6-1-selecting-a-map-orientation-for-the-weather-data-link-page | Map orientation of the page: "North up", "Track up", "HDG up" or "SYNC"; SYNC takes the orientation of the navigation map | std | sourced | low |
| WXR-172 | 02177-03b#s6-1-selecting-a-map-orientation-for-the-weather-data-link-page | The orientation is set in 'Weather Setup': with satellite radio in the group 'Map', with the broadcast or the satellite telephone source in the field 'Orientation' at the foot of 'Product Group 1' | std | sourced | low |
| WXR-173 | 02177-03b#s6-1-restoring-default-weather-data-link-page-settings | Restoring defaults: with 'Weather Setup' open, MENU, then the choice between all settings and the selected one, then ENT | std | sourced | low |
| WXR-181 | 02177-03b#tab-6-5 | NEXRAD/radar precipitation can be shown on: PFD maps, navigation map, Weather Data Link page, 'Aux - Trip Planning', Nearest pages, flight plan pages; not on 'WPT - Weather Information' | std | sourced | low |
| WXR-187 | 02177-03b#s6-1-weather-product-map-overlays | SIGMETs/AIRMETs can be shown on the Weather Data Link page only | std | sourced | low |
| WXR-188 | 02177-03b#tab-6-5 | METARs can be shown on all seven: PFD maps, navigation map, Weather Data Link page, 'WPT - Weather Information', 'Aux - Trip Planning', Nearest pages, flight plan pages | std | sourced | low |
| WXR-192 | 02177-03b#tab-6-5 | With the broadcast source, winds aloft are not available inside the VSD; they are shown on the Weather Data Link page only | std | sourced | low |
| WXR-196 | 02177-03b#tab-6-5 | PIREPs can be shown on the Weather Data Link page and on 'WPT - Weather Information' | std | sourced | low |
| WXR-199 | 02177-03b#tab-6-5 | No radar coverage can be shown on the same maps as NEXRAD | std | sourced | low |
| WXR-200 | 02177-03b#s6-1-weather-product-map-overlays | TFRs can be shown on all seven kinds of maps | std | sourced | low |
| WXR-201 | 02177-03b#tab-6-5 | TAFs can be shown on the Weather Data Link page and on 'WPT - Weather Information' | std | sourced | low |
| WXR-202 | 02177-03b#s6-1-displaying-data-link-weather-products-on-the-map-navigation | Navigation map weather softkeys: "Map Opt", then the softkey of the product ("NEXRAD", key 7; "METAR", key 9; with satellite radio also "XM LTNG", key 8; with satellite telephone "PRECIP" and "DL LTNG") | std | sourced | low |
| WXR-203 | 02177-03b#s6-1-displaying-data-link-weather-products-on-the-map-navigation | "Legend" softkey (key 10) in the "Map Opt" level of the navigation map: opens and closes the legends window; subdued if no weather product is on | std | sourced | low |
| WXR-204 | 02177-03b#s6-1-showing-removing-the-weather-legend-on-the-map-navigation | The legends window of the navigation map also closes with a push of the FMS knob or with CLR | std | sourced | low |
| WXR-205 | 02177-03b#s6-1-setting-up-and-customizing-weather-data-for-the-navigation | Navigation map settings: MENU, 'Map Settings', ENT, group 'Weather': per product On/Off and maximum range; the settings count for all navigation maps, those of the PFD too | std | sourced | low |
| WXR-206 | 02177-03b#s6-1-displaying-data-link-weather-products-on-the-pfd | PFD maps: "Map/HSI" softkey, then the softkey of the weather product switches it on the PFD map | std | sourced | low |
| WXR-207 | 02177-03b#s6-1-displaying-data-link-weather-products-on-the-pfd | The symbol and age of a product stand on an MFD map when the product is on and the map range is within its maximum | std | sourced | low |
| WXR-208 | 02177-03b#s6-1-enabling-disabling-the-weather-product-icon-and-age-display | "WX LGND" softkey: switches the box with product age, source and symbols on PFD maps on and off | std | sourced | low |
| WXR-209 | 02177-03b#s6-1-enabling-disabling-the-weather-product-icon-and-age-display | The weather settings of the navigation map and those of the Weather Data Link page are separate | std | sourced | low |
| WXR-240 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | No radar coverage is always shown when NEXRAD or echo tops is on: areas without radar data in a gray shade of purple (legend colour about #554E60) | std | sourced | low |
| WXR-249 | 02177-03b#s6-1-nexrad-siriusxm | Rain colours, >55 to >10 dBZ: #EF4427, #F3732A, #F9A52B, #FFDC2C, #FFDC2C, #59AE47, #6BBE4A (measured on the legend; >40 and >30 look the same in the figure) | std | sourced | low |
| WXR-260 | 02177-03b#s6-1-nexrad-fis-b | Broadcast NEXRAD cannot be shown at the same time as relative terrain; switching one on switches the other off | std | derived | low |
| WXR-261 | 02177-03b#s6-1-nexrad-fis-b | Broadcast NOTAMs go when they are more than 30 minutes old | std | sourced | low |
| WXR-262 | 02177-03b#s6-1-nexrad-fis-b | The edge of the regional NEXRAD data is drawn on the map as a white circle with ticks; inside it areas without coverage are gray-purple | std | sourced | low |
| WXR-263 | 02177-03b#s6-1-nexrad-fis-b | With NXRD "REG" the age box shows only the regional symbol and its age, e.g. "1m" | std | sourced | low |
| WXR-264 | 02177-03b#s6-1-nexrad-fis-b | Regional NEXRAD covers an area around the ground station, finer and renewed more often; the national picture is coarser and renewed less often | std | sourced | low |
| WXR-265 | 02177-03b#s6-1-nexrad-fis-b | With "All", regional NEXRAD is drawn over the national one where it has data | std | sourced | low |
| WXR-266 | 02177-03b#s6-1-displaying-the-nexrad-weather-product-on-the-map-weather | The mode stands in cyan on the "NXRD" softkey: "Off", "US", "REG", "All" | std | sourced | low |
| WXR-267 | 02177-03b#s6-1-displaying-the-nexrad-weather-product-on-the-map-weather | In 'Weather Setup' national NEXRAD has its own On/Off field, set with the small FMS knob and ENT | std | sourced | low |
| WXR-268 | 02177-03b#s6-1-nexrad-fis-b | In 'Weather Setup' the region has its own field; the text calls it Regional On/Off, the figure shows "Region: Combined", which counts | std | sourced | low |
| WXR-269 | 02177-03b#s6-1-displaying-the-nexrad-weather-product-on-the-map-weather | With NXRD "US" the age box shows the patch symbol, "US" and the age, e.g. "9m" | std | sourced | low |
| WXR-270 | 02177-03b#fig-6-15 | Broadcast page menu entries: 'Display FIS-B Weather', 'Display Connext Weather' (each only when installed and not shown), 'Weather Setup', 'Weather Legend', 'Enable FIS-B Weather' / 'Disable FIS-B Weather' last (order of figure 6-15 in 190-02177-01 and -02) | std | sourced | low |
| WXR-271 | 02177-03b#s6-1-displaying-the-nexrad-weather-product-on-the-map-weather | 'Weather Setup' with the broadcast source, group box 'Product Group 1', has the rows NEXRAD (On, 1000NM), Region (Combined), SIGMET / AIRMET, METAR, Winds Aloft, TEMP(°C), Altitude (1000FT), PIREPS, TFR, Orientation (North up); each product with On/Off and a maximum range | std | sourced | low |
| WXR-272 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-the-map | Navigation map with the broadcast source: "Map Opt", "NEXRAD" switches the picture on and off (no cycling on this key) | std | sourced | low |
| WXR-273 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-the-map | Kind of NEXRAD on navigation maps: 'Map Settings', group 'Weather', field NEXRAD Data Region: 'CONUS', 'RGNL' or 'Combined'; it counts for the PFD maps too | std | sourced | low |
| WXR-274 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | PFD maps with the broadcast source: "Map/HSI", "NEXRAD" switches the picture on and off | std | sourced | low |
| WXR-275 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | With regional NEXRAD on, a white spiked boundary encloses the area of the regional data; its shape follows the ground stations received | std | sourced | low |
| WXR-276 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | With the national picture (US) no coverage boundary is drawn | std | sourced | low |
| WXR-277 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | Each block shows the maximum reflectivity of the single radar sweeps (composite) | std | sourced | low |
| WXR-278 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | The legends of all weather products can be viewed on the Weather Data Link page; that of NEXRAD with "Legend" while NEXRAD is on | std | sourced | low |
| WXR-279 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | Broadcast NEXRAD legend ("FIS-B Weather Legends", section "NEXRAD"): the columns Rain, Mixed, Snow by DBZ as for satellite radio, then "No Coverage" (gray-purple patch) and "Coverage Boundary" (white line with ticks) | std | sourced | low |
| WXR-280 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | No radar coverage is drawn whenever NEXRAD is on: areas whose data are not available, not yet received or not collected, in a gray shade of purple | std | sourced | low |
| WXR-281 | 02177-03b#s6-1-displaying-the-fis-b-nexrad-weather-product-on-pfd-maps | During first acquisition areas of no coverage appear and vanish as data arrive; all data may take up to approximately ten minutes with good reception | std | sourced | low |
| WXR-282 | 02177-03b#s6-1-nexrad-fis-b-nexrad-limitations | The smallest block of the regional NEXRAD is 1.5 nm in width and 1 nm in height | std | sourced | low |
| WXR-283 | 02177-03b#s6-1-nexrad-fis-b-nexrad-limitations | Smallest block of the national NEXRAD: 7.5 nm wide by 5 nm tall (printed "wide" twice) | std | derived | low |
| WXR-284 | 02177-03b#s6-1-nexrad-fis-b-nexrad-limitations | The colour of a block is that of the highest reflectivity inside it | std | sourced | low |
| WXR-285 | 02177-03b#s6-1-nexrad-fis-b-nexrad-limitations | Beyond 60° of latitude there is no national NEXRAD | std | sourced | low |
| WXR-314 | 02177-03b#s6-1-displaying-sigmets-and-airmets | SIGMETs and AIRMETs are switched together with "SIG/AIR" | std | sourced | low |
| WXR-317 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Text of a SIGMET or AIRMET: joystick push, pointer on its icon or area, ENT opens the 'Information' window with the text | std | sourced | low |
| WXR-318 | 02177-03b#s6-1-sigmets-and-airmets | The SIGMET or AIRMET under the pointer is highlighted on the map | std | sourced | low |
| WXR-319 | 02177-03b#s6-1-displaying-sigmets-and-airmets | 'Information' window for SIGMET / AIRMET: 294 x 682 px at the right edge, title "Information", box "SIGMET / AIRMET", text in cyan, first line highlighted, foot text 'Press the "ENT" key to return to the base page' | std | sourced | low |
| WXR-320 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend "SIGMET": yellow dashed line | std | sourced | low |
| WXR-321 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend "Localized SIGMET": green diamond, 15 px across, with an X inside | std | sourced | low |
| WXR-322 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend AIRMET "Icing": teal dash-dot line | std | sourced | low |
| WXR-323 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend AIRMET "Turbulence": orange dash-dot line | std | sourced | low |
| WXR-324 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend AIRMET "IFR": purple dash-dot line | std | sourced | low |
| WXR-325 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend AIRMET "MTN Obscuration": pink dash-dot line | std | sourced | low |
| WXR-326 | 02177-03b#s6-1-displaying-sigmets-and-airmets | Legend AIRMET "Surface Winds": light green dash-dot line | std | sourced | low |
| WXR-327 | 02177-03b#s6-1-metars-and-tafs | Pressure in decoded METARs is in hPa, in the United States in inches of mercury; temperatures in Celsius | std | sourced | low |
| WXR-328 | 02177-03b#s6-1-metars-and-tafs | METARs are shown only inside the service area of the installed navigation database | std | sourced | low |
| WXR-329 | 02177-03b#s6-1-metars-and-tafs | METARs are hourly; one issued between has the code "SPECI" in its text | std | sourced | low |
| WXR-330 | 02177-03b#s6-1-metars-and-tafs | METARs are drawn as coloured flags (a bar 20 px wide and 2 thick, a triangle 10 wide and 18 high hanging from its left end, 22 x 21 with the dark edge) at the airports that send them | std | sourced | low |
| WXR-331 | 02177-03b#s6-1-metars-and-tafs | Pointer on a METAR flag: the flag is picked out and a box shows the original text line by line | std | sourced | low |
| WXR-332 | 02177-03b#s6-1-metars-and-tafs | TAFs look 24 hours ahead, some of them up to 36 hours | std | sourced | low |
| WXR-333 | 02177-03b#s6-1-metars-and-tafs | METAR and TAF are shown on 'WPT - Weather Information' as original text and below it decoded | std | sourced | low |
| WXR-334 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | Weather Data Link page, METAR on, pointer on an airport, ENT: opens 'WPT - Weather Information' with the METAR and TAF text of that airport | std | sourced | low |
| WXR-335 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | The texts are scrolled with the FMS knob or ENT; the METAR text must be scrolled to its end before the TAF text moves | std | sourced | low |
| WXR-336 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | The FMS knob push or CLR returns to the Weather Data Link page | std | sourced | low |
| WXR-337 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | 'WPT - Weather Information' is also opened with the "WX" softkey in the Waypoint page group; FMS knob push, airport entered with the FMS knob, ENT shows its weather | std | sourced | low |
| WXR-338 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | 'WPT - Weather Information' layout: map left, right column with the boxes "Airport", "METAR", "TAF"; TAF text only if available | std | sourced | low |
| WXR-339 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | 'WPT - Weather Information' softkeys: "Map Opt" (3), "Chart" (4), "Info 1" (5), "DP" (6), "STAR" (7), "APR" (8), "WX" (9, on), "NOTAM" (10), "Go Back" (11), "Checklist" (12) | std | sourced | low |
| WXR-340 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | A METAR whose category cannot be determined has a gray flag | std | sourced | low |
| WXR-341 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | METAR legend "VFR": cyan flag (about #20BEC1) | std | sourced | low |
| WXR-342 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | METAR legend "MVFR": green flag (about #5CB138) | std | sourced | low |
| WXR-343 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | METAR legend "IFR": yellow flag (about #B9B027) | std | sourced | low |
| WXR-344 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | METAR legend "LIFR": purple flag (about #9258A4) | std | sourced | low |
| WXR-345 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | METAR legend "Unknown": gray flag (about #777D7D) | std | sourced | low |
| WXR-346 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | 'FPL - Active Flight Plan' page of the MFD: a solid METAR flag next to a waypoint with a METAR | std | sourced | low |
| WXR-347 | 02177-03b#s6-1-displaying-metar-and-taf-text-on-the-mfd | 'FPL - Active Flight Plan' page: a hollow METAR flag next to a waypoint without a METAR of its own when there is one within 30 NM; the text then says from which station and where it lies | std | sourced | low |
| WXR-348 | 02177-03b#s6-1-displaying-original-metar-text-on-the-fpl-active-flight-plan | 'FPL - Active Flight Plan' page: with the cursor on a waypoint that has a flag, the original METAR text stands in the window 'Selected Waypoint Weather' below | std | sourced | low |
| WXR-349 | 02177-03b#s6-1-displaying-original-metar-text-on-the-fpl-active-flight-plan | The FMS knob push removes the cursor; the FPL key leaves the page | std | sourced | low |
| WXR-350 | 02177-03b#s6-1-displaying-original-metar-text-on-the-fpl-active-flight-plan | On navigation maps with METAR flags, panning the pointer over a flag shows the METAR text in a box near the flag | std | sourced | low |
| WXR-351 | 02177-03b#s6-1-displaying-original-metar-text-information-on-the-pfd-inset | PFD inset map: "Map/HSI", "METAR", joystick push and pan to a flag shows the original text on the map; a joystick push removes the pointer | std | sourced | low |
| WXR-361 | 02177-03b#s6-1-winds-aloft | Winds aloft: the forecast of the wind's speed and direction, for the surface and for steps of 3000 feet up to 42,000 feet MSL | std | sourced | low |
| WXR-362 | 02177-03b#s6-1-winds-aloft | With the broadcast source, the temperature aloft stands next to each wind arrow on the Weather Data Link page | std | sourced | low |
| WXR-363 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | Path: "More WX", "Wind", altitude softkey, "Next"/"PREV" for further altitudes; the label of the "Wind" key shows the altitude | std | sourced | low |
| WXR-364 | 02177-03b#s6-1-winds-aloft | Age box while on: the barb symbol with its age and below it the chosen altitude in cyan, e.g. "12000FT" | std | sourced | low |
| WXR-365 | 02177-03b#s6-1-winds-aloft | Winds legend: "0 Knots" a dot; "5 Knots or Less" half barb; "10 Knots or Less" full barb; "50 Knots or Less" filled triangle; the dot marks the station | std | sourced | low |
| WXR-373 | 02177-03b#s6-1-enabling-disabling-the-vertical-situation-display-containing | VSD on and off: "Map Opt", "Inset", "VSD"; or MENU, 'Show VSD' or 'Hide VSD', ENT | std | sourced | low |
| WXR-393 | 02177-03b#s6-1-displaying-pirep-and-airep-text | Path: "More WX", then "PIREPS" (or "AIREPS") | std | sourced | low |
| WXR-394 | 02177-03b#s6-1-displaying-pirep-and-airep-text | A gray circle appears around the pilot report under the pointer | std | sourced | low |
| WXR-395 | 02177-03b#s6-1-displaying-pirep-and-airep-text | ENT on a selected report shows its text, first decoded, then the original | std | sourced | low |
| WXR-396 | 02177-03b#s6-1-displaying-pirep-and-airep-text | The report text is scrolled with the FMS knob or ENT; the FMS knob push or CLR returns to the map | std | sourced | low |
| WXR-397 | 02177-03b#s6-1-displaying-pirep-and-airep-text | Report window: "Location", "Age" as hours+minutes e.g. "1+01", decoded text, then "ORIGINAL PIREP TEXT:" and the text | std | sourced | low |
| WXR-399 | 02177-03b#s6-1-displaying-pirep-and-airep-text | PIREP colour on the map: urgent (UUA) yellow, routine (UA) blue | std | sourced | low |
| WXR-400 | 02177-03b#s6-1-tfrs | The text says that TFR data is shown without its age; without data or after expiry 'TFR N/A' stands in the upper-left corner of maps that can show TFRs by the text, in the box of the ages at the upper right in figure 8-7 (02177-03b#fig-8-7): drawn as in the figure | std | sourced | low |
| WXR-401 | 02177-03b#s6-1-tfrs | TFRs are drawn as yellow outlines (circle or polygon) on the map | std | sourced | low |
| WXR-402 | 02177-03b#s6-1-displaying-tfr-data | Pointer on a TFR highlights it and shows its summary above the map or in a box: "TFR: PRESIDENTIAL", start and end in UTC, "Surface to 18000FT msl" | std | sourced | low |
| WXR-403 | 02177-03b#s6-1-displaying-tfr-data | ENT on a TFR opens a pop-up menu with 'Review TFRs' and 'Create User Waypoint'; 'Review TFRs' with ENT opens the TFR information window | std | sourced | low |
| WXR-404 | 02177-03b#s6-1-displaying-tfr-data | The FMS knob push or CLR closes the TFR information window | std | sourced | low |
| WXR-405 | 02177-03b#s6-1-displaying-tfr-data | TFR information window: title "Information", box "TFR", text such as "1. TFR: 1/4071", then type, active, expire, maximum and minimum altitude | std | sourced | low |
| WXR-406 | 02177-03b#s6-1-setting-up-and-customizing-tfr-data-for-maps-on-which-tfr | TFR maximum range: navigation map 'Map Settings', group 'Aviation' (not 'Weather'), Off or a range; beyond it TFRs are removed; other maps follow this setting | std | sourced | low |
| WXR-407 | 02177-03b#s6-1-fis-b-weather-status | 'Aux - ADS-B Status' page in the Aux page group shows the status of the broadcast weather | std | sourced | low |
| WXR-408 | 02177-03b#s6-1-enabling-disabling-the-fis-b-weather-feature | Page menu of the Weather Data Link (FIS-B) page: 'Enable FIS-B Weather' / 'Disable FIS-B Weather'; disabled removes all broadcast weather products and their softkeys from all maps. The entry is the last of the menu, under 'Weather Legend' | std | sourced | low |
| WXR-409 | 02177-03b#s6-1-enabling-disabling-the-fis-b-weather-feature | "FIS-B Processing" reads "Enabled": broadcast weather is processed and shown | std | sourced | low |
| WXR-410 | 02177-03b#s6-1-enabling-disabling-the-fis-b-weather-feature | "FIS-B Processing" reads "Disabled": broadcast weather is switched off | std | sourced | low |
| WXR-411 | 02177-03b#s6-1-enabling-disabling-the-fis-b-weather-feature | "FIS-B Processing" reads "----------------": no broadcast weather received from the transponder | std | sourced | low |
| WXR-412 | 02177-03b#tab-6-7 | Weather products listed on the status page: AIRMET, CONUS NEXRAD, METAR, METAR Graphical, NOTAM/TFR, PIREP, Regional NEXRAD, SIGMET, TAF, Winds/Temp Aloft | std | sourced | low |
| WXR-413 | 02177-03b#tab-6-7 | Product status "Available": data can be shown | std | sourced | low |
| WXR-414 | 02177-03b#tab-6-7 | Product status "Not Available": no data for the product, or the broadcast is not received | std | sourced | low |
| WXR-415 | 02177-03b#tab-6-7 | Product status "Awaiting Data": the broadcast is received, the product not yet | std | sourced | low |
| WXR-416 | 02177-03b#s6-1-fis-b-weather-abnormal-operations | Banner "FIS-B WEATHER UNAVAILABLE": the present position is outside the broadcast coverage area | std | sourced | low |
| WXR-417 | 02177-03b#tab-6-7 | Banner "NOT RECEIVING WEATHER DATA": the transponder is off line or receives no broadcast weather | std | sourced | low |
| WXR-437 | 02177-03b#s6-1-abnormal-operations-for-garmin-connext-weather | In reversionary mode there are only the weather products that the maps of the PFD can draw | std | sourced | low |
| TER-001 | 02177-03b#s6-3 | Terrain data are not shown outside the area of the installed terrain database | std | sourced | medium |
| TER-002 | 02177-03b#s6-3 | No terrain or obstacle alerting near the poles, beyond 89° North and beyond 89° South | std | sourced | medium |
| TER-003 | 02177-03b#s6-3 | Exactly one terrain system is installed: terrain proximity, SV terrain (with synthetic vision when TAWS-B is not installed) or TAWS-B | std | sourced | medium |
| TER-005 | 02177-03b#s6-3 | SV terrain alerts to terrain, obstacles and wires on the projected flight path with annunciations and voice | std | sourced | medium |
| TER-007 | 02177-03b#s6-3 | The terrain system alerts only with a valid 3-D GPS position and with valid databases, that of the terrain and that of the obstacles | std | sourced | medium |
| TER-008 | 02177-03b#s6-3 | Relative terrain and all alerts use the GPS altitude above geodetic sea level (GSL), not the baro-corrected altitude; a wrong altimeter setting does not change them | std | sourced | medium |
| TER-009 | 02177-03b#s6-3-relative-terrain-symbology | Obstacles are in the picture when higher than 200 feet above ground level | std | sourced | medium |
| TER-010 | 02177-03b#s6-3-relative-terrain-symbology | On the ground: red for terrain that rises 400 feet or more over the aircraft altitude, black for all the rest | std | sourced | medium |
| TER-011 | 02177-03b#s6-3-relative-terrain-symbology | In the air relative terrain is red, yellow, green or black | std | sourced | medium |
| TER-012 | 02177-03b#s6-3 | Between ground and air (both ways) the colours fade over momentarily | std | sourced | medium |
| TER-013 | 02177-03b#s6-3-relative-terrain-symbology | If an alert occurs while the ground colours are shown, the display goes over to the in-air colours | std | sourced | medium |
| TER-014 | 02177-03b#s6-3-relative-terrain-symbology | On-ground legend: "Terrain", "FT", "400" at the red band, "-100", "-1000", "-2000" on black | std | sourced | medium |
| TER-015 | 02177-03b#s6-3-relative-terrain-symbology | In-air legend: "Terrain", "FT", "-100" (red above), "-1000" (yellow above), "-2000" (green above), black below | std | sourced | medium |
| TER-016 | 02177-03b#s6-3-relative-terrain-symbology | In the air: red for terrain higher than the aircraft altitude or no more than 100 feet lower | std | sourced | medium |
| TER-017 | 02177-03b#s6-3-relative-terrain-symbology | In the air: yellow for terrain 100 feet to 1000 feet lower than the aircraft altitude | std | sourced | medium |
| TER-018 | 02177-03b#s6-3-relative-terrain-symbology | In the air: green for terrain 1000 feet to 2000 feet lower than the aircraft altitude | std | sourced | medium |
| TER-019 | 02177-03b#s6-3-relative-terrain-symbology | In the air: black for terrain 2000 feet or more lower than the aircraft altitude | std | sourced | medium |
| TER-020 | 02177-03b#s6-3-relative-terrain-symbology | The vertical situation display (VSD) has gray for terrain 2000 feet or more lower than the aircraft altitude | std | sourced | medium |
| TER-021 | 02177-03b#tab-6-11 | Point obstacle red: higher than the aircraft altitude or no more than 100 ft lower | std | sourced | medium |
| TER-022 | 02177-03b#tab-6-11 | Point obstacle yellow: 100 ft to 1000 ft lower than the aircraft altitude | std | sourced | medium |
| TER-023 | 02177-03b#tab-6-11 | Point obstacle white: over 1000 ft lower than the aircraft altitude | std | sourced | medium |
| TER-024 | 02177-03b#s6-3-relative-terrain-symbology | Unlighted obstacle < 1000' AGL: a caret (open peak) with a dot in its foot | std | sourced | medium |
| TER-025 | 02177-03b#s6-3-relative-terrain-symbology | Unlighted obstacle > 1000' AGL: a tall mast on spread legs with a dot | std | sourced | medium |
| TER-026 | 02177-03b#s6-3-relative-terrain-symbology | Lighted obstacle < 1000' AGL: the caret with rays about its tip | std | sourced | medium |
| TER-027 | 02177-03b#s6-3-relative-terrain-symbology | Lighted obstacle > 1000' AGL: the mast with rays about its tip | std | sourced | medium |
| TER-028 | 02177-03b#tab-6-12 | Wire obstacle red (dashed line): as high as the aircraft altitude or higher | std | sourced | medium |
| TER-029 | 02177-03b#tab-6-12 | Wire obstacle yellow: between the aircraft altitude and 250 feet below it | std | sourced | medium |
| TER-030 | 02177-03b#tab-6-12 | Wire obstacle white: over 250 ft lower than the aircraft altitude | std | sourced | medium |
| TER-031 | 02177-03b#s6-3-relative-terrain-symbology | Wind turbine, unlighted: three blades on a slim mast; lighted: the same with rays | std | sourced | medium |
| TER-032 | 02177-03b#tab-6-13 | Wind turbine red: higher than the aircraft altitude or no more than 100 ft lower | std | sourced | medium |
| TER-033 | 02177-03b#tab-6-13 | Wind turbine yellow: 100 ft to 1000 ft lower than the aircraft altitude | std | sourced | medium |
| TER-034 | 02177-03b#tab-6-13 | Wind turbine white: over 1000 ft lower than the aircraft altitude | std | sourced | medium |
| TER-035 | 02177-03b#tab-6-14 | Potential impact area of a warning: a red area with a white edge on the terrain, or a red obstacle symbol on a white disc; annunciation "PULL UP" (TAWS-B), "TERRAIN" (SV terrain) | std | sourced | medium |
| TER-036 | 02177-03b#tab-6-14 | Potential impact area of a caution: a yellow area with a white edge, or a yellow obstacle symbol on a white disc; annunciation "TERRAIN" | std | sourced | medium |
| TER-037 | 02177-03b#s6-3-displaying-relative-terrain-information | Relative terrain can be shown on: PFD maps, navigation map, terrain page, 'Aux - Trip Planning', 'FPL - Active Flight Plan' | std | sourced | medium |
| TER-038 | 02177-03b#s6-3-displaying-relative-terrain-information-mfd-maps-other-than | Softkey "TER" (MFD: under "Map Opt", key 4; PFD: under "Map/HSI", key 4) cycles 'Off', 'Topo', 'REL'; the choice stands in cyan on the key | std | sourced | medium |
| TER-039 | 02177-03b#s6-3-displaying-relative-terrain-information-pfd-maps | While 'REL' is on, each map but that of the terrain page carries an icon for relative terrain; the navigation map shows the legend with it; the terrain page shows the legend alone | std | sourced | medium |
| TER-040 | 02177-03b#s6-3-customizing-terrain-and-obstacle-display-on-the-navigation | Navigation map 'Map Settings', group 'Map', 'Terrain Display': 'REL', 'Topo' or 'Off', and the maximum range at which terrain is shown | std | sourced | medium |
| TER-041 | 02177-03b#s6-3-customizing-terrain-and-obstacle-display-on-the-navigation | 'Map Settings', group 'Map', 'Point Obstacle': On/Off and maximum range | std | sourced | medium |
| TER-042 | 02177-03b#s6-3-customizing-terrain-and-obstacle-display-on-the-navigation | 'Map Settings', group 'Map', 'Wire Obstacle': On/Off and maximum range | std | sourced | medium |
| TER-043 | 02177-03b#s6-3-displaying-relative-terrain-information-pfd-maps | The on/off choice for terrain counts for the MFD only; the maximum range counts for the PFD maps too | std | sourced | medium |
| TER-044 | 02177-03b#s6-3-displaying-relative-terrain-information-pfd-maps | Terrain can be shown without point or wire obstacles; obstacles with a caution or warning are still shown when terrain is on and the range within its limit | std | sourced | medium |
| TER-045 | 02177-03b#s6-3-displaying-relative-terrain-information-pfd-maps | Other maps follow the settings of the navigation map; if its maximum obstacle range is set below 20 nm, the highest obstacle ranges of the other maps are reduced proportionally | std | sourced | medium |
| TER-046 | 02177-03b#s6-3-displaying-relative-terrain-information | With the pointer on an obstacle a box shows its heights, e.g. "6362FT MSL" and "269FT AGL" | std | sourced | medium |
| TER-048 | 02177-03b#s6-3-terrain-page | Page title 'Map - Terrain-SVT' | std | sourced | medium |
| TER-050 | 02177-03b#s6-3-terrain-page | The terrain page shows terrain and obstacles against the present altitude, without the base map | std | sourced | medium |
| TER-051 | 02177-03b#s6-3-terrain-page | Aviation data (airports, VORs, other NAVAIDs) on the terrain page: MENU, 'Show Aviation Data' or 'Hide Aviation Data' (the one that changes the present state), ENT | std | sourced | medium |
| TER-052 | 02177-03b#s6-3-terrain-page | Terrain page: potential impact areas are drawn (not with terrain proximity) | std | sourced | medium |
| TER-053 | 02177-03b#s6-3-terrain-page | If the projected flight path meets terrain, an obstacle or a wire, the range of the terrain page changes by itself, if needed, to bring out the impact area | std | sourced | medium |
| TER-054 | 02177-03b#s6-3-terrain-page | The terrain page is always heading up; without a valid heading track up | std | sourced | medium |
| TER-055 | 02177-03b#s6-3-terrain-page | Range of the terrain page: joystick, from 250 feet to 1000 nm, shown on the range arc | std | sourced | medium |
| TER-056 | 02177-03b#s6-3-displaying-the-terrain-page | The terrain page is opened in the Map page group with the small FMS knob | std | sourced | medium |
| TER-057 | 02177-03b#s6-3 | Terrain page, upper right: box "GPS ALT" with the GSL altitude in magenta, e.g. "7000FTGSL" (digits large, "FTGSL" small) | std | sourced | medium |
| TER-058 | 02177-03b#s6-3-showing-hiding-aviation-information-on-the-terrain-page | Terrain page, upper left: the map orientation, e.g. "HDG UP" | std | sourced | medium |
| TER-059 | 02177-03b#s6-3 | Terrain page softkeys: "Inhibit" (key 5), "Checklist" (key 12) | std | sourced | medium |
| TER-060 | 02177-03b#s6-3-wire-obstacle-information-and-alerting | Wires of the obstacle database are drawn on maps and in the synthetic vision display | std | sourced | medium |
| TER-061 | 02177-03b#s6-3-wire-obstacle-information-and-alerting | SV terrain and TAWS-B issue cautions and warnings for wires | std | sourced | medium |
| TER-062 | 02177-03b#s6-3-wire-obstacle-information-and-alerting | The wire data hold mainly high voltage transmission lines of the sectional charts, in the United States, with parts of Canada and Mexico; wire heights are estimates | std | sourced | medium |
| TER-063 | 02177-03b#s6-3-wire-obstacle-information-and-alerting | Wires are not drawn in the VSD | std | sourced | medium |
| TER-064 | 02177-03b#s6-3-vertical-situation-display-vsd-terrain | VSD: a window at the foot of the navigation map with the profile of terrain and obstacles ahead; no terrain alerts and no impact areas in it | std | sourced | medium |
| TER-065 | 02177-03b#s6-3-enabling-disabling-the-vertical-situation-display-vsd | VSD on and off: "Map Opt", "Inset", "VSD"; or MENU, 'Show VSD' / 'Hide VSD', ENT | std | sourced | medium |
| TER-066 | 02177-03b#s6-3-vsd-display | The settings for terrain and obstacles of the navigation map count for the VSD too | std | sourced | medium |
| TER-067 | 02177-03b#s6-3-vsd-display | With "TER" off the terrain in the VSD is gray | std | sourced | medium |
| TER-068 | 02177-03b#s6-3-vsd-display | The profile is the highest terrain within a width across the track, sampled at the resolution of the database, from the aircraft to the end of the map range | std | sourced | medium |
| TER-069 | 02177-03b#s6-3-vsd-display | VSD width in flight phase Approach: 0.6 nm | std | sourced | medium |
| TER-070 | 02177-03b#s6-3-vsd-display | VSD width in flight phase Departure: 0.6 nm | std | sourced | medium |
| TER-071 | 02177-03b#s6-3-vsd-display | VSD width in flight phase Terminal: 2.0 nm | std | sourced | medium |
| TER-072 | 02177-03b#s6-3-vsd-display | VSD width in flight phase Enroute: 4.0 nm | std | sourced | medium |
| TER-073 | 02177-03b#s6-3-vsd-display | VSD width in flight phase Oceanic: 4.0 nm | std | sourced | medium |
| TER-074 | 02177-03b#s6-3-vsd-display | The window of the VSD names its mode in the top-left corner | std | sourced | medium |
| TER-075 | 02177-03b#s6-3-vsd-display | VSD flight plan mode (FPL): the profile follows the active flight plan; without one the window reads "Flight Plan Not Available" | std | sourced | medium |
| TER-076 | 02177-03b#s6-3-vsd-display | VSD track mode (TRK): the profile follows the ground track | std | sourced | medium |
| TER-077 | 02177-03b#s6-3-vsd-display | VSD auto mode: the active flight plan if there is one, otherwise the ground track | std | sourced | medium |
| TER-078 | 02177-03b#s6-3-selecting-a-vsd-mode | The VSD mode softkey (key 5 under "Inset") cycles FPL, TRK, Auto; the mode stands in cyan on it | std | sourced | medium |
| TER-079 | 02177-03b#s6-3-selecting-a-vsd-mode | The length of the VSD is the distance on the range arc of the map, but never less than one nautical mile | std | sourced | medium |
| TER-080 | 02177-03b#s6-3-selecting-a-vsd-mode | When the map range is so large that coloured terrain or obstacles are removed from the map, they are removed from the VSD too; only the outline of the terrain remains, in black | std | sourced | medium |
| TER-081 | 02177-03b#s6-3-selecting-a-vsd-mode | Obstacles higher than 200 feet AGL stand in the VSD at their height; the top of the symbol is the top of the obstacle | std | sourced | medium |
| TER-082 | 02177-03b#s6-3-selecting-a-vsd-mode | A very tall obstacle has a vertical line from the symbol down to the ground in the VSD | std | sourced | medium |
| TER-083 | 02177-03b#s6-3-track-mode-boundary | Track mode boundary: a white rectangle on the navigation map with the width and length of the VSD, only with the VSD on and in track mode | std | sourced | medium |
| TER-084 | 02177-03b#s6-3-track-mode-boundary | Range marks on both long sides of the rectangle match those of the VSD scale when the profile is at least four nautical miles (7.5 km in metric units) long | std | sourced | medium |
| TER-085 | 02177-03b#s6-3-customizing-the-track-mode-boundary-display-on-the-map | 'Map Settings', group 'VSD', 'TRK Mode BNDRY': On/Off and maximum range | std | sourced | medium |
| TER-086 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | A terrain alert gives annunciation and voice at the same time, on PFD and MFD | std | sourced | medium |
| TER-087 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | PFD: the terrain annunciation has its place left of the box with the selected altitude; MFD: at the bottom left of the terrain page | std | sourced | medium |
| TER-088 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | If the terrain page is not shown, a pop-up opens on the MFD | std | sourced | medium |
| TER-089 | 02177-03b#s6-3 | The pop-up is acknowledged with CLR, which returns to the page shown before | std | sourced | medium |
| TER-090 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | The pop-up is acknowledged with ENT, which opens the terrain page | std | sourced | medium |
| TER-091 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | Pop-up at the lower right of the MFD: title "TERRAIN ALERT", a plate with the alert text (white on red for a warning), 'Press "ENT" for TAWS-B page', 'Press "CLR" for previous page', and a line on how to inhibit; the softkeys are blank while it is open | std | sourced | medium |
| TER-092 | 02177-03b#tab-6-16 | SV terrain, reduced required terrain clearance warning (RTC): annunciation "TERRAIN", pop-up "WARNING - TERRAIN", voice "Warning; Terrain, Terrain" | std | sourced | medium |
| TER-093 | 02177-03b#tab-6-16 | SV terrain, reduced required line clearance warning (RLC; printed without "Warning"): "TERRAIN", "WARNING - WIRE", "Warning; Wire, Wire" | std | derived | medium |
| TER-094 | 02177-03b#tab-6-16 | SV terrain, imminent terrain impact warning (ITI): "TERRAIN", "WARNING - TERRAIN", "Warning; Terrain, Terrain" | std | sourced | medium |
| TER-095 | 02177-03b#tab-6-16 | SV terrain, reduced required obstacle clearance warning (ROC): "TERRAIN", "WARNING - OBSTACLE", "Warning; Obstacle, Obstacle" | std | sourced | medium |
| TER-096 | 02177-03b#tab-6-16 | SV terrain, imminent obstacle impact warning (IOI): "TERRAIN", "WARNING - OBSTACLE", "Warning; Obstacle, Obstacle" | std | sourced | medium |
| TER-097 | 02177-03b#tab-6-16 | SV terrain, reduced required terrain clearance caution (RTC): "TERRAIN", "CAUTION - TERRAIN", "Caution; Terrain, Terrain" | std | sourced | medium |
| TER-098 | 02177-03b#tab-6-16 | SV terrain, imminent line impact caution (ILI): "TERRAIN", "CAUTION - WIRE", "Caution, Wire, Wire" | std | sourced | medium |
| TER-099 | 02177-03b#tab-6-16 | SV terrain, imminent terrain impact caution (ITI): "TERRAIN", "CAUTION - TERRAIN", "Caution; Terrain, Terrain" | std | sourced | medium |
| TER-100 | 02177-03b#tab-6-16 | SV terrain, reduced required line clearance caution (RLC): "TERRAIN", "CAUTION - WIRE", "Caution, Wire, Wire" | std | sourced | medium |
| TER-101 | 02177-03b#tab-6-16 | SV terrain, reduced required obstacle clearance caution (ROC): "TERRAIN", "CAUTION - OBSTACLE", "Caution; Obstacle, Obstacle" | std | sourced | medium |
| TER-102 | 02177-03b#tab-6-16 | SV terrain, imminent obstacle impact caution (IOI): "TERRAIN", "CAUTION - OBSTACLE", "Caution; Obstacle, Obstacle" | std | sourced | medium |
| TER-103 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | SV terrain warning plate "TERRAIN": white letters on red; caution plate "TERRAIN": black letters on yellow | std | sourced | medium |
| TER-122 | 02177-03b#s6-3-forward-looking-terrain-avoidance | Forward looking terrain avoidance (FLTA) compares the flight path projected from GPS data with terrain and obstacles and alerts on a conflict | std | sourced | medium |
| TER-123 | 02177-03b#s6-3-forward-looking-terrain-avoidance | The projected path is a volume ahead, to the sides and below; it grows with ground speed and differs for level, turning and descending flight | std | sourced | medium |
| TER-124 | 02177-03b#s6-3-forward-looking-terrain-avoidance | The projected path becomes narrower as the aircraft comes nearer to the nearest runway along its track | std | sourced | medium |
| TER-125 | 02177-03b#s6-3-forward-looking-terrain-avoidance | FLTA alerts are of two types: reduced required clearance (RTC, ROC, RLC) and imminent impact (ITI, IOI, ILI). Imminent impact: the aircraft is below the elevation of terrain or an obstacle in the projected path; reduced clearance: above it, but it will enter the required clearance (01004-03p#s10-5-6-2, 02537-02a#s6-7-forward-looking-terrain-avoidance-flta) | std | sourced | medium |
| TER-126 | 02177-03b#s6-3-forward-looking-terrain-avoidance | Required clearance in level flight by distance from the runway: 0 ft up to 0.5 NM, 175 ft at 2 NM, then rising 25 ft per NM to 700 ft at 23 NM, constant beyond (read off the curve) | std | sourced | medium |
| TER-127 | 02177-03b#s6-3-forward-looking-terrain-avoidance | Required clearance in descent by distance from the runway: 0 ft up to 0.5 NM, 120 ft at 2 NM, then rising 25 ft per NM to 500 ft at 17.3 NM, constant beyond (read off the curve) | std | sourced | medium |
| TER-128 | 02177-03b#s6-3-forward-looking-terrain-avoidance | The system gives no FLTA alerts close to the runway: lower than 200 feet over the elevation of the destination runway with 0.5 nm or less to the approach runway, and between the runway ends | std | sourced | medium |
| TER-143 | 02177-03b#s6-3-inhibiting-alerting | The pilot can inhibit FLTA alerts; with TAWS-B PDA alerts are inhibited with them | std | sourced | medium |
| TER-144 | 02177-03b#s6-3-inhibiting-alerting | While inhibited the annunciation "TER INH" stands on the PFD and the terrain page | std | sourced | medium |
| TER-146 | 02177-03b#s6-3-inhibiting-enabling-taws-b-or-terrain-svt-alerting | Softkey "Inhibit" on the terrain page switches the inhibition; its annunciator is green while inhibited | std | sourced | medium |
| TER-147 | 02177-03b#s6-3-inhibiting-enabling-taws-b-or-terrain-svt-alerting | The same by MENU: the entry to inhibit or to enable, ENT | std | sourced | medium |
| TER-148 | 02177-03b#s6-3-terrain-svt | At power-up SV terrain tests its annunciations and voices and ends with a voice alert | std | sourced | medium |
| TER-149 | 02177-03b#tab-6-18 | SV terrain, test in progress: annunciation "TER TEST", centre banner "TERRAIN TEST", no voice | std | sourced | medium |
| TER-150 | 02177-03b#tab-6-18 | SV terrain, test passed: no annunciation, voice "Terrain System Test OK" | std | sourced | medium |
| TER-151 | 02177-03b#tab-6-18 | SV terrain, alerting inhibited: "TER INH", no banner, no voice | std | sourced | medium |
| TER-152 | 02177-03b#tab-6-18 | SV terrain, no GPS position: "TER N/A", banner "NO GPS POSITION", voice "Terrain System Not Available" | std | sourced | medium |
| TER-153 | 02177-03b#tab-6-18 | SV terrain, GPS signal excessively degraded or out of the database area: "TER N/A", no banner, voice "Terrain System Not Available" | std | sourced | medium |
| TER-154 | 02177-03b#tab-6-18 | SV terrain, test failed, database missing or invalid, invalid software configuration or audio fault: "TER FAIL", banner "TERRAIN FAIL", voice "Terrain System Failure" | std | sourced | medium |
| TER-155 | 02177-03b#tab-6-18 | MFD terrain or obstacle database missing or invalid while the system works with those of the PFD: no annunciation, banner "TERRAIN DATABASE FAILURE", no voice | std | sourced | medium |
| TER-156 | 02177-03b#tab-6-18, 02765-04r3#s9-5 | When the GPS signal or the database area is regained: voice "Terrain System Available". It comes about 10 s after the position of the GPS is stable again. | std | sourced | medium |
| TER-157 | 02177-03b#s6-3-terrain-svt | SV terrain needs a 3-D GPS solution with vertical accuracy minimums (not given) | std | sourced | medium |
| TER-158 | 02177-03b#tab-6-18 | Status plates "TER TEST" and "TER INH": black letters on white; "TER N/A" and "TER FAIL": black letters on yellow; centre banners: yellow letters on black | std | sourced | medium |
| TER-170 | 02177-03b#s6-3-terrain-page | Map - Terrain-SVS: Inhibit (4) suppresses forward-looking terrain and obstacle alerting; a bar shows it is on. | std | assumed | medium |
| TER-171 | 02177-03b#s6-3-terrain-page | Map - Terrain-SVS: Test (6) runs the terrain self-test. | std | assumed | medium |
| TER-172 | 02177-03b#s6-3-terrain-page | Map - Terrain-SVS: Mute (10) silences the active terrain alert voice. | std | assumed | medium |
| TFC-004 | 02177-03b#s6-4 | Traffic without altitude reporting is shown without altitude difference and without climb or descent arrow | std | sourced | medium |
| TFC-014 | 02177-03b#s6-4-displaying-traffic-data | The traffic page has the title 'Map - Traffic Map' and is a page of the Map page group | std | sourced | medium |
| TFC-015 | 02177-03b#s6-4-displaying-traffic-data | Traffic also appears in the synthetic vision picture on the PFD while synthetic terrain is on | std | sourced | medium |
| TFC-016 | 02177-03b#s6-4-enabling-disabling-traffic-overlays-mfd-navigation-maps | Traffic on MFD maps: "Map Opt", "Traffic" (key 1); an icon shows that it is on | std | sourced | medium |
| TFC-017 | 02177-03b#s6-4-enabling-disabling-traffic-overlays-mfd-navigation-maps | Traffic beyond the set maximum range of a map is removed (symbols and labels have a range each) | std | sourced | medium |
| TFC-064 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, TA with direction: yellow disc with a black-edged arrowhead pointing along its track | std | sourced | medium |
| TFC-065 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, TA without direction: yellow disc | std | sourced | medium |
| TFC-066 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#tab-6-37 | Symbol, TA beyond the range with direction: half yellow, half black disc with arrowhead at the outer ring, at its bearing | std | sourced | medium |
| TFC-067 | 02177-03b#tab-6-26, 02177-03b#tab-6-37 | Symbol, TA beyond the range without direction: half yellow, half black disc at the outer ring, at its bearing | std | sourced | medium |
| TFC-068 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, PA with direction: solid white arrowhead along its track | std | sourced | medium |
| TFC-069 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, PA without direction: solid white diamond | std | sourced | medium |
| TFC-070 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, other traffic with direction: open white arrowhead along its track | std | sourced | medium |
| TFC-071 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#tab-6-37 | Symbol, other traffic without direction: open white diamond | std | sourced | medium |
| TFC-072 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#tab-6-37 | Symbol, traffic on the ground with direction: black arrowhead with a brown edge; only in SURF mode or with own aircraft on the ground | std | sourced | medium |
| TFC-073 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#tab-6-37 | Symbol, traffic on the ground without direction: black diamond with a brown edge; only in SURF mode or with own aircraft on the ground | std | sourced | medium |
| TFC-074 | 02177-03b#s6-5-traffic-display-symbology, 02177-03b#s6-6-ads-b-traffic-display-symbology | Symbol, vehicle on the ground with direction: black box with four wheels, brown edge, pointed end along its way; only in SURF mode or with own aircraft on the ground | std | sourced | medium |
| TFC-075 | 02177-03b#tab-6-26, 02177-03b#tab-6-37 | Symbol, vehicle on the ground without direction: black box with four wheels, brown edge; only in SURF mode or with own aircraft on the ground | std | sourced | medium |
| TFC-076 | 02177-03b#s6-5-traffic-display-symbology | A PA is traffic within ±1200 feet and within six nautical miles that is not a TA | std | sourced | medium |
| TFC-077 | 02177-03b#s6-5-traffic-display-symbology | Other non-threat traffic is all that is neither TA nor PA | std | sourced | medium |
| TFC-078 | 02177-03b#s6-5-traffic-display-symbology | Altitude difference in hundreds of feet above or below the symbol, two digits, "+" when the traffic is higher, "-" when lower | std | sourced | medium |
| TFC-079 | 02177-03b#s6-5-traffic-display-symbology | Up or down arrow to the right of the symbol for more than 500 fpm (02177-03b#s6-6-ads-b-traffic-display-symbology: at least 500 feet per minute) | std | sourced | medium |
| TFC-080 | 02177-03b#s6-5-traffic-display-symbology | With track information and vectors on, a line goes from the symbol along the motion | std | sourced | medium |
| TFC-087 | 02177-03b#s6-5-traffic-alerts, 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | A new TA is announced once: "Traffic!" and then bearing, relative altitude and distance, e.g. "Traffic! 12 o'clock, high, four miles" | std | sourced | medium |
| TFC-088 | 02177-03b#tab-6-28, 02177-03b#tab-6-36 | Voice bearing: "One o'clock" through "Twelve o'clock", or "No Bearing" | std | sourced | medium |
| TFC-089 | 02177-03b#tab-6-28, 02177-03b#tab-6-36 | Voice relative altitude: "High", "Low", "Same Altitude" (within 200 feet of own altitude) or "Altitude not available" | std | sourced | medium |
| TFC-091 | 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | Voice distance (ADS-B): "Less than one mile" for everything under 1 NM, "One Mile" through "Ten Miles", "More than ten miles". "Zero miles" stands only in this table, not in the list of voice messages in 02177-03b#voice-alerts, nor in any other edition: not spoken | std | sourced | medium |
| TFC-092 | 02177-03b#s6-5-traffic-alerts, 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | 'TRAFFIC' comes up beside the airspeed indicator of the PFD, on its right (black letters on yellow), flashes for five seconds and goes when no TA is left | std | sourced | medium |
| TFC-093 | 02177-03b#s6-5-traffic-alerts, 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | With a new TA: an inset or HSI map already shown gets the traffic; otherwise the traffic map opens on the PFD | std | sourced | medium |
| TFC-094 | 02177-03b#s6-5-traffic-alerts, 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | A TA whose bearing is unknown is written out instead of drawn, in the centre of the traffic page and at the bottom left of the inset map of the PFD: "TA", distance, relative altitude and trend, if known, in amber/yellow, e.g. "TA 2.0NM +06↓" | std | sourced | medium |
| TFC-095 | 02177-03b#s6-5-traffic-alerts, 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | A TA is shown for at least eight seconds, even if its cause is over | std | sourced | medium |
| TFC-096 | 02177-03b#s6-5-system-test, 02177-03b#s6-6-system-test | Test: approximately ten seconds; meanwhile there is no surveillance | std | sourced | medium |
| TFC-097 | 02177-03b#s6-5-system-test, 02177-03b#s6-6-system-test | Test pattern on all shown traffic maps, turned with the present heading: a climbing TA to the west, level other traffic to the northwest, a descending PA to the northeast | std | sourced | medium |
| TFC-099 | 02177-03b#s6-5-system-test, 02177-03b#s6-6-system-test | Test voices with the ADS-B in transponder: "Traffic System Test Passed" or "Traffic System Test Failed" | std | sourced | medium |
| TFC-100 | 02177-03b#s6-5-system-test, 02177-03b#s6-6-system-test | After the test the traffic system is in Standby | std | sourced | medium |
| TFC-101 | 02177-03b#s6-5-testing-the-traffic-system, 02177-03b#s6-6-system-test | The "Test" softkey needs the "ADS-B" softkey off and, with a TAS, "TAS STBY" on (figure 6-81 has it subdued while operating) | std | sourced | medium |
| TFC-102 | 02177-03b#s6-5-testing-the-traffic-system, 02177-03b#s6-6-system-test | Test from the menu: in standby with ADS-B off, MENU, 'Test Mode', ENT | std | sourced | medium |
| TFC-103 | 02177-03b#s6-5-testing-the-traffic-system, 02177-03b#s6-6-system-test | For the whole test pattern the pilot has to set the range 2/6 nm | std | sourced | medium |
| TFC-104 | 02177-03b#s6-5-testing-the-traffic-system, 02177-03b#s6-6-system-test | During the test "TEST MODE" stands in the centre of the traffic page and the mode box reads "ADS-B: TEST" (TAS: "TEST") | std | sourced | medium |
| TFC-111 | 02177-03b#s6-6-map-traffic-map-page, 02177-03b#s6-5-map-traffic-map-page | The traffic page shows traffic relative to own place and altitude without base map; as long as there is a valid heading, that is at the top | std | sourced | medium |
| TFC-112 | 02177-03b#s6-6-map-traffic-map-page, 02177-03b#s6-5-map-traffic-map-page | Joystick changes the range; each ring carries its range | std | sourced | medium |
| TFC-113 | 02177-03b#s6-6-map-traffic-map-page, 02177-03b#s6-5-map-traffic-map-page | Upper right corner of the traffic page: the traffic mode ("ADS-B: AIRB") and below it the altitude display mode ("UNRESTRICTED") | std | sourced | medium |
| TFC-114 | 02177-03b#s6-5-altitude-display-mode, 02177-03b#s6-6-altitude-display-mode | Altitude display mode limits other traffic and PAs only; a TA is always shown | std | sourced | medium |
| TFC-115 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | Softkey "ALT Mode" (key 11) opens "Above", "Normal", "Below", "UNREST", "Back" | std | sourced | medium |
| TFC-116 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | "Above": from 9900 feet above to 2700 feet below | std | sourced | medium |
| TFC-117 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | "Normal": from 2700 feet above to 2700 feet below | std | sourced | medium |
| TFC-118 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | "Below": from 2700 feet above to 9900 feet below | std | sourced | medium |
| TFC-119 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | "UNREST": all traffic from 9900 feet above to 9900 feet below | std | sourced | medium |
| TFC-120 | 02177-03b#s6-5-changing-the-altitude-range, 02177-03b#s6-6-changing-the-altitude-range | The same from the menu: MENU, 'Above', 'Normal', 'Below' or 'Unrestricted', ENT | std | sourced | medium |
| TFC-121 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 750 ft (one ring) | std | sourced | medium |
| TFC-122 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 750 ft and 1500 ft | std | sourced | medium |
| TFC-123 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 1500 ft and 0.5 nm | std | sourced | medium |
| TFC-124 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 0.5 nm and 1 nm | std | sourced | medium |
| TFC-125 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 1 nm and 2 nm | std | sourced | medium |
| TFC-126 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 2 and 6 nm | std | sourced | medium |
| TFC-127 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 6 and 12 nm | std | sourced | medium |
| TFC-128 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 12 and 24 nm | std | sourced | medium |
| TFC-129 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page, 02177-03b#s6-6-changing-the-display-range-on-the-map-traffic-map-page | Traffic page range step 24 and 40 nm | std | sourced | medium |
| TFC-131 | 02177-03b#s6-5-additional-traffic-displays, 02177-03b#s6-6-additional-traffic-displays | Traffic can be shown on: PFD maps, navigation map, traffic page, 'Aux - Trip Planning', Nearest pages, 'FPL - Active Flight Plan' | std | sourced | medium |
| TFC-132 | 02177-03b#s6-5-enabling-disabling-traffic-information-mfd-maps-other-than | While traffic is on, a map shows the traffic icon and under it the altitude display mode: 'Above', 'Below', 'Normal' or 'Unres' (drawn "UNRES") | std | sourced | medium |
| TFC-133 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Map Settings', group 'Traffic': 'Traffic' on or off | std | sourced | medium |
| TFC-134 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Traffic Mode' 'All Traffic': all traffic | std | sourced | medium |
| TFC-135 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Traffic Mode' 'TA/PA': only TAs and PAs | std | sourced | medium |
| TFC-136 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Traffic Mode' 'TA Only': only TAs | std | sourced | medium |
| TFC-137 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Traffic Symbols': maximum range for the symbols | std | sourced | medium |
| TFC-138 | 02177-03b#s6-6-customizing-the-traffic-display-on-the-map-navigation-map, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | 'Traffic Labels': maximum range for relative altitude and trend, or off | std | sourced | medium |
| TFC-139 | 02177-03b#s6-6-additional-traffic-displays, 02177-03b#s6-5-customizing-the-traffic-display-on-the-map-navigation-map | The other maps follow the traffic settings of the navigation map | std | sourced | medium |
| TFC-140 | 02177-03b#s6-5-additional-traffic-displays, 02177-03b#s6-6-additional-traffic-displays | PFD softkey "TFC Map": without a map on the PFD it opens a traffic map as inset; with an inset or HSI navigation map it puts the traffic map in its place; again removes it | std | sourced | medium |
| TFC-141 | 02177-03b#s6-5-additional-traffic-displays, 02177-03b#s6-6-additional-traffic-displays | The traffic map on the PFD is heading up and looks like the traffic page | std | sourced | medium |
| TFC-142 | 02177-03b#s6-5-enabling-disabling-traffic-overlay-on-pfd-navigation-maps, 02177-03b#s6-6-enabling-disabling-traffic-overlay-on-pfd-navigation-maps | PFD: "Map/HSI", "Traffic" switches the traffic overlay on the navigation inset or HSI map on and off | std | sourced | medium |
| TFC-143 | 02177-03b#s6-5-showing-the-hsi-traffic-map, 02177-03b#s6-6-showing-the-hsi-traffic-map | PFD: "Map/HSI", "Layout", "HSI Trfc" puts the traffic map into the HSI | std | sourced | medium |
| TFC-155 | 02177-03b#s6-6 | The transponder sends ADS-B on 1090 MHz and receives ADS-B traffic on it, and traffic and weather from ground stations on 978 MHz | std | sourced | medium |
| TFC-156 | 02177-03b#s6-6-ads-b-system-overview | A traffic report tells where the aircraft is, who it is (call sign or flight ID, tail number or registration number), its pressure altitude, track and ground speed, and whether it is in an emergency | std | sourced | medium |
| TFC-157 | 02177-03b#s6-6-automatic-dependent-surveillance-rebroadcast-ads-r | Rebroadcast (ADS-R): aircraft on the other frequency are seen only through a ground station in reach | std | sourced | medium |
| TFC-158 | 02177-03b#s6-6-traffic-information-service-broadcast-tis-b | Radar traffic (TIS-B): aircraft no farther away than 15 NM and ±3,500 feet, only inside ground station and secondary radar coverage; one report every three to thirteen seconds | std | sourced | medium |
| TFC-159 | 02177-03b#tab-6-34 | Seen by own aircraft: 1090 ES out equipped: yes | std | sourced | medium |
| TFC-160 | 02177-03b#tab-6-34 | Seen by own aircraft: UAT receive only: no | std | sourced | medium |
| TFC-161 | 02177-03b#tab-6-34 | Seen by own aircraft: UAT transmit equipped: yes | std | sourced | medium |
| TFC-162 | 02177-03b#tab-6-34 | Seen by own aircraft: no transponder, no ADS-B: no | std | sourced | medium |
| TFC-163 | 02177-03b#tab-6-34 | Seen by own aircraft: no ADS-B, with Mode C or S transponder: yes, only inside ground station and radar coverage, or with an active traffic unit in its range | std | sourced | medium |
| TFC-165 | 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | ADS-B traffic alerts follow the ADS-B traffic advisory criteria (ATAS), those of the active unit the TAS criteria | std | sourced | medium |
| TFC-166 | 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | ADS-B gives no voice for a TA as long as own aircraft is lower than 400 feet AGL; symbols and 'TRAFFIC' are not said to be suppressed | std | sourced | medium |
| TFC-167 | 02177-03b#tab-6-35 | ATAS level 4, 1500 feet or less above the airport reference point and within 5 NM of it: look-ahead 30 sec, vertical threshold 400 feet, protected volume 0.20 NM | std | sourced | medium |
| TFC-169 | 02177-03b#tab-6-35 | ATAS level 4, airport height and radar altitude unavailable, height above terrain 1500 feet or less: 30 sec, 400 feet, 0.20 NM | std | sourced | medium |
| TFC-170 | 02177-03b#tab-6-35 | ATAS level 5, all heights unavailable or above 1500, own altitude 5000 feet or less: 35 sec, 700 feet, 0.35 NM | std | sourced | medium |
| TFC-171 | 02177-03b#tab-6-35 | ATAS level 6, own altitude above 5000 to 10,000 feet: 40 sec, 700 feet, 0.55 NM | std | sourced | medium |
| TFC-172 | 02177-03b#tab-6-35 | ATAS level 7, own altitude above 10,000 to 20,000 feet: 45 sec, 700 feet, 0.80 NM | std | sourced | medium |
| TFC-173 | 02177-03b#tab-6-35 | ATAS level 8, own altitude above 20,000 feet: 48 sec, 700 feet, 1.10 NM | std | sourced | medium |
| TFC-174 | 02177-03b#s6-6-airborne-and-surface-applications | The system selects AIRB or SURF by itself; the pilot has no choice | std | sourced | medium |
| TFC-175 | 02177-03b#s6-6-airborne-and-surface-applications | AIRB is on when the nearest airport is more than five NM away and more than 1,500 feet below; only airborne traffic is shown | std | sourced | medium |
| TFC-176 | 02177-03b#s6-6-airborne-and-surface-applications | SURF is on when the field is no more than five NM away and less than 1,500 feet below; airborne and ground traffic is shown | std | sourced | medium |
| TFC-177 | 02177-03b#s6-6-airborne-and-surface-applications | In SURF at a range of one nm or less the traffic page shows the airport with runways and taxiways from the taxi diagram database | std | sourced | medium |
| TFC-178 | 02177-03b#s6-6-airborne-and-surface-applications | SURF needs more precise data: traffic shown in AIRB may be missing in SURF | std | sourced | medium |
| TFC-179 | 02177-03b#s6-6-enabling-disabling-the-display-of-ads-b-traffic | Softkey "ADS-B" (key 3) switches the display of ADS-B traffic on and off; the same by MENU, 'ADS-B On' / 'ADS-B Off', ENT | std | sourced | medium |
| TFC-180 | 02177-03b#s6-6-displaying-motion-vectors | Absolute motion vectors show track and ground speed of the traffic; line in the colour of the symbol (white, yellow for a TA) | std | sourced | medium |
| TFC-181 | 02177-03b#s6-6-displaying-motion-vectors | Relative motion vectors show the motion seen from own aircraft, from both tracks and speeds; green line, yellow for a TA | std | sourced | medium |
| TFC-182 | 02177-03b#s6-6-displaying-motion-vectors | Without enough data for a vector none is drawn | std | sourced | medium |
| TFC-183 | 02177-03b#s6-6-displaying-motion-vectors | Lower right corner of the traffic page: box "Motion:" with "ABS", "REL" or "Off" in cyan | std | sourced | medium |
| TFC-184 | 02177-03b#s6-6-displaying-motion-vectors | Softkey "Motion" (key 10) opens "Absolute" (5), "Relative" (6), "Off" (7), "Duration" (9), "Back" (11) | std | sourced | medium |
| TFC-185 | 02177-03b#s6-6-enabling-disabling-the-motion-vector-display | Motion from the menu: MENU, 'Relative Motion', 'Absolute Motion' or 'Motion Vector Off', ENT | std | sourced | medium |
| TFC-186 | 02177-03b#s6-6-adjusting-the-duration-for-the-motion-vector-projected-time | "Duration" opens "30 SEC", "1 MIN", "2 MIN", "5 MIN": the time the vector looks ahead | std | sourced | medium |
| TFC-187 | 02177-03b#s6-6-enabling-disabling-flight-id-display | Softkey "FLT ID" (key 9), or MENU, 'Show Flight IDs' / 'Hide Flight IDs', ENT, shows the flight ID above or below each symbol on the traffic page | std | sourced | medium |
| TFC-188 | 02177-03b#s6-6-flight-id-display | Not every installation can show flight IDs | std | sourced | medium |
| TFC-189 | 02177-03b#s6-6-showing-additional-traffic-information | FMS knob push on the traffic page puts a cyan border on the first traffic symbol; a window at the lower left tells of the traffic | std | sourced | medium |
| TFC-190 | 02177-03b#s6-6-displaying-additional-traffic-information | The window has tail number or flight ID, type (glider, small/medium/large aircraft, service vehicle, unmanned airborne vehicle), course, track, ground speed and other data | std | sourced | medium |
| TFC-191 | 02177-03b#s6-6-showing-additional-traffic-information | Turning the FMS knob moves the border to another symbol; pushing it again ends the selection | std | sourced | medium |
| TFC-192 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: TEST": centre "TEST MODE" (white), icon on other maps crossed out | std | sourced | medium |
| TFC-193 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: AIRB": no centre banner, plain icon | std | sourced | medium |
| TFC-194 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: SURF": no centre banner, plain icon | std | sourced | medium |
| TFC-195 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: OFF": centre "ADS-B TRFC OFF" (white), icon crossed out | std | sourced | medium |
| TFC-196 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: N/A": centre "NO TRK/HDG" (yellow), icon crossed out | std | sourced | medium |
| TFC-197 | 02177-03b#s6-6-ads-b-system-status | Mode "ADS-B: FAIL": centre "FAILED" (yellow), icon crossed out | std | sourced | medium |
| TFC-199 | 02177-03b#s6-6-ads-b-system-status | Traffic centre "NO DATA" (yellow): nothing received from the traffic unit | std | sourced | medium |
| TFC-200 | 02177-03b#tab-6-39 | Traffic centre "DATA FAILED" (yellow): the unit reports a failure of its own | std | sourced | medium |
| TFC-201 | 02177-03b#s6-6-ads-b-system-status | Traffic centre "FAILED" (yellow): data in a wrong format | std | sourced | medium |
| TFC-202 | 02177-03b#s6-6-ads-b-system-status | During a failure Operating cannot be selected | std | sourced | medium |
| TFC-203 | 02177-03b#tab-6-40 | Banner lower left of maps "TA OFF SCALE" (yellow on black): a TA outside the selected range; removed when it comes within; on the traffic page the off-scale symbol instead | std | sourced | medium |
| TFC-204 | 02177-03b#tab-6-40 | Banner "TA X.X ± XX ↕": TA without bearing; on the traffic page in the centre | std | sourced | medium |
| TFC-205 | 02177-03b#tab-6-40 | Banner "TRFC FAIL": the traffic unit has failed or sends wrong data | std | sourced | medium |
| TFC-206 | 02177-03b#tab-6-40 | Banner "NO TRFC DATA": nothing received from the traffic unit | std | sourced | medium |
| TFC-207 | 02177-03b#s6-6-ads-b-system-status | White antenna icon in the mode box: ADS-B traffic services received from a ground station | std | sourced | medium |
| TFC-208 | 02177-03b#s6-6-ads-b-system-status | The antenna icon with a white X: no ADS-B services from a ground station | std | sourced | medium |
| TFC-209 | 02177-03b#s6-6-viewing-ads-b-traffic-status | 'Aux - ADS-B Status' page: opened in the Aux page group with the small FMS knob | std | sourced | medium |
| TFC-210 | 02177-03b#s6-6-viewing-ads-b-traffic-status | 'Aux - ADS-B Status' page layout: at the left the boxes "Traffic Application Status", "TIS-B/ADS-R Status", "GPS Status", "Ground Uplink Status", "FIS-B Weather Status", at the right the list "Weather Products" / "Status" | std | sourced | medium |
| TFC-211 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Status page rows "Airborne (AIRB)", "Surface (SURF)", "Airborne Alerts" (text "ATAS", figure "CSA"), each with one of the following states | std | sourced | medium |
| TFC-212 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "On": running, inputs available and good enough | std | sourced | medium |
| TFC-213 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "Available to Run": ready, waits for its conditions | std | sourced | medium |
| TFC-214 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "Not Available": inputs available, not good enough | std | sourced | medium |
| TFC-215 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "Fault": the application has failed, or it lacks inputs | std | sourced | medium |
| TFC-216 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "Not Configured" | std | sourced | medium |
| TFC-217 | 02177-03b#s6-6-viewing-ads-b-traffic-status | Application state "----------------": invalid or unknown | std | sourced | medium |
| TFC-218 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "TIS-B/ADS-R Coverage": "Available" | std | sourced | medium |
| TFC-219 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "TIS-B/ADS-R Coverage": "Not Available" | std | sourced | medium |
| TFC-220 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "TIS-B/ADS-R Coverage": "---------------": invalid or unknown | std | sourced | medium |
| TFC-221 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "GPS Source": "External #1" when the transponder uses GPS receiver 1 | std | sourced | medium |
| TFC-222 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "GPS Source": "External #2" when the transponder uses GPS receiver 2 | std | sourced | medium |
| TFC-223 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "GPS Source": "---------": invalid or unknown | std | sourced | medium |
| TFC-224 | 02177-03b#s6-6-viewing-ads-b-traffic-status | "Last Uplink": minutes since the last message of a ground station, e.g. "0 MIN"; "------" when none was received or the status is invalid | std | sourced | medium |
| TFC-225 | 02177-03b#s6-6-map-traffic-map-page | Map - Traffic Map: Operate (4) turns traffic operation on; a bar shows it is on. | std | assumed | medium |
| TFC-226 | 02177-03b#s6-6-map-traffic-map-page | Map - Traffic Map: Standby (5) places traffic in standby; a bar shows it is on. | std | assumed | medium |
| TFC-227 | 02177-03b#s6-6-system-test | Map - Traffic Map: Test (6) runs the traffic self-test. | std | assumed | medium |
| TFC-228 | 02177-03b#s6-6-changing-the-altitude-range | Map - Traffic Map: ALT (8) cycles NRM, ABV, BLW, UNR. | std | assumed | medium |
| TFC-229 | 02177-03b#s6-6-displaying-motion-vectors | Map - Traffic Map: MOT (9) cycles Off, ABS, REL. | std | assumed | medium |
| TFC-230 | 02177-03b#s6-6-ads-b-traffic-advisory-system-atas | Map - Traffic Map: Mute (10) silences the current traffic advisory voice. | std | assumed | medium |
| AFC-001 | 02177-03b#s7-1 | The autopilot consists of a flight director, an autopilot with pitch, roll and pitch-trim servos, automatic pitch trim (works while the autopilot is engaged) and manual electric trim (MET; works while the autopilot is not engaged). | std | sourced | high |
| AFC-002 | 02177-03b#s7-1 | There is no yaw damper: servos exist for pitch, pitch trim and roll only (3 servos), and no yaw damper label or key is shown. | std | sourced | high |
| AFC-003 | 02177-03b#s7-1-basic-autopilot-operation | Pushing the AP key engages the autopilot; the engagement is annunciated on the flight display. | std | sourced | high |
| AFC-004 | 02177-03b#s7-1-basic-autopilot-operation | Engaging the autopilot while the flight director is off holds the present attitude: 'PIT' and 'ROL' are annunciated. | std | sourced | high |
| AFC-005 | 02177-03b#s7-1-basic-autopilot-operation | Engaging the autopilot while the flight director is on leaves the director's modes as they are; the aircraft pitches and rolls smoothly onto the command bars. | std | sourced | high |
| AFC-006 | 02177-03b#s7-1-basic-autopilot-operation | Pressing and releasing the AP DISC button on the control wheel disconnects the autopilot, sounds the disconnect tone and annunciates it on the flight display. | std | sourced | high |
| AFC-007 | 02177-03b#s7-1-basic-autopilot-operation | The AP DISC button also silences the disconnect tone. | std | sourced | high |
| AFC-008 | 02177-03b#s7-1-basic-autopilot-operation | The AP key of either display switches a running autopilot off. | std | sourced | high |
| AFC-009 | 02177-03b#s7-1-basic-autopilot-operation, 02177-03b#s7-5-disengagement | Pressing the GA button disconnects the autopilot only in an aircraft without the enhanced autopilot (E-AFCS); with it the autopilot stays engaged in go-around mode. | std | sourced | high |
| AFC-010 | 02177-03b#s7-1-basic-autopilot-operation | Operating the MET switch disconnects the autopilot. | std | sourced | high |
| AFC-011 | 02177-03b#s7-1-basic-autopilot-operation | The autopilot goes off when its circuit breaker is pulled. | std | sourced | high |
| AFC-012 | 02177-03b#s7-1-basic-autopilot-operation, 02177-03b#s7-7-mitigating-suspected-autopilot-failure-or-trim-failure | Pressing and holding the AP DISC button disconnects the autopilot and removes all power from the servos, the trim motor and the engaged solenoids for as long as it is held. | std | sourced | high |
| AFC-013 | 02177-03b#s7-1-afcs-preflight-test-pft | The preflight test (PFT) starts by itself at system start and is shown by a white 'PFT' annunciation. | std | sourced | high |
| AFC-014 | 02177-03b#s7-1-afcs-preflight-test-pft, 02177-03b#tab-7-6 | If the AP DISC button is pressed while the servos start or the preflight test runs, the test may fail or never begin; only cycling the servos' power mends it. | std | sourced | high |
| AFC-015 | 02177-03b#s7-2-afcs-controller | The autopilot keys stand on the bezels of both displays and do the same on either. | std | sourced | high |
| AFC-016 | 02177-03b#s7-2-afcs-controller | Bezel key 'AP' (left column, 1st): engages/disengages the autopilot. | std | sourced | high |
| AFC-017 | 02177-03b#s7-2-afcs-controller | Bezel key 'HDG' (left column, 2nd): selects/deselects heading select mode. | std | sourced | high |
| AFC-018 | 02177-03b#s7-2-afcs-controller | Bezel key 'NAV' (left column, 3rd): selects/deselects navigation mode. | std | sourced | high |
| AFC-019 | 02177-03b#s7-2-afcs-controller | Bezel key 'APR' (left column, 4th): selects/deselects approach mode. | std | sourced | high |
| AFC-020 | 02177-03b#s7-2-afcs-controller | Bezel key 'VS' (left column, 5th): selects/deselects vertical speed mode. | std | sourced | high |
| AFC-021 | 02177-03b#s7-2-afcs-controller | Bezel key 'FLC' (left column, 6th): selects/deselects flight level change mode. | std | sourced | high |
| AFC-022 | 02177-03b#s7-2-afcs-controller | Bezel key 'FD' (right column, 1st): turns the flight director on in the default pitch and roll modes; pressed again it turns the director off and removes the command bars. | std | sourced | high |
| AFC-023 | 02177-03b#s7-3-activating-the-flight-director, 02177-03b#s7-2-afcs-controller | With the autopilot engaged the FD key has no effect. | std | sourced | high |
| AFC-024 | 02177-03b#s7-2-afcs-controller | Bezel key 'ALT' (right column, 2nd): selects/deselects altitude hold mode. | std | sourced | high |
| AFC-025 | 02177-03b#s7-2-afcs-controller | Bezel key 'VNV' (right column, 3rd): selects/deselects vertical path tracking. | std | sourced | high |
| AFC-026 | 02177-03b#s7-2-afcs-controller | Bezel key 'BC' (right column, 4th): selects/deselects backcourse mode. | std | sourced | high |
| AFC-027 | 02177-03b#s7-2-afcs-controller | Bezel key 'NOSE UP' (right column, 5th): moves the reference of the pitch axis nose up, be it in pitch hold, in vertical speed or in flight level change. | std | sourced | high |
| AFC-028 | 02177-03b#s7-2-afcs-controller | Bezel key 'NOSE DN' (right column, 6th): moves the same references nose down. | std | sourced | high |
| AFC-029 | 02177-03b#s7-2-afcs-controller | The controller has no LVL, TRK, IAS, YD or TO key. | std | sourced | high |
| AFC-030 | 02177-03b#s7-2-additional-afcs-controls | AP DISC button, on the pilot's control yoke: switches the autopilot off, stops a running pitch trim, and can silence the disconnect alert. | std | sourced | high |
| AFC-031 | 02177-03b#s7-5-control-wheel-steering, 02177-03b#s7-2-additional-afcs-controls | CWS button, on the pilot's control yoke: while it is pressed with the autopilot engaged the pitch and roll servos let go and the aircraft is flown by hand; the command bars follow the present pitch (unless in GS or GP) and the present roll (in ROL). | std | sourced | high |
| AFC-032 | 02177-03b#s7-2-additional-afcs-controls | When the CWS button is released the director may take new references, depending on the active modes. | std | sourced | high |
| AFC-033 | 02177-03b#s7-2-additional-afcs-controls | GA button, on the instrument panel above the throttle: in the air it brings go-around mode. | std | sourced | high |
| AFC-034 | 02177-03b#s7-2-additional-afcs-controls | With GPS as the selected navigation source, or VOR/LOC with a valid frequency tuned, the GA button activates the missed approach as well. | std | sourced | high |
| AFC-035 | 02177-03b#s7-2-additional-afcs-controls | MET switch, on the pilot's control yoke: a split switch, left half ARM contact, right half DN (forward) and UP (rearward). | std | sourced | high |
| AFC-036 | 02177-03b#s7-2-additional-afcs-controls | The MET ARM half can disengage the autopilot, acknowledge a disconnect alert and mute its tone. | std | sourced | high |
| AFC-037 | 02177-03b#s7-2-additional-afcs-controls, 02177-03b#s7-5-pitch-axis-and-trim | Manual trim runs only while the two halves of the MET switch are moved together. | std | sourced | high |
| AFC-038 | 02177-03b#s7-2-additional-afcs-controls | If either half of the MET switch is active alone for more than three seconds, MET is disabled and 'PTRM' is shown as the status annunciation. | std | sourced | high |
| AFC-039 | 02177-03b#s7-2-additional-afcs-controls | MET stays disabled until both halves of the switch are released. | std | sourced | high |
| AFC-040 | 02177-03b#s7-5-pitch-axis-and-trim | Manual electric trim speed is scheduled with airspeed. | std | sourced | high |
| AFC-041 | 02177-03b#s7-5-pitch-axis-and-trim | Automatic pitch trim relieves a sustained effort of the pitch servo while the autopilot is engaged. | std | sourced | high |
| AFC-042 | 02177-03b#s7-5 | The servos slip: the pilot can override them by force at set clutch torques. | std | sourced | high |
| AFC-043 | 02177-03b#s7-3-activating-the-flight-director | The director's largest pitch commands are +20° and -15°. | std | sourced | high |
| AFC-044 | 02177-03b#s7-3, 02177-03b#tab-7-3 | The director's largest roll command is 22°. | std | sourced | high |
| AFC-045 | 02177-03b#s7-3 | Vertical acceleration and roll rate of the commands are limited (no figure printed). | std | sourced | high |
| AFC-046 | 02177-03b#tab-7-1 | The first press of a mode key while the director is off turns the director on in the modes of Table 7-1. | std | sourced | high |
| AFC-047 | 02177-03b#tab-7-1 | Table 7-1: FD key with the director off gives ROL and PIT. | std | sourced | high |
| AFC-048 | 02177-03b#tab-7-1 | Table 7-1: AP key with the director off gives ROL and PIT. | std | sourced | high |
| AFC-049 | 02177-03b#tab-7-1 | Table 7-1: CWS button with the director off gives ROL and PIT. | std | sourced | high |
| AFC-050 | 02177-03b#tab-7-1 | Table 7-1: GA button with the director off gives GA and GA, in the air only. | std | sourced | high |
| AFC-051 | 02177-03b#tab-7-1 | Table 7-1: ALT key with the director off gives ROL and ALT. | std | sourced | high |
| AFC-052 | 02177-03b#tab-7-1 | Table 7-1: VS key with the director off gives ROL and VS. | std | sourced | high |
| AFC-053 | 02177-03b#tab-7-1 | Table 7-1: VNV key with the director off gives ROL and VPTH; a valid VNV flight plan must have been entered before the key turns the director on. | std | sourced | high |
| AFC-054 | 02177-03b#tab-7-1 | Table 7-1: NAV key with the director off gives GPS, VOR or LOC (by the source) and PIT; for that the selected receiver needs a valid signal of the VOR or LOC, or an active GPS course. | std | sourced | high |
| AFC-055 | 02177-03b#tab-7-1 | Table 7-1: BC key with the director off gives BC and PIT; the selected receiver must have a valid LOC signal. | std | sourced | high |
| AFC-056 | 02177-03b#tab-7-1 | Table 7-1: APR key with the director off gives GPS, VAPP or LOC (by the source) and PIT; the same validity is needed as for the NAV key. | std | sourced | high |
| AFC-057 | 02177-03b#tab-7-1 | Table 7-1: HDG key with the director off gives HDG and PIT. | std | sourced | high |
| AFC-058 | 02177-03b#tab-7-1 | Table 7-1 has no FLC row; FLC turns the director on in ROL and FLC (our reading, as for VS). | std | derived | high |
| AFC-059 | 02177-03b#s7-3-afcs-status-box | Status box layout: lateral modes on the left, director selection and autopilot status in the centre, vertical modes on the right. | std | sourced | high |
| AFC-060 | 02177-03b#s7-3-afcs-status-box, 02177-03b#s7-3-flight-director-modes | Armed modes are white, active modes green. | std | sourced | high |
| AFC-061 | 02177-03b#fig-7-2 | Order in the box, left to right: lateral armed, lateral active, autopilot status, vertical active, mode reference, vertical armed (figure 7-2). | std | sourced | high |
| AFC-062 | 02177-03b#s7-3-flight-director-modes | Mode annunciations are shown only while the flight director is active. | std | sourced | high |
| AFC-063 | 02177-03b#s7-3 | The status box stands on the flight display at x 260 to 766, y 28 to 56 (506 x 28 px), below the 28 px navigation status row. | std | sourced | high |
| AFC-064 | 02177-03b#s7-3 | The status box background is a vertical gradient from about rgb(45,56,62) to rgb(45,59,68), with two thin light dividers at x 122 and x 238 of the box. | std | sourced | high |
| AFC-065 | 02177-03b#s7-3 | Active mode letters have a cap height of 17 to 18 px, armed ones of 13 px. | std | sourced | high |
| AFC-066 | 02177-03b#s7-3-afcs-status-box | Lateral armed at box x 11 to 40, lateral active from box x 60, both left-aligned. | std | sourced | high |
| AFC-067 | 02177-03b#s7-3-afcs-status-box | Autopilot status 'AP' stands centred at box x 173 (160 to 187). | std | sourced | high |
| AFC-068 | 02177-03b#s7-3 | Vertical active from box x 244; the reference is right-aligned at box x 381 with digits 14 px high and small unit letters (FT, FPM, KT). | std | sourced | high |
| AFC-069 | 02177-03b#s7-3 | Vertical armed modes have two places, right-aligned at box x 443 and x 495: the first takes the altitude capture (or VPTH when none is armed), the second the approach path (GP, GS, GP/V, GS/V) or VPTH beside an altitude capture (figures 7-14 to 7-20). | std | sourced | high |
| AFC-070 | 02177-03b#s7-3 | The reference stays shown together with the armed modes. | std | sourced | high |
| AFC-071 | 02177-03b#s7-3-flight-director-modes | A mode key works by turns: one press switches its mode on, the next one off. | std | sourced | high |
| AFC-072 | 02177-03b#s7-3-flight-director-modes | When the key of the active mode is pressed, the director goes back to the default mode of that axis (ROL or PIT). | std | sourced | high |
| AFC-073 | 02177-03b#s7-3-flight-director-modes | An automatic change from armed to active moves the white word to the green active field and flashes it for 10 seconds. | std | sourced | high |
| AFC-074 | 02177-03b#s7-3 | While it flashes, the active word alternates with dark letters on a green rounded plate (box x 241 to 303, y 2 to 25 for 'ALTV'). | std | sourced | high |
| AFC-075 | 02177-03b#s7-3-flight-director-modes | If the data of a mode become invalid or unavailable, the director goes to the default mode of that axis by itself. | std | sourced | high |
| AFC-076 | 02177-03b#s7-3-flight-director-modes | The lost mode flashes in amber: ADC data, VOR, LOC, GPS, VNV or SBAS. | std | sourced | high |
| AFC-077 | 02177-03b#s7-3-flight-director-modes | "Annunciator light" beside the amber flash: the guide names a light on the key as well; the bezel of this deck has none in its figures. | std | sourced | high |
| AFC-078 | 02177-03b#s7-3-flight-director-modes | On loss of a lateral mode the wings are rolled level (ROL); on loss of a vertical mode the pitch is held (PIT). | std | sourced | high |
| AFC-079 | 02177-03b#s7-3-flight-director-modes | The amber flash ends when the key of the lost mode is pressed or another mode of the axis is selected. | std | sourced | high |
| AFC-080 | 02177-03b#s7-3-flight-director-modes | With no action the amber flash ends after 10 seconds. | std | sourced | high |
| AFC-081 | 02177-03b#fig-7-3 | Drawing of the loss (figure 7-3): 'GPS' in dark letters on an amber rounded plate at box x 58 to 104, y 2 to 25. | std | sourced | high |
| AFC-082 | 02177-03b#s7-3-flight-director-modes | The flight director turns itself off when the attitude it needs for the default modes becomes invalid or unavailable. | std | sourced | high |
| AFC-083 | 02177-03b#s7-3-command-bars | The command bars are a magenta single cue; they never cover the aircraft symbol. | std | sourced | high |
| AFC-084 | 02177-03b#s7-3-command-bars | The bars move together up and down for pitch and bank for roll. | std | sourced | high |
| AFC-085 | 02177-03b#s7-3-command-bars | The command bars are removed while the attitude sent to the director is invalid or unavailable. | std | sourced | high |
| AFC-086 | 02177-03b#s7-3-command-bars | The command bars go when pitch is beyond +30° or -20°, or bank beyond 65°. | std | sourced | high |
| AFC-087 | 02177-03b#tab-7-2 | Table 7-2: pitch hold is annunciated 'PIT', has no key (default), reference range -15° to +20°, step 0.5°. | std | sourced | high |
| AFC-088 | 02177-03b#tab-7-2 | Table 7-2: selected altitude capture is annunciated 'ALTS' and has no key. | std | sourced | high |
| AFC-089 | 02177-03b#tab-7-2 | Table 7-2: altitude hold is annunciated 'ALT xx,xxx ft', key ALT, holds the current altitude reference; no reference step is printed. | std | sourced | high |
| AFC-090 | 02177-03b#tab-7-2 | Table 7-2: vertical speed is annunciated 'VS x,xxx fpm', key VS, reference range -2,000 to +1,500 fpm, step 100 fpm. | std | sourced | high |
| AFC-091 | 02177-03b#tab-7-2 | Table 7-2: flight level change is annunciated 'FLC xxx kt', key FLC, reference range 70 to 150 kts, step 1 kt. | std | sourced | high |
| AFC-094 | 02177-03b#s7-4-vertical-modes | The reference is shown beside the active mode for ALT, VS and FLC (and for ALTS and ALTV, 02177-03b#s7-4-selected-altitude-capture-mode-alts and 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv). | std | sourced | high |
| AFC-095 | 02177-03b#s7-4-vertical-modes | The NOSE UP/NOSE DN keys change the reference in PIT, VS and FLC only. | std | sourced | high |
| AFC-096 | 02177-03b#tab-7-2, 02177-03b#s7-4-selected-altitude-capture-mode-alts | ALTS arms by itself while PIT, VS, FLC or GA is active, and under VPTH if the capture is to be at the selected altitude and not at the VNV target altitude. | std | sourced | high |
| AFC-097 | 02177-03b#s7-4-pitch-hold-mode-pit | In PIT the pitch reference is the aircraft's pitch at the moment the mode is selected. | std | sourced | high |
| AFC-098 | 02177-03b#s7-4-pitch-hold-mode-pit | If the aircraft's pitch is past the command limits when PIT begins, the director commands the limit. | std | sourced | high |
| AFC-099 | 02177-03b#s7-4-changing-the-pitch-reference | The pitch reference is changed with the NOSE UP/NOSE DN keys or by CWS: press, hand-fly, release. | std | sourced | high |
| AFC-100 | 02177-03b#s7-4-selected-altitude-capture-mode-alts | The white 'ALTS' tells that selected altitude capture is armed. | std | sourced | high |
| AFC-101 | 02177-03b#s7-4-selected-altitude-capture-mode-alts | The ALT knob sets the selected altitude, which is written over the altimeter. | std | sourced | high |
| AFC-102 | 02177-03b#s7-4-selected-altitude-capture-mode-alts | While 'ALTS' is active the selected altitude is shown as altitude reference beside it, and 'ALT' is armed in white. | std | sourced | high |
| AFC-103 | 02177-03b#s7-4-selected-altitude-capture-mode-alts | The green 'ALTS' flashes for up to 10 seconds after the automatic change. | std | sourced | high |
| AFC-104 | 02177-03b#s7-4-altitude-hold-mode-alt | ALT keeps the altitude that the aircraft has, rounded to 10 feet. | std | sourced | high |
| AFC-105 | 02177-03b#s7-4-altitude-hold-mode-alt | The status box has an altitude reference of its own; it need not be the selected altitude above the altimeter. | std | sourced | high |
| AFC-106 | 02177-03b#s7-4-vertical-modes | ALT is armed by itself during ALTS and during ALTV. | std | sourced | high |
| AFC-107 | 02177-03b#s7-4-changing-the-altitude-reference | In ALT, hand-flying with CWS and releasing it makes the present altitude the new altitude reference. | std | sourced | high |
| AFC-108 | 02177-03b#s7-4-vertical-speed-mode-vs | The reference of VS is the present vertical speed, rounded to 100 fpm. | std | sourced | high |
| AFC-109 | 02177-03b#s7-4-vertical-speed-mode-vs | The vertical speed reference stands over the vertical speed indicator too, and it has a bug on the scale. | std | sourced | high |
| AFC-110 | 02177-03b#s7-4-changing-the-vertical-speed-reference | NOSE UP, NOSE DN and CWS change the vertical speed reference. | std | sourced | high |
| AFC-111 | 02177-03b#s7-4-changing-the-vertical-speed-reference | A press of CWS in VS during which the aircraft reaches the selected altitude leaves the altitude reference alone; for CWS to change it, it must be released and pressed once more. | std | sourced | high |
| AFC-112 | 02177-03b#fig-7-8 | Figure 7-8: a climbing vertical speed reference in the status box has an up arrow before the figure ('VS', arrow, '500 FPM'), a descending one a down arrow. | std | sourced | high |
| AFC-113 | 02177-03b#s7-4-flight-level-change-mode-flc | FLC takes the present airspeed as its reference and holds it all the way to the selected altitude, up or down. | std | sourced | high |
| AFC-114 | 02177-03b#s7-4-flight-level-change-mode-flc | FLC on the ground takes the present airspeed as its reference, not below 70 kt; the guide says nothing about the ground. | std | assumed | high |
| AFC-115 | 02177-03b#s7-4-flight-level-change-mode-flc | The airspeed reference stands right over the airspeed indicator too, and it has a bug on the tape. | std | sourced | high |
| AFC-116 | 02177-03b#s7-4-flight-level-change-mode-flc | FLC stays at the present altitude until power or the airspeed reference is changed, and it never flies away from the selected altitude, neither up nor down. | std | sourced | high |
| AFC-117 | 02177-03b#s7-4-changing-the-airspeed-reference | NOSE UP, NOSE DN and CWS change the airspeed reference. | std | sourced | high |
| AFC-118 | 02177-03b#s7-4-changing-the-airspeed-reference | NOSE UP lowers and NOSE DN raises the airspeed reference by 1 kt (our reading: the keys name the pitch). | std | derived | high |
| AFC-119 | 02177-03b#s7-4-changing-the-airspeed-reference | A press of CWS in FLC during which the aircraft reaches the selected altitude leaves the airspeed reference alone; for CWS to change it, it must be released and pressed once more. | std | sourced | high |
| AFC-120 | 02177-03b#tab-7-3 | Table 7-3: roll hold 'ROL', default mode, at most 22°. | std | sourced | high |
| AFC-121 | 02177-03b#tab-7-3 | Table 7-3: heading select 'HDG', key HDG, at most 22°. | std | sourced | high |
| AFC-122 | 02177-03b#tab-7-3 | Table 7-3: navigation GPS 'GPS', key NAV, at most 22° to capture and 10° to track. | std | sourced | high |
| AFC-123 | 02177-03b#tab-7-3 | Table 7-3: navigation VOR 'VOR', key NAV, at most 22° to capture and 10° to track. | std | sourced | high |
| AFC-124 | 02177-03b#tab-7-3 | Table 7-3: navigation localizer without glideslope 'LOC', key NAV, at most 22° to capture and 10° to track. | std | sourced | high |
| AFC-125 | 02177-03b#s7-4-lateral-modes | CWS changes no lateral reference of HDG, navigation, BC or approach modes; on release the autopilot flies back to the selected heading or course. | std | sourced | high |
| AFC-126 | 02177-03b#s7-4-roll-hold-mode-rol | When ROL begins by a reversion, the wings are rolled level whatever the bank. | std | sourced | high |
| AFC-127 | 02177-03b#tab-7-4 | Table 7-4: ROL begun at less than 6° of bank rolls the wings level. | std | sourced | high |
| AFC-128 | 02177-03b#tab-7-4 | Table 7-4: ROL begun at 6 to 22° keeps the present bank. | std | sourced | high |
| AFC-129 | 02177-03b#tab-7-4 | Table 7-4: ROL begun beyond 22° limits the bank to 22°. | std | sourced | high |
| AFC-130 | 02177-03b#s7-4-changing-the-roll-reference | The roll reference is changed only by CWS: press, bank, release. No key changes it. | std | sourced | high |
| AFC-131 | 02177-03b#s7-4-heading-select-mode-hdg | HDG flies the selected heading, which the HSI shows by a cyan bug and in a box at its upper left. | std | sourced | high |
| AFC-132 | 02177-03b#s7-4-changing-the-selected-heading | Pressing the HDG knob sets the selected heading to the present heading. | std | sourced | high |
| AFC-133 | 02177-03b#s7-4-changing-the-selected-heading | Turns follow the direction the bug was turned, also beyond 180° (a 270° turn to the right stays to the right). | std | sourced | high |
| AFC-134 | 02177-03b#s7-4-changing-the-selected-heading | A change of the selected heading of more than 330° at a time reverses the turn. | std | sourced | high |
| AFC-135 | 02177-03b#s7-4-navigation-mode | A GPS leg is intercepted at about 45° to the track between its two waypoints; the director does not fly to the starting waypoint of the leg. | std | sourced | high |
| AFC-136 | 02177-03b#s7-4-navigation-mode | With GPS as source the director follows GPS roll steering; with VOR or LOC it steers by the selected course and the deviation. | std | sourced | high |
| AFC-137 | 02177-03b#s7-4-navigation-mode | The armed lateral mode is written in white, left of the active one. | std | sourced | high |
| AFC-138 | 02177-03b#s7-4-navigation-mode | NAV may also fly non-precision GPS and LOC approaches that need no vertical guidance. | std | sourced | high |
| AFC-139 | 02177-03b#s7-4-changing-the-selected-course, 02177-03b#s7-4-approach-modes-changing-the-selected-course, 02177-03b#s7-4-backcourse-mode-bc-changing-the-selected-course | With a VOR or a localizer as source, or with GPS in OBS mode, the CRS knob sets the selected course. | std | sourced | high |
| AFC-140 | 02177-03b#tab-7-5 | Table 7-5: vertical path tracking 'VPTH', key VNV, captures and tracks the descent legs of an active vertical profile. | std | sourced | high |
| AFC-141 | 02177-03b#tab-7-5 | Table 7-5: VNV target altitude capture 'ALTV', no key; armed by itself under VPTH if the capture is to be at the VNV target altitude and not at the selected altitude. | std | sourced | high |
| AFC-142 | 02177-03b#tab-7-5 | Table 7-5: VOR approach 'VAPP', key APR, 22° capture, 10° track. | std | sourced | high |
| AFC-143 | 02177-03b#tab-7-5 | Table 7-5: GPS approach 'GPS', key APR, 22° capture, 10° track. | std | sourced | high |
| AFC-144 | 02177-03b#tab-7-5 | Table 7-5: glidepath 'GP', key APR, follows the glidepath of the approach, whether from SBAS or from baro-VNAV. | std | sourced | high |
| AFC-145 | 02177-03b#tab-7-5 | Table 7-5: LOC approach 'LOC', key APR, 22° capture, 10° track. | std | sourced | high |
| AFC-146 | 02177-03b#tab-7-5 | Table 7-5: glideslope 'GS', key APR, tracks the ILS glideslope. | std | sourced | high |
| AFC-147 | 02177-03b#tab-7-5 | Table 7-5: backcourse 'BC', key BC, 22° capture, 10° track. | std | sourced | high |
| AFC-148 | 02177-03b#tab-7-5 | Table 7-5: go around 'GA' in both axes, GA button, constant pitch angle of 7° and wings level, in the air. | std | sourced | high |
| AFC-149 | 02177-03b#tab-7-5 | Table 7-5: level 'LVL' in both axes, no key; straight and level flight; becomes active only through stability protection. | std | sourced | high |
| AFC-150 | 02177-03b#s7-4-vertical-navigation-modes | VNV is disabled while parallel track or dead reckoning is active. | std | sourced | high |
| AFC-151 | 02177-03b#s7-4-vertical-navigation-modes | No vertical constraint comes before the selected altitude. | std | sourced | high |
| AFC-152 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control needs GPS as the selected navigation source. | std | sourced | high |
| AFC-153 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control needs an active VNV flight plan in which one waypoint or more has an altitude constraint, or an active vertical direct-to. | std | sourced | high |
| AFC-154 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control needs VNV enabled (VNV ENBL softkey on the multi-function display). | std | sourced | high |
| AFC-155 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control needs a valid cross-track error within certain limits (not printed here; 10 NM taken from 02327-03h#navigation-advisories). | std | sourced | high |
| AFC-156 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control needs a valid desired/actual track and a track angle error within certain limits (not printed here; 75° taken from 02537-02a#s7-4-vertical-navigation-modes-v). | std | sourced | high |
| AFC-157 | 02177-03b#s7-4-vertical-navigation-modes | VNV flight control does not work while the active waypoint has a VNV target altitude more than 250 ft above the aircraft. | std | sourced | high |
| AFC-158 | 02177-03b#s7-4-vertical-navigation-modes | The director takes VNV as an armed mode at any time; while the aircraft climbs, however, it captures no target altitude. | std | sourced | high |
| AFC-159 | 02177-03b#s7-4-vertical-navigation-modes | On reaching the last waypoint of the VNV plan the director goes to ALT and cancels every armed VNV mode. | std | sourced | high |
| AFC-160 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | 'VPTH' is annunciated in white besides the modes already armed; while GP or GS is armed too, '/V' is written behind it ('GP/V', 'GS/V'). | std | sourced | high |
| AFC-161 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | With VPTH armed an altitude capture is armed too, for the higher of the next VNV target ('ALTV') and the selected altitude ('ALTS'). | std | sourced | high |
| AFC-162 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | VPTH is captured only if, before the path is met, the selected altitude is set 75 feet or more below the aircraft. | std | sourced | high |
| AFC-163 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth, 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | One minute before the top of descent 'TOD within 1 minute' appears in the navigation status box, the voice says "Vertical track", and the VNV target altitude, deviation and required vertical speed appear in magenta. | std | sourced | high |
| AFC-164 | 02177-03b#fig-7-15 | Figure 7-15: 'TOD within 1 minute' stands in black letters on a white box at x 549 to 758 of the display, in the navigation status row (y 0 to 28). | std | sourced | high |
| AFC-165 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | If the barometric setting is changed during VPTH, the descent rate changes by at most 500 fpm to rejoin the path, and no climb is commanded. | std | sourced | high |
| AFC-166 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | On an approach with vertical guidance the enroute baro-VNAV solution stays until the FAF is the active leg. | std | sourced | high |
| AFC-167 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Once the FAF is the active leg, VNAV stays only if VPTH is flying a coupled descent; otherwise the enroute solution is removed and the approach's path is shown. | std | sourced | high |
| AFC-168 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Before the FAF leg the enroute solution stays even if the top of descent lies on the leg from FAF-1 to the FAF. | std | sourced | high |
| AFC-169 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | After another vertical mode interrupted VPTH, the profile is captured again only when at least 10 seconds have passed and the deviation has exceeded 250 feet and is now less than 200 feet. | std | sourced | high |
| AFC-170 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Two presses of the VNV key arm VPTH again, to capture the path at once. | std | sourced | high |
| AFC-171 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Armed ALTV and armed ALTS exclude each other; while ALTV is armed ALTS is armed too but not annunciated. | std | sourced | high |
| AFC-172 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | In ALTV the VNV target altitude is the reference beside the mode, and it still stands over the vertical speed indicator; the bug for the required vertical speed is removed. | std | sourced | high |
| AFC-173 | 02177-03b#fig-7-18 | Figure 7-18: 'ALTV' flashing with 'ALT' and 'VPTH' white, then 'ALT' flashing with 'VPTH' white. | std | sourced | high |
| AFC-174 | 02177-03b#s7-4-approach-modes | The NAV, APR and BC modes need a valid VOR or LOC signal or an active GPS course in the selected receiver; otherwise the key does nothing. | std | sourced | high |
| AFC-175 | 02177-03b#s7-4-vor-approach-mode-vapp | VAPP tracks the VOR with greater sensitivity than VOR navigation mode (no figure printed). | std | sourced | high |
| AFC-176 | 02177-03b#s7-4-selecting-gps-approach-mode-without-a-glidepath, 02177-03b#s7-4-selecting-glidepath-mode | A GPS approach mode needs a GPS approach in the active flight plan with an active waypoint of the plan (not a direct-to outside the plan) and GPS as source. | std | sourced | high |
| AFC-177 | 02177-03b#s7-4-selecting-gps-approach-mode-without-a-glidepath | Flying a GPS approach without its glidepath: press the NAV key. | std | sourced | high |
| AFC-178 | 02177-03b#s7-4-approach-modes, 02177-03b#s7-4-selecting-glidepath-mode | Arming the GPS approach mode with the APR key arms the glidepath too: 'GP' in white. | std | sourced | high |
| AFC-179 | 02177-03b#s7-4-selecting-glidepath-mode | The autopilot does not level the aircraft at the MDA or DH, even when it is set as selected altitude. | std | sourced | high |
| AFC-180 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: the loaded approach is one by GPS that guides vertically (LPV, LNAV/VNAV, LP+V, LNAV+V). | std | sourced | high |
| AFC-181 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: the lateral course has been captured. | std | sourced | high |
| AFC-182 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: the FAF is the active waypoint or already passed. | std | sourced | high |
| AFC-183 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: the vertical deviation is valid. | std | sourced | high |
| AFC-184 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: the deviation on the CDI is smaller than full scale. | std | sourced | high |
| AFC-185 | 02177-03b#s7-4-selecting-glidepath-mode | Glidepath capture condition: waypoint sequencing is not suspended (no 'SUSP' on the HSI). | std | sourced | high |
| AFC-186 | 02177-03b#s7-4-localizer-approach-mode | Arming the LOC approach mode with the APR key arms the glideslope too: 'GS' in white. | std | sourced | high |
| AFC-187 | 02177-03b#s7-4-localizer-approach-mode | A localizer is not captured while the heading differs from the localizer course by more than 105°. | std | sourced | high |
| AFC-188 | 02177-03b#s7-4-glideslope-mode-gs | Armed 'GS' implies LOC approach armed or active as lateral mode. | std | sourced | high |
| AFC-189 | 02177-03b#s7-4-selecting-glideslope-mode | The localizer and the glideslope can be captured once LOC is the navigation source. | std | sourced | high |
| AFC-190 | 02177-03b#s7-4-backcourse-mode-bc | BC: the selected course is set to the localizer's front course. | std | sourced | high |
| AFC-191 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | A DME arc of the active plan is intercepted and flown only in GPS navigation mode, with GPS as source and the arc as active leg. | std | sourced | high |
| AFC-192 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | With LOC or VAPP armed before the initial approach fix, the approach mode does not become active until the arc is completed. | std | sourced | high |
| AFC-193 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | After HDG or ROL was selected on an arc, the arc is not flown again until its leg is activated and GPS navigation is armed. | std | sourced | high |
| AFC-194 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | The arc is not flown before the initial approach fix that begins it. | std | sourced | high |
| AFC-195 | 02177-03b#s7-4-go-around-ga-mode | GA arms ALTS by itself. | std | sourced | high |
| AFC-196 | 02177-03b#s7-4-level-mode | LVL commands 0° of roll and 0 fpm. | std | sourced | high |
| AFC-197 | 02177-03b#s7-4-level-mode | LVL begins when the aircraft was outside the normal flight envelope for over 50% of the last 20 seconds; the autopilot engages, a voice tells it, and both axes show 'LVL'. | std | sourced | high |
| AFC-198 | 02177-03b#s7-5-engagement | The autopilot is engaged: green 'AP' in the centre of the status box. | std | sourced | high |
| AFC-199 | 02177-03b#s7-5-disengagement | Manual disengagement: 'AP' in amber letters, without a plate, flashes for five seconds. | std | sourced | high |
| AFC-200 | 02177-03b#s7-5-disengagement | Manual disengagement: the disconnect tone sounds for three seconds. | std | sourced | high |
| AFC-201 | 02177-03b#s7-5-disengagement | The tone after a manual disengagement is cancelled by the MET ARM switch or the AP DISC button. | std | sourced | high |
| AFC-202 | 02177-03b#s7-5-disengagement | The AP DISC button also ends the amber flash; the MET ARM switch does not. | std | sourced | high |
| AFC-203 | 02177-03b#s7-5-disengagement | Automatic disengagement: 'AP' flashes red and white and the disconnect tone sounds until the AP DISC or the MET ARM switch is pushed. | std | sourced | high |
| AFC-204 | 02177-03b#s7-5-disengagement | The autopilot disengages by itself when a system fails, when data of a sensor is invalid, and when the default director modes cannot be computed (the director goes off as well). | std | sourced | high |
| AFC-205 | 02177-03b#s7-5-control-wheel-steering | While CWS is held, 'CWS' in white takes the place of 'AP' (box x 151 to 195). | std | sourced | high |
| AFC-206 | 02177-03b#s7-6-afcs-status-alerts | Status alerts stand on the flight display above the airspeed and attitude indicators; one at a time, the most critical wins. | std | sourced | high |
| AFC-207 | 02177-03b#s7-6-afcs-status-alerts | Priority of the status alerts, lowest to highest: aileron right, aileron left, elevator down, elevator up, ROLL, PTRM, PTCH, AFCS, PFT. | std | sourced | high |
| AFC-208 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'AIL→': aileron mistrim right, the roll servo gives a sustained force that way; black letters on amber. | std | sourced | high |
| AFC-209 | 02177-03b#s7-6-afcs-status-alerts | Status alert '←AIL': aileron mistrim left; black letters on amber. | std | sourced | high |
| AFC-210 | 02177-03b#s7-6-afcs-status-alerts | Status alert '↓ELE': elevator mistrim down, the pitch servo gives a sustained force that way (may tell of a failed trim servo); black letters on amber. | std | sourced | high |
| AFC-211 | 02177-03b#s7-6-afcs-status-alerts | Status alert '↑ELE': elevator mistrim up; black letters on amber. | std | sourced | high |
| AFC-212 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'ROLL': roll axis control failure, autopilot inoperative; white letters on red. | std | sourced | high |
| AFC-213 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'PTRM': pitch trim failure or stuck MET switch; white letters on red. | std | sourced | high |
| AFC-214 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'PTCH': pitch axis control failure, autopilot inoperative; white letters on red. | std | sourced | high |
| AFC-215 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'AFCS': system failure, autopilot and MET unavailable, the director may still be available; white letters on red. | std | sourced | high |
| AFC-216 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'PFT' white: the preflight test runs; a tone sounds when it is completed. | std | sourced | high |
| AFC-217 | 02177-03b#s7-6-afcs-status-alerts | Status alert 'PFT' red: the preflight test failed; a tone sounds at the failure. | std | sourced | high |
| AFC-218 | 02177-03b#s7-6-overspeed-protection | Overspeed protection limits the pitch command in PIT, VS, FLC, VPTH and the altitude captures when the reference cannot be held without exceeding Vne. | std | sourced | high |
| AFC-219 | 02177-03b#s7-6-overspeed-protection | Overspeed protection does not work in ALT, GS and GP. | std | sourced | high |
| AFC-220 | 02177-03b#s7-6-overspeed-protection | While overspeed protection works, the airspeed reference stands in a box above the airspeed indicator with a flashing amber 'MAXSPD'; it goes when the overspeed ends. | std | sourced | high |
| AFC-221 | 02177-03b#fig-7-30 | Figure 7-30: 'MAXSPD' in black on an amber box of 87 x 30 px, as wide as the airspeed tape and on top of it; the airspeed readout is red. | std | sourced | high |
| AFC-222 | 02177-03b#s7-6-underspeed-protection | Underspeed protection works while the autopilot is on, in aircraft with stability protection. | std | sourced | high |
| AFC-223 | 02177-03b#s7-6-underspeed-protection | At the alert speed an amber 'MINSPD' appears above the airspeed indicator, drawn like 'MAXSPD'. | std | sourced | high |
| AFC-224 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | The altitude-critical modes are ALT, GS, GP, GA and FLC. | std | sourced | high |
| AFC-225 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | Altitude-critical: a voice says "AIRSPEED" 5 to 10 seconds before the stall warning would be reached. | std | sourced | high |
| AFC-226 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | Altitude-critical, protection active: the lateral and the vertical modes change from active to armed (green to white), the aircraft pitches down and the wings level. | std | sourced | high |
| AFC-227 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | Altitude-critical, protection active: the voice repeats "AIRSPEED" every five seconds. | std | sourced | high |
| AFC-228 | 02177-03b#fig-7-32 | Protection active: beside the vertical speed indicator, on its right, comes a red annunciation of underspeed protection ('USP ACTIVE' in figure 7-32 and the crew alert table, "UNDERSPEED PROTECT ACTIVE" in the text). | std | sourced | high |
| AFC-229 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | Altitude-critical: the nose is held down until the airspeed equals the speed at which the stall warning turns off plus two knots; above it the aircraft pitches up to recapture the vertical reference and the modes go from armed to active. | std | sourced | high |
| AFC-230 | 02177-03b#tab-7-7 | Table 7-7 (altitude-critical, all flap settings): 'MINSPD' appears at 60 kias, protection acts at 60 kias. | std | sourced | high |
| AFC-232 | 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | The other modes, not altitude-critical, are VS, VNAV (VPTH), PIT and LVL. | std | sourced | high |
| AFC-233 | 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | Not altitude-critical: one single voice "AIRSPEED" when the airspeed trend vector reaches the alert speed. | std | sourced | high |
| AFC-234 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc, 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | Not altitude-critical, protection active: only the vertical mode changes from active to armed (but see AFC-237 for this aircraft); the aircraft pitches down to hold the minimum speed, and back up when the speed is above it. | std | sourced | high |
| AFC-235 | 02177-03b#tab-7-8 | Table 7-8 (not altitude-critical, all flap settings): 'MINSPD' at 60 kias, protection at 60 kias. | std | sourced | high |
| AFC-237 | 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | This aircraft uses the minimum speed method in all modes: with a valid airspeed below the table's value the lateral and vertical modes go from active to armed, the aircraft pitches down and the wings level. | std | sourced | high |
| AFC-238 | 02177-03b#s7-7-reversionary-mode | If the flight display fails, the multi-function display goes to reversionary mode, the autopilot disconnects and the tone sounds until the AP DISC button is pressed. | std | sourced | high |
| AFC-239 | 02177-03b#s7-7-reversionary-mode | If the multi-function display fails, the flight display goes to reversionary mode, the autopilot keeps working in its modes, and the keys on the flight display's bezel select modes. | std | sourced | high |
| AFC-240 | 02177-03b#s7-1-afcs-preflight-test-pft, 02177-03b#s7-6-afcs-status-alerts | Transition (status): in power off, on power on, if servos powered → PFT (white), then OFF with a tone when it passes | std | sourced | high |
| AFC-241 | 02177-03b#s7-1-afcs-preflight-test-pft, 02177-03b#s7-6-afcs-status-alerts | Transition (status): in PFT, on a failed test, or AP DISC pressed during it → PFT failed (red, tone); the autopilot cannot engage until the servos' power is cycled | std | sourced | high |
| AFC-242 | 02177-03b#s7-1-basic-autopilot-operation | Transition (status): in OFF, on AP key, if attitude and air data valid, servos ready, no PFT → AP engaged; director on in ROL and PIT | std | sourced | high |
| AFC-243 | 02177-03b#s7-1-basic-autopilot-operation | Transition (status): in FD only, on AP key, if the same → AP engaged; modes unchanged | std | sourced | high |
| AFC-244 | 02177-03b#s7-1-afcs-preflight-test-pft, 02177-03b#s7-6-afcs-status-alerts | Transition (status): in OFF or FD only, on AP key, if PFT runs or failed, status alert AFCS, ROLL or PTCH stands, or AP DISC is held → refused, nothing changes (our reading; the guide does not print it) | std | derived | high |
| AFC-245 | 02177-03b#s7-2 | Transition (status): in OFF, on FD key, if attitude valid → FD only, in ROL and PIT | std | sourced | high |
| AFC-246 | 02177-03b#s7-2-afcs-controller | Transition (status): in FD only, on FD key → OFF; the command bars and all modes, armed ones too, go | std | sourced | high |
| AFC-247 | 02177-03b#s7-2-afcs-controller, 02177-03b#s7-3-activating-the-flight-director | Transition (status): in AP engaged, on FD key → refused, nothing changes | std | sourced | high |
| AFC-248 | 02177-03b#s7-1-basic-autopilot-operation, 02177-03b#s7-5-disengagement | Transition (status): in AP engaged, on AP key, AP DISC or MET ARM pressed → FD only with the modes unchanged; manual disconnect alert (amber 'AP' 5 s, tone 3 s) | std | sourced | high |
| AFC-249 | 02177-03b#s7-5-disengagement | Transition (status): in manual disconnect alert, on AP DISC → tone and amber flash end | std | sourced | high |
| AFC-250 | 02177-03b#s7-5-disengagement | Transition (status): in manual disconnect alert, on MET ARM → the tone ends, the amber flash runs on to 5 s | std | sourced | high |
| AFC-251 | 02177-03b#s7-5-disengagement | Transition (status): in AP engaged, on servo or system failure, or sensor data invalid, if the default modes can still be computed → FD only; automatic disconnect alert (red/white 'AP', tone) until acknowledged | std | sourced | high |
| AFC-252 | 02177-03b#s7-5-disengagement, 02177-03b#s7-3-command-bars | Transition (status): in AP engaged or FD only, on attitude lost → OFF; the command bars go; with the autopilot engaged the automatic disconnect alert as well | std | sourced | high |
| AFC-253 | 02177-03b#s7-5-disengagement | Transition (status): in automatic disconnect alert, on AP DISC or MET ARM → alert and tone end | std | sourced | high |
| AFC-254 | 02177-03b#s7-5-disengagement | Transition (status): in automatic disconnect alert, on AP key, if the autopilot can engage → AP engaged, the alert ends (our reading; the guide does not print it) | std | derived | high |
| AFC-255 | 02177-03b#s7-5-control-wheel-steering, 02177-03b#s7-2-additional-afcs-controls | Transition (status): in AP engaged, on CWS pressed → servos let go, 'CWS' in white, command bars follow the aircraft | std | sourced | high |
| AFC-256 | 02177-03b#s7-5 | Transition (status): in CWS, on CWS released → AP engaged again, references as the vertical and lateral rows say | std | sourced | high |
| AFC-257 | 02177-03b#tab-7-1 | Transition (status): in OFF, on CWS pressed → FD only in ROL and PIT, references taken at release | std | sourced | high |
| AFC-258 | 02177-03b#s7-2-additional-afcs-controls | Transition (status): in FD only, on CWS pressed and released → no servos to let go; the references follow the aircraft and are taken anew at release (our reading; the guide does not print it) | std | derived | high |
| AFC-259 | 02177-03b#s7-1-basic-autopilot-operation, 02177-03b#s7-7-mitigating-suspected-autopilot-failure-or-trim-failure | Transition (status): in any, on AP DISC held → no servo power and no trim; AP cannot engage until release | std | sourced | high |
| AFC-260 | 02177-03b#s7-7 | Transition (status): in AP engaged, on flight display fails → AP off, automatic disconnect tone until AP DISC | std | sourced | high |
| AFC-261 | 02177-03b#s7-7 | Transition (status): in AP engaged, on multi-function display fails → no change; the keys on the flight display's bezel remain | std | sourced | high |
| AFC-262 | 02177-03b#s7-2-additional-afcs-controls | Transition (status): in MET ready, on one half of the switch active alone for more than 3 s → MET disabled, status alert 'PTRM' | std | sourced | high |
| AFC-263 | 02177-03b#s7-2-additional-afcs-controls | Transition (status): in MET disabled, on both halves released → MET ready, 'PTRM' ends | std | sourced | high |
| AFC-264 | 02177-03b#s7-3-activating-the-flight-director, 02177-03b#s7-4-altitude-hold-mode-alt | Transition (vertical): in PIT, VS or FLC, on ALT key → ALT at the present altitude to the nearest 10 ft; ALTS no longer armed | std | sourced | high |
| AFC-265 | 02177-03b#s7-4-vertical-modes | Transition (vertical): in ALTS or ALTV, on ALT key → ALT at the present altitude, not at the captured one (our reading; the guide does not print it) | std | derived | high |
| AFC-266 | 02177-03b#s7-3 | Transition (vertical): in ALT, on ALT key → PIT with ALTS armed | std | sourced | high |
| AFC-267 | 02177-03b#s7-4-vertical-speed-mode-vs | Transition (vertical): in PIT, FLC or ALT, on VS key → VS at the present vertical speed to 100 fpm, ALTS armed | std | sourced | high |
| AFC-268 | 02177-03b#s7-4-vertical-speed-mode-vs | Transition (vertical): in ALTS or ALTV, on VS key → VS as above, ALTS armed anew (our reading; the guide does not print it) | std | derived | high |
| AFC-269 | 02177-03b#s7-3 | Transition (vertical): in VS, on VS key → PIT with ALTS armed | std | sourced | high |
| AFC-270 | 02177-03b#s7-4-flight-level-change-mode-flc | Transition (vertical): in PIT, VS or ALT, on FLC key → FLC at the present airspeed, ALTS armed | std | sourced | high |
| AFC-271 | 02177-03b#s7-4-flight-level-change-mode-flc | Transition (vertical): in ALTS or ALTV, on FLC key → FLC as above, ALTS armed anew (our reading; the guide does not print it) | std | derived | high |
| AFC-272 | 02177-03b#s7-3 | Transition (vertical): in FLC, on FLC key → PIT with ALTS armed | std | sourced | high |
| AFC-273 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on ALT, VS or FLC key → that mode; VPTH goes back to armed with the proper altitude capture | std | sourced | high |
| AFC-274 | 02177-03b#s7-4-glideslope-mode-gs | Transition (vertical): in GP or GS, on ALT, VS or FLC key → that mode; the path is left and not armed again; the lateral mode stays (our reading; the guide does not print it) | std | derived | high |
| AFC-275 | 02177-03b#s7-4-combination-modes | Transition (vertical): in GA, on ALT, VS or FLC key → that mode; the lateral axis goes to ROL (GA is a mode of both axes) (our reading; the guide does not print it) | std | assumed | high |
| AFC-276 | 02177-03b#s7-4-level-mode | Transition (vertical): in LVL, on ALT, VS or FLC key → that mode; the lateral axis stays in LVL until a lateral mode is chosen (our reading; the guide does not print it) | std | assumed | high |
| AFC-277 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in PIT, VS, FLC, ALT, ALTS or GA, on VNV key, if the VNV conditions of 02177-03b#s7-4-vertical-navigation-modes hold → VPTH armed, with ALTV or ALTS | std | sourced | high |
| AFC-278 | 02177-03b#s7-4-vertical-navigation-modes | Transition (vertical): in any, on VNV key, if no VNV plan or vertical direct-to, or VNV disabled → refused, nothing changes | std | sourced | high |
| AFC-279 | 02177-03b#s7-3-flight-director-modes, 02177-03b#s7-4-vertical-navigation-modes | Transition (vertical): in any with VPTH armed, on VNV key → VPTH no longer armed; ALTS as before | std | sourced | high |
| AFC-280 | 02177-03b#s7-3-flight-director-modes | Transition (vertical): in VPTH, on VNV key → PIT with ALTS armed | std | sourced | high |
| AFC-281 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in ALTV, on VNV key → the VPTH that armed itself is given up; ALTV is flown to its end (our reading; the guide does not print it) | std | derived | high |
| AFC-282 | 02177-03b#s7-4-vertical-navigation-modes | Transition (vertical): in GP or GS, on VNV key → refused: the approach's path has the axis (our reading; the guide does not print it) | std | derived | high |
| AFC-283 | 02177-03b#s7-4-combination-modes | Transition (vertical): in LVL, on VNV key, if the VNV conditions hold → VPTH armed, LVL stays (our reading; the guide does not print it) | std | derived | high |
| AFC-284 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH armed, on the path is met, if selected altitude at least 75 ft below the aircraft → VPTH active (flashes 10 s) with ALTV or ALTS armed | std | sourced | high |
| AFC-285 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH armed after ALT, VS, FLC or PIT interrupted it, on the path is met again, if at least 10 s passed, and the deviation was over 250 ft and is under 200 ft → VPTH active | std | sourced | high |
| AFC-286 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH armed after an interruption, on VNV key twice → VPTH armed for immediate capture | std | sourced | high |
| AFC-287 | 02177-03b#s7-4-vertical-modes, 02177-03b#s7-4-changing-the-pitch-reference | Transition (vertical): in PIT, on NOSE UP or NOSE DN → pitch reference ±0.5°, within -15° to +20° | std | sourced | high |
| AFC-288 | 02177-03b#s7-4-vertical-modes, 02177-03b#s7-4-vertical-speed-mode-vs | Transition (vertical): in VS, on NOSE UP or NOSE DN → vertical speed reference ±100 fpm, within -2,000 to +1,500 fpm | std | sourced | high |
| AFC-289 | 02177-03b#s7-4-vertical-modes, 02177-03b#s7-4-changing-the-airspeed-reference | Transition (vertical): in FLC, on NOSE UP or NOSE DN → airspeed reference -1 or +1 kt, within 70 to 150 kt | std | sourced | high |
| AFC-290 | 02177-03b#s7-4-go-around-ga-mode | Transition (vertical): in GA, on NOSE UP or NOSE DN → PIT and ROL | std | sourced | high |
| AFC-291 | 02177-03b#s7-2 | Transition (vertical): in ALT, ALTS, ALTV, VPTH, GP, GS or LVL, on NOSE UP or NOSE DN → no effect (our reading; the guide does not print it) | std | derived | high |
| AFC-292 | 02177-03b#s7-4-changing-the-pitch-reference | Transition (vertical): in PIT, on CWS released → PIT at the present pitch | std | sourced | high |
| AFC-293 | 02177-03b#s7-4-changing-the-altitude-reference | Transition (vertical): in ALT, on CWS released → ALT at the present altitude | std | sourced | high |
| AFC-294 | 02177-03b#s7-4-changing-the-vertical-speed-reference | Transition (vertical): in VS, on CWS released → VS at the present vertical speed | std | sourced | high |
| AFC-295 | 02177-03b#s7-4-changing-the-airspeed-reference | Transition (vertical): in FLC, on CWS released → FLC at the present airspeed | std | sourced | high |
| AFC-296 | 02177-03b#s7-4-selected-altitude-capture-mode-alts, 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in ALTS or ALTV, on CWS pressed and released → the mode is not cancelled, its altitude stays | std | sourced | high |
| AFC-297 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth, 02177-03b#s7-4-gps-approach-mode, 02177-03b#s7-4-selecting-glideslope-mode | Transition (vertical): in VPTH, GP or GS, on CWS pressed and released → the mode is not cancelled; the autopilot flies back to the path | std | sourced | high |
| AFC-298 | 02177-03b#s7-4-go-around-ga-mode | Transition (vertical): in GA, on CWS pressed → PIT and ROL | std | sourced | high |
| AFC-299 | 02177-03b#s7-4-level-mode | Transition (vertical): in LVL, on CWS pressed and released → LVL stays, for this button selects no other mode (our reading; the guide does not print it) | std | derived | high |
| AFC-300 | 02177-03b#s7-4-changing-the-vertical-speed-reference, 02177-03b#s7-4-changing-the-airspeed-reference | Transition (vertical): in VS or FLC with CWS held, on the selected altitude is reached → the reference is not changed at release; CWS must be pressed again for that | std | sourced | high |
| AFC-301 | 02177-03b#s7-2-additional-afcs-controls, 02177-03b#s7-4-go-around-ga-mode | Transition (combined): in any, in the air, on GA button → GA in both axes (7° up, wings level), director on, ALTS armed, everything else disarmed; the missed approach becomes active (GPS, or VOR/LOC with a valid frequency) | std | sourced | high |
| AFC-302 | 02177-03b#tab-7-1 | Transition (combined): in any, on the ground, on GA button → refused, nothing changes (table 7-1: "in air") (our reading; the guide does not print it) | std | assumed | high |
| AFC-303 | 02177-03b#s7-4-selected-altitude-capture-mode-alts, 02177-03b#s7-4-vertical-modes | Transition (vertical): in PIT, VS, FLC or GA, and in VPTH while the new selected altitude is below the aircraft, on ALT knob → the mode stays, ALTS is armed for the new selected altitude, but in VPTH ALTV where the next VNV target altitude is higher | std | sourced | high |
| AFC-304 | 02177-03b#s7-4-vertical-modes | Transition (vertical): in ALTS, on ALT knob → PIT with ALTS armed for the new selected altitude | std | sourced | high |
| AFC-305 | 02177-03b#s7-4-changing-the-selected-altitude | Transition (vertical): in ALT, on ALT knob → only the selected altitude changes | std | sourced | high |
| AFC-306 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in ALTV, GP, GS or LVL, on ALT knob → only the selected altitude changes (our reading; the guide does not print it) | std | derived | high |
| AFC-307 | 02177-03b#s7-4-selected-altitude-capture-mode-alts | Transition (vertical): in PIT, VS, FLC, GA or VPTH with ALTS armed, on the selected altitude comes near → ALTS active (flashes up to 10 s), ALT armed | std | sourced | high |
| AFC-308 | 02177-03b#s7-4-selected-altitude-capture-mode-alts, 02177-03b#s7-4-altitude-hold-mode-alt | Transition (vertical): in ALTS, on 50 ft from the selected altitude → ALT active (flashes 10 s) at the selected altitude | std | sourced | high |
| AFC-309 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in VPTH with ALTV armed, on the VNV target altitude comes near → ALTV active (flashes up to 10 s), ALT armed | std | sourced | high |
| AFC-310 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in ALTV, on 50 ft from the VNV target altitude, if another constraint follows → ALT active (flashes 10 s) at that altitude, VPTH armed by itself | std | sourced | high |
| AFC-311 | 02177-03b#s7-4-vertical-navigation-modes | Transition (vertical): in ALTV or VPTH, on the last waypoint of the VNV plan is reached → ALT; armed VNV modes are cancelled | std | sourced | high |
| AFC-312 | 02177-03b#s7-4-vnv-target-altitude-capture-mode-altv | Transition (vertical): in ALTV, on the VNV target altitude is changed → PIT; VPTH and the proper altitude capture armed | std | sourced | high |
| AFC-313 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on barometric setting changed, if the deviation stays valid and within the reversion limits → VPTH stays; the descent rate changes by up to 500 fpm, no climb | std | sourced | high |
| AFC-314 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on deviation over 200 ft during an overspeed → PIT; VPTH and altitude capture armed | std | sourced | high |
| AFC-315 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on a jump of the deviation of more than 200 ft that leaves it over 200 ft → PIT; VPTH and altitude capture armed | std | sourced | high |
| AFC-316 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on the deviation becomes invalid → PIT (amber VPTH flash); VPTH and altitude capture armed unless VNV is disabled | std | sourced | high |
| AFC-317 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on a display goes to reversionary mode, if no vertical direct-to is active → PIT; VPTH and altitude capture armed | std | sourced | high |
| AFC-318 | 02177-03b#s7-4-vertical-path-tracking-mode-vpth | Transition (vertical): in VPTH, on VNV is disabled → PIT with ALTS armed; VPTH not armed | std | sourced | high |
| AFC-319 | 02177-03b#s7-4-selecting-glidepath-mode | Transition (vertical): in GP armed, on the glidepath is reached, if the six conditions of 02177-03b#s7-4-selecting-glidepath-mode → GP active (flashes 10 s); no altitude capture is armed under it (table 7-2) and VPTH is given up (our reading) | std | derived | high |
| AFC-320 | 02177-03b#s7-4-glideslope-mode-gs | Transition (vertical): in GS armed, on the glideslope is reached, if LOC active, signal valid → GS active (flashes 10 s); no altitude capture is armed under it (table 7-2) and VPTH is given up (our reading) | std | derived | high |
| AFC-321 | 02177-03b#s7-3-flight-director-modes | Transition (vertical): in GP or GS, on the path or its signal is lost → PIT with amber GP or GS for 10 s, ALTS armed; the lateral mode stays while it is valid | std | sourced | high |
| AFC-322 | 02177-03b#s7-3 | Transition (vertical): in ALT, ALTS, ALTV, VS, FLC, VPTH, GP, GS or LVL, on air data lost, if attitude valid → PIT at the present pitch, amber flash of the lost mode; the autopilot disconnects by itself (invalid sensor data) | std | sourced | high |
| AFC-323 | 02177-03b#s7-3 | Transition (vertical): in PIT or GA, on air data lost, if attitude valid → the mode stays, ALTS is no longer armed; the autopilot disconnects by itself (our reading; the guide does not print it) | std | derived | high |
| AFC-324 | 02177-03b#s7-4-lateral-modes | Transition (lateral): in ROL, GPS, VOR, LOC, VAPP or BC, on HDG key → HDG | std | sourced | high |
| AFC-325 | 02177-03b#s7-4-lateral-modes | Transition (lateral): in GPS or LOC with GP or GS active or armed, on HDG key → an active path gives PIT, an armed one is disarmed (our reading; the guide does not print it) | std | assumed | high |
| AFC-326 | 02177-03b#s7-4-heading-select-mode-hdg | Transition (lateral): in any, a lateral mode armed, on HDG key → the armed mode stays armed (our reading; the guide does not print it) | std | derived | high |
| AFC-327 | 02177-03b#s7-3 | Transition (lateral): in HDG, on HDG key → ROL at the present bank | std | sourced | high |
| AFC-328 | 02177-03b#s7-4-lateral-modes, 02177-03b#s7-4-combination-modes | Transition (lateral): in GA, on HDG key → HDG; the vertical axis goes to PIT at the present pitch (GA is a mode of both axes) (our reading; the guide does not print it) | std | assumed | high |
| AFC-329 | 02177-03b#s7-4-level-mode | Transition (lateral): in LVL, on HDG, NAV, APR or BC key → that mode active or armed; the vertical axis stays in LVL until a vertical mode is chosen (our reading; the guide does not print it) | std | assumed | high |
| AFC-330 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in ROL or HDG, on NAV key, if source valid, deviation more than one dot → the mode of the source (GPS, VOR, LOC) armed in white | std | sourced | high |
| AFC-331 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in ROL or HDG, on NAV key, if source valid, deviation less than one dot → the mode of the source active at once | std | sourced | high |
| AFC-332 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-approach-modes | Transition (lateral): in any, on NAV, APR or BC key, if no valid signal or course → refused, nothing changes | std | sourced | high |
| AFC-333 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in a mode armed by the NAV, APR or BC key, on less than one dot of deviation, if LOC: heading within 105° of the course → active (flashes 10 s) | std | sourced | high |
| AFC-334 | 02177-03b#s7-3 | Transition (lateral): in a mode armed by a key, on the same key → no longer armed | std | sourced | high |
| AFC-335 | 02177-03b#s7-3-flight-director-modes | Transition (lateral): in GPS, VOR or LOC, on NAV key, if chosen by the NAV key → ROL at the present bank | std | sourced | high |
| AFC-336 | 02177-03b#s7-4-combination-modes | Transition (lateral): in GPS or LOC with GP or GS armed or active, on NAV key → the course stays, the path is given up (an active one gives PIT) (our reading; the guide does not print it) | std | derived | high |
| AFC-337 | 02177-03b#s7-4-vor-approach-mode-vapp | Transition (lateral): in VAPP, on NAV key → VOR (our reading; the guide does not print it) | std | derived | high |
| AFC-338 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in BC, on NAV key, if heading within 105° of the front course → LOC armed; BC until it is captured (our reading; the guide does not print it) | std | derived | high |
| AFC-339 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in GA, on NAV, APR or BC key, if source valid → armed, or active under one dot; when it becomes active the vertical axis goes to PIT (our reading; the guide does not print it) | std | derived | high |
| AFC-340 | 02177-03b#s7-4-approach-modes | Transition (lateral): in ROL or HDG, source VOR, on APR key, if valid signal → VAPP armed (over one dot) or active | std | sourced | high |
| AFC-341 | 02177-03b#s7-4-approach-modes, 02177-03b#s7-4-selecting-glidepath-mode | Transition (lateral): in ROL, HDG or GPS, source GPS, on APR key, if a GPS approach with vertical guidance is loaded → GPS armed or active, GP armed | std | sourced | high |
| AFC-342 | 02177-03b#s7-4-selecting-loc-approach-mode, 02177-03b#s7-4-glideslope-mode-gs | Transition (lateral): in ROL, HDG or LOC, source LOC, on APR key, if valid localizer → LOC armed or active, GS armed | std | sourced | high |
| AFC-343 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-localizer-approach-mode | Transition (lateral): in GPS on an ILS or LOC approach, source still GPS, on APR key, if before the automatic source switch → LOC and GS armed, GPS stays active until the localizer is captured | std | sourced | high |
| AFC-344 | 02177-03b#s7-3 | Transition (lateral): in VAPP, or GPS or LOC with its path armed or active, on APR key → ROL (and, our reading, GP or GS disarmed, PIT for an active path) | std | derived | high |
| AFC-345 | 02177-03b#s7-4-approach-modes | Transition (lateral): in VOR, on APR key → VAPP (our reading; the guide does not print it) | std | derived | high |
| AFC-346 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in BC, on APR key, if heading within 105° of the front course → LOC and GS armed; BC until the localizer is captured (our reading; the guide does not print it) | std | derived | high |
| AFC-347 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in ROL or HDG, on BC key, if valid localizer, over one dot → BC armed | std | sourced | high |
| AFC-348 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in LOC, on BC key, if valid localizer → BC armed or active by the one-dot rule; GS is given up (our reading; the guide does not print it) | std | derived | high |
| AFC-349 | 02177-03b#s7-4-backcourse-mode-bc | Transition (lateral): in ROL or HDG, on BC key, if valid localizer, under one dot → BC active | std | sourced | high |
| AFC-350 | 02177-03b#s7-3 | Transition (lateral): in BC, on BC key → ROL at the present bank | std | sourced | high |
| AFC-351 | 02177-03b#tab-7-1 | Transition (lateral): in GPS, VOR or VAPP, on BC key, if the source is not a valid localizer → refused, nothing changes | std | sourced | high |
| AFC-352 | 02177-03b#s7-4-roll-hold-mode-rol | Transition (lateral): in ROL, on CWS released → ROL at the present bank: level under 6°, at most 22° | std | sourced | high |
| AFC-353 | 02177-03b#s7-4-lateral-modes | Transition (lateral): in HDG, GPS, VOR, LOC, VAPP or BC, on CWS pressed and released → the mode and its course or heading stay; the autopilot flies back | std | sourced | high |
| AFC-354 | 02177-03b#s7-4-changing-the-selected-heading | Transition (lateral): in HDG, on HDG knob → the aircraft turns with the bug, in the direction the bug was turned | std | sourced | high |
| AFC-355 | 02177-03b#s7-4-changing-the-selected-heading | Transition (lateral): in ROL, GPS, VOR, LOC, VAPP, BC, GA or LVL, on HDG knob → only the selected heading changes (our reading; the guide does not print it) | std | derived | high |
| AFC-356 | 02177-03b#s7-4-changing-the-selected-course, 02177-03b#s7-4-approach-modes-changing-the-selected-course, 02177-03b#s7-4-backcourse-mode-bc-changing-the-selected-course | Transition (lateral): in VOR, LOC, VAPP, BC, or GPS in OBS mode, on CRS knob → the mode stays and flies the new course | std | sourced | high |
| AFC-357 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in ROL, HDG, GA or LVL, on CRS knob → no effect on the mode (our reading; the guide does not print it) | std | derived | high |
| AFC-358 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-selecting-loc-approach-mode | Transition (lateral): in GPS, VOR, LOC, VAPP or BC, on CDI softkey (source changed by hand) → ROL, wings level (and, our reading, PIT for GP or GS; nothing stays armed, except LOC and GS armed on the GPS plan when the crew itself chooses that localizer) | std | derived | high |
| AFC-359 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in ROL, HDG, GA or LVL, on CDI softkey → the mode stays; what was armed for the old source is disarmed, except LOC and GS as in AFC-358 (our reading; the guide does not print it) | std | derived | high |
| AFC-360 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in GPS, on the source switches from GPS to LOC by itself, if a LOC or ILS approach; APR not pressed before → GPS stays active, LOC armed | std | sourced | high |
| AFC-361 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-selecting-loc-approach-mode | Transition (lateral): in GPS with LOC and GS armed, on the source switches from GPS to LOC by itself, if APR pressed before → GPS stays active, LOC and GS stay armed | std | sourced | high |
| AFC-362 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in GPS with LOC armed, on the localizer signal is captured, if under one dot, heading within 105° → LOC active | std | sourced | high |
| AFC-363 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-selecting-loc-approach-mode | Transition (lateral): in GPS, on the FAF is crossed, if the source has switched to LOC by itself, LOC not captured → ROL, wings level | std | sourced | high |
| AFC-364 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in VOR, on another VOR is tuned → ROL, wings level; VOR armed | std | sourced | high |
| AFC-365 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in VAPP, on another VOR is tuned → ROL, wings level; VAPP armed (our reading; the guide does not print it) | std | derived | high |
| AFC-366 | 02177-03b#s7-4-navigation-mode | Transition (lateral): in LOC or BC, on another localizer is tuned → ROL, wings level; nothing armed, GS gives PIT (our reading; the guide does not print it) | std | derived | high |
| AFC-367 | 02177-03b#s7-4-selecting-loc-approach-mode | Transition (lateral): in GPS, LOC or VAPP chosen by the APR key, on a vectors-to-final is activated → ROL, wings level | std | sourced | high |
| AFC-368 | 02177-03b#s7-3-flight-director-modes | Transition (lateral): in GPS, VOR, LOC, VAPP or BC, on the signal or the GPS course is lost → ROL, wings level, amber flash of the lost mode for 10 s (and, our reading, PIT for GP or GS) | std | derived | high |
| AFC-369 | 02177-03b#s7-3-flight-director-modes | Transition (lateral): in HDG, on the heading is lost, if attitude valid → ROL, wings level, amber HDG flash | std | sourced | high |
| AFC-370 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | Transition (lateral): in any, on the DME arc becomes the active leg, if GPS is the source and GPS mode is armed or active → the arc is flown in GPS | std | sourced | high |
| AFC-371 | 02177-03b#s7-4-intercepting-and-flying-a-dme-arc | Transition (lateral): in GPS on an arc with LOC or VAPP armed, on the localizer or radial is in range → GPS stays until the arc is completed | std | sourced | high |
| AFC-372 | 02177-03b#s7-6-overspeed-protection | Transition (speed): in PIT, VS, FLC, VPTH, ALTS or ALTV, on the reference cannot be held without exceeding Vne → 'MAXSPD' flashing; the pitch is raised to keep the speed; the mode stays | std | sourced | high |
| AFC-373 | 02177-03b#s7-6-overspeed-protection | Transition (speed): in ALT, GS or GP, on overspeed → no protection | std | sourced | high |
| AFC-374 | 02177-03b#s7-6-overspeed-protection | Transition (speed): in GA or LVL, on overspeed → no protection: neither is in the list of 02177-03b#s7-6-overspeed-protection (our reading; the guide does not print it) | std | assumed | high |
| AFC-375 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc, 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | Transition (speed): in AP in ALT, GS, GP, GA or FLC, on airspeed valid and below 60 kias → underspeed protection: lateral and vertical modes armed (white), pitch down, wings level, voice "AIRSPEED" every 5 s, red annunciation | std | sourced | high |
| AFC-376 | 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | Transition (speed): in AP in VS, VPTH, PIT or LVL, on airspeed valid and below 60 kias → underspeed protection: lateral and vertical modes armed (AFC-237 for this aircraft; 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl names only the vertical), pitch held for the minimum speed, wings level, one voice "AIRSPEED", red annunciation | std | sourced | high |
| AFC-377 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc, 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl | Transition (speed): in AP in ALTS or ALTV, on airspeed below 60 kias → as in AFC-375, the voice "AIRSPEED" every 5 s (our choice; the guide names neither capture, and ALTV comes from VNAV, which it counts with the other modes) | std | assumed | high |
| AFC-378 | 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc, 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl, 02177-03b#tab-7-8 | Transition (speed): in underspeed protection, on airspeed above 60 kias → the modes go from armed to active; pitch up until the vertical reference is recaptured. The guide has this for the modes that are not altitude-critical; that it holds for the others too, in place of the speed of AFC-229, is our reading | std | derived | high |
| AFC-379 | 02177-03b#s7-6-underspeed-protection | Transition (speed): in underspeed protection, on AP disconnected → protection ends (it needs the autopilot); stability protection takes over by hand (our reading; the guide does not print it) | std | derived | high |
| AFC-380 | 02177-03b#s7-4-level-mode, 02177-03b#s8-11 | Transition (combined): in OFF or FD only, stability protection pushing, on 10 s of pushing within 20 s, not for low airspeed → AP engaged, LVL in both axes, voice "Engaging Autopilot" | std | sourced | high |
| AFC-381 | 00352-00n#s4-10-2-1, 00907-00b#s5-13-2 | The status alert 'AFCS' stands until both integrated avionics units, the attitude unit and the servos are online; the preflight test must pass on both units and fails when it is not complete after one minute. (Generation before.) | std | sourced | high |
| AFC-382 | 00352-00n#s4-10-2-1 | Loss of an integrated avionics unit in flight: 'AFCS' stands, an engaged autopilot disconnects by itself, the flight director goes on (inference from the preflight test and AFC-215). | std | derived | high |
| AFC-383 | 02177-03b#s7-6-underspeed-protection | The modes that a low airspeed has set back stand in white in the places of the active ones, for as long as they are set back. What the vertical one keeps stays beside it, in white too | std | assumed | medium |
| AFC-384 | 02177-03b#s7-3-afcs-status-box, 02177-03b#fig-7-3 | A mode that is lost stands in the place of the active one, by turns in dark letters on an amber plate and in amber letters, until its flash ends; the mode that has taken over comes after it. No reference stands beside a vertical mode that is lost | std | assumed | medium |
| AFC-385 | 02177-03b#s2-5-unusual-attitudes | At an unusual attitude the modes, the autopilot status, the status alert, the references and the command bars go; `MAXSPD` and `MINSPD` stay | std | assumed | medium |
| AFC-386 | 02177-03b#s7-6-afcs-status-alerts | The status alert stands right of the airspeed and above the attitude, at x 248 to 294 and y 90 to 111, in a plate with round corners | std | derived | low |
| AFC-387 | 02177-03b#s7-3-afcs-status-box | The reference of a vertical speed of nothing has no arrow. An altitude has its figures without a comma | std | assumed | low |
| AFC-388 | 02177-03b#s7-6-overspeed-protection | While `MAXSPD` flashes, the airspeed that is kept stands in its place for the dark half of a second, if there is one | std | assumed | low |
| AFC-389 | 02177-03b#s7-3-command-bars | The point of the command bars goes no further than 135 px above and 75 px below the symbol of the aircraft | std | assumed | low |
| AFC-390 | 02177-03b#s7-6-overspeed-protection, 172sphus-05#fig-2-1 | Vne of this aircraft is 163 kias. Overspeed protection and the force against a high airspeed (ESP-033) begin above it and end at it | std | derived | high |
| AFC-391 | 02177-03b#s7-6-afcs-status-alerts | A servo that holds more than 0.5 of what it can do for 5 seconds gives the sustained force of AFC-208 to AFC-211 | std | assumed | medium |
| AFC-392 | 02177-03b#s7-5-pitch-axis-and-trim | The switch on the yoke trims at the full rate, 1, up to 70 kias, at 0.7 of it at 110 kias and at 0.4 of it from 150 kias on, and in straight lines between these | std | assumed | medium |
| AFC-393 | 02177-03b#s7-1-afcs-preflight-test-pft | The preflight test lasts 8 seconds | std | assumed | low |
| AFC-394 | 02177-03b#s7-6-non-altitude-critical-modes-vs-vnav-pit-lvl, 02177-03b#s7-6-altitude-critical-modes-alt-gs-gp-ga-flc | The alert of a low airspeed comes 6 seconds before the airspeed is there, in every mode | std | assumed | medium |
| AFC-395 | 02177-03b#tab-7-3, 02177-03b#s7-3, 02177-03b#s7-4-navigation-mode | While the director follows the roll steering of GPS (AFC-136), a turn from one leg to the next is a capture of the next leg, with at most 22° of bank; along a leg the 10° of AFC-122 hold | std | assumed | high |
| AFC-396 | 02177-03b#s7-5-disengagement, 02177-03b#s8-11-roll-engagement, 02177-03b#s8-11-pitch-engagement | An engaged autopilot lets go beyond 50° of pitch, up or down, and beyond 75° of bank, to either side, and none can be engaged there: the limits of ESP-005 are those of the servos | std | assumed | high |
| AFC-397 | 02177-03b#s7-1-basic-autopilot-operation, 02177-03b#s7-5-disengagement | This aircraft has the enhanced autopilot of AFC-009: the GA button leaves the autopilot engaged | std | assumed | high |
| AFC-398 | 02177-03b#s7-4-vertical-navigation-modes, 02177-03b#s7-4-selected-altitude-capture-mode-alts | Transition (vertical): in VPTH, on ALT knob to a selected altitude that is not below the aircraft → PIT, with VPTH armed anew: the path is not followed away from the selected altitude | std | assumed | high |
| AFC-399 | 02177-03b#s7-4-navigation-mode, 02177-03b#s7-4-localizer-approach-mode | The autopilot works out how far the aircraft is beside a radial or a localizer from the angle and the distance to the station: by its place in the navigation database, else by DME. Where neither tells it, a localizer counts as 5 NM away and a VOR as 10 NM, and the second dot of a localizer is 2.5° from its middle. | std | assumed | high |
| AFC-400 | 02177-03b#s7-4-selecting-glideslope-mode | The director follows the glideslope by the way that is left to the runway of the approach in the active flight plan; the glideslope leads 50 ft over its threshold. | std | assumed | high |
| AFC-401 | 02177-03b#s7-5-disengagement, 02177-03b#s7-6-afcs-status-alerts | The disconnect tone is two notes in turn without a gap, and ends at once when it is silenced; the tone at the end of the preflight test is one note of half a second. They are heard together with a chime and the voice. | std | assumed | low |
| ADD-001 | 02177-03b#s8-1 | The database of taxi diagrams covers more than 700 airports of the United States; an airport that it does not hold is drawn without one. | std | sourced | low |
| ADD-002 | 02177-03b#s8-2 | The taxi diagram is drawn on a map when its range is at or below a range the pilot sets; the lower the range, the finer the detail. | std | sourced | low |
| ADD-003 | 02177-03b#s8-2 | The diagram shows taxiways with their letters or numbers, runways, ramps, buildings, control towers, other landmarks and hot spots. | std | sourced | low |
| ADD-004 | 02177-03b#s8-2 | A magenta circle or outline marks each hot spot. | std | sourced | low |
| ADD-005 | 02177-03b#s8-2 | Runway holding lines are shown. | std | sourced | low |
| ADD-006 | 02177-03b#s8-2 | When the map pointer is moved over the airport, the name of the feature beneath it (holding line, taxiway) is shown. | std | sourced | low |
| ADD-007 | 02177-03b#s8-2 | During ground operations the diagram has the aircraft symbol on it. | std | sourced | low |
| ADD-008 | 02177-03b#s8-2 | The diagram can be seen on: 'Map - Navigation Map'. | std | sourced | low |
| ADD-009 | 02177-03b#s8-2 | The diagram can be seen on: 'Map - Weather Datalink'. | std | sourced | low |
| ADD-010 | 02177-03b#s8-2 | The diagram can be seen on: the inset map of the flight display. | std | sourced | low |
| ADD-011 | 02177-03b#s8-2 | The diagram can be seen on: all 'WPT' pages. | std | sourced | low |
| ADD-012 | 02177-03b#s8-2 | The diagram can be seen on: 'Aux - Trip Planning'. | std | sourced | low |
| ADD-013 | 02177-03b#s8-2 | The diagram can be seen on: all 'NRST' pages. | std | sourced | low |
| ADD-014 | 02177-03b#s8-2 | The diagram can be seen on: 'FPL - Active Flight Plan'. | std | sourced | low |
| ADD-015 | 02177-03b#s8-2 | The diagram can be seen on: 'FPL - Flight Plan Catalog'. | std | sourced | low |
| ADD-016 | 02177-03b#fig-8-1 | Figure 8-1 colours: grass green, runways grey with white edges and dashes, taxiways darker than the runways and lighter than the aprons, buildings dark slate, hold lines orange, hot spots a translucent magenta outline. | std | sourced | low |
| ADD-017 | 02177-03b#fig-8-1 | Figure 8-1 letters: taxiway names white on blue rounded squares; building names white in outlined pills ('TERMINAL 2', 'TWR 221', 'FIRE STATION #2'). | std | sourced | low |
| ADD-018 | 02177-03b#fig-8-1 | Figure 8-1 frame: 'HDG UP' at the top left, north arrow, range box 'AUTO 1500FT'. | std | sourced | low |
| ADD-019 | 02177-03b#s8-2 | The Detail softkey's label goes 'Detail All', 'Detail 3', 'Detail 2', 'Detail 1' with each press, then back. | std | sourced | low |
| ADD-020 | 02177-03b#s8-2 | Pressing 'Detail All' removes the taxiway markings and the airport feature labels. | std | sourced | low |
| ADD-021 | 02177-03b#s8-2 | Pressing 'Detail 3' removes the VOR station identifier, the VOR symbol and intersection names inside the airport plan view. | std | sourced | low |
| ADD-022 | 02177-03b#s8-2 | Pressing 'Detail 2' removes the airport's runway layout, unless the airport is part of the active route. | std | sourced | low |
| ADD-023 | 02177-03b#s8-2 | Pressing 'Detail 1' goes back to the full detail. | std | sourced | low |
| ADD-024 | 02177-03b#s8-2-configuring-safetaxi-range | The range is set by: MENU on 'Map - Navigation Map', 'Map Settings', group 'Aviation', field 'SafeTaxi', small knob for the list, either knob for the distance, ENT, push the FMS knob to leave. | std | sourced | low |
| ADD-025 | 02177-03b#fig-8-3 | Figure 8-3: the range list of the field holds '1NM', '1.5NM', '2.5NM', '4NM', '5NM'; shown value 1.5NM; default 1.5 and largest 5 (part 3, map tables). | std | sourced | low |
| ADD-026 | 02177-03b#fig-8-2 | Figure 8-2 page menu of the navigation map: 'Map Settings', 'Declutter (Current Detail All)', 'Measure Bearing/Distance', 'Clear Stormscope® Lightning', 'Chart Mode On', 'Show VSD'; a chosen line is inverse cyan, one that cannot be used subdued grey. | std | sourced | low |
| ADD-027 | 02177-03b#fig-8-3 | Figure 8-3 rows of the group 'Aviation': 'Large Airport' 100NM, 'Medium Airport' 50NM, 'Small Airport' 25NM, 'SafeTaxi' On 1.5NM, 'Runway Extension' Off, 'Missed APPR' On, 'INT' Off, 'NDB' Off, 'VOR' On, 'Compass Rose' Off, 'VRP' Off 25NM, 'TFR' Off 250NM, 'VNAV Constraints' On 1000NM, 'Show All' On (as shown in the picture, not the defaults). | std | sourced | low |
| ADD-062 | 02177-03b#s8-4 | Electronic charts can be shown on the multi-function display and on the flight display. | std | sourced | low |
| ADD-064 | 02177-03b#s8-4 | The government charts look like the paper charts, in high resolution and colour. | std | sourced | low |
| ADD-065 | 02177-03b#s8-4-flitecharts | The aircraft symbol is drawn on a geo-referenced chart while the position is within its boundaries. | std | sourced | low |
| ADD-066 | 02177-03b#s8-4-flitecharts | When the aircraft cannot be shown (chart not geo-referenced), the 'Aircraft Not Shown' icon stands in the lower right corner (20 x 22 px: an aircraft crossed out). | std | sourced | low |
| ADD-067 | 02177-03b#s8-4-flitecharts | Off-scale areas of a chart are shaded grey; an aircraft symbol within them is placed relative to the plan view. | std | sourced | low |
| ADD-068 | 02177-03b#s8-4-flitecharts | Kinds of government charts: arrivals (STAR), departures (DP), approaches (APR), airport diagrams (Info), NOTAMs. | std | sourced | low |
| ADD-069 | 02177-03b#s8-4-flitecharts-softkeys | The Charts softkey stands on 'Map - Navigation Map', 'WPT - Airport Information', 'FPL - Active Flight Plan' and 'NRST - Nearest Airport'; it shows the available terminal chart and the chart selection softkeys. | std | sourced | low |
| ADD-070 | 02177-03b#s8-4-flitecharts-softkeys | Chart selection softkeys: 'CHRT Opt', 'SYNC', 'Info', 'DP', 'STAR', 'APR', 'NOTAM', 'Charts', 'Checklist'; which are there depends on the page. | std | sourced | low |
| ADD-071 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'CHRT Opt' opens the chart option softkeys. | std | sourced | low |
| ADD-072 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'SYNC' shows the chart linked to the current phase of flight. | std | sourced | low |
| ADD-073 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'Info' shows the airport diagram. | std | sourced | low |
| ADD-074 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'DP' shows the chart of the departure, if there is one. | std | sourced | low |
| ADD-075 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'STAR' shows the chart of the arrival, if there is one. | std | sourced | low |
| ADD-076 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'APR' shows the chart of the approach, if there is one. | std | sourced | low |
| ADD-077 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'NOTAM' shows the NOTAMs of the airport, pressed again it removes them; without NOTAMs its label is subdued and it does nothing. | std | sourced | low |
| ADD-078 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'Charts' changes between the chart and the map in the 'WPT' page group. | std | sourced | low |
| ADD-079 | 02177-03b#s8-4-flitecharts-softkeys | Softkey 'Checklist' opens the checklists. | std | sourced | low |
| ADD-080 | 02177-03b#s8-4-chart-options | On the chart option level, 45 seconds without a softkey bring the chart selection softkeys back. | std | sourced | low |
| ADD-081 | 02177-03b#s8-4-chart-options | Chart option softkey 'ROT CCW' turns the chart counterclockwise (by 90 degrees, 02177-03b#s8-4-chartview-softkeys-chart-options). | std | sourced | low |
| ADD-082 | 02177-03b#s8-4-chart-options | Chart option softkey 'ROT CW' turns the chart clockwise (by 90 degrees, 02177-03b#s8-4-chartview-softkeys-chart-options). | std | sourced | low |
| ADD-083 | 02177-03b#s8-4-chart-options | Chart option softkey 'Fit WIDTH' fits the chart's width into the viewing area. | std | sourced | low |
| ADD-084 | 02177-03b#s8-4-chart-options | Chart option softkey 'Full SCN' removes and restores the data window at the right. | std | sourced | low |
| ADD-085 | 02177-03b#s8-4-chart-options | Chart option softkey 'Back' returns to the higher level. | std | sourced | low |
| ADD-086 | 02177-03b#s8-4-selecting-terminal-procedures-charts | A chart is also opened from the navigation map by MENU, 'Chart Mode On', ENT; then MENU offers 'Show Information Chart', 'Show Departure Chart', 'Show Arrival Chart', 'Show Approach Chart'. | std | sourced | low |
| ADD-087 | 02177-03b#s8-4-selecting-terminal-procedures-charts | When no chart is available the banner 'No Available Charts' stands on the screen (white bold on black, 267 x 26 px). | std | sourced | low |
| ADD-088 | 02177-03b#s8-4-selecting-terminal-procedures-charts | When a chart cannot be drawn (data error, failure of a chart) the banner 'Unable To Display Chart' stands on the screen (323 x 26 px; the text writes 'Unable to Display Chart'). | std | sourced | low |
| ADD-089 | 02177-03b#s8-4-selecting-terminal-procedures-charts, 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-terminal-procedures-charts | The first chart shown belongs to the destination or to the airport that is selected in the active flight plan. | std | sourced | low |
| ADD-090 | 02177-03b#s8-4-selecting-terminal-procedures-charts, 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-terminal-procedures-charts | Without an active flight plan or direct-to the chart of the nearest airport is shown. | std | sourced | low |
| ADD-091 | 02177-03b#s8-4-selecting-terminal-procedures-charts, 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-terminal-procedures-charts | Without an airport diagram 'Info' shows the takeoff or alternate minimums; if there are no information pages either, the approach chart. | std | sourced | low |
| ADD-092 | 02177-03b#s8-4-selecting-a-chart | Choosing a chart: push the FMS knob, large knob to 'Airport' or 'Charts', enter the airport with both knobs, ENT, large knob to 'Charts', small knob opens the list, either knob scrolls, ENT chooses. | std | sourced | low |
| ADD-093 | 02177-03b#s8-4-selecting-a-chart | As long as the 'Charts' box is selected, the softkeys have no labels. | std | sourced | low |
| ADD-094 | 02177-03b#s8-4-selecting-a-chart | The joystick scales (turn) and pans (move) the chart; pushing it centres the chart. | std | sourced | low |
| ADD-095 | 02177-03b#s8-4-selecting-a-chart | The chart scale box, at the lower right, shows the scale or 'NOT TO SCALE'. | std | sourced | low |
| ADD-096 | 02177-03b#s8-4-selecting-a-chart | 'Info' does nothing while the airport diagram is shown; from any other chart it goes back to the diagram. | std | sourced | low |
| ADD-097 | 02177-03b#s8-4-terminal-procedures-charts, 02177-03b#s8-4-selecting-full-screen-on-or-off, 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-full-screen-on-or-off | The page menu's 'Full Screen Off' gives the split screen (chart left, map right), 'Full Screen On' the full chart. | std | sourced | low |
| ADD-098 | 02177-03b#fig-8-15 | Split screen (figure 8-15, 873 x 712 crop at display x 151, y 56): chart pane x 0 to 435, with a cyan border while it is active, header of two lines, map pane right; a tag 'Pane / Push Pan / Hold Wide' at x 409 to 447, y 443 to 580. | std | sourced | low |
| ADD-099 | 02177-03b#s8-4-selecting-additional-information | From 'WPT - Airport Information' the cursor reaches the boxes Airport, Runways and Frequencies, and the small FMS knob their choices. | std | sourced | low |
| ADD-100 | 02177-03b#s8-4-selecting-full-screen-on-or-off | Page menu while a chart is shown: 'Full Screen Off', 'SYNC Phase of Flight', 'Load Approach', 'View Departure Airport', 'View Destination Airport', 'Show Information Chart', 'Show Departure Chart', 'Show Arrival Chart', 'Show Approach Chart', 'View NOTAMs', 'Chart Mode Off', 'Chart Setup'; unavailable ones subdued. | std | sourced | low |
| ADD-101 | 02177-03b#s8-4-selecting-day-night-or-automatic-view | 'Chart Setup' window (295 x 251 px): 'Color Scheme' with 'Day', 'Auto' or 'Night'; in 'Auto' a percentage field. | std | sourced | low |
| ADD-102 | 02177-03b#s8-4-selecting-day-night-or-automatic-view | In 'Auto' the chart changes between day and night when the display's backlight crosses the percentage of full brightness. | std | sourced | low |
| ADD-103 | 02177-03b#s8-4-selecting-day-night-or-automatic-view | A new colour setting takes effect only when the display is changed (another page or range). | std | sourced | low |
| ADD-104 | 02177-03b#s8-4-day-night-view | The softkeys are blank while the 'Chart Setup' window is open. | std | sourced | low |
| ADD-105 | 02177-03b#s8-4-day-night-view | Day view: white background; night view: black background with light lines (measured in figure 8-19: ground (38, 42, 45)). | std | sourced | low |
| ADD-106 | 02177-03b#fig-8-13 | Chart page header (figure 8-13): bar y 0 to 30 of the crop with 'Airport' and its identifier, 'Charts' and a cyan-framed field with the chart's name, 'Source' with 'FliteCharts' at the right; the pull-down list at x 240 to 695, y 35 to 312, rows of 25 px, with a scroll bar. | std | sourced | low |
| ADD-107 | 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-a-chart | The aircraft symbol on charts is magenta. | std | sourced | low |
| ADD-123 | 02177-03b#s8-4-ifr-vfr-charts-optional | 'Map - IFR/VFR Charts' shows navigation information on a VFR sectional chart, an IFR low altitude or an IFR high altitude enroute chart. | std | sourced | low |
| ADD-124 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: map pointer (distance and bearing to the pointer, its position and the name of what lies there). | std | sourced | low |
| ADD-125 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: 17 map ranges, the smallest 1 nm, the largest 150 nm. | std | sourced | low |
| ADD-126 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: map orientation, always North Up. | std | sourced | low |
| ADD-127 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: aircraft icon at the present position. | std | sourced | low |
| ADD-128 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: wind direction and speed. | std | sourced | low |
| ADD-129 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: of the map features that are switched on, only traffic has icons. | std | sourced | low |
| ADD-130 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: flight plan legs. | std | sourced | low |
| ADD-131 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: track vector. | std | sourced | low |
| ADD-132 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: runway extension. | std | sourced | low |
| ADD-133 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: missed approach preview. Switched by 'Missed APPR' in the group 'Aviation' of the map settings (ADD-027), On at first; no range | std | sourced | low |
| ADD-134 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: intersections, only those of the active flight plan. | std | sourced | low |
| ADD-135 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: visual reporting points. | std | sourced | low |
| ADD-136 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: VNAV constraints. | std | sourced | low |
| ADD-137 | 02177-03b#s8-4-ifr-vfr-charts-optional | Overlay: selected altitude intercept arc. | std | sourced | low |
| ADD-138 | 02177-03b#s8-4-ifr-vfr-charts-optional | Nothing else of the navigation map is overlaid; panning works as on the navigation map; the range is common to both pages. | std | sourced | low |
| ADD-139 | 02177-03b#s8-4-ifr-vfr-charts-optional | A grey circle of uncertainty is centred on the aircraft icon; its size changes with the chart and the zoom. | std | sourced | low |
| ADD-140 | 02177-03b#s8-4-selecting-ifr-low-ifr-high-or-vfr-charts | The chart is chosen with the softkeys 'VFR', 'IFR Low', 'IFR High', or MENU with 'Display VFR', 'Display IFR Low', 'Display IFR High' and ENT. | std | sourced | low |
| ADD-141 | 02177-03b#s8-4-enabling-disabling-the-traffic-overlay | Traffic is overlaid with 'Map Opt', then 'Traffic'. | std | sourced | low |
| ADD-142 | 02177-03b#s8-4-enabling-disabling-the-traffic-overlay | Figures 8-30 to 8-32: 'NORTH UP' at the top left, range ring with its box ('15NM'), grey translucent uncertainty circle, magenta active leg, white aircraft. | std | sourced | low |
| ADD-207 | 02177-03b#s8-6 | A wireless transceiver links the deck with a mobile device: database transfer, two-way flight plan transfer, streaming of attitude, traffic, position and time, and the flight data log; with their receivers also satellite telephone and messages, satellite weather and remote control of the satellite radio. | std | sourced | low |
| ADD-208 | 02177-03b#s8-6 | The deck can be found for pairing whenever the page 'Aux - Connext Setup' is shown; the pairing is completed on the mobile device. | std | sourced | low |
| ADD-209 | 02177-03b#s8-6 | Page 'Aux - Connext Setup': box 'Device' ('Connext Device', 'Flight Plan Import', 'WiFi Database Import'). | std | sourced | low |
| ADD-210 | 02177-03b#s8-6-changing-the-bluetooth-name | Same page, box 'Bluetooth': 'Bluetooth Name', 'MAC Address', 'Pairing Mode'. | std | sourced | low |
| ADD-211 | 02177-03b#s8-6 | Same page, box 'WiFi': 'SSID', 'Password', '510 MAC Addr', 'Connection Status'. | std | sourced | low |
| ADD-212 | 02177-03b#s8-6 | Same page, box 'Paired Devices': 'Name', 'Status', 'Auto Reconnect'. | std | sourced | low |
| ADD-213 | 02177-03b#s8-6-changing-the-bluetooth-name | 'Bluetooth Name' is entered character by character: large FMS knob for the place, small for the character, ENT ends. | std | sourced | low |
| ADD-214 | 02177-03b#s8-6-enabling-disabling-flight-plan-importing-from-garmin-pilot | 'Flight Plan Import' is 'Enabled' or 'Disabled' (small FMS knob). | std | sourced | low |
| ADD-215 | 02177-03b#s8-6-enabling-disabling-wifi-database-importing-from-garmin-pilot | 'WiFi Database Import' is 'Enabled' or 'Disabled'. | std | sourced | low |
| ADD-216 | 02177-03b#s8-6-enabling-disabling-automatic-reconnection-of-a-paired-device | 'Auto Reconnect' of a paired device is 'Enabled' (it connects by itself when detected) or 'Disabled'. | std | sourced | low |
| ADD-217 | 02177-03b#s8-6-removing-a-paired-device-from-the-list-of-paired-devices | 'Remove' softkey on a paired device asks 'Are you sure you want to remove the selected device? The device will have to be manually paired to use again.' with 'Yes or No'; ENT on 'Yes' removes it. | std | sourced | low |
| ADD-229 | 02177-03b#s8-8 | Flight and engine data are written once each second while the multi-function display is on, to an SD card (up to 16GB) in its top slot. | std | sourced | low |
| ADD-230 | 02177-03b#s8-8 | About 1,000 flight hours fit on each 1GB. | std | sourced | low |
| ADD-231 | 02177-03b#s8-8 | Each time the system is powered up with a card in the slot, a new file begins. | std | sourced | low |
| ADD-232 | 02177-03b#s8-8 | File name: 'log_', local date YYMMDD, '_', local 24 h time HHMMSS, '_', nearest airport's identifier (blank when none is found), '.csv': 'log_210219_112408_KNPA.csv'. | std | sourced | low |
| ADD-233 | 02177-03b#s8-8 | 'Aux - Utility' shows whether data is written to the card and whether there is none, in the words of SYS-445. | std | sourced | low |
| ADD-234 | 02177-03b#s8-8 | Logged: date; time (local, as in the file name; the guide does not say which for the rows). | std | derived | low |
| ADD-235 | 02177-03b#s8-8 | Logged: altitude by GPS, over MSL and by the WGS84 datum. | std | sourced | low |
| ADD-236 | 02177-03b#s8-8 | Logged: altitude (feet) with the baro correction in it; that correction itself (in/Hg). | std | sourced | low |
| ADD-237 | 02177-03b#s8-8 | Logged: airspeed as indicated (kts); vertical speed (fpm), and the same by GPS (fpm). | std | sourced | low |
| ADD-238 | 02177-03b#s8-8 | Logged: OAT (degrees C); true airspeed (knots). | std | sourced | low |
| ADD-239 | 02177-03b#s8-8 | Logged: pitch attitude angle; roll attitude angle (degrees). | std | sourced | low |
| ADD-240 | 02177-03b#s8-8 | Logged: lateral and vertical G force (g). | std | sourced | low |
| ADD-241 | 02177-03b#s8-8 | Logged: speed over the ground (kts); track over the ground, magnetic (degrees). | std | sourced | low |
| ADD-242 | 02177-03b#s8-8 | Logged: latitude (geodetic, +North); longitude (geodetic, +East); magnetic heading (degrees). | std | sourced | low |
| ADD-243 | 02177-03b#s8-8 | Logged: HSI source; selected course. | std | sourced | low |
| ADD-244 | 02177-03b#s8-8 | Logged: COM1/COM2 frequency; NAV1/NAV2 frequency. | std | sourced | low |
| ADD-245 | 02177-03b#s8-8 | Logged: CDI deflection; VDI/GP/GS deflection. | std | sourced | low |
| ADD-246 | 02177-03b#s8-8 | Logged: wind direction (degrees); wind speed (knots). | std | sourced | low |
| ADD-247 | 02177-03b#s8-8 | Logged: identifier of the active waypoint; how far away the next waypoint is (nm) and how it bears (degrees). | std | sourced | low |
| ADD-248 | 02177-03b#s8-8 | Logged: magnetic variation (degrees). | std | sourced | low |
| ADD-249 | 02177-03b#s8-8 | Logged: whether the autopilot is on or off; the modes of the AFCS in roll and in pitch. | std | sourced | low |
| ADD-250 | 02177-03b#s8-8 | Logged: AFCS roll/pitch commands. | std | sourced | low |
| ADD-251 | 02177-03b#s8-8 | Logged: GPS fix. | std | sourced | low |
| ADD-252 | 02177-03b#s8-8 | Logged: GPS horizontal and vertical alert limits; SBAS GPS horizontal and vertical protection levels. | std | sourced | low |
| ADD-253 | 02177-03b#s8-8 | Logged: fuel in the right and in the left tank (gals); fuel flow (gph); pressure (psi) and temperature (deg. F) of the oil. | std | sourced | low |
| ADD-281 | 02177-03b#what-is-raim-and-how-does-it-affect-approach-operations | The satellite receiver needs at least five satellites to watch its integrity, and six to leave out a faulty one. | std | sourced | low |
| ADD-282 | 02177-03b#what-is-raim-and-how-does-it-affect-approach-operations | Protection limits of the integrity watch: 2.0 nm oceanic and enroute, 1.0 nm terminal, 0.3 nm non-precision approach. | std | sourced | low |
| ADD-283 | 02177-03b#what-is-raim-and-how-does-it-affect-approach-operations | If integrity is not predicted for the final course the approach does not become active: message 'RAIM not available from FAF to MAP' and 'LOI' at the HSI. | std | sourced | low |
| ADD-284 | 02177-03b#why-are-there-not-any-approaches-available-for-a-flight-plan | An airport without a published approach shows 'NONE' for the procedures. | std | sourced | low |
| ADD-285 | 02177-03b#arrival-be-stored | A procedure loaded into the active plan is a group of waypoints under a header with its title; the enroute part stays active until the procedure is activated. | std | sourced | low |
| ADD-286 | 02177-03b#arrival-be-stored | Switching the power off erases the active flight plan. | std | sourced | low |
| ADD-287 | 02177-03b#arrival-be-stored | Stored plans take the coordinates of their procedures from the database of the day, if the procedure was not changed by hand. | std | sourced | low |
| ADD-288 | 02177-03b#arrival-be-stored | A stored plan whose procedure no longer exists is locked until the procedure is deleted from it. | std | sourced | low |
| ADD-289 | 02177-03b#what-does-the-obs-softkey-do | 'OBS' holds the sequence at the active waypoint and lets the course be set by hand; released, the sequence goes on after the waypoint is crossed. | std | sourced | low |
| ADD-290 | 02177-03b#what-does-the-obs-softkey-do | 'OBS' cannot be set on the final approach course or in published holding patterns. | std | sourced | low |
| ADD-291 | 02177-03b#what-does-the-obs-softkey-do | Crossing the missed approach point stops the sequence: 'SUSP' at the HSI, and the 'OBS' softkey reads 'SUSP'. | std | sourced | low |
| ADD-292 | 02177-03b#what-does-the-obs-softkey-do, 02177-03b#what-is-the-correct-missed-approach-procedure-how-is-the | Pressing 'SUSP' starts the sequence again: the first waypoint of the missed approach becomes active; the softkey returns to 'OBS'. | std | sourced | low |
| ADD-293 | 02177-03b#why-might-the-system-not-automatically-sequence-to-the-next | A leg gives way to the next only when the aircraft crosses the bisector of the turn. | std | sourced | low |
| ADD-294 | 02177-03b#how-can-a-waypoint-be-skipped-in-an-approach-a-departure-or | Any leg of a procedure can be made active: cursor on the waypoint, softkey 'ACT Leg', ENT. | std | sourced | low |
| ADD-295 | 02177-03b#when-does-turn-anticipation-begin | Turns between legs are smoothed for 15° of bank, up to 30°. | std | sourced | low |
| ADD-296 | 02177-03b#when-does-turn-anticipation-begin | 10 seconds before the turn comes a waypoint alert, 'Next DTK ###° in # seconds' or 'Next HDG ###° in # seconds', which flashes and counts down to zero. | std | sourced | low |
| ADD-297 | 02177-03b#when-does-turn-anticipation-begin | A flashing turn advisory 'Turn [right/left] to ###° in # seconds' comes 10 seconds before the turn; at zero 'Turn [right/left] to ###° now' or 'Next [DTK/HDG] to ###° now'. | std | sourced | low |
| ADD-298 | 02177-03b#when-does-turn-anticipation-begin | The to/from arrow turns over for a moment at the middle of the turn. | std | sourced | low |
| ADD-299 | 02177-03b#when-does-the-cdi-scale-change | Full scale of the course deviation: 0.3 nm when a departure is activated, then 1.0 nm (terminal), ramping to 2.0 nm (enroute) at 30 nm from the departure airport. | std | sourced | low |
| ADD-300 | 02177-03b#when-does-the-cdi-scale-change | From 31 nm to the destination it goes smoothly from 2.0 to 1.0 nm; from 2.0 nm before the final approach fix it narrows further, by the type of approach. | std | sourced | low |
| ADD-301 | 02177-03b#when-does-the-cdi-scale-change | In a missed approach it is 0.3 nm. | std | sourced | low |
| ADD-302 | 02177-03b#frequently-asked-questions | The deviation is a distance from the course, the same at every distance from the waypoint, also with 'OBS'. | std | sourced | low |
| ADD-303 | 02177-03b#what-is-the-correct-missed-approach-procedure-how-is-the | The missed approach can be started before its point with 'ACT Leg' on one of its legs. | std | sourced | low |
| ADD-304 | 02177-03b#activated | Activating the current approach again before the missed approach point asks 'Are you sure you want to discontinue the current approach?'. | std | sourced | low |
| ADD-305 | 02177-03b#activated | After the missed approach the approach is flown again with PROC, 'Activate Approach', ENT. | std | sourced | low |
| ADD-306 | 02177-03b#activated | Another approach of the same airport: PROC, 'Select Approach', the approach, ENT, the transition, activate. | std | sourced | low |
| ADD-307 | 02177-03b#activated | An approach at another airport: direct-to that airport first, then the approach. | std | sourced | low |
| ADD-308 | 02177-03b#why-might-the-system-not-automatically-sequence-to-the-next | Activating a leg whose end is already behind the aircraft keeps that leg active until the aircraft crosses its end rather than skipping immediately to the next leg. | std | assumed | low |
| ADD-317 | 02177-03b#s8-8 | The first line of the file names what stands in each column with its unit, in the order in which the guide lists it, and each line after it is for one moment. A value that no unit tells is an empty cell, and so is each of ADD-249, ADD-250, ADD-252 and the altitude by the WGS84 datum for as long as nothing on board tells it. | std | assumed | low |
| ADD-318 | 02177-03b#s8-8 | The file begins with its first line, a second after the power comes. A card that is put in while the display is on begins a file in the same way. | std | assumed | low |
| ADD-319 | 02177-03b#s8-8 | While the receiver does not tell the day, the date and the time in the name of the file are both those of the clock of the computer, with the same offset, and the cell of the date is empty. | std | assumed | low |
| ADD-320 | 02177-03b#s8-8 | A deflection is told as a part of the full scale, above zero to the right and upwards. At the stop of its scale it is the full one. | std | assumed | low |
| ADD-321 | 02177-03b#s8-8 | A file whose name is on the card already has a number behind its name, from 2 on, and nothing on the card is written over. When the card cannot be written to, it counts as none until the program begins anew. | std | assumed | low |
| ADD-323 | 02177-03b#s8-8 | Up to 60 lines wait for a program that does not fetch them, and up to 120 lines for a card that is slow. One that finds no room is lost, and the file goes on with the next. At its end the program waits up to 5 seconds for what still has to be written. The log says how many lines are lost. | std | assumed | low |
| ESP-001 | 02177-03b#s8-11 | Stability protection discourages flying past set attitude and airspeed limits by a servo force the pilot feels as resistance; it is no full envelope protection and does no recoveries. | std | sourced | high |
| ESP-002 | 02177-03b#s8-11 | As long as the autopilot is engaged it does nothing. | std | sourced | high |
| ESP-003 | 02177-03b#s8-11 | It works only above 200 feet AGL (from the GPS altitude) and is enabled by itself there. | std | sourced | high |
| ESP-004 | 02177-03b#s8-11 | It works only in flight: GPS ground speed above 30 kts, or TAS above 50 kts. | std | sourced | high |
| ESP-005 | 02177-03b#s8-11, 02177-03b#s8-11-pitch-engagement | It works only within ±50° of pitch and ±75° of bank (maximum engagement limits); beyond them no force is applied. | std | sourced | high |
| ESP-006 | 02177-03b#fig-8-72 | At power-up the aircraft with protection says so on the power-up page: the blue lines 'With Electronic Stability and Protection System' and 'Garmin ESP' in the middle of the picture (figure 8-72 shows it for the type 182; for this type the two lines are drawn in 02177-02a#fig-8-53). | std | sourced | high |
| ESP-007 | 02177-03b#s8-11 | Without GPS integrity the protection stays enabled, but its low speed part is off. | std | sourced | high |
| ESP-008 | 02177-03b#s8-11 | The force grows the farther the aircraft goes past a limit, up to a largest force, and then stays the same up to the maximum engagement limit. | std | sourced | high |
| ESP-009 | 02177-03b#s8-11 | The high airspeed part has no maximum engagement limit. | std | sourced | high |
| ESP-010 | 02177-03b#s8-11 | When it has pushed for more than ten seconds in all within an interval of 20 seconds, the autopilot engages in level mode by itself. | std | sourced | high |
| ESP-011 | 02177-03b#s8-11 | That comes with the voice "Engaging Autopilot" and 'LVL' as vertical and lateral mode. | std | sourced | high |
| ESP-012 | 02177-03b#s8-11 | Low airspeed protection does not engage level mode. | std | sourced | high |
| ESP-013 | 02177-03b#s8-11 | The guide prints no height limit for the automatic engagement of level mode beyond the 200 ft of the protection itself. | std | sourced | high |
| ESP-014 | 02177-03b#s8-11 | Holding the CWS button or the AP DISC button interrupts the protection; on release the force comes back if the aircraft is still within the engagement limits. | std | sourced | high |
| ESP-015 | 02177-03b#s8-11 | Holding AP DISC does not turn the protection off for good. | std | sourced | high |
| ESP-016 | 02177-03b#s8-11 | The pilot can override the force by the servos' slip clutches. | std | sourced | high |
| ESP-017 | 02177-03b#s8-11-enabling-disabling-esp | It is turned on or off on 'Aux - System Setup 2' (softkey 'Setup 2' of 'Aux - System Setup'), field 'Stability & Protection', values 'Enabled' and 'Disabled', with the small FMS knob. | std | sourced | high |
| ESP-018 | 02177-03b#s8-11 | It is enabled again at each system start. | std | sourced | high |
| ESP-019 | 02177-03b#s8-11-roll-engagement | The roll limit indicators, double white ticks at 45° to the left and to the right on the roll scale, show where the protection engages. | std | sourced | high |
| ESP-020 | 02177-03b#s8-11-roll-engagement | When the bank exceeds 45° the protection engages and the indicator of that side moves to 30°, where it will let go; the other one stays at 45°. | std | sourced | high |
| ESP-021 | 02177-03b#s8-11-roll-engagement | Engaged in roll the force works between 30° and 75°, growing with the bank; it ends at 30°. | std | sourced | high |
| ESP-022 | 02177-03b#fig-8-76 | At 74° of bank figure 8-76 shows three double ticks on the roll scale: 75° (upper disengage limit) and 30° on the side of the bank, 45° on the other; at 46° (figure 8-74) the one at 75° is not yet there. | std | sourced | high |
| ESP-023 | 02177-03b#s8-11-roll-engagement | At 75° of bank the protection disengages by itself. | std | sourced | high |
| ESP-024 | 02177-03b#s8-11-pitch-engagement | Nothing on the display marks the pitch limits. | std | sourced | high |
| ESP-025 | 02177-03b#tab-8-5 | Table 8-5, nose high: the force begins at 16°. | std | sourced | high |
| ESP-026 | 02177-03b#tab-8-5 | Table 8-5, nose high: largest force at 20°. | std | sourced | high |
| ESP-027 | 02177-03b#tab-8-5 | Table 8-5, nose high: it lets go at 14°. | std | sourced | high |
| ESP-028 | 02177-03b#tab-8-6 | Table 8-6, nose low: the force begins at -16°. | std | sourced | high |
| ESP-029 | 02177-03b#tab-8-6 | Table 8-6, nose low: largest force at -20°. | std | sourced | high |
| ESP-030 | 02177-03b#tab-8-6 | Table 8-6, nose low: it lets go at -14°. | std | sourced | high |
| ESP-033 | 02177-03b#s8-11-cessna-172 | Above Vne a force raises the nose; it ends when the speed is right again. | std | sourced | high |
| ESP-034 | 02177-03b#s8-11-cessna-172 | Below 55 KIAS for 1 second a nose-down force begins; it ends when the airspeed is above 55 KIAS. | std | sourced | high |
| ESP-036 | 02177-03b#advisory-annunciations | The crew alerts of the protection are 'ESP OFF', 'ESP FAIL', 'ESP DEGRADE', 'ESP CONFIG' and 'ESP CONFIG VALID' (white; see the advisory rows). | std | sourced | high |
| ESP-037 | 02177-03b#s8-11 | The force is greatest at a bank of 60°, at an airspeed of 50 kias when it is too low and at 168 kias when it is too high | std | assumed | medium |
| ESP-038 | 02177-03b#s8-11 | The largest force of the protection takes 0.45 of what the servos can do, so that a hand on the yoke overcomes it | std | assumed | medium |
| ESP-039 | 02177-03b#s8-11-enabling-disabling-esp, 02177-03b#fig-1-14 | An aircraft without the protection has no box 'Stability & Protection' on 'System Setup 2'. 'Restore Page Defaults' of that page turns the protection on, and that of the first page leaves it as it is. | std | assumed | medium |
| ANN-001 | 02177-03b#annunciations-and-alerts | The crew alert (CAS) window opens on the flight display when a crew alert comes; it stands at the right side, right of the vertical speed indicator. | std | sourced | high |
| ANN-002 | 02177-03b#annunciations-and-alerts | It shows up to 12 messages. | std | sourced | high |
| ANN-003 | 02177-03b#annunciations-and-alerts | With more than 12 messages the softkeys 'CAS Up' and 'CAS Dn' come and scroll the window. | std | sourced | high |
| ANN-004 | 02177-03b#annunciations-and-alerts | A white horizontal line separates the acknowledged from the unacknowledged alerts. | std | sourced | high |
| ANN-005 | 02177-03b#annunciations-and-alerts | Higher priority alerts stand toward the top, lower toward the bottom. | std | sourced | high |
| ANN-006 | 02177-03b#annunciations-and-alerts | The 'Alerts' window lists up to 64 system messages in order of priority; the 'Alerts' softkey opens it, pressed again closes it; the FMS knob scrolls. | std | sourced | high |
| ANN-007 | 02177-03b#annunciations-and-alerts | The 'Alerts' softkey becomes a flashing 'WARNING' or 'CAUTION' during such alerts; pressing it acknowledges the alert and the label returns to 'Alerts'. | std | sourced | high |
| ANN-008 | 02177-03b#annunciations-and-alerts | As long as there are alerts the 'Alerts' label is black on white; pressing it again opens the window. | std | sourced | high |
| ANN-009 | 02177-03b#annunciations-and-alerts | A large red 'X' covers an instrument whose data come from a failed unit. | std | sourced | high |
| ANN-010 | 02177-03b#cas-message-prioritization | Crew alerts that come when the system is first powered count as acknowledged already. | std | sourced | high |
| ANN-011 | 02177-03b#cas-message-prioritization | There are four levels: warning, caution, advisory, safe; within a level the latest stands on top. | std | sourced | high |
| ANN-012 | 02177-03b#cas-message-prioritization | Warnings are not scrolled: they stay at the top. | std | sourced | high |
| ANN-013 | 02177-03b#cas-message-prioritization | A scroll bar appears when more cautions and advisories exist than can be shown or some are scrolled away. | std | sourced | high |
| ANN-014 | 02177-03b#cas-message-prioritization | Warning: red text, a chime that repeats without end, and a flashing 'WARNING' softkey; pressing the softkey acknowledges it and stops the tone. | std | sourced | high |
| ANN-015 | 02177-03b#cas-message-prioritization | Caution: a new one stands black on amber, with the 'CAUTION' softkey and a single chime; pressing the softkey acknowledges all amber alerts and the softkey goes out. | std | sourced | high |
| ANN-016 | 02177-03b#cas-message-prioritization | An acknowledged caution stays (amber text) until its cause is gone. | std | sourced | high |
| ANN-017 | 02177-03b#cas-message-prioritization | Advisory: a new one stands black on white; no sound. | std | sourced | high |
| ANN-018 | 02177-03b#cas-message-prioritization | Safe operating advisory: green text; no sound. | std | sourced | high |
| ANN-019 | 02177-03b#cas-message-prioritization | A system message is shown in the 'Alerts' window only, not among the crew alerts; a white flashing 'Message' softkey tells it. | std | sourced | high |
| ANN-020 | 02177-03b#cas-message-prioritization | Pressing the 'Message' softkey acknowledges the message, turns the label into 'Alerts' and opens the window with its text; the label stays 'Alerts' until a new message comes. | std | sourced | high |
| ANN-021 | 02177-03b#cas-message-prioritization | The same text can come at two levels but is shown only once, at the higher. | std | sourced | high |
| ANN-022 | 02177-03b#cas-message-prioritization | An alert that rises to a higher level flashes and must be acknowledged again. | std | sourced | high |
| ANN-023 | 02177-03b#cas-message-prioritization | An alert that falls to a lower level moves to the top of that group and needs no new acknowledgement. | std | sourced | high |
| ANN-024 | 02177-03b#cas-annunciations | Colours: red warning, amber caution, white advisory, green safe. | std | sourced | high |
| ANN-025 | 02177-03b#fig-a-3 | Figure A-3: softkey 'WARNING' white on red, 'CAUTION' black on amber, each in the cell of the 'Alerts' softkey (rightmost, x 939 to 1024, y 738 to 768). | std | sourced | high |
| ANN-026 | 02177-03b#fig-a-1, 02177-03b#fig-1-19, 02177-03b#fig-5-83 | Figure A-1: the 'Alerts' window stands at x 717 to 1023, y 490 to 711 of the flight display: title 'Alerts' in cyan over a white line (figures 1-19 and 5-83), messages as 'TITLE - text' in white, each with the room of two rows, 63 px, and a thin line below it (figure 1-19: none below one of the scheduler that no other follows), a scroll bar at the right; the selected message's title is black on white. | std | sourced | high |
| ANN-027 | 02177-03b#fig-a-1 | Figure A-1: the crew alert box stands at x 877 to 1023, from y 424 down, one line of 20 px per alert on a dark plate; its last line, grey, 'CAS', number, up arrow, number, down arrow, tells how many are scrolled away on either side. | std | sourced | high |
| ANN-029 | 02177-03b#warning-annunciations | Warning 'HIGH VOLTS': repeating chime. | std | sourced | high |
| ANN-030 | 02177-03b#warning-annunciations | Warning 'LOW VOLTS': repeating chime. | std | sourced | high |
| ANN-031 | 02177-03b#warning-annunciations | Warning 'OIL PRESSURE': repeating chime. | std | sourced | high |
| ANN-032 | 02177-03b#warning-annunciations | Warning 'USP ACTIVE': repeating chime. | std | sourced | high |
| ANN-033 | 02177-03b#caution-annunciations | Caution 'LOW FUEL L': single chime. | std | sourced | high |
| ANN-034 | 02177-03b#caution-annunciations | Caution 'LOW FUEL R': single chime. | std | sourced | high |
| ANN-037 | 02177-03b#caution-annunciations | Caution 'STBY BATT': single chime. | std | sourced | high |
| ANN-039 | 02177-03b#advisory-annunciations | Advisory 'ESP CONFIG': configuration error, service required; no sound. | std | sourced | high |
| ANN-040 | 02177-03b#advisory-annunciations | Advisory 'ESP CONFIG VALID': correctly configured; no sound. | std | sourced | high |
| ANN-041 | 02177-03b#advisory-annunciations | Advisory 'ESP DEGRADE': the airspeed part of the protection does not work; no sound. | std | sourced | high |
| ANN-042 | 02177-03b#advisory-annunciations | Advisory 'ESP FAIL': the protection does not work; no sound. | std | sourced | high |
| ANN-043 | 02177-03b#advisory-annunciations | Advisory 'ESP OFF': the protection was selected off; no sound. | std | sourced | high |
| ANN-045 | 02177-03b#display-inhibits | If two levels of one message are active only the higher is displayed. | std | sourced | high |
| ANN-046 | 02177-03b#display-inhibits | If an engine/airframe unit or an integrated avionics unit fails, all crew alerts that depend on its sensors are inhibited; invalid sensor data do not inhibit. | std | sourced | high |
| ANN-047 | 02177-03b#voice-alerts | Voice "Airspeed": the aircraft is too slow or about to be (aircraft with stability protection). | std | sourced | high |
| ANN-048 | 02177-03b#voice-alerts | Voice "Minimums, minimums": the aircraft is now lower than the barometric minimum descent altitude that was set. | std | sourced | high |
| ANN-049 | 02177-03b#voice-alerts | Voice "Vertical track": one minute before the top of descent, only while vertical navigation is enabled. | std | sourced | high |
| ANN-050 | 02177-03b#voice-alerts | Voice "Traffic": a traffic advisory (TIS and ADS-B). | std | sourced | high |
| ANN-051 | 02177-03b#voice-alerts | Voice "Traffic Not Available": no traffic information service, be it TIS or ADS-B, covers the place of the aircraft. | std | sourced | high |
| ANN-053 | 02177-03b#voice-alerts | Voice "Traffic System Test": during a self test the pilot started (the ADS-B transponder). | std | sourced | high |
| ANN-056 | 02177-03b#voice-alerts | Voices "One o'clock" to "Twelve o'clock" or "No Bearing": bearing of the traffic. | std | sourced | high |
| ANN-057 | 02177-03b#voice-alerts | Voices "High", "Low", "Same Altitude" (within 200 feet of the own altitude) or "Altitude not available": altitude of the traffic. | std | sourced | high |
| ANN-058 | 02177-03b#voice-alerts | Voices "Less than one mile", "One Mile" to "Ten Miles" or "More than ten miles": distance of the traffic. | std | sourced | high |
| ANN-059 | 02177-03b#audio-alerting-system-test | If the first integrated avionics unit fails, no tones and voices are given. | std | sourced | high |
| ANN-060 | 02177-03b#testing-the-system-annunciation-tone | The tone is tested on 'Aux - System Status' with the softkey 'ANN Test', or MENU, 'Enable Annunciator Test Mode', ENT. | std | sourced | high |
| ANN-061 | 02177-03b#system-messages | A message about a failed unit normally comes with the red 'X' over what it supplied. | std | sourced | medium |
| ANN-062 | 02177-03b#fig-a-1 | Figure A-1: a failed altimeter and vertical speed indicator are tinted dark red over their whole area with two thin red diagonals from corner to corner; the selected altitude above and the barometric setting below stay legible. | std | sourced | high |
| ANN-063 | 02177-03b#system-messages | System message 'ABORT APR – Loss of GPS navigation. Abort approach.': abort the approach: GPS navigation is lost. | std | sourced | medium |
| ANN-064 | 02177-03b#system-messages | System message 'ADC1 ALT EC – ADC1 altitude error correction is unavailable': the air data computer has no altitude error correction. | std | sourced | medium |
| ANN-065 | 02177-03b#system-messages | System message 'ADC1 AS EC – ADC1 airspeed error correction is unavailable.': the air data computer has no airspeed error correction. | std | sourced | medium |
| ANN-066 | 02177-03b#system-messages | System message 'ADC1 SERVICE – ADC1 needs service. Return unit for repair.': the air data computer should be serviced. | std | sourced | medium |
| ANN-068 | 02177-03b#system-messages | System message 'AHRS1 CAL – AHRS1 calibration version error. Srvc req'd.': the version of the calibration is wrong. | std | sourced | medium |
| ANN-069 | 02177-03b#system-messages | System message 'AHRS1 CONFIG – AHRS1 config error. Config service req'd.': settings differ from the backup configuration memory. | std | sourced | medium |
| ANN-070 | 02177-03b#system-messages | System message 'AHRS1 GPS – AHRS1 using backup GPS source.': the usual way to the GPS data has failed. | std | sourced | medium |
| ANN-071 | 02177-03b#system-messages | System message 'AHRS1 GPS – AHRS1 not receiving any GPS information.': no useful GPS information. | std | sourced | medium |
| ANN-072 | 02177-03b#system-messages | System message 'AHRS1 GPS – AHRS1 not receiving backup GPS information.': the backup GPS information is missing. | std | sourced | medium |
| ANN-073 | 02177-03b#system-messages | System message 'AHRS1 GPS – AHRS1 operating exclusively in no-GPS mode.': only the mode without GPS is left. | std | sourced | medium |
| ANN-074 | 02177-03b#system-messages | System message 'AHRS1 SERVICE – AHRS1 Magnetic-field model needs update.': the model of the earth's magnetic field is out of date. | std | sourced | medium |
| ANN-075 | 02177-03b#system-messages | System message 'AHRS1 TAS – AHRS1 not receiving airspeed.': no true airspeed; GPS stands in. | std | sourced | medium |
| ANN-076 | 02177-03b#system-messages | System message 'APR ADVISORY – SBAS VNAV not available. Using Baro VNAV.': the vertical profile is computed from the barometric altitude. | std | sourced | medium |
| ANN-077 | 02177-03b#system-messages | System message 'APR DWNGRADE – Approach downgraded.': use the LNAV minima. | std | sourced | medium |
| ANN-078 | 02177-03b#system-messages | System message 'APR INACTV – Approach is not active.': an approach is loaded and still has to be activated when it is needed. | std | sourced | medium |
| ANN-079 | 02177-03b#system-messages | System message 'ARSPC AHEAD – Airspace ahead less than 10 minutes.': special use airspace will be entered within 10 minutes. | std | sourced | medium |
| ANN-080 | 02177-03b#system-messages | System message 'ARSPC NEAR – Airspace near – less than 2 nm.': special use airspace within 2 nm. | std | sourced | medium |
| ANN-081 | 02177-03b#system-messages | System message 'ARSPC NEAR – Airspace near and ahead.': special use airspace near and ahead. | std | sourced | medium |
| ANN-082 | 02177-03b#system-messages | System message 'AUDIO MANIFEST – Audio software mismatch, communication halted.': wrong software in the audio panel. | std | sourced | medium |
| ANN-083 | 02177-03b#system-messages | System message 'CHECK CRS – Database course for LOC1 / [LOC ID] is [CRS]°.': the selected course of LOC1 differs from the published one by more than 10 degrees. | std | sourced | medium |
| ANN-084 | 02177-03b#system-messages | System message 'CHECK CRS – Database course for LOC2 / [LOC ID] is [CRS]°.': the same for LOC2. | std | sourced | medium |
| ANN-085 | 02177-03b#system-messages | System message 'CNFG MODULE – PFD1 configuration module is inoperative.': the configuration module's backup memory has failed. | std | sourced | medium |
| ANN-088 | 02177-03b#system-messages | System message 'COM #[1, 2] INOP - CAL – Check COM calibration.': calibration version error. | std | sourced | medium |
| ANN-089 | 02177-03b#system-messages | System message 'COM #[1, 2] INOP - CRNT – Check COM current.': current is low. | std | sourced | medium |
| ANN-090 | 02177-03b#system-messages | System message 'COM #[1, 2] INOP - INTRL – Com internal fault.': internal fault. | std | sourced | medium |
| ANN-091 | 02177-03b#system-messages | System message 'COM #[1, 2] INOP - SYNTH – COM synthesizer lock fault.': synthesizer lock fault. | std | sourced | medium |
| ANN-092 | 02177-03b#system-messages | System message 'COM #[1, 2] INOP - VOLT – Check COM voltage.': voltage is low. | std | sourced | medium |
| ANN-093 | 02177-03b#system-messages | System message 'COM #[1, 2] REDUCED TX POWER – COM synthesizer lock fault.': reduced transmission power. | std | sourced | medium |
| ANN-094 | 02177-03b#system-messages | System message 'COM1 CONFIG – COM1 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-095 | 02177-03b#system-messages | System message 'COM1 PTT – COM1 push-to-talk key is stuck.': the switch does not come back after it was pressed; press it again (printed twice in the list). | std | sourced | medium |
| ANN-096 | 02177-03b#system-messages | System message 'COM1 RMT XFR – COM1 remote transfer key is stuck.': the transfer switch is stuck pressed. | std | sourced | medium |
| ANN-097 | 02177-03b#system-messages | System message 'COM1 MANIFEST – COM1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-098 | 02177-03b#system-messages | System message 'COM1 SERVICE – COM1 needs service. Return unit for repair.': failure found; COM1 may still work. | std | sourced | medium |
| ANN-099 | 02177-03b#system-messages | System message 'COM1 TEMP – COM1 over temp. Reducing transmitter power.': too hot; the transmitter works at reduced power. | std | sourced | medium |
| ANN-100 | 02177-03b#system-messages | System message 'COM2 CONFIG – COM2 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-101 | 02177-03b#system-messages | System message 'COM2 MANIFEST – COM2 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-102 | 02177-03b#system-messages | System message 'COM2 PTT – COM2 push-to-talk key is stuck.': the switch does not come back after it was pressed. | std | sourced | medium |
| ANN-103 | 02177-03b#system-messages | System message 'COM2 RMT XFR – COM2 remote transfer key is stuck.': the transfer switch is stuck pressed. | std | sourced | medium |
| ANN-104 | 02177-03b#system-messages | System message 'COM2 SERVICE – COM2 needs service. Return unit for repair.': failure found; COM2 may still work. | std | sourced | medium |
| ANN-105 | 02177-03b#system-messages | System message 'COM2 TEMP – COM2 over temp. Reducing transmitter power.': too hot; the transmitter works at reduced power. | std | sourced | medium |
| ANN-106 | 02177-03b#system-messages | System message 'CONFIRM BARO QFE – Confirm BARO QFE Reference Elevation': confirm the reference elevation. | std | sourced | medium |
| ANN-107 | 02177-03b#system-messages | System message 'COPILOT PRIM PTT KEYSTK – Copilot primary push-to-talk key is stuck.': the switch at the audio panel is stuck pressed. | std | sourced | medium |
| ANN-108 | 02177-03b#system-messages | System message 'COPILOT SEC PTT KEYSTK – Copilot secondary push-to-talk key is stuck.': the switch at the audio panel is stuck pressed. | std | sourced | medium |
| ANN-109 | 02177-03b#system-messages | System message 'DATA LOST – Pilot stored data was lost. Recheck settings.': the pilot profile is lost; the default profile and settings are used. | std | sourced | medium |
| ANN-110 | 02177-03b#system-messages | System message 'DATABASE CHANGE – Verify user modified procedures.': after a navigation database update a stored plan has procedures edited by hand. | std | sourced | medium |
| ANN-111 | 02177-03b#system-messages | System message 'DATABASE CHANGE – Verify stored airways.': after an update a stored plan has an airway that no longer agrees. | std | sourced | medium |
| ANN-112 | 02177-03b#system-messages | System message 'DATABASES EXPIRED – Restart avionics to activate standby databases.': a restart makes the standby databases active. | std | sourced | medium |
| ANN-113 | 02177-03b#system-messages | System message 'DATABASES MISMATCHED – Restart displays to correct mismatch.': the displays have different versions or regions. | std | sourced | medium |
| ANN-114 | 02177-03b#system-messages | System message 'DB ERR – Database error exists.': database verification error; reload. | std | sourced | medium |
| ANN-115 | 02177-03b#system-messages | System message 'DB MISMATCH – Navigation database mismatch. Xtalk is off.': the displays have different navigation databases; crossfill is off. | std | sourced | medium |
| ANN-116 | 02177-03b#system-messages | System message 'DB MISMATCH – Obstacle database mismatch.': the displays have different obstacle databases. | std | sourced | medium |
| ANN-117 | 02177-03b#system-messages | System message 'DB MISMATCH – Terrain database mismatch.': the displays have different terrain databases. | std | sourced | medium |
| ANN-118 | 02177-03b#system-messages | System message 'DIG GMA1 MANIFEST – DIG GMA 1 software mismatch, communication halted.': wrong software in the digital audio controller. | std | sourced | medium |
| ANN-120 | 02177-03b#system-messages | System message 'FAILED PATH – A data path has failed.': a data path to a display or an integrated avionics unit has failed. | std | sourced | medium |
| ANN-121 | 02177-03b#system-messages | System message 'FPL TRUNC – Flight plan has been truncated.': a new navigation database removed an obsolete approach or arrival of a stored plan. | std | sourced | medium |
| ANN-122 | 02177-03b#system-messages | System message 'FPL WPT LOCK – Flight plan waypoint is locked.': a stored plan has a waypoint no database has any more. | std | sourced | medium |
| ANN-123 | 02177-03b#system-messages | System message 'FPL WPT MOVE – Flight plan waypoint moved.': a waypoint's coordinates changed with a new database. | std | sourced | medium |
| ANN-124 | 02177-03b#system-messages | System message 'FS 510 MANIFEST – FS 510 software mismatch.': wrong software version. | std | sourced | medium |
| ANN-125 | 02177-03b#system-messages | System message 'FS510 CARD ERROR – FS510 not detected in MFD Bottom Slot.': the card of the wireless transceiver is no longer in its slot. | std | sourced | medium |
| ANN-126 | 02177-03b#system-messages | System message 'G/S1 FAIL – G/S1 is inoperative.': glideslope receiver 1 has failed. | std | sourced | medium |
| ANN-127 | 02177-03b#system-messages | System message 'G/S1 SERVICE – G/S1 needs service. Return unit for repair.': failure found; receiver 1 may still work. | std | sourced | medium |
| ANN-128 | 02177-03b#system-messages | System message 'G/S2 FAIL – G/S2 is inoperative.': glideslope receiver 2 has failed. | std | sourced | medium |
| ANN-129 | 02177-03b#system-messages | System message 'G/S2 SERVICE – G/S2 needs service. Return unit for repair.': failure found; receiver 2 may still work. | std | sourced | medium |
| ANN-130 | 02177-03b#system-messages | System message 'GDC1 MANIFEST – GDC1 software mismatch, communication halted.': wrong software in the air data and attitude unit. | std | sourced | medium |
| ANN-134 | 02177-03b#system-messages | System message 'GEA #1 CM INOP - COMM – Check GEA config module connection.': the configuration module's connection. | std | sourced | medium |
| ANN-135 | 02177-03b#system-messages | System message 'GEA #1 CM INOP - TEMP – Check GEA config module cooling.': the configuration module is too hot. | std | sourced | medium |
| ANN-136 | 02177-03b#system-messages | System message 'GEA #1 INOP - CAL – Check GEA rigging.': rigging. | std | sourced | medium |
| ANN-137 | 02177-03b#system-messages | System message 'GEA #1 INOP - CNFG – Check GEA software and configuration.': software configuration. | std | sourced | medium |
| ANN-138 | 02177-03b#system-messages | System message 'GEA #1 INOP - INTRL – GEA internal fault.': internal fault. | std | sourced | medium |
| ANN-139 | 02177-03b#system-messages | System message 'GEA #1 INOP - SENS – Check GEA configuration.': configuration error. | std | sourced | medium |
| ANN-140 | 02177-03b#system-messages | System message 'GEA #1 INOP - TEMP – Check GEA cooling arrangement.': too hot. | std | sourced | medium |
| ANN-141 | 02177-03b#system-messages | System message 'GEA #1 INOP - VOLT – Check GEA voltages.': voltage is low. | std | sourced | medium |
| ANN-142 | 02177-03b#system-messages | System message 'GEA #1 INSPECT REQD – Redundant power supply is not present.': the second source of power is missing. | std | sourced | medium |
| ANN-143 | 02177-03b#system-messages | System message 'GEA1 MANIFEST – GEA1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-144 | 02177-03b#system-messages | System message 'GEO LIMITS – AHRS1 too far North/South, no magnetic compass.': outside the geographical limits; the heading is invalid. | std | sourced | medium |
| ANN-145 | 02177-03b#system-messages | System message 'GFC MANIFEST – GFC software mismatch, communication halted.': wrong servo software or gains. | std | sourced | medium |
| ANN-146 | 02177-03b#system-messages | System message 'GIA #[1, 2] INOP - CRNT – Check GIA current.': current is low. | std | sourced | medium |
| ANN-147 | 02177-03b#system-messages | System message 'GIA #[1, 2] INOP - SERL – Check GIA Serial Communication.': communication does not work. | std | sourced | medium |
| ANN-148 | 02177-03b#system-messages | System message 'GIA #[1, 2] INOP - VOLT – Check GIA voltages.': voltage is low. | std | sourced | medium |
| ANN-149 | 02177-03b#system-messages | System message 'GIA #[1, 2] OVER TEMP – Check GIA temperature.': too hot. | std | sourced | medium |
| ANN-150 | 02177-03b#system-messages | System message 'GIA1 CONFIG – GIA1 audio config error. Config service req'd.': the settings for the audio are wrong. | std | sourced | medium |
| ANN-151 | 02177-03b#system-messages | System message 'GIA1 CONFIG – GIA1 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-152 | 02177-03b#system-messages | System message 'GIA1 COOLING – GIA1 temperature too low.': too cold; let the unit warm up. | std | sourced | medium |
| ANN-153 | 02177-03b#system-messages | System message 'GIA1 COOLING – GIA1 over temperature.': too hot. | std | sourced | medium |
| ANN-154 | 02177-03b#system-messages | System message 'GIA1 MANIFEST – GIA1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-155 | 02177-03b#system-messages | System message 'GIA1 SERVICE – GIA1 needs service. Return the unit for repair.': the self-test found a problem. | std | sourced | medium |
| ANN-156 | 02177-03b#system-messages | System message 'GIA2 CONFIG – GIA2 audio config error. Config service req'd.': the settings for the audio are wrong. | std | sourced | medium |
| ANN-157 | 02177-03b#system-messages | System message 'GIA2 CONFIG – GIA2 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-158 | 02177-03b#system-messages | System message 'GIA2 COOLING – GIA2 over temperature.': too hot. | std | sourced | medium |
| ANN-159 | 02177-03b#system-messages | System message 'GIA2 COOLING – GIA2 temperature too low.': too cold; let the unit warm up. | std | sourced | medium |
| ANN-160 | 02177-03b#system-messages | System message 'GIA2 MANIFEST – GIA2 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-161 | 02177-03b#system-messages | System message 'GIA2 SERVICE – GIA2 needs service. Return the unit for repair.': the self-test found a problem. | std | sourced | medium |
| ANN-162 | 02177-03b#system-messages | System message 'GMA1 AUX MANIFEST – GMA 1 AUX software mismatch, communication halted.': wrong software in the digital audio controller. | std | sourced | medium |
| ANN-163 | 02177-03b#system-messages | System message 'GMA1 CONFIG – GMA1 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-164 | 02177-03b#system-messages | System message 'GMA1 INSPECTION REQUIRED – Redundant power supply is not present.': the second source of power is missing. | std | sourced | medium |
| ANN-165 | 02177-03b#system-messages | System message 'GMA1 FAIL – GMA1 is inoperative.': the audio panel has failed. | std | sourced | medium |
| ANN-166 | 02177-03b#system-messages | System message 'GMA1 MANIFEST – GMA1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-167 | 02177-03b#system-messages | System message 'GMA1 SERVICE – GMA1 needs service. Return unit for repair.': the self-test found a problem; some functions may still work. | std | sourced | medium |
| ANN-168 | 02177-03b#system-messages | System message 'GMU1 MANIFEST – GMU1 software mismatch, communication halted.': wrong software in the magnetometer. | std | sourced | medium |
| ANN-169 | 02177-03b#system-messages | System message 'GPS #[1, 2] INOP - CAL – Calibration Fault.': calibration version error. | std | sourced | medium |
| ANN-170 | 02177-03b#system-messages | System message 'GPS #[1, 2] INSPECT RQRD - BATT – Check GPS Battery.': the receiver's battery. | std | sourced | medium |
| ANN-171 | 02177-03b#system-messages | System message 'GPS NAV LOST – Loss of GPS navigation. Enable GPS sensors.': enable the GPS sensors. | std | sourced | medium |
| ANN-172 | 02177-03b#system-messages | System message 'GPS NAV LOST – Loss of GPS navigation. GPS fail.': GPS failure. | std | sourced | medium |
| ANN-173 | 02177-03b#system-messages | System message 'GPS NAV LOST – Loss of GPS navigation. Position error.': position error. | std | sourced | medium |
| ANN-174 | 02177-03b#system-messages | System message 'GPS1 SERVICE – GPS1 needs service. Return unit for repair.': failure found; the receiver may still work. | std | sourced | medium |
| ANN-175 | 02177-03b#system-messages | System message 'GPS2 SERVICE – GPS2 needs service. Return unit for repair.': failure found; the receiver may still work. | std | sourced | medium |
| ANN-176 | 02177-03b#system-messages | System message 'GRS1 MANIFEST – GRS1 software mismatch, communication halted.': wrong software in the attitude unit. | std | sourced | medium |
| ANN-179 | 02177-03b#system-messages | System message 'GTX1 MANIFEST – GTX1 software mismatch, communication halted.': wrong software in the transponder. | std | sourced | medium |
| ANN-180 | 02177-03b#system-messages | System message 'HDG FAULT – AHRS1 magnetometer fault has occurred.': the heading is invalid; GPS stands in. | std | sourced | medium |
| ANN-181 | 02177-03b#system-messages | System message 'HOLD EXPIRED – Holding EFC time expired.': the expect-further-clearance time of a user hold has passed. | std | sourced | medium |
| ANN-182 | 02177-03b#system-messages | System message 'HW MISMATCH – GIA hardware mismatch. GIA1 communication halted.': only one of the two units can use SBAS. | std | sourced | medium |
| ANN-183 | 02177-03b#system-messages | System message 'HW MISMATCH – GIA hardware mismatch. GIA2 communication halted.': the same for the second unit. | std | sourced | medium |
| ANN-184 | 02177-03b#system-messages | System message 'INSIDE ARSPC – Inside airspace.': the aircraft flies in that airspace. | std | sourced | medium |
| ANN-186 | 02177-03b#system-messages | System message 'LOCKED FPL – Cannot navigate locked flight plan.': the plan being activated has a locked waypoint. | std | sourced | medium |
| ANN-187 | 02177-03b#system-messages | System message 'LOI – GPS integrity lost. Crosscheck with other NAVS.': integrity too low for the phase of flight. | std | sourced | medium |
| ANN-188 | 02177-03b#system-messages | System message 'LOSS OF GPS NAVIGATION – Poor Satellite Coverage.': too few satellites. | std | sourced | medium |
| ANN-191 | 02177-03b#system-messages | System message 'LRG MAG VAR – Verify all course angles.': near the magnetic poles; shown courses may be wrong by more than 2°. | std | sourced | medium |
| ANN-192 | 02177-03b#system-messages | System message 'LRU CARD1 ERR – LRU card 1 is invalid.': the card in the top slot is invalid. | std | sourced | medium |
| ANN-193 | 02177-03b#system-messages | System message 'LRU CARD1 REM – LRU card 1 was removed. Reinsert card.': the card was taken from the top slot. | std | sourced | medium |
| ANN-194 | 02177-03b#system-messages | System message 'LRU CARD2 ERR – LRU card 2 is invalid.': the card in the bottom slot is invalid. | std | sourced | medium |
| ANN-195 | 02177-03b#system-messages | System message 'LRU CARD2 REM – LRU card 2 was removed. Reinsert card.': the card was taken from the bottom slot. | std | sourced | medium |
| ANN-196 | 02177-03b#system-messages | System message 'LRU CARD3 ERR – LRU card 3 is invalid.': the internal card is invalid. | std | sourced | medium |
| ANN-197 | 02177-03b#system-messages | System message 'LRU CARD3 REM – LRU card 3 was removed. Reinsert card.': the internal card was taken out. | std | sourced | medium |
| ANN-198 | 02177-03b#system-messages | System message 'LRU CONFIG – LRU config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-199 | 02177-03b#system-messages | System message 'LRU COOLING – LRU has poor cooling. Reducing power usage.': too hot; the display is dimmed. | std | sourced | medium |
| ANN-200 | 02177-03b#system-messages | System message 'LRU DB ERR – LRU multiple database errors exists.': more than one database failed. | std | sourced | medium |
| ANN-201 | 02177-03b#system-messages | System message 'LRU DB ERR – LRU obstacle database error exists.': the obstacle database failed. | std | sourced | medium |
| ANN-202 | 02177-03b#system-messages | System message 'LRU DB ERR – LRU terrain database error exists.': the terrain database failed. | std | sourced | medium |
| ANN-203 | 02177-03b#system-messages | System message 'LRU DB ERR – LRU terrain database missing.': present on another unit, missing here. | std | sourced | medium |
| ANN-204 | 02177-03b#system-messages | System message 'LRU FAN FAIL – LRU internal fan failure. Unit needs service.': the fan has failed. | std | sourced | medium |
| ANN-205 | 02177-03b#system-messages | System message 'LRU REPLACEMENT – [LRU name].': a unit was replaced. | std | sourced | medium |
| ANN-206 | 02177-03b#system-messages | System message 'LRU SERVICE – LRU needs service. Return unit for repair.': the self-test found a problem. | std | sourced | medium |
| ANN-207 | 02177-03b#system-messages | System message 'LRU SOFTWARE – LRU mismatch, communication halted.': different software versions. | std | sourced | medium |
| ANN-208 | 02177-03b#system-messages | System message 'LRU TERRAIN DSP – LRU Terrain awareness display unavailable.': a terrain or obstacle database needed for the alerting is missing or invalid. | std | sourced | medium |
| ANN-209 | 02177-03b#system-messages | System message 'LRU VOLTAGE – LRU has low voltage. Reducing power usage.': voltage is low. | std | sourced | medium |
| ANN-210 | 02177-03b#system-messages | System message 'MANIFEST – MFD1 software mismatch, communication halted.': wrong software in a display. | std | sourced | medium |
| ANN-211 | 02177-03b#system-messages | System message 'MANIFEST – PFD1 software mismatch, communication halted.': wrong software in a display. | std | sourced | medium |
| ANN-212 | 02177-03b#system-messages | System message 'MFD SOFTWARE – MFD mismatch, communication halted.': different software versions. | std | sourced | medium |
| ANN-213 | 02177-03b#system-messages | System message 'MFD TERRAIN DSP – MFD Terrain awareness display unavailable.': a terrain or obstacle database is missing or invalid. | std | sourced | medium |
| ANN-214 | 02177-03b#system-messages | System message 'MFD1 BACKLIGHT CALIBRATION – MFD1 calibration. Return for repair.': backlight calibration missing or invalid. | std | sourced | medium |
| ANN-215 | 02177-03b#system-messages | System message 'MFD1 CARD1 ERR – MFD1 card 1 is invalid.': top slot. | std | sourced | medium |
| ANN-216 | 02177-03b#system-messages | System message 'MFD1 CARD1 REM – MFD1 card 1 was removed. Reinsert card.': top slot. | std | sourced | medium |
| ANN-217 | 02177-03b#system-messages | System message 'MFD1 CARD2 ERR – MFD1 card 2 is invalid.': bottom slot. | std | sourced | medium |
| ANN-218 | 02177-03b#system-messages | System message 'MFD1 CARD2 REM – MFD1 card 2 was removed. Reinsert card.': bottom slot. | std | sourced | medium |
| ANN-219 | 02177-03b#system-messages | System message 'MFD1 CARD3 ERR – MFD1 card 3 is invalid.': internal card. | std | sourced | medium |
| ANN-220 | 02177-03b#system-messages | System message 'MFD1 CARD3 REM – MFD1 card 3 was removed. Reinsert card.': internal card. | std | sourced | medium |
| ANN-221 | 02177-03b#system-messages | System message 'MFD1 CONFIG – MFD1 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-222 | 02177-03b#system-messages | System message 'MFD1 COOLING – MFD1 has poor cooling. Reducing power usage.': too hot; the display is dimmed. | std | sourced | medium |
| ANN-223 | 02177-03b#system-messages | System message 'MFD1 DB ERR – MFD1 multiple database errors exists.': more than one database failed. | std | sourced | medium |
| ANN-224 | 02177-03b#system-messages | System message 'MFD1 DB ERR – MFD1 obstacle database missing.': present on another unit, missing here. | std | sourced | medium |
| ANN-225 | 02177-03b#system-messages | System message 'MFD1 DB ERR – MFD1 terrain database missing.': present on another unit, missing here. | std | sourced | medium |
| ANN-226 | 02177-03b#system-messages | System message 'MFD1 KEYSTK – MFD1 [key name] is stuck.': a bezel key is stuck. | std | sourced | medium |
| ANN-227 | 02177-03b#system-messages | System message 'MFD1 MANIFEST – MFD1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-228 | 02177-03b#system-messages | System message 'MFD1 SERVICE – MFD1 needs service. Return unit for repair.': the self-test found a problem. | std | sourced | medium |
| ANN-229 | 02177-03b#system-messages | System message 'MFD1 VOLTAGE – MFD1 has low voltage. Reducing power usage': voltage is low. | std | sourced | medium |
| ANN-230 | 02177-03b#system-messages | System message 'NAV #[1-2] INOP - CAL – Check NAV calibration.': calibration version error. | std | sourced | medium |
| ANN-231 | 02177-03b#system-messages | System message 'NAV #[1-2] INOP - CONFIG – Check NAV Software and Config.': settings differ from the backup memory. | std | sourced | medium |
| ANN-232 | 02177-03b#system-messages | System message 'NAV #[1-2] INOP - INTRL – NAV internal fault.': internal fault. | std | sourced | medium |
| ANN-233 | 02177-03b#system-messages | System message 'NAV #[1-2] INOP - SERL – Check NAV Serial Communication.': communication does not work. | std | sourced | medium |
| ANN-234 | 02177-03b#system-messages | System message 'NAV #[1-2] INOP - SYNTH – NAV synthesizer lock fault.': synthesizer lock fault. | std | sourced | medium |
| ANN-235 | 02177-03b#system-messages | System message 'NAV1 MANIFEST – NAV1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-236 | 02177-03b#system-messages | System message 'NAV1 RMT XFR – NAV1 remote transfer key is stuck.': the transfer switch is stuck pressed. | std | sourced | medium |
| ANN-237 | 02177-03b#system-messages | System message 'NAV1 SERVICE – NAV1 needs service. Return unit for repair.': failure found; the receiver may still work. | std | sourced | medium |
| ANN-238 | 02177-03b#system-messages | System message 'NAV2 MANIFEST – NAV2 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-239 | 02177-03b#system-messages | System message 'NAV2 RMT XFR – NAV2 remote transfer key is stuck.': the transfer switch is stuck pressed. | std | sourced | medium |
| ANN-240 | 02177-03b#system-messages | System message 'NAV2 SERVICE – NAV2 needs service. Return unit for repair.': failure found; the receiver may still work. | std | sourced | medium |
| ANN-241 | 02177-03b#system-messages | System message 'NON-MAGNETIC UNITS– Non-magnetic NAV ANGLE display units are active.': the navigation angle was not magnetic at power-on. | std | sourced | medium |
| ANN-242 | 02177-03b#system-messages | System message 'NON WGS84 WPT – Do not use GPS for navigation to [xxxx]': the waypoint's position is not of the WGS84 datum. | std | sourced | medium |
| ANN-244 | 02177-03b#system-messages | System message 'PFD1 BACKLIGHT CALIBRATION – PFD1 calibration lost. Return for repair.': backlight calibration missing or invalid. | std | sourced | medium |
| ANN-245 | 02177-03b#system-messages | System message 'PFD1 CONFIG – PFD1 config error. Config service req'd.': settings differ from the backup memory (printed twice in the list). | std | sourced | medium |
| ANN-246 | 02177-03b#system-messages | System message 'PFD1 COOLING – PFD1 has poor cooling. Reducing power usage.': too hot; the display is dimmed. | std | sourced | medium |
| ANN-247 | 02177-03b#system-messages | System message 'PFD1 CARD1 ERR – PFD1 card 1 is invalid.': top slot. | std | sourced | medium |
| ANN-248 | 02177-03b#system-messages | System message 'PFD1 CARD2 ERR – PFD1 card 2 is invalid.': bottom slot. | std | sourced | medium |
| ANN-249 | 02177-03b#system-messages | System message 'PFD1 CARD3 ERR – PFD1 card 3 is invalid.': internal card. | std | sourced | medium |
| ANN-250 | 02177-03b#system-messages | System message 'PFD1 CARD1 REM – PFD1 card 1 was removed. Reinsert card.': top slot. | std | sourced | medium |
| ANN-251 | 02177-03b#system-messages | System message 'PFD1 CARD2 REM – PFD1 card 2 was removed. Reinsert card.': bottom slot. | std | sourced | medium |
| ANN-252 | 02177-03b#system-messages | System message 'PFD1 CARD3 REM – PFD1 card 3 was removed. Reinsert card.': internal card. | std | sourced | medium |
| ANN-253 | 02177-03b#system-messages | System message 'PFD1 DB ERR – PFD1 multiple database errors exists.': more than one database failed; reload. | std | sourced | medium |
| ANN-254 | 02177-03b#system-messages | System message 'PFD1 DB ERR – PFD1 obstacle database missing.': present on another unit, missing here. | std | sourced | medium |
| ANN-255 | 02177-03b#system-messages | System message 'PFD1 DB ERR – PFD1 terrain database missing.': present on another unit, missing here. | std | sourced | medium |
| ANN-256 | 02177-03b#system-messages | System message 'PFD1 KEYSTK – PFD1 [key name] is stuck.': a bezel key is stuck. | std | sourced | medium |
| ANN-257 | 02177-03b#system-messages | System message 'PFD1 MANIFEST – PFD1 software mismatch, communication halted.': wrong software. | std | sourced | medium |
| ANN-258 | 02177-03b#system-messages | System message 'PFD1 SERVICE – PFD1 needs service. Return unit for repair.': the self-test found a problem. | std | sourced | medium |
| ANN-259 | 02177-03b#system-messages | System message 'PFD1 TERRAIN DSP – PFD1 Terrain awareness display unavailable.': a terrain or obstacle database is missing or invalid. | std | sourced | medium |
| ANN-260 | 02177-03b#system-messages | System message 'PFD1 VOLTAGE – PFD1 has low voltage. Reducing power usage': voltage is low. | std | sourced | medium |
| ANN-261 | 02177-03b#system-messages | System message 'SCHEDULER [#] – <message>.': a reminder with the pilot's own text. | std | sourced | medium |
| ANN-262 | 02177-03b#system-messages | System message 'SLCT FREQ – Select appropriate frequency for approach.': load the approach's frequency into the navigation receiver. | std | sourced | medium |
| ANN-263 | 02177-03b#system-messages | System message 'SLCT MAG– Select MAGNETIC NAV ANGLE display units.': set the navigation angle to magnetic. | std | sourced | medium |
| ANN-264 | 02177-03b#system-messages | System message 'SLCT NAV – Select NAV on CDI for approach.': set the CDI to the right receiver. | std | sourced | medium |
| ANN-265 | 02177-03b#system-messages | System message 'SLCT NON-MAG– Select alternate NAV ANGLE display units.': set the navigation angle to true. | std | sourced | medium |
| ANN-266 | 02177-03b#system-messages | System message 'STEEP TURN – Steep turn ahead.': a turn of more than 90 degrees of direction is 15 seconds ahead. | std | sourced | medium |
| ANN-273 | 02177-03b#system-messages | System message 'SVT DISABLED – Out of available terrain region.': synthetic vision is off: outside the terrain database. | std | sourced | medium |
| ANN-274 | 02177-03b#system-messages | System message 'SVT DISABLED – Terrain DB resolution too low.': synthetic vision is off: the terrain database is too coarse. | std | sourced | medium |
| ANN-275 | 02177-03b#system-messages | System message 'SW MISMATCH – GDU software version mismatch. Xtalk is off.': the displays have different software. | std | sourced | medium |
| ANN-276 | 02177-03b#system-messages | System message 'SYSTEM CONFIG – SYSTEM config error. Config service req'd.': the settings have become different, which was not to be expected. | std | sourced | medium |
| ANN-277 | 02177-03b#system-messages | System message 'TERRAIN AUD CFG – Trn Awareness audio config error. Service req'd.': terrain alerting is off: audio configuration. | std | sourced | medium |
| ANN-278 | 02177-03b#system-messages | System message 'TERRAIN DISABLED – Terrain Awareness DB resolution too low.': terrain alerting is off: the database is too coarse. | std | sourced | medium |
| ANN-279 | 02177-03b#system-messages | System message 'TIMER EXPIRD – Timer has expired.': a timer has run out. | std | sourced | medium |
| ANN-280 | 02177-03b#system-messages | System message 'TRAFFIC FAIL – Traffic device has failed.': no data from the traffic system. | std | sourced | medium |
| ANN-281 | 02177-03b#system-messages | System message 'TRN AUD FAIL – Trn Awareness audio source unavailable': no terrain voices. | std | sourced | medium |
| ANN-282 | 02177-03b#system-messages | System message 'UNABLE V WPT – Can't reach current vertical waypoint.': to reach it, path angle or vertical speed would have to be greater than the largest allowed; the next one is taken. | std | sourced | medium |
| ANN-283 | 02177-03b#system-messages | System message 'VNV UNAVAILABLE – Excessive crosstrack error.': the vertical deviation is invalid. Limit as in PFD-083 | std | sourced | medium |
| ANN-284 | 02177-03b#system-messages | System message 'VNV UNAVAILABLE – Excessive track angle error.': the vertical deviation is invalid. Limit as in PFD-083 | std | sourced | medium |
| ANN-285 | 02177-03b#system-messages | System message 'VNV UNAVAILABLE – Parallel course selected.': the vertical deviation is invalid. | std | sourced | medium |
| ANN-286 | 02177-03b#system-messages | System message 'VNV UNAVAILABLE – Unsupported leg type in flight plan.': a procedure turn, vector or such a leg lies before the active vertical waypoint. | std | sourced | medium |
| ANN-287 | 02177-03b#system-messages | System message 'WPT ARRIVAL – Arriving at waypoint -[xxxx]': arriving at the waypoint named. | std | sourced | medium |
| ANN-288 | 02177-03b#system-messages | System message 'XPDR1 ADS-B 1090 – Datalinik: ADS-B 1090 receiver has failed.': the 1090 receiver has failed ('Datalinik' as printed). | std | sourced | medium |
| ANN-289 | 02177-03b#system-messages | System message 'XPDR1 ADS-B NO POS – Transponder: ADS-B is not transmitting position.': the transponder has no position. | std | sourced | medium |
| ANN-290 | 02177-03b#system-messages | System message 'XPDR1 ADS-B NO TX – Transponder: ADS-B out has failed.': ADS-B out does not work. | std | sourced | medium |
| ANN-291 | 02177-03b#system-messages | System message 'XPDR1 ADS-B TRFC – Transponder: ADS-B traffic has failed': no traffic information. | std | sourced | medium |
| ANN-292 | 02177-03b#system-messages | System message 'XPDR1 ADS-B UAT – Datalink: ADS-B in UAT receiver has failed.': the UAT receiver has failed. | std | sourced | medium |
| ANN-293 | 02177-03b#system-messages | System message 'XPDR1 CONFIG – XPDR1 config error. Config service req'd.': settings differ from the backup memory. | std | sourced | medium |
| ANN-294 | 02177-03b#system-messages | System message 'XPDR1 CSA FAIL – Traffic: ADS-B In traffic alerting has failed.': no ADS-B traffic alerts. | std | sourced | medium |
| ANN-295 | 02177-03b#system-messages | System message 'XPDR1 FAIL – XPDR1 is inoperative.': no communication with the transponder. | std | sourced | medium |
| ANN-296 | 02177-03b#system-messages | System message 'XPDR1 FAULT – Datalink: ADS-B in has failed.': no ADS-B information. | std | sourced | medium |
| ANN-297 | 02177-03b#system-messages | System message 'XPDR1 FIS-B WX – Datalink: FIS-B Weather has failed.': no FIS-B weather. | std | sourced | medium |
| ANN-298 | 02177-03b#system-messages | System message 'XPDR1 GND TEST – Transponder: Ground test mode active.': ground test. | std | sourced | medium |
| ANN-299 | 02177-03b#system-messages | System message 'XPDR1 OVER TEMP – Transponder: Transponder over temp.': too hot; reduced power. | std | sourced | medium |
| ANN-300 | 02177-03b#system-messages | System message 'XPDR1 PRES ALT – Transponder: ADS-B no pressure altitude.': no pressure altitude. | std | sourced | medium |
| ANN-301 | 02177-03b#system-messages | System message 'XPDR1 SERVICE – XPDR1 needs service. Return unit for repair.': service when possible. | std | sourced | medium |
| ANN-302 | 02177-03b#system-messages | System message 'XPDR1 TEST MODE – Transponder: Test mode active.': test mode. | std | sourced | medium |
| ANN-303 | 02177-03b#system-messages | System message 'XPDR1 UNDER TEMP – Transponder: Transponder under temp.': too cold; reduced power. | std | sourced | medium |
| ANN-304 | 02177-03b#system-messages | System message 'XTALK ERROR – A flight display crosstalk error has occurred.': the two displays do not communicate. | std | sourced | medium |
| ANN-305 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'ADC MISCOMPARE': air data of a unit out of tolerance against the others. | std | sourced | medium |
| ANN-306 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'ADC MISSING': air data of a unit are missing. | std | sourced | medium |
| ANN-307 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'AHRS 1/2: Magnetic model outdated': on the ground: the magnetic model must be updated. | std | sourced | medium |
| ANN-308 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'AHRS MISCOMPARE': attitude data of a unit out of tolerance against the others. | std | sourced | medium |
| ANN-309 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'AHRS MISSING': attitude data of a unit are missing. | std | sourced | medium |
| ANN-310 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'AHRS 1/2 not receiving GPS aiding': no GPS data although configured. | std | sourced | medium |
| ANN-311 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Backlight calibration lost': on the ground: the calibration cannot be read. | std | sourced | medium |
| ANN-312 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Battery operation warning': battery fault; the battery is unavailable. | std | sourced | medium |
| ANN-313 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Battery unavailable: Capacity test': the capacity test is overdue or failed. | std | sourced | medium |
| ANN-314 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Battery unavailable: Communication lost': communication with the battery is lost. | std | sourced | medium |
| ANN-315 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Battery warning: Charge inhibited': a fault inhibits charging. | std | sourced | medium |
| ANN-316 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'GPS 1/2 inoperative': the GPS source named failed or is not received. | std | sourced | medium |
| ANN-317 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Key Stuck: Key knob is stuck': a knob is stuck down. | std | sourced | medium |
| ANN-318 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Max Temp Exceeded': the expansion board is too hot. | std | sourced | medium |
| ANN-319 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service required': on the ground only: the unit needs service. | std | sourced | medium |
| ANN-320 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 1 of 8: an attitude unit reports that it receives no air data. | std | sourced | medium |
| ANN-321 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 2 of 8: an air data unit reports a configuration error. | std | sourced | medium |
| ANN-322 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 3 of 8: an air data unit reports that static error correction is configured though none is expected. | std | sourced | medium |
| ANN-323 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 4 of 8: on the ground: interfaced units have different software versions. | std | sourced | medium |
| ANN-324 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 5 of 8: the SDI check has failed. | std | sourced | medium |
| ANN-325 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 6 of 8: on the ground: the configuration checksum of an attitude or air data unit differs from the stored one. | std | sourced | medium |
| ANN-326 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 7 of 8: on the ground only: an internal fault was found but the unit goes on working. | std | sourced | medium |
| ANN-327 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'Service soon': cause 8 of 8: on the ground: an external unit reports that its configuration module needs service. | std | sourced | medium |
| ANN-328 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'System is in Battery Mode': the instrument runs on its battery. | std | sourced | medium |
| ANN-329 | 02177-03b#standby-adi-gi-275-system-messages | Standby instrument message 'USB and WiFi Unavailable': on the internal battery these are switched off. | std | sourced | medium |
| ANN-330 | 02765-04r3#s5-1-1 | The message 'FAILED PATH' stays in the list until the next power cycle, also when it was read and the path works again. A new flight counts as a power cycle: assumed, ANN-343. | std | sourced | medium |
| ANN-331 | 02177-03b#fig-a-2, 02177-03b#caution-annunciations | Caution 'LOW FUEL L-R': single chime; stands in one line instead of the cautions of both tanks (ANN-033, ANN-034) while both are low. | std | derived | high |
| ANN-332 | 02177-03b#warning-annunciations, 02177-03b#s3-1-oil-pressure-and-temperature-gauges | The crew alert for the oil pressure comes when the pointer stands in either red band of its gauge. There is none for the oil temperature. | std | derived | medium |
| ANN-333 | 02177-03b#warning-annunciations | The crew alerts for the voltage go by the main bus: low below 24.5 volts, high from 31.5 volts on. | std | assumed | medium |
| ANN-334 | 02177-03b#caution-annunciations, 02177-03b#s3-1-fuel-quantity | A tank counts as low once its pointer stood in the amber or the red band for 60 seconds, and no longer once it stood above them for 60 seconds. | std | assumed | medium |
| ANN-335 | 02177-03b#caution-annunciations | The crew alert for the standby battery comes when it gives more than half an ampere. | std | assumed | medium |
| ANN-336 | 02177-03b#cas-message-prioritization | Every crew alert but that of a tank comes at once, and ends when its value was within the limits for 5 seconds. The alerts for a low and a high voltage end each other at once. | std | assumed | medium |
| ANN-337 | 02177-03b#cas-message-prioritization | What a sensor tells for the first time within 10 seconds after the power has come counts as there when the system was powered: its alert comes at once and is acknowledged. What it tells first later is a new alert. A new flight counts as new power: no alert stays from the one before. | std | assumed | medium |
| ANN-338 | 02177-03b#cas-message-prioritization | A new advisory stands inverse until the softkey of the alerts is pressed for the next time, whatever stands on it. | std | assumed | medium |
| ANN-339 | 02177-03b#annunciations-and-alerts | The line between acknowledged and other alerts is drawn wherever one of either kind stands above one of the other. | std | assumed | medium |
| ANN-340 | 02177-03b#annunciations-and-alerts | The crew alert window goes back to its top when an alert comes that waits for the crew. | std | assumed | medium |
| ANN-341 | 02177-03b#annunciations-and-alerts | While several kinds wait, the softkey says WARNING before CAUTION before Message; a press acknowledges what it says, and with WARNING or CAUTION neither opens nor closes the window of the messages. | std | assumed | medium |
| ANN-342 | 02177-03b#warnings-cautions-and-notes, 02177-03b#system-messages | The geographical limits of the message 'GEO LIMITS': north of 72 degrees north and south of 70 degrees south everywhere; north of 65 north from 75 to 120 west; north of 70 north from 70 to 128 west and from 85 to 114 east; south of 55 south from 120 to 165 east. | std | derived | medium |
| ANN-343 | 02177-03b#annunciations-and-alerts | A system message about a unit comes when its cause has held for 3 seconds, and anew each time that this happens. Once read it leaves when the softkey closes the window, or with its cause if that still holds then; another window that takes the place of this one leaves it there. What was never told since the power came is not lost and makes no message. A message that names a localizer comes anew for another one, and for a course that is, in whole degrees, more than 1 degree away from the one that it names. A new flight counts as new power: no message about a unit stays from the one before. | std | assumed | medium |
| ANN-344 | 02177-03b#annunciations-and-alerts | Order of the messages: those about units first, then those that the crew has scheduled, then that of the timer. Among those about units: heading, airspeed and position, then the radios, then the transponder, then the data path, then the north of the directions, then the steep turn, then the airspaces in the order of their list, then the arrival, then what the units report of themselves, in the order of the table of alerts. | std | assumed | medium |
| ANN-345 | 02765-04r3#s5-1-1, 02177-03b#system-messages | The message 'FAILED PATH' comes when a unit that was heard is silent: attitude and heading, air data, satellite receiver, a radio, the transponder or the unit that hears the engine. | std | assumed | medium |
| ANN-350 | 02177-03b#fig-a-1, 02177-03b#fig-a-2 | The crew alert window has the room below it that its lines need, and lies over the window of the lower right corner: from the third alert on it covers the right end of that one's title. | std | assumed | medium |
| ANN-351 | 02177-03b#cas-message-prioritization, 02177-03b#fig-a-1 | A press of the 'Message' softkey acknowledges the messages that stand or stood in the open window, and no other. Where one waits that did not, the window goes to the first of them, and acknowledges it with those that come into sight beside it. While others still wait the softkey stays 'Message', and the next press goes on to them. The window has room for three messages, and the knob scrolls it only as far as the selected one needs. | std | assumed | medium |
| ANN-352 | 02177-03b#system-messages | What a unit reports of itself and no reading tells, such as wrong software, wrong settings, heat or that it needs service, has its message as soon as it is reported, and anew when it is reported again after it was over. Otherwise it goes as in ANN-343. With new power and with a new flight what is still reported has its message anew. The message says only what is reported; what the unit then no longer does, its readings tell. | std | assumed | medium |
| ANN-353 | 02177-03b#system-messages | A fault that comes with the readings of a unit has the message whose words say the same of that unit. One for which the list has no such words has none. It is over when the unit does not report it for as long as the core lets a report count. | std | assumed | medium |
| ANN-354 | 02177-03b#audio-alerting-system-test, 02177-03b#s1-1-line-replaceable-units-lru | For the sounds the first integrated avionics unit has failed when the first COM and the first NAV radio, which are both in it, have both failed: they say so, or were heard and are no longer. This holds whether or not the display on the left works. | std | derived | high |
| ANN-355 | 02177-03b#audio-alerting-system-test, 02177-03b#annunciations-and-alerts | The chime of a warning has four notes and begins every 1.5 seconds, and it ends at once when the warning is acknowledged; that of a caution has one note; the tone of the selected altitude lasts one second. All are quieter than the voice, which is heard together with them. | std | assumed | low |
| ANN-356 | 02177-03b#testing-the-system-annunciation-tone | The tone that the crew tests is that of a caution, once for each press. | std | assumed | low |
| ANN-357 | 02177-03b#system-messages | The three messages about an approach come in the air within 15 nautical miles of its final fix: `APR INACTV` on the way towards the fix, while no leg of the approach in the plan is flown, and once for as long as the airplane stays there without flying one; `SLCT FREQ` while no NAV radio is tuned to the localizer of the approach that is flown; `SLCT NAV` while one is and the course comes from elsewhere, before the fix only once the localizer has been the source. An approach by a VOR has neither of these two. On the missed approach there is none | std | assumed | medium |
| DBM-001 | 02177-03b#s8-12-cycle-number-and-revision | The deck holds these databases: navigation, basemap land, terrain, obstacle, taxi diagrams, airport directory, government charts, commercial charts, IFR/VFR charts, checklist. | std | sourced | low |
| DBM-002 | 02177-03b#s8-12-cycle-number-and-revision | Expired data can still be viewed until the disables date. | std | sourced | medium |
| DBM-003 | 02177-03b#tab-8-7 | The power-up page tells the state of each chart database in one of four texts below the line 'FliteCharts Data:' (table 8-7, pictures only; the meanings are our reading): 'N/A' (white), none installed or no date. | std | derived | low |
| DBM-004 | 02177-03b#s8-12-cycle-number-and-revision | Second text: 'Expires DD-MMM-YYYY' (white): the data are current. | std | sourced | low |
| DBM-005 | 02177-03b#s8-12-cycle-number-and-revision | Third text: 'Disables DD-MMM-YYYY' (white): past the expiration, still viewable until that date (our reading). | std | derived | low |
| DBM-006 | 02177-03b#s8-12-cycle-number-and-revision | Fourth text: 'Disabled', with the line above it, in amber: no longer viewable. | std | sourced | low |
| DBM-007 | 02177-03b#fig-8-72 | The power-up page lists, each with its icon and a second line below: the aircraft ('System 2501.11'), 'Checklist File:', 'Basemap Land:', 'SafeTaxi Data:', 'Terrain Data:', 'Obstacle Data:', 'Navigation Data:', 'Apt Directory:', 'ChartView Data:' (if installed), 'FliteCharts Data:', 'IFR/VFR charts:', 'Crew Profile:' (figure 8-72). | std | sourced | low |
| DBM-008 | 02177-03b#s8-11 | Second lines of that list: basemap and terrain a version number ('5.16', '3.00'), IFR/VFR charts 'Date: 31-DEC-2020', the crew profile 'DEFAULT PROFILE', the others 'Expires 25-FEB-2021'; an expired one stands in amber with its title (navigation in the picture). | std | sourced | low |
| DBM-009 | 02177-03b#s8-11 | Foot of the power-up page: at the left 'All map and terrain data provided is only to be used as a general reference to aid in situational awareness.', at the right 'Press ENT or rightmost softkey to continue'. | std | sourced | low |
| DBM-010 | 02177-03b#s8-12-cycle-number-and-revision | White text means current; amber text, such as 'Chart data is out of date!' or 'FliteCharts Data: Disabled', means expired and no longer viewable. | std | sourced | medium |
| DBM-011 | 02177-03b#s8-12-cycle-number-and-revision | 'Aux - System Status' shows for each database region, cycle number, and the dates 'Effective', 'Expires', 'Disables'; white inside the period, amber outside it. | std | sourced | medium |
| DBM-012 | 02177-03b#s8-12-viewing-database-information | The softkeys 'MFD1 DB' and 'PFD1 DB' of 'Aux - System Status' choose the display whose databases the window shows. | std | sourced | low |
| DBM-013 | 02177-03b#s8-12-viewing-database-information | The window scrolls with the FMS knob or ENT while the cursor flashes in it. | std | sourced | low |
| DBM-014 | 02177-03b#s8-12-cycle-number-and-revision | The softkey of a function without a valid database is subdued. | std | sourced | medium |
| DBM-015 | 02177-03b#s8-12-yyii | Cycle number YYII: two digits of the year, two of the issue in that year (05 is the fifth). | std | sourced | low |
| DBM-016 | 02177-03b#s8-12-yyti | Cycle number YYTI: two digits of the year, a letter for the type of database, one digit for the issue. | std | sourced | low |
| DBM-017 | 02177-03b#s8-12-yyii | Table 8-8: navigation, YYII, 28 days. | std | sourced | low |
| DBM-018 | 02177-03b#s8-12-yyii | Table 8-8: basemap land, YYMI, no cycle. | std | sourced | low |
| DBM-019 | 02177-03b#s8-12-yyti | Table 8-8: terrain, YYTI, no cycle. | std | sourced | low |
| DBM-020 | 02177-03b#s8-12-yyii | Table 8-8: obstacle, YYBI, 56 days. | std | sourced | low |
| DBM-021 | 02177-03b#tab-8-8 | Table 8-8: taxi diagrams, YYSI, 56 days. | std | sourced | low |
| DBM-022 | 02177-03b#tab-8-8 | Table 8-8: airport directory, YYDI, 56 days. | std | sourced | low |
| DBM-023 | 02177-03b#tab-8-8 | Table 8-8: government charts, YYII, 28 days. | std | sourced | low |
| DBM-025 | 02177-03b#tab-8-8 | Table 8-8: IFR/VFR charts, YYII, 56 days. | std | sourced | low |
| DBM-026 | 02177-03b#s8-12-yyii | Each database has its icon: magenta round with a needle (navigation), blue and red shield '80' (basemap), red and yellow peaks (terrain), white mast (obstacle), black 'A' and arrow on yellow (taxi), blue books (directory), sheet with green edge (charts), folded map (IFR/VFR charts). | std | sourced | low |
| DBM-027 | 02177-03b#s8-13-datalink-troubleshooting, 02765-04r3#s5-1 | 'Aux - System Status', window 'LRU Information', lists each unit with 'Status', 'Serial Number' and 'Version'; a green check mark is good, a red 'X' failed. The red X also stands when the display cannot reach the unit. | std | sourced | low |
| DBM-028 | 02177-03b#s8-13 | The page shows further windows: 'Airframe' (airframe, software version, configuration ID, part number, system ID, checklist) and 'MFD1 Database'. | std | sourced | low |
| DBM-029 | 02177-03b#s8-13 | Its softkeys are 'LRU', 'ARFRM', 'MFD1 DB' or 'PFD1 DB', 'ANN Test' and 'Checklist'. | std | sourced | low |
| DBM-039 | 02177-03b#loading-updated-databases | While updates are loaded the 'DB MISMATCH' message stays until all displays agree and the power was switched off and on. | std | sourced | medium |
| DBM-040 | 02177-03b#loading-updated-databases, 02177-03b#update-databases | The page 'Aux - Databases' shows per database the cycle and date of the standby copy, headed 'Standby (Effective)', and of the active copy, headed 'Active (Expires)'. | std | sourced | medium |
| DBM-041 | 02177-03b#loading-updated-databases | An active database past its expiration date stands in amber there. | std | sourced | medium |
| DBM-042 | 02177-03b#loading-updated-databases | A cyan double-sided arrow between the two copies means that they change places at the next power cycle; it comes by itself when the active one is expired and a standby one is ready to become effective. | std | sourced | medium |
| DBM-043 | 02177-03b#loading-updated-databases | The arrow is set or taken away by hand with the cursor on the row and ENT, if a valid, verified standby copy exists. | std | sourced | medium |
| DBM-044 | 02177-03b#loading-updated-databases | The navigation database is revised every 28 days; basemap and terrain have no expiration date. | std | sourced | low |
| DBM-045 | 02177-03b#loading-updated-databases | An obstacle is in the obstacle database if it is 200 feet high or higher. | std | sourced | low |
| DBM-046 | 02177-03b#loading-updated-databases | Obstacle, airport directory and taxi databases are revised every 56 days. | std | sourced | low |
| DBM-047 | 02177-03b#loading-updated-databases | Government charts stop working 180 days after the expiration date if not updated. | std | sourced | low |
| DBM-049 | 02177-03b#loading-updated-databases | IFR/VFR charts are revised every 28 days, the Canadian ones every 56 days; IFR High is for 18,000 ft and above, IFR Low for below. | std | sourced | low |
| DBM-050 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card | All databases are loaded by one card in the bottom slot of the multi-function display: its files are copied to standby and to all powered displays; then the card is removed and the copies stay in the system. | std | sourced | low |
| DBM-051 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card | Standby databases are not used until they are made active. | std | sourced | medium |
| DBM-052 | 02177-03b#update-databases | Loading starts by itself at power-up with the card in place; the page shows the state of each until 'Sync Complete'. | std | sourced | low |
| DBM-053 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card | The power-up page is acknowledged with ENT or the rightmost softkey of the multi-function display. | std | sourced | low |
| DBM-054 | 02177-03b#update-databases | The page is reached with the large FMS knob ('Aux') and the small one ('Databases'). | std | sourced | low |
| DBM-055 | 02177-03b#update-databases, 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases, 02177-03b#update-databases-from-the-aux-databases-page | Page menu line 'Swap Standby and Active' does the same as ENT on the row: the cyan double-sided arrow appears. | std | sourced | medium |
| DBM-056 | 02177-03b#update-databases, 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases, 02177-03b#update-databases-from-the-aux-databases-page | After power was removed and applied the standby copies marked stand in the 'Active' column. | std | sourced | medium |
| DBM-057 | 02177-03b#update-databases, 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases, 02177-03b#update-databases-from-the-aux-databases-page | Softkey 'Details' or menu line 'View Details' shows more about the database under the cursor; ENT or the FMS knob closes it. | std | sourced | low |
| DBM-058 | 02177-03b#update-databases | Window 'Status' of the page, line 'Databases': 'OK' in white or 'Database Out of Date' in amber. | std | sourced | medium |
| DBM-059 | 02177-03b#update-databases, 02177-03b#update-databases-from-the-aux-databases-page | Window 'Status', line 'Database Update': 'No update in progress', 'Restart avionics to activate selected standby databases', or 'Updating 5 databases: 88% complete, 0:00 remaining' (numbers as they are). | std | sourced | low |
| DBM-060 | 02177-03b#update-databases-from-the-aux-databases-page | Window 'Status', line 'Preferred Device': name of the tablet, cyan. | std | sourced | low |
| DBM-061 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card | Dates on this page have the form 25-FEB-21; databases without a date show 'N/A'. | std | sourced | low |
| DBM-062 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card, 02177-03b#update-databases-from-the-aux-databases-page | Order and names of the rows: 'Navigation', 'Basemap Land', 'Terrain', 'Obstacle', 'SafeTaxi', 'Airport Directory', 'FliteCharts', 'ChartView', and further ones by scrolling. | std | sourced | low |
| DBM-063 | 02177-03b#update-databases-from-the-aux-databases-page | Texts in the 'Standby' column during a load: 'Transfer Complete', 'Not Available'. | std | sourced | low |
| DBM-064 | 02177-03b#update-databases, 02177-03b#update-databases-from-the-aux-databases-page | Softkeys of the page: 'Device' (or 'Stby/Actv'), 'Details', 'Update', 'Checklist'. | std | sourced | low |
| DBM-065 | 02177-03b#updating-databases-with-garmin-pilot-wireless-transceiver | With the wireless transceiver in the bottom slot, databases can come from a tablet paired by Bluetooth, over WiFi. | std | sourced | low |
| DBM-066 | 02177-03b#updating-databases-with-garmin-pilot-wireless-transceiver | The system connects by itself to the preferred device, or else to the first paired device found. | std | sourced | low |
| DBM-067 | 02177-03b#updating-databases-with-garmin-pilot-wireless-transceiver | The preferred device is chosen on 'Aux - Databases' from a list of the paired devices. | std | sourced | low |
| DBM-068 | 02177-03b#updating-databases-with-garmin-pilot-wireless-transceiver | Databases on the tablet more recent than the standby copy, or without a standby copy, are selected by themselves. | std | sourced | low |
| DBM-069 | 02177-03b#updating-databases-with-garmin-pilot-wireless-transceiver | The system gives a WiFi signal only if new databases were found over Bluetooth. | std | sourced | low |
| DBM-070 | 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases | 'WiFi Database Import' must be 'Enabled' on 'Aux - Connext Setup', window 'Device'. | std | sourced | low |
| DBM-071 | 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases | On every page of the multi-function display but 'Aux - Databases' a window 'Database Update Available', 'Database updates are available on [device].' comes with the softkeys 'Ignore', 'View' and 'Update'. | std | sourced | low |
| DBM-072 | 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases | 'Update' starts the load; 'View' opens 'Aux - Databases'; 'Ignore' puts it off until something is done by hand. | std | sourced | low |
| DBM-073 | 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases | The next window is 'Starting Database Transfer', 'Attempting to connect to [device] WiFi.' with 'Close', 'View' and 'Cancel'. | std | sourced | low |
| DBM-074 | 02177-03b#update-databases-from-any-mfd-page-except-the-aux-databases | At the end: 'Database Transfer Complete', 'Selected databases have been successfully transferred.' with 'Close'. | std | sourced | low |
| DBM-075 | 02177-03b#update-databases-from-the-aux-databases-page | On 'Aux - Databases' the softkey 'Device' shows the tablet's databases in place of the active ones; 'Stby/Actv' returns. | std | sourced | low |
| DBM-076 | 02177-03b#update-databases-from-the-aux-databases-page | A single cyan arrow to the left marks a database selected to load from the tablet. | std | sourced | low |
| DBM-077 | 02177-03b#update-databases-from-the-aux-databases-page | The softkey 'Update' starts the load; the progress stands in the 'Status' window. | std | sourced | low |
| DBM-078 | 02177-03b#deleting-databases | Menu line 'Delete Databases' asks 'Delete all internal databases?' with 'OK' or 'Cancel'. | std | sourced | low |
| DBM-079 | 02177-03b#deleting-databases | After 'OK' a second window tells 'Internal databases will be deleted with an on ground power cycle.' with 'OK'. | std | sourced | low |
| DBM-080 | 02177-03b#database-management | They are gone after the next power cycle. | std | sourced | low |
| DBM-081 | 02177-03b#magnetic-field-variation-database-update | The navigation database carries a copy of the magnetic variation database; at start-up it is compared with the one the attitude unit uses. | std | sourced | medium |
| DBM-082 | 02177-03b#magnetic-field-variation-database-update | If an update is due the 'Map - Navigation Map' page shows 'GRS1 MV DB Update Available: Update from 2015 to 2020?' with 'OK' or 'CANCEL' (years as they are), 'OK' highlighted. | std | sourced | medium |
| DBM-083 | 02177-03b#loading-the-magnetic-field-variation-database-update | ENT on 'OK' opens 'Uploading GRS1 Mag Var Database' with 'UPLOADING' and a bar with the percentage; when it is full the system is ready. | std | sourced | medium |
| DBM-084 | 02177-03b#fig-8-72 | The power-up page has the name of this program and the type of the aircraft over a plain horizon where the original has the names and signs of the makers, and calls the databases with the name of a product by what is in them. There is one line for all charts of the airports. A database that is not good yet stands in amber as an expired one, checklists from a file without a name are 'Available', and a longer name ends at the edge. | std | assumed | low |
| DBM-085 | 02177-03b#fig-8-72 | The power-up page comes each time the multi-function display gets its power after it was dark, and not when the deck begins with the display on. In reversion it waits behind the flight instruments until the crew can read it. A key of the step in which the pages open is lost. | std | assumed | low |
| DBM-086 | 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card, 02177-03b#update-databases | The page 'Aux - Databases' lists 'Navigation', 'Basemap Land', 'Terrain', 'Obstacle', 'Taxiways', 'Airport Directory', 'FliteCharts' and 'IFR/VFR Charts'. A copy that is not there is 'Not Available', and so is the state in the window 'Status' while no database is aboard. Nothing tells of standby copies, so that column has none, 'Swap Standby and Active' is subdued and no update is in progress. A database before its first day is out of date as well as one behind its last, and so is the state. The softkey 'Details' (slot 7) and the line 'View Details' are subdued without the cursor and while the window is open. The window has the region, the cycle and both dates, with a line of dashes for what nobody tells, and CLR closes it too. While the knob moves the cursor, the window closes before the cursor goes. | std | assumed | low |

## Options

### Satellite radio weather

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-012 | 02177-03b#s1-1-line-replaceable-units-lru | Satellite weather and radio receiver: weather to the multi-function display and the flight display map, audio entertainment; needs a subscription. | opt: satellite radio weather | sourced | high |
| SYS-235 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 8 XM LTNG: satellite lightning on 'Map - Navigation Map'. | opt: satellite radio weather | sourced | low |
| WXR-005 | 02177-03b#s6-1 | Satellite radio weather is received at any altitude throughout North America, periodically and automatically, given an active subscription | opt: satellite radio weather | sourced | low |
| WXR-007 | 02177-03b#s6-1-activating-the-siriusxm-weather-service | 'Aux - XM Information' page: opened from the 'Aux - XM Radio' page with the "Info" softkey | opt: satellite radio weather | sourced | low |
| WXR-008 | 02177-03b#s6-1-activating-the-siriusxm-weather-service | 'Aux - XM Information' page shows the "Data Radio ID" (weather) and the "Audio Radio ID" (entertainment); the two may be identical | opt: satellite radio weather | sourced | low |
| WXR-009 | 02177-03b#s6-1-verifying-the-siriusxm-weather-service-activation | 'Aux - XM Information' page lists the supported "Weather Products"; a white empty box stands next to an unavailable product, a green filled box next to an available one | opt: satellite radio weather | sourced | low |
| WXR-010 | 02177-03b#s6-1-verifying-the-siriusxm-weather-service-activation | After activation products become available one by one over several minutes; the activation signal itself may take approximately 15 minutes | opt: satellite radio weather | sourced | low |
| WXR-011 | 02177-03b#s6-1-verifying-the-siriusxm-weather-service-activation | 'Aux - XM Information' page fields as drawn: "Data Radio ID", "Audio Radio ID", "Data Signal Strength", "Audio Signal Strength", "Service Class", "Weather Products" | opt: satellite radio weather | sourced | low |
| WXR-012 | 02177-03b#s6-1-activating-data-link-weather-services | The list of weather products has the entries AIRMET, Canada, City Forecast, Cloud Tops, County Warnings, Cyclone, Echo Tops, Freezing Levels, Lightning, METAR, NEXRAD, Radar Coverage, Cell Movement, SIGMET, Surface Analysis, TAF, TFR, Winds Aloft, Icing/SLD, Turbulence, AIREPS, PIREPS | opt: satellite radio weather | sourced | low |
| WXR-013 | 02177-03b#s6-1-verifying-the-siriusxm-weather-service-activation | 'Aux - XM Information' page softkeys: "Radio" (key 3), "Info" (key 4, on), "Mute" (key 9), "Checklist" (key 12) | opt: satellite radio weather | sourced | low |
| WXR-028 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio NEXRAD: expires after 30 minutes; symbol a green-yellow-red precipitation patch | opt: satellite radio weather | sourced | low |
| WXR-029 | 02177-03b#tab-6-1 | Satellite radio Cloud Top (CLD TOP): expires after 60 minutes; symbol a white cloud, large | opt: satellite radio weather | sourced | low |
| WXR-030 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Echo Top (ECHO TOP): expires after 30 minutes; symbol a small white cloud in the upper half | opt: satellite radio weather | sourced | low |
| WXR-031 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Lightning (LTNG): expires after 30 minutes; symbol three yellow "+" | opt: satellite radio weather | sourced | low |
| WXR-032 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Cell Movement: expires after 30 minutes; symbol a white square with orange edge and an orange arrow to the upper right | opt: satellite radio weather | sourced | low |
| WXR-033 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio SIGMETs/AIRMETs: expire after 60 minutes; symbol the words "SIGM" over "AIRM" in white | opt: satellite radio weather | sourced | low |
| WXR-034 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio METARs: expire after 90 minutes; symbol a white-gray wind sock hanging from a pole | opt: satellite radio weather | sourced | low |
| WXR-035 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio City Forecast: expires after 90 minutes; symbol a yellow sun with white buildings | opt: satellite radio weather | sourced | low |
| WXR-036 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Surface Analysis: expires after 60 minutes; symbol an orange diagonal front with a blue corner | opt: satellite radio weather | sourced | low |
| WXR-037 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Freezing Levels: expire after 120 minutes; symbol a violet snow crystal | opt: satellite radio weather | sourced | low |
| WXR-038 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Winds Aloft: expire after 90 minutes; symbol a white wind barb with a dot at its lower left | opt: satellite radio weather | sourced | low |
| WXR-039 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio County Warnings: expire after 60 minutes; symbol a yellow, an orange and a blue disc | opt: satellite radio weather | sourced | low |
| WXR-040 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Cyclone Warnings: expire after 60 minutes; symbol an orange cyclone spiral | opt: satellite radio weather | sourced | low |
| WXR-041 | 02177-03b#tab-6-1 | Satellite radio Icing Potential (CIP and SLD): expires after 90 minutes; symbol a field of magenta dots | opt: satellite radio weather | sourced | low |
| WXR-042 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Pilot Weather Report (PIREP): expires after 90 minutes; symbol a blue square before a yellow one, both with white edges | opt: satellite radio weather | sourced | low |
| WXR-043 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Air Report (AIREP): expires after 90 minutes; symbol a green square with a white edge | opt: satellite radio weather | sourced | low |
| WXR-044 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite radio Turbulence: expires after 180 minutes; symbol a yellow peaked turbulence sign | opt: satellite radio weather | sourced | low |
| WXR-045 | 02177-03b#tab-6-1 | Satellite radio Radar Coverage Not Available: expires after 30 minutes; no symbol | opt: satellite radio weather | sourced | low |
| WXR-046 | 02177-03b#tab-6-1 | Satellite radio Temporary Flight Restriction (TFR): expires after 60 minutes; symbol the word "TFR" | opt: satellite radio weather | sourced | low |
| WXR-047 | 02177-03b#tab-6-1 | Satellite radio Terminal Aerodrome Forecast (TAF): expires after 60 minutes; no symbol | opt: satellite radio weather | sourced | low |
| WXR-074 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "NEXRAD" (satellite radio, level 1): switches the NEXRAD overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-075 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Echo Top" (satellite radio, level 1): switches the echo tops overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-076 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "CLD Top" (satellite radio, level 1): switches the cloud tops overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-077 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "XM LTNG" (satellite radio, level 1): switches the data link lightning overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-078 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Cell MOV" (satellite radio, level 1): switches the cell movement overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-079 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "SIG/AIR" (satellite radio, level 1): switches the SIGMET/AIRMET overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-080 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "METAR" (satellite radio, level 1): switches the graphical METAR overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-081 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Legend" (satellite radio, level 1): opens and closes the weather legends window; it can be pressed only when at least one weather product is on | opt: satellite radio weather | sourced | low |
| WXR-082 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "More WX" (satellite radio, level 1): shows the second level "Cyclone, SFC, FRZ LVL, Wind, ICNG, TURB, AIREPS, PIREPS, County, Back" | opt: satellite radio weather | sourced | low |
| WXR-083 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Cyclone" (satellite radio, level 2): switches the cyclone overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-084 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "SFC" (satellite radio, level 2): shows the third level for the surface analysis and city forecast; the key carries the present choice, e.g. "Off" | opt: satellite radio weather | sourced | low |
| WXR-085 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Off" (satellite radio, SFC level 3): switches the surface analysis and city forecast off | opt: satellite radio weather | sourced | low |
| WXR-086 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Current" (satellite radio, SFC level 3): shows the surface analysis of the present time | opt: satellite radio weather | sourced | low |
| WXR-087 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "12 HR" (satellite radio, SFC level 3): shows surface analysis and city forecast for 12 hours ahead | opt: satellite radio weather | sourced | low |
| WXR-088 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "24 HR" (satellite radio, SFC level 3): the same for 24 hours ahead | opt: satellite radio weather | sourced | low |
| WXR-089 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "36 HR" (satellite radio, SFC level 3): the same for 36 hours ahead | opt: satellite radio weather | sourced | low |
| WXR-090 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "48 HR" (satellite radio, SFC level 3): the same for 48 hours ahead | opt: satellite radio weather | sourced | low |
| WXR-091 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Legend" (satellite radio, SFC level 3): legends window on and off; only with a product on | opt: satellite radio weather | sourced | low |
| WXR-092 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Back" (satellite radio, SFC level 3): returns to the second level | opt: satellite radio weather | sourced | low |
| WXR-093 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "FRZ LVL" (satellite radio, level 2): switches the freezing level overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-094 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Wind" (satellite radio, level 2): shows the third level for the winds aloft altitudes; the key carries the present choice, e.g. "Off" | opt: satellite radio weather | sourced | low |
| WXR-095 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "PREV" (satellite radio, Wind level 3): shows the previous set of altitude softkeys | opt: satellite radio weather | sourced | low |
| WXR-096 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Off" (satellite radio, Wind level 3): switches the winds aloft overlay off | opt: satellite radio weather | sourced | low |
| WXR-097 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Wind level 3 altitude softkeys (satellite radio): the surface ("SFC") to 42,000 feet in steps of 3,000 feet, "SFC, 3000, 6000, 9000, 12000, 15000" on the first set; pressing one switches the winds of that altitude on, pressing it again switches them off | opt: satellite radio weather | sourced | low |
| WXR-098 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Next" (satellite radio, Wind level 3): shows the next set of altitude softkeys | opt: satellite radio weather | sourced | low |
| WXR-099 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Legend" (satellite radio, Wind level 3): legends window on and off; only with a product on | opt: satellite radio weather | sourced | low |
| WXR-100 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Back" (satellite radio, Wind level 3): returns to the second level | opt: satellite radio weather | sourced | low |
| WXR-101 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "ICNG" (satellite radio, level 2): shows the altitude softkeys for icing; the key carries the present choice, e.g. "Off" | opt: satellite radio weather | sourced | low |
| WXR-102 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "PREV" (satellite radio, ICNG level 3): shows the previous set of icing altitudes | opt: satellite radio weather | sourced | low |
| WXR-103 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Off" (satellite radio, ICNG level 3): switches the icing overlay off | opt: satellite radio weather | sourced | low |
| WXR-104 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | ICNG level 3 altitude softkeys (satellite radio): 1,000 feet to 30,000 feet, "1000, 3000, 6000, 9000, 12000, 15000" on the first set, then every 3,000 feet; pressing one switches the icing of that altitude on or off | opt: satellite radio weather | sourced | low |
| WXR-105 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Next" (satellite radio, ICNG level 3): shows the next set of icing altitudes | opt: satellite radio weather | sourced | low |
| WXR-106 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Legend" (satellite radio, ICNG level 3): legends window on and off; only with a product on | opt: satellite radio weather | sourced | low |
| WXR-107 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Back" (satellite radio, ICNG level 3): returns to the second level (no table row; drawn in the figure of the icing page) | opt: satellite radio weather | sourced | low |
| WXR-108 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "TURB" (satellite radio, level 2): shows the altitude softkeys for turbulence; the key carries the present choice, e.g. "Off" | opt: satellite radio weather | sourced | low |
| WXR-109 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "PREV" (satellite radio, TURB level 3): shows the previous set of turbulence altitudes | opt: satellite radio weather | sourced | low |
| WXR-110 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Off" (satellite radio, TURB level 3): switches the turbulence overlay off | opt: satellite radio weather | sourced | low |
| WXR-111 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | TURB level 3 altitude softkeys (satellite radio): 21,000 feet to 45,000 feet in steps of 3,000 feet, "21000, 24000, 27000, 30000, 33000, 36000" on the first set; pressing one switches the turbulence of that altitude on or off | opt: satellite radio weather | derived | low |
| WXR-112 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "Next" (satellite radio, TURB level 3): shows the next set of turbulence altitudes | opt: satellite radio weather | derived | low |
| WXR-113 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Legend" (satellite radio, TURB level 3): legends window on and off; only with a product on | opt: satellite radio weather | sourced | low |
| WXR-114 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Back" (satellite radio, TURB level 3): returns to the second level | opt: satellite radio weather | sourced | low |
| WXR-115 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "AIREPS" (satellite radio, level 2): switches the air report overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-116 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "PIREPS" (satellite radio, level 2): switches the pilot report overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-117 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | Softkey "County" (satellite radio, level 2): switches the county warnings overlay on and off | opt: satellite radio weather | sourced | low |
| WXR-118 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Back" (satellite radio, level 2): returns to the first level | opt: satellite radio weather | sourced | low |
| WXR-159 | 02177-03b#s6-1-viewing-legends-for-displayed-weather-products-on-the | The information on the feature under the pointer stands in a box next to the pointer, e.g. "SCIT (PATH 223° AT 4KT)" over "TOP: 15000FT" | opt: satellite radio weather | sourced | low |
| WXR-182 | 02177-03b#tab-6-5 | Cloud top can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-183 | 02177-03b#tab-6-5 | Echo top can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-186 | 02177-03b#tab-6-5 | Cell movement can be shown on: navigation map, Weather Data Link page, 'Aux - Trip Planning' | opt: satellite radio weather | sourced | low |
| WXR-189 | 02177-03b#tab-6-5 | Surface analysis and city forecast can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-190 | 02177-03b#tab-6-5 | Freezing levels can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-193 | 02177-03b#tab-6-5 | County warnings can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-194 | 02177-03b#tab-6-5 | Cyclone warnings can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-195 | 02177-03b#tab-6-5 | Icing potential can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-197 | 02177-03b#tab-6-5 | AIREPs can be shown on the Weather Data Link page and on 'WPT - Weather Information' | opt: satellite radio weather | sourced | low |
| WXR-198 | 02177-03b#tab-6-5 | Turbulence can be shown on the Weather Data Link page only | opt: satellite radio weather | sourced | low |
| WXR-233 | 02177-03b#s6-1-nexrad-siriusxm | Satellite radio NEXRAD shares the map with none of these: relative terrain, echo tops, icing, turbulence; switching one on switches the other off | opt: satellite radio weather | derived | low |
| WXR-234 | 02177-03b#s6-1-nexrad-siriusxm | The US picture is composite reflectivity (the strongest echo of all tilt angles); the Canadian picture is base reflectivity (the lowest tilt angle) | opt: satellite radio weather | sourced | low |
| WXR-235 | 02177-03b#s6-1-nexrad-siriusxm | NEXRAD colours tell the intensity of the echo and, where known, the kind of precipitation (rain, mixed, snow) | opt: satellite radio weather | sourced | low |
| WXR-236 | 02177-03b#s6-1-nexrad-siriusxm | Softkey path on the Weather Data Link page: "NEXRAD" | opt: satellite radio weather | sourced | low |
| WXR-237 | 02177-03b#s6-1-enabling-disabling-nexrad-weather-information-on-mfd | Softkey path on MFD navigation maps: "Map Opt", "NEXRAD" | opt: satellite radio weather | sourced | low |
| WXR-238 | 02177-03b#s6-1-enabling-disabling-nexrad-weather-information-on-pfd-maps | Softkey path on PFD maps: "Map/HSI", "NEXRAD" | opt: satellite radio weather | sourced | low |
| WXR-239 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | 'Weather Setup', field NEXRAD Region: 'US' or 'CNDA' (Canada); the mosaic of that region is shown | opt: satellite radio weather | sourced | low |
| WXR-241 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | NEXRAD animation is available on the Weather Data Link page and on navigation maps, except the HSI map | opt: satellite radio weather | sourced | low |
| WXR-242 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | The animation begins once at least two recent NEXRAD pictures have been received since power-up | opt: satellite radio weather | sourced | low |
| WXR-243 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | While animated, the map has a timeline at its top right (not on the PFD inset map); its pointer shows where the frame lies between the oldest and the newest | opt: satellite radio weather | sourced | low |
| WXR-244 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | While animated, the NEXRAD age is that of the shown frame | opt: satellite radio weather | sourced | low |
| WXR-245 | 02177-03b#s6-1-changing-the-nexrad-coverage-region | The animation has up to six frames with the region USA and up to three with Canada | opt: satellite radio weather | sourced | low |
| WXR-246 | 02177-03b#s6-1-displaying-time-lapse-nexrad-animation-on-the-map-weather | Animation on the Weather Data Link page is switched in 'Weather Setup', 'Product Group 1', field NEXRAD Animation On/Off | opt: satellite radio weather | sourced | low |
| WXR-247 | 02177-03b#s6-1-displaying-time-lapse-nexrad-animation-on-navigation-maps | Animation on navigation maps is switched in 'Map Settings', group 'Weather', field NEXRAD Animation On/Off | opt: satellite radio weather | sourced | low |
| WXR-248 | 02177-03b#s6-1-nexrad-limitations | NEXRAD legend columns "Rain", "Mixed", "Snow", rows "DBZ" >55, >50, >45, >40, >30, >20, >10 | opt: satellite radio weather | sourced | low |
| WXR-250 | 02177-03b#s6-1-nexrad-siriusxm | Mixed colours, >55 to >10 dBZ: #D12F71, #EF456C, #E44796, #B164A8, #9E70B0, #AC85BC, #D8CAE3 (measured) | opt: satellite radio weather | sourced | low |
| WXR-251 | 02177-03b#s6-1-nexrad-siriusxm | Snow colours, >55 to >10 dBZ: #26306B, #1B4699, #0C4CA3, #0050A2, #2D6BB4, #30C2E9, #A4DCDD (measured) | opt: satellite radio weather | sourced | low |
| WXR-252 | 02177-03b#s6-1-nexrad-limitations | Precipitation of unknown kind may be shown as mixed | opt: satellite radio weather | sourced | low |
| WXR-253 | 02177-03b#s6-1-nexrad-limitations | NEXRAD data are drawn as squares; the smallest square is about four square kilometres (2 km by 2 km) and has the strongest echo inside it | opt: satellite radio weather | sourced | low |
| WXR-254 | 02177-03b#s6-1-nexrad-limitations | South of 52°N precipitation of an unknown kind is drawn as rain | opt: satellite radio weather | sourced | low |
| WXR-255 | 02177-03b#s6-1-nexrad-limitations | Radar errors to expect in the data, none of them removed by the display: ground clutter, strobes and spurious data, sun strobes, shadows of buildings and mountains, chaff | opt: satellite radio weather | sourced | low |
| WXR-256 | 02177-03b#s6-1-nexrad-limitations-canada | Canadian radar coverage ends at 55°N; north of it is drawn as no coverage | opt: satellite radio weather | sourced | low |
| WXR-257 | 02177-03b#s6-1-nexrad-limitations-canada | Canadian precipitation between 52°N and 55°N is always drawn as mixed | opt: satellite radio weather | sourced | low |
| WXR-258 | 02177-03b#s6-1-nexrad-limitations-canada | Canadian precipitation of unknown kind is drawn as rain (the rule above for 52°N to 55°N goes before it: a reading) | opt: satellite radio weather | derived | low |
| WXR-259 | 02177-03b#s6-1-nexrad-limitations-canada | With the region Canada the age box reads "CN" and the age, e.g. "CN 4m" | opt: satellite radio weather | sourced | low |
| WXR-294 | 02177-03b#s6-1-echo-tops-sirisuxm | Echo tops share the map neither with cloud tops nor with NEXRAD; switching echo tops on removes both | opt: satellite radio weather | sourced | low |
| WXR-295 | 02177-03b#s6-1-echo-tops-sirisuxm | Echo tops tell how high up there is precipitation (from the radar data), not how high the clouds reach | opt: satellite radio weather | sourced | low |
| WXR-296 | 02177-03b#s6-1-displaying-echo-tops-information | Echo tops: with the pointer on an area a box reads "ECHO TOP: 10000FT" | opt: satellite radio weather | sourced | low |
| WXR-297 | 02177-03b#s6-1-displaying-echo-tops-information | Echo tops legend: steps from "70000 FT" down to "5000 FT" in 5000 FT, then "Ground"; white at the top going to dark gray at the ground (#FFFFFF, #F0F0F0, #DCE0E3, #D3D7DA, #C2C7CA, #ABB0B4, #9DA2A6, #858A8D, #797D80, #65696C, #585C5F, #464A4D, #414548, #3C4043, #323639 measured), and a patch "No Coverage". On the map the greys are others: 10000, 15000 and 20000 FT are about 126, 131 and 136 of 255 (02177-03b#fig-6-22, 02177-03b#fig-6-24; 02046-02a#fig-6-26, 02046-02a#fig-6-27) | opt: satellite radio weather | sourced | low |
| WXR-298 | 02177-03b#s6-1-cloud-tops-siriusxm | Cloud tops cannot be shown at the same time as echo tops; switching cloud tops on removes echo tops | opt: satellite radio weather | sourced | low |
| WXR-299 | 02177-03b#s6-1-cloud-tops-siriusxm | Cloud tops: with the pointer on an area a box reads "CLOUD TOP: 10000FT" | opt: satellite radio weather | sourced | low |
| WXR-300 | 02177-03b#s6-1-displaying-cloud-tops-information | Cloud tops legend: steps from "70000 FT" down to "0 FT" in the same white to dark gray scale as echo tops. On the map the greys are those of WXR-297 | opt: satellite radio weather | sourced | low |
| WXR-306 | 02177-03b#s6-1-cell-movement-siriusxm | Storm cells are drawn as squares (text: yellow; figure: white fill with orange edge) with a short orange arrow in the direction of movement | opt: satellite radio weather | sourced | low |
| WXR-307 | 02177-03b#s6-1-datalink-weather-product-overlays | Pointer on a storm cell: the box gives path, speed and top, e.g. "SCIT (PATH 072° AT 56KT)" over "TOP: 20000FT" | opt: satellite radio weather | sourced | low |
| WXR-308 | 02177-03b#s6-1-cell-movement-siriusxm | The base height of a storm cell is shown as 0 feet with the newer satellite radio receivers | opt: satellite radio weather | sourced | low |
| WXR-309 | 02177-03b#s6-1-cell-movement-siriusxm | Cell movement legend: section "NEXRAD Cell Movement", row "Direction" | opt: satellite radio weather | sourced | low |
| WXR-310 | 02177-03b#s6-1-setting-up-the-system-to-display-cell-movement-with-nexrad | Navigation map: 'Map Settings', group 'Weather', 'Cell Movement' On/Off; On: cells are switched with the "NEXRAD" softkey together with the radar picture; Off: no cells on navigation maps | opt: satellite radio weather | sourced | low |
| WXR-315 | 02177-03b#s6-1-sigmets-and-airmets | With satellite radio, SIGMETs/AIRMETs are not available until at least one was received; the age then reads "N/A" | opt: satellite radio weather | sourced | low |
| WXR-352 | 02177-03b#s6-1-surface-analysis-and-city-forecast-siriusxm | Surface analysis is available for now and, with the city forecast, for 12, 24, 36 and 48 hours ahead | opt: satellite radio weather | sourced | low |
| WXR-353 | 02177-03b#s6-1-displaying-surface-analysis-and-city-forecast-information | Path: "More WX", "SFC", then "Current", "12 HR", "24 HR", "36 HR", "48 HR" or "Off"; the label of the "SFC" key shows the choice | opt: satellite radio weather | sourced | low |
| WXR-354 | 02177-03b#s6-1-displaying-surface-analysis-and-city-forecast-information | Age box while on: the surface analysis symbol with its age, the city forecast symbol with its age, and the chosen time in cyan, e.g. "CURRENT" | opt: satellite radio weather | sourced | low |
| WXR-355 | 02177-03b#s6-1-surface-analysis-and-city-forecast-siriusxm | City forecast symbols in the legend: "Sunny", "Part Sun", "Cloudy", "Rainy", "T-Storm", "Snow", "Windy", "Foggy", "Haze", and "High/Low TEMP __/__F" | opt: satellite radio weather | sourced | low |
| WXR-356 | 02177-03b#s6-1-surface-analysis-and-city-forecast-siriusxm | Fronts in the legend: "Cold" blue line with triangles, "Warm" yellow line with half discs, "Stationary" blue triangles and yellow half discs on opposite sides, "Occluded" both on one side, "Trough" yellow dashes | opt: satellite radio weather | sourced | low |
| WXR-357 | 02177-03b#s6-1-surface-analysis-and-city-forecast-siriusxm | Pressure centres in the legend: "High" a blue H, "Low" an orange L | opt: satellite radio weather | sourced | low |
| WXR-358 | 02177-03b#s6-1-freezing-level-siriusxm | Freezing level: coloured contour lines with their altitude; an altitude without data was not received or is out of date and was removed | opt: satellite radio weather | sourced | low |
| WXR-359 | 02177-03b#s6-1-displaying-freezing-level-information | Path: "More WX", "FRZ LVL" | opt: satellite radio weather | sourced | low |
| WXR-360 | 02177-03b#fig-6-39, 02177-03b#fig-6-38 | Freezing level legend "Freezing Levels (FT)": 2000 purple, 4000 cyan, 6000 pale cyan, 8000 green, 10000 yellow-green, 12000 yellow, 14000 light orange, 16000 orange, 18000 magenta-pink, 20000 purple, the same on the map. The legend figure 6-39 has another order, which its own map (figure 6-38) does not follow; the order here is that of the map and of the legend in 02046-02a#fig-6-45 | opt: satellite radio weather | sourced | low |
| WXR-375 | 02177-03b#s6-1-county-warnings-siriusxm | County warnings: tornado, severe thunderstorm and flood warnings of the weather service, each with its symbol at its county | opt: satellite radio weather | sourced | low |
| WXR-376 | 02177-03b#s6-1-displaying-county-warning-information | Path: "More WX", "County" | opt: satellite radio weather | sourced | low |
| WXR-377 | 02177-03b#s6-1-county-warnings-siriusxm | Pointer on a county warning: a box reads e.g. "COUNTY WARN: Amelia" over "TORNADO" | opt: satellite radio weather | sourced | low |
| WXR-378 | 02177-03b#s6-1-county-warnings-siriusxm | County warning legend: "Severe Thunderstorm" yellow disc with cloud and bolt, "Tornado" yellow disc with funnel, "Flood" blue disc with waves | opt: satellite radio weather | sourced | low |
| WXR-379 | 02177-03b#s6-1-cyclone-siriusxm | Cyclones: present place of hurricanes and tropical storms with name and projected track; the times along the track read DD/HH:MM, e.g. "26/18:00UTC" | opt: satellite radio weather | sourced | low |
| WXR-380 | 02177-03b#s6-1-displaying-cyclone-hurricane-track-information | Path: "More WX", "Cyclone" | opt: satellite radio weather | sourced | low |
| WXR-381 | 02177-03b#s6-1-cyclone-siriusxm | Cyclone legend: "Current Position" an orange spiral, "Forecast Track" an orange dashed line with dots | opt: satellite radio weather | sourced | low |
| WXR-382 | 02177-03b#s6-1-displaying-cyclone-hurricane-track-information | With the newer satellite radio receivers the cyclone product is not available until one cyclone or tropical storm was received; its age then reads "N/A" | opt: satellite radio weather | sourced | low |
| WXR-383 | 02177-03b#s6-1-icing-cip-sld-siriusxm | Icing is the present analysis, not a forecast, in four categories light, moderate, severe, extreme | opt: satellite radio weather | sourced | low |
| WXR-384 | 02177-03b#s6-1-icing-cip-sld-siriusxm | Supercooled large droplet (SLD) areas are magenta dots over the icing colours | opt: satellite radio weather | sourced | low |
| WXR-385 | 02177-03b#s6-1-displaying-icing-data | Path: "More WX", "ICNG", altitude 1,000 feet to 30,000 feet, "Next"/"PREV"; the label of the "ICNG" key shows the altitude | opt: satellite radio weather | sourced | low |
| WXR-386 | 02177-03b#fig-6-48, 02177-03b#fig-6-47 | Icing legend: "Light" #9AD7D8, "Moderate" #0C4DA2, "Severe" #18489C, "Extreme" #26316F (measured), "SLD Threat" magenta dots. On the map (figure 6-47) "Light" is a brighter blue than in the legend | opt: satellite radio weather | sourced | low |
| WXR-387 | 02177-03b#s6-1-displaying-icing-data | Icing age box: the symbol with the age and below it the chosen altitude in cyan, e.g. "6000FT" | opt: satellite radio weather | sourced | low |
| WXR-388 | 02177-03b#s6-1-turbulence-siriusxm | Turbulence in four classes light, moderate, severe, extreme, between 21,000 and 45,000 feet | opt: satellite radio weather | sourced | low |
| WXR-389 | 02177-03b#s6-1-displaying-turbulence-data | Path: "More WX", "TURB", altitude 21,000 to 45,000 feet, "Next"/"PREV"; the label of the "TURB" key shows the altitude | opt: satellite radio weather | sourced | low |
| WXR-390 | 02177-03b#s6-1-turbulence-siriusxm | Turbulence age box: the symbol with the age and below it the chosen altitude in cyan, e.g. "61m" and "21000FT" | opt: satellite radio weather | sourced | low |
| WXR-391 | 02177-03b#s6-1-turbulence-siriusxm | Turbulence legend: "Light" #CBDA3F, "Moderate" #FFC52C, "Severe" #F3732C, "Extreme" #EF4426 (measured) | opt: satellite radio weather | sourced | low |
| WXR-392 | 02177-03b#s6-1-pireps-and-aireps | AIREPs exist only with satellite radio weather; the "AIREPS" softkey exists only there | opt: satellite radio weather | sourced | low |
| WXR-398 | 02177-03b#s6-1-displaying-pirep-and-airep-text | Report legend: "All Aireps" green square; "PIREPS": "Urgent" yellow square, "Routine" blue square; all with a white edge | opt: satellite radio weather | sourced | low |

### Satellite telephone weather

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-426 | 02177-03b#fig-6-58 | Map Opt level, slot 7 PRECIP: precipitation on the navigation map; it stands in the place of NEXRAD while the satellite telephone is the source of the weather. | opt: satellite telephone weather | sourced | low |
| SYS-427 | 02177-03b#fig-6-58 | Map Opt level, slot 8 DL LTNG: lightning on the navigation map while the satellite telephone is the source of the weather. | opt: satellite telephone weather | sourced | low |
| SYS-428 | 02177-03b#fig-6-66, 02177-03b#s6-1-displaying-precipitation-weather-information | Map/HSI level, slot 6 PRECIP: precipitation on the map of the flight display; it stands in the place of NEXRAD, as in the Map Opt level. | opt: satellite telephone weather | derived | low |
| WXR-006 | 02177-03b#s6-1 | Satellite telephone weather is sent only after the pilot has defined an area and has made a manual request or an automatically repeated one; it is worldwide, with products that vary by region | opt: satellite telephone weather | sourced | low |
| WXR-014 | 02177-03b#s6-1-obtaining-the-lru-serial-numbers-and-system-id | Serial numbers for the registration: on the 'Aux - System Status' page the "LRU" softkey puts the cursor into the 'LRU Information' window; turning the FMS knob scrolls to 'GSR 1' and shows its serial number; pushing the FMS knob ends the cursor | opt: satellite telephone weather | sourced | low |
| WXR-016 | 02177-03b#s6-1-registering-the-system-to-receive-garmin-connext-weather | Page menu entry 'Register With Connext' on the 'Map - Weather Data Link (CNXT)' page, taken with the ENT key, opens the 'Connext Registration' window | opt: satellite telephone weather | sourced | low |
| WXR-017 | 02177-03b#s6-1-registering-the-system-to-receive-garmin-connext-weather | The 'Connext Registration' window opens by itself when the page is shown and the system is not yet registered | opt: satellite telephone weather | sourced | low |
| WXR-018 | 02177-03b#s6-1-registering-the-system-to-receive-garmin-connext-weather | 'Connext Registration' window: the 'Access Code' field takes the code; the ENT key then highlights 'Register'; a second ENT sends the registration | opt: satellite telephone weather | sourced | low |
| WXR-019 | 02177-03b#s6-1-registering-the-system-to-receive-garmin-connext-weather | The registration is done once the "Current Registration" window has the right "Airframe", "Tail Number", "Airframe Serial Number" and "Iridium Serial Number"; before that each shows "N/A" and the status is "Not Registered" | opt: satellite telephone weather | sourced | low |
| WXR-020 | 02177-03b#s6-1-registering-the-system-to-receive-garmin-connext-weather | Pushing the FMS knob removes the 'Connext Registration' window | opt: satellite telephone weather | sourced | low |
| WXR-058 | 02177-03b#tab-6-3 | Satellite telephone Radar Precipitation: expires after 30 minutes; symbol a precipitation patch | opt: satellite telephone weather | sourced | low |
| WXR-059 | 02177-03b#tab-6-3 | Satellite telephone Infrared Satellite: expires after 60 minutes; symbol a white cloud | opt: satellite telephone weather | sourced | low |
| WXR-060 | 02177-03b#tab-6-3 | Satellite telephone Datalink Lightning: expires after 30 minutes; symbol three yellow "+" | opt: satellite telephone weather | sourced | low |
| WXR-061 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite telephone SIGMETs/AIRMETs: expire after 60 minutes; symbol "SIGM" over "AIRM" | opt: satellite telephone weather | sourced | low |
| WXR-062 | 02177-03b#tab-6-3 | Satellite telephone METARs: expire after 90 minutes; symbol a wind sock | opt: satellite telephone weather | sourced | low |
| WXR-063 | 02177-03b#s6-1-enabling-disabling-the-weather-product-age-for-pfd-maps | Satellite telephone Winds Aloft: expire after 90 minutes; symbol a white wind barb with a dot | opt: satellite telephone weather | sourced | low |
| WXR-064 | 02177-03b#tab-6-3 | Satellite telephone Pilot Weather Report (PIREPs): expire after 90 minutes; symbol a blue square before a yellow one | opt: satellite telephone weather | sourced | low |
| WXR-065 | 02177-03b#tab-6-3 | Satellite telephone Temporary Flight Restrictions (TFRs): expire after 60 minutes; symbol the word "TFR" | opt: satellite telephone weather | sourced | low |
| WXR-066 | 02177-03b#tab-6-3 | Satellite telephone Terminal Aerodrome Reports (TAFs): expire after 60 minutes; no symbol | opt: satellite telephone weather | sourced | low |
| WXR-072 | 02177-03b#s6-1-weather-data-link-xm-page-softkeys | The page menu with the satellite telephone source has: "Connext Data Request", "Display FIS-B Weather", "Display XM Weather", "Weather Setup", "Weather Legend", "Register With Connext" | opt: satellite telephone weather | sourced | low |
| WXR-119 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "PRECIP" (satellite telephone, level 1): switches the precipitation overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-120 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "IR SAT" (satellite telephone, level 1): switches the infrared satellite overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-121 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "DL LTNG" (satellite telephone, level 1): switches the data link lightning overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-122 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "SIG/AIR" (satellite telephone, level 1): switches the SIGMET/AIRMET overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-123 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "METAR" (satellite telephone, level 1): switches the METAR overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-124 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Legend" (satellite telephone, level 1): legends window on and off; only with a product on | opt: satellite telephone weather | sourced | low |
| WXR-125 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "More WX" (satellite telephone, level 1): shows the second level "Wind, PIREPs, Back" | opt: satellite telephone weather | sourced | low |
| WXR-126 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Wind" (satellite telephone, level 2): shows the third level "PREV, Off, altitudes, Next, Legend, Back" for the winds aloft | opt: satellite telephone weather | sourced | low |
| WXR-127 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "PREV" (satellite telephone, Wind level 3): previous set of altitudes | opt: satellite telephone weather | sourced | low |
| WXR-128 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Off" (satellite telephone, Wind level 3): winds aloft off | opt: satellite telephone weather | sourced | low |
| WXR-129 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Wind level 3 altitude softkeys (satellite telephone): from the surface (SFC) in steps of 3,000 feet, to 42,000 feet (the description says "through 15,000 feet"; the operating steps and the figures go on to 42,000) | opt: satellite telephone weather | sourced | low |
| WXR-130 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Next" (satellite telephone, Wind level 3): next set of altitudes | opt: satellite telephone weather | sourced | low |
| WXR-131 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Legend" (satellite telephone, Wind level 3): legends window on and off; only with a product on | opt: satellite telephone weather | sourced | low |
| WXR-132 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Back" (satellite telephone, Wind level 3): returns to the second level | opt: satellite telephone weather | sourced | low |
| WXR-133 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "PIREPs" (satellite telephone, level 2): switches the pilot report overlay on and off | opt: satellite telephone weather | sourced | low |
| WXR-134 | 02177-03b#s6-1-weather-data-link-cnxt-page-softkeys | Softkey "Back" (satellite telephone, level 2): returns to the first level | opt: satellite telephone weather | sourced | low |
| WXR-184 | 02177-03b#tab-6-5 | Infrared satellite can be shown on the Weather Data Link page only | opt: satellite telephone weather | sourced | low |
| WXR-210 | 02177-03b#s6-1-connext-data-requests | 'Connext Data Request' menu: coverage areas, automatic update interval, send and cancel, and a 'Request Status' window | opt: satellite telephone weather | sourced | low |
| WXR-211 | 02177-03b#s6-1-connext-data-requests | A request needs at least the present position or a waypoint (of a flight plan, or typed into the 'WAYPOINT' field) in its area; otherwise the status is "INVALID COVERAGE AREA" and the request is refused | opt: satellite telephone weather | sourced | low |
| WXR-212 | 02177-03b#s6-1-connext-data-requests | Destination, flight plan and waypoint may be ticked while there is none; no data are fetched for them until there is one | opt: satellite telephone weather | sourced | low |
| WXR-213 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | A coverage choice is highlighted with the large FMS knob; ENT shows or removes a green check mark; several may be ticked | opt: satellite telephone weather | sourced | low |
| WXR-214 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | Coverage 'Present Position': data around the present position | opt: satellite telephone weather | sourced | low |
| WXR-215 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | Coverage 'Destination': data around the destination of the active flight plan; a direct-to destination does not count | opt: satellite telephone weather | sourced | low |
| WXR-216 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | Coverage 'FPL': data along the active flight plan for the look-ahead distance chosen with the small FMS knob, or 'Remaining FPL' | opt: satellite telephone weather | sourced | low |
| WXR-217 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | Coverage 'Waypoint': data around a waypoint entered with the FMS knobs; it may lie off the route | opt: satellite telephone weather | sourced | low |
| WXR-218 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | 'Diameter / Route Width' field: one distance for the circles and for the width along the route, chosen with the small FMS knob, taken with ENT | opt: satellite telephone weather | sourced | low |
| WXR-219 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | 'Send Request' with ENT sends at once; a push of the FMS knob leaves the menu without a request | opt: satellite telephone weather | sourced | low |
| WXR-220 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | While connecting the status reads "Contacting Connext..." | opt: satellite telephone weather | sourced | low |
| WXR-221 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | While data arrive the status reads "Receiving Wx Data... Time Remaining:" with the estimate in minutes or seconds | opt: satellite telephone weather | sourced | low |
| WXR-222 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | A request goes on in the background when the menu is closed with the FMS knob | opt: satellite telephone weather | sourced | low |
| WXR-223 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | A request typically takes 1 to 4 minutes, longer with a larger area, more weather and a weaker signal | opt: satellite telephone weather | sourced | low |
| WXR-224 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | The first request fetches all available products of the area, whether they are on or not | opt: satellite telephone weather | sourced | low |
| WXR-225 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | Later requests keep text data (METARs, TAFs) that have not expired and fetch new text and all pictures again | opt: satellite telephone weather | sourced | low |
| WXR-226 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | After success the status reads "OK" if the menu is still open | opt: satellite telephone weather | sourced | low |
| WXR-227 | 02177-03b#s6-1-manually-requesting-garmin-connext-weather-information | The edge of the fetched area is drawn as a white line with ticks towards the inside: a circle about a position or waypoint, a band with round ends along the route | opt: satellite telephone weather | sourced | low |
| WXR-228 | 02177-03b#s6-1-cancelling-a-connext-data-request-in-progress | 'Cancel Request' with ENT stops a request; the status reads "Request Cancelled" | opt: satellite telephone weather | sourced | low |
| WXR-229 | 02177-03b#s6-1-cancelling-a-connext-data-request-in-progress | Automatic requests repeat until switched off or until power is removed; the status shows the minutes or seconds until the next one | opt: satellite telephone weather | sourced | low |
| WXR-230 | 02177-03b#s6-1-enabling-disabling-automatic-connext-data-requests | 'Update Rate' choices: Off, 5 Min, 10 Min, 15 Min, 20 Min, 30 Min, 45 Min, 60 Min | opt: satellite telephone weather | sourced | low |
| WXR-231 | 02177-03b#s6-1-enabling-disabling-automatic-connext-data-requests | After an update rate is taken, 'Send Request' is highlighted and the status counts down; ENT then sends at once | opt: satellite telephone weather | sourced | low |
| WXR-232 | 02177-03b#s6-1-cancelling-a-connext-data-request-in-progress | Automatic requests that were on before reversionary mode go on in it; the request window and its options are not available in reversionary mode | opt: satellite telephone weather | sourced | low |
| WXR-286 | 02177-03b#s6-1-precipitation-garmin-connext | Satellite telephone precipitation cannot be shown at the same time as terrain data; switching one on switches the other off | opt: satellite telephone weather | derived | low |
| WXR-287 | 02177-03b#s6-1-precipitation-garmin-connext | The edge of the requested area is drawn around the precipitation data (white line with ticks inwards) | opt: satellite telephone weather | sourced | low |
| WXR-288 | 02177-03b#s6-1-displaying-precipitation-weather-information | Path to precipitation on navigation maps: "Map Opt", "PRECIP"; on PFD maps "Map/HSI", "PRECIP"; on the Weather Data Link page "PRECIP" alone | opt: satellite telephone weather | sourced | low |
| WXR-289 | 02177-03b#s6-1-displaying-precipitation-weather-information | Precipitation of the United States is composite reflectivity; that of Canada, Europe and Australia base reflectivity | opt: satellite telephone weather | sourced | low |
| WXR-290 | 02177-03b#s6-1-displaying-precipitation-weather-information | Precipitation legend ("Connext Weather Legends", section "Precipitation"): Rain, Mixed, Snow by DBZ, "No Coverage", "Coverage Boundary" | opt: satellite telephone weather | sourced | low |
| WXR-291 | 02177-03b#s6-1-displaying-precipitation-weather-information | No radar coverage is always shown with precipitation, in a gray shade of purple | opt: satellite telephone weather | sourced | low |
| WXR-292 | 02177-03b#s6-1-precipitation-limitations | The smallest block of precipitation is approximately four square kilometers and shows the highest level inside it | opt: satellite telephone weather | sourced | low |
| WXR-293 | 02177-03b#s6-1-precipitation-limitations | Satellite telephone radar errors to expect in the data, none removed by the display: ground clutter, strobes and spurious data, sun strobes, shadows of buildings and mountains, chaff | opt: satellite telephone weather | sourced | low |
| WXR-311 | 02177-03b#s6-1-infrared-satellite-garmin-connext | Infrared satellite shows cloud top temperatures; brighter colours are colder and higher | opt: satellite telephone weather | sourced | low |
| WXR-312 | 02177-03b#s6-1-infrared-satellite-garmin-connext | Infrared satellite: with the pointer on an area a box reads "IR SAT TEMPERATURE RANGE: -37°C to -25°C" | opt: satellite telephone weather | sourced | low |
| WXR-313 | 02177-03b#s6-1-displaying-infrared-satellite-information | Infrared satellite legend: a gray scale from white at "-100°C" through "0°C" to dark at "50°C" | opt: satellite telephone weather | sourced | low |
| WXR-316 | 02177-03b#s6-1-sigmets-and-airmets | With satellite telephone a SIGMET or AIRMET is drawn whole as soon as a part of it lies in the requested area | opt: satellite telephone weather | sourced | low |
| WXR-418 | 02177-03b#tab-6-9 | Request status "Auto requests inhibited Send manual request to reset.": automatic requests stopped after excessive errors; a manual request resumes them | opt: satellite telephone weather | sourced | low |
| WXR-419 | 02177-03b#tab-6-9 | Request status "Auto update retry: ## Seconds": another automatic try after an error, counting down | opt: satellite telephone weather | sourced | low |
| WXR-420 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [1]": general error | opt: satellite telephone weather | sourced | low |
| WXR-421 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [2]": communication error with an integrated avionics unit | opt: satellite telephone weather | sourced | low |
| WXR-422 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [3]": general error | opt: satellite telephone weather | sourced | low |
| WXR-423 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [4]": several automatic requests failed lately, or an integrated avionics unit is off line | opt: satellite telephone weather | sourced | low |
| WXR-424 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [5]": satellite telephone or weather service not accessible | opt: satellite telephone weather | sourced | low |
| WXR-425 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [6]": communication error | opt: satellite telephone weather | sourced | low |
| WXR-426 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [7]": transfer timed out | opt: satellite telephone weather | sourced | low |
| WXR-427 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [8]": server error or invalid data | opt: satellite telephone weather | sourced | low |
| WXR-428 | 02177-03b#tab-6-9 | Request status "Connext Comm Error [9]": something went wrong while data was read or written | opt: satellite telephone weather | sourced | low |
| WXR-429 | 02177-03b#tab-6-9 | Request status "Connext Login Invalid": problem with the registration | opt: satellite telephone weather | sourced | low |
| WXR-430 | 02177-03b#tab-6-9 | Request status "Connext Server Temp Inop": server out of service, back in less than 30 minutes | opt: satellite telephone weather | sourced | low |
| WXR-431 | 02177-03b#tab-6-9 | Request status "Connext Server Inop": the server will not be back within 30 minutes | opt: satellite telephone weather | sourced | low |
| WXR-432 | 02177-03b#tab-6-9 | Request status "Invalid Coverage Area": no ticked waypoint, flight plan or destination with contents | opt: satellite telephone weather | sourced | low |
| WXR-433 | 02177-03b#tab-6-9 | Request status "No Connext Subscription": not subscribed, or wrong access code | opt: satellite telephone weather | sourced | low |
| WXR-434 | 02177-03b#tab-6-9 | Request status "Reduce Request Area": the data exceed the memory | opt: satellite telephone weather | sourced | low |
| WXR-435 | 02177-03b#tab-6-9 | Request status "Request Canceled": cancelled by the user (02177-03b#s6-1-cancelling-a-connext-data-request-in-progress spells "Request Cancelled") | opt: satellite telephone weather | sourced | low |
| WXR-436 | 02177-03b#tab-6-9 | Request status "Request Failed - Try Again": the request timed out | opt: satellite telephone weather | sourced | low |
| WXR-438 | 02177-03b#s6-1-abnormal-operations-for-garmin-connext-weather | In reversionary mode no new data come from manual requests; automatic requests on before go on unless inhibited by errors | opt: satellite telephone weather | sourced | low |

### Satellite telephone

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-010 | 02177-03b#s1-1-line-replaceable-units-lru | Satellite telephone transceiver: voice through the headsets, data link weather and text messages. | opt: satellite telephone | sourced | high |
| SYS-285 | 02177-03b#tab-1-5 | Group Aux: Satellite Phone: Telephone (Phone softkey) and Text Messaging (SMS softkey). | opt: satellite telephone | sourced | low |
| CNS-031 | 02177-03b#s4-1-audio-panel-controls | TEL key: telephone audio; lamp off, white (wired source), blue (wireless source) in turn. | opt: satellite telephone | sourced | medium |
| ADD-143 | 02177-03b#s8-5 | A satellite transceiver gives low speed datalink, telephone and short messages (SMS); the telephone is heard and spoken through the audio panel and the headsets. | opt: satellite telephone | sourced | low |
| ADD-144 | 02177-03b#s8-5 | Pages: 'Aux - Telephone' and 'Aux - Text Messaging', both reached at 'Aux - Satellite Phone' in the page list; the 'Phone' and 'SMS' softkeys change between them. | opt: satellite telephone | sourced | low |
| ADD-145 | 02177-03b#s8-5 | With a wireless transceiver too, calls and messages can be made from a portable device. | opt: satellite telephone | sourced | low |
| ADD-146 | 02177-03b#s8-5-registering-the-system-for-datalink-services | The transceiver's serial number stands on 'Aux - System Status' under the LRU 'GSR 1', the 'System ID' in the 'Airframe' box; both are needed to register the service. | opt: satellite telephone | sourced | low |
| ADD-147 | 02177-03b#s8-5-disabling-enabling-telephone-and-low-speed-data-services | Page menu line 'Disable Iridium Transmission' turns the transceiver off; the line then reads 'Enable Iridium Transceiver' and turns it on. | opt: satellite telephone | sourced | low |
| ADD-148 | 02177-03b#fig-8-34 | Figure 8-34 layout of 'Aux - Telephone': boxes 'Phone Status', 'Volume Out' ('Adjust On Audio Panel'), 'Contact Details' ('Name', 'Phone Number', 'Email', 'Save', 'Cancel'), 'Contacts' (saved names, 'New Entry', 'Contacts Used 0 / 250'). | opt: satellite telephone | sourced | low |
| ADD-149 | 02177-03b#s8-5-disabling-enabling-telephone-and-low-speed-data-services | Softkeys of 'Aux - Telephone': 'Phone', 'SMS', 'Keypad', 'Dial', 'Answer', 'Hangup', 'Checklist'. | opt: satellite telephone | sourced | low |
| ADD-150 | 02177-03b#s8-5-contacts | Page menu of 'Aux - Telephone': 'Open Keypad', 'Dial a Phone Call', 'Answer Incoming Call', 'Hang Up Cockpit Phone', 'Disable Incoming Call Alerts', 'Disable Iridium Transmission', 'Call Selected Contact', 'Send SMS Text To Contact Email'; unavailable lines subdued. | opt: satellite telephone | sourced | low |
| ADD-151 | 02177-03b#s8-5-creating-a-new-contact | New contact: cursor to 'New Entry', ENT; the cursor goes to 'Name', 'Phone Number', 'Email', each closed with ENT; then 'Save' is highlighted and ENT stores the contact. | opt: satellite telephone | sourced | low |
| ADD-152 | 02177-03b#s8-5-creating-a-new-contact | While a text is entered the 'Symbols' softkey offers special characters: '*', '#', '.', ',', '-', '_', '!', '?', '@', 'More', 'Back'; 'More' cycles to further ones. | opt: satellite telephone | sourced | low |
| ADD-153 | 02177-03b#s8-5-editing-a-contact | Edit a contact: cursor on its name, 'Edit' softkey, cursor in 'Name', ENT after each field, then 'Save' highlighted, ENT. | opt: satellite telephone | sourced | low |
| ADD-154 | 02177-03b#s8-5-deleting-a-contact | Delete a contact: cursor on its name, 'Delete' softkey, confirmation window, ENT on 'OK'. | opt: satellite telephone | sourced | low |
| ADD-155 | 02177-03b#s8-5-viewing-the-aux-telephone-page | The phone status box draws the internal phone, the external phone and the line between them. | opt: satellite telephone | sourced | low |
| ADD-156 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone is idle (white and blue handset). | opt: satellite telephone | sourced | low |
| ADD-157 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone is ringing (white with cyan arcs). | opt: satellite telephone | sourced | low |
| ADD-158 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone has a dial tone or is connected to another phone (green). | opt: satellite telephone | sourced | low |
| ADD-159 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone dialed is busy (light blue circle with an hourglass). | opt: satellite telephone | sourced | low |
| ADD-160 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: this phone is calling another one (green). | opt: satellite telephone | sourced | low |
| ADD-161 | 02177-03b#s8-5 | Table 8-2 symbol: phone has failed (orange circle). | opt: satellite telephone | sourced | low |
| ADD-162 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone status not known (white circle with an orange X). | opt: satellite telephone | sourced | low |
| ADD-163 | 02177-03b#s8-5-viewing-the-aux-telephone-page | Table 8-2 symbol: phone is disabled (white satellite). | opt: satellite telephone | sourced | low |
| ADD-164 | 02177-03b#tab-8-2 | Table 8-2 symbol: this phone is kept free for data (green). | opt: satellite telephone | sourced | low |
| ADD-165 | 02177-03b#tab-8-2 | Table 8-2 line: calling the other phone or incoming call from it (blue, dashed). | opt: satellite telephone | sourced | low |
| ADD-166 | 02177-03b#tab-8-2 | Table 8-2 line: the other phone is on hold (green, dashed). | opt: satellite telephone | sourced | low |
| ADD-167 | 02177-03b#tab-8-2 | Table 8-2 line: the phones are connected (green, solid). | opt: satellite telephone | sourced | low |
| ADD-168 | 02177-03b#s8-5-incoming-calls | An incoming call shows a pop-up window on every page but 'Aux - Telephone', a ringing phone symbol to the right of the page title, and the voice "Incoming Call" on the selected cockpit audio; the window shows 'Iridium' for a call over that network. | opt: satellite telephone | sourced | low |
| ADD-169 | 02177-03b#s8-5-incoming-calls | The pop-up may be held back, for example during takeoff. | opt: satellite telephone | sourced | low |
| ADD-170 | 02177-03b#s8-5-incoming-calls | The microphone is live from 'Answer' until the call ends; the push-to-talk switch is not used. | opt: satellite telephone | sourced | low |
| ADD-171 | 02177-03b#s8-5-incoming-calls | A call is answered with the 'Answer' softkey or the menu line 'Answer Incoming Call'. | opt: satellite telephone | sourced | low |
| ADD-172 | 02177-03b#s8-5-answering-a-call-from-the-cockpit | Pop-up softkey 'Ignore' closes the window and leaves the call unanswered; 'Phone' opens 'Aux - Telephone'. | opt: satellite telephone | sourced | low |
| ADD-173 | 02177-03b#s8-5-muting-incoming-call-alerts | Menu line 'Disable Incoming Call Alerts' silences voice and pop-up; the 'Phone Status' box then says 'Incoming Call Alerts Disabled'. | opt: satellite telephone | sourced | low |
| ADD-174 | 02177-03b#s8-5-outgoing-calls | An outside number is dialed as country code, city or area code, number. | opt: satellite telephone | sourced | low |
| ADD-175 | 02177-03b#tab-8-3 | Table 8-3 country codes of satellite systems (five rows): 870; 8810 or 8811; 8812 or 8813; 8816 or 8817; 8818 or 8819. | opt: satellite telephone | sourced | low |
| ADD-176 | 02177-03b#s8-5-making-an-external-call-from-the-cockpit-using-the-iridium | Dialing: 'Dial' softkey, window 'Phone Call' ('Phone To Call', 'Enter Phone Number', 'OK', 'Cancel'), number by FMS knob or number softkeys, ENT highlights 'OK', ENT calls. | opt: satellite telephone | sourced | low |
| ADD-177 | 02177-03b#s8-5-making-an-external-call-from-the-cockpit-using-the-iridium | 'Hangup' ends the call. | opt: satellite telephone | sourced | low |
| ADD-178 | 02177-03b#s8-5-making-an-external-call-from-the-cockpit-by-using-the | Calling a contact: cursor on the name with the small FMS knob, 'Call' softkey. | opt: satellite telephone | sourced | low |
| ADD-179 | 02177-03b#s8-5-placing-a-call-on-hold | 'Hold' softkey (or menu 'Put Current Call On Hold') isolates the cockpit phone from the call; 'Hold' again resumes it. | opt: satellite telephone | sourced | low |
| ADD-180 | 02177-03b#s8-5-text-messaging-sms | A text message has at most 160 characters, the email address included. | opt: satellite telephone | sourced | low |
| ADD-181 | 02177-03b#fig-8-42 | Figure 8-42 layout of 'Aux - Text Messaging': list 'SMS Text Messages' with 'Type', 'Address', 'Date / Time', below it 'Viewing', 'Sorting By', 'Message(s)'; box 'Notices' ('New', 'Sending', 'Used n / 250'). | opt: satellite telephone | sourced | low |
| ADD-182 | 02177-03b#s8-5-viewing-the-aux-text-messaging-page | Softkeys of 'Aux - Text Messaging': 'Phone', 'SMS', 'New', 'View', 'MRK Read', 'Delete', 'Arrange', 'Checklist'. | opt: satellite telephone | sourced | low |
| ADD-183 | 02177-03b#tab-8-4 | Table 8-4 symbol: received message not opened (closed envelope). | opt: satellite telephone | sourced | low |
| ADD-184 | 02177-03b#tab-8-4 | Table 8-4 symbol: received message opened (open envelope). | opt: satellite telephone | sourced | low |
| ADD-185 | 02177-03b#tab-8-4 | Table 8-4 symbol: a reply has been sent (open envelope with an arrow). | opt: satellite telephone | sourced | low |
| ADD-186 | 02177-03b#tab-8-4 | Table 8-4 symbol: saved message, draft not sent (sheet with a pencil). | opt: satellite telephone | sourced | low |
| ADD-187 | 02177-03b#tab-8-4 | Table 8-4 symbol: system is sending the message (bubble with an arrow). | opt: satellite telephone | sourced | low |
| ADD-188 | 02177-03b#tab-8-4 | Table 8-4 symbol: message has been sent (bubble with lines). | opt: satellite telephone | sourced | low |
| ADD-189 | 02177-03b#tab-8-4 | Table 8-4 symbol: system failed to send (bubble with an X). | opt: satellite telephone | sourced | low |
| ADD-190 | 02177-03b#s8-5-viewing-a-text-message-when-received | A new message shows a pop-up window ('1 New Text Message') on every page but 'Aux - Text Messaging', with the softkeys 'View', 'Ignore', 'Ignore All', 'SMS'. | opt: satellite telephone | sourced | low |
| ADD-191 | 02177-03b#s8-5-viewing-a-text-message-when-received | 'View' opens the message, 'Ignore' closes the window and leaves it unopened, 'Ignore All' also ignores all later messages, 'SMS' opens the page. | opt: satellite telephone | sourced | low |
| ADD-192 | 02177-03b#s8-5-enabling-disabling-incoming-text-message-pop-up-alerts | Menu lines 'Disable New Message Popups' and 'Enable New Message Popups'; while disabled the 'Notices' box says 'New Message Popups Disabled'. | opt: satellite telephone | sourced | low |
| ADD-193 | 02177-03b#s8-5-viewing-a-text-message-when-received | Page menu of 'Aux - Text Messaging' (as far as the pictures show it): 'Delete All Messages In List', 'Hide Inbox Messages', 'Hide Outbox Messages', 'Hide Draft Messages', 'Sort By Type', 'Sort By Address', 'Edit Predefined Messages', 'Disable New Message Popups'. | opt: satellite telephone | sourced | low |
| ADD-194 | 02177-03b#s8-5-reply-to-a-text-message | A read message is answered with the 'Reply' softkey or the menu line 'Reply To Message'. | opt: satellite telephone | sourced | low |
| ADD-195 | 02177-03b#s8-5-sending-a-new-text-message | A new message begins with the 'New' softkey or the menu line 'Draft New Message'; window 'SMS Text Message Draft' with 'To', 'Message' and 'Used 0 / 160', cursor in 'To'. | opt: satellite telephone | sourced | low |
| ADD-196 | 02177-03b#s8-5-sending-a-new-text-message | Text entry: FMS knob for letters, digits and "@"; softkeys 'Numbers', 'CapsLock' (upper and lower case), 'Symbols'. | opt: satellite telephone | sourced | low |
| ADD-197 | 02177-03b#s8-5-sending-a-new-text-message | Draft softkeys: 'Send' (asks; ENT on 'Yes' sends), 'Save' (kept in the outbox for later), 'Cancel' (deletes), 'Delete', 'PREDEFD'. | opt: satellite telephone | sourced | low |
| ADD-198 | 02177-03b#s8-5-sending-a-new-text-message-email-to-a-saved-contact | From 'Aux - Telephone' a contact gets a message with the softkeys 'Text EML' (email address) or 'Text PHN' (phone number). | opt: satellite telephone | sourced | low |
| ADD-199 | 02177-03b#s8-5-text-messaging-sms, 02177-03b#s8-5-creating-a-predefined-text-message | Predefined messages: menu 'Edit Predefined Messages', then 'New' or 'Draft New Predefined Message'; window 'Predefined SMS Text Message' with 'Title' and 'Message'; 'Save' or 'Cancel'. | opt: satellite telephone | sourced | low |
| ADD-200 | 02177-03b#s8-5-sending-a-predefined-text-message | In a draft 'PREDEFD' opens the 'Predefined Message Menu' window (list 'Options', box 'Preview'); ENT puts the text into the message, where it can be edited; the softkey is there only once a predefined message exists. | opt: satellite telephone | sourced | low |
| ADD-201 | 02177-03b#s8-5-text-message-boxes | Boxes: Inbox (read and unread), Outbox (sent and unsent), drafts; 'Arrange' offers 'Inbox', 'Outbox', 'Drafts', each a toggle with a green mark while shown. | opt: satellite telephone | sourced | low |
| ADD-202 | 02177-03b#s8-5-showing-inbox-messages | The list window names the boxes it shows at its lower left. | opt: satellite telephone | sourced | low |
| ADD-203 | 02177-03b#s8-5-viewing-messages-sorted-by-type, 02177-03b#s8-5-managing-text-messages | 'Arrange' also sorts: 'Type', 'Time', 'Address' (menu: 'Sort By Type', 'Sort By Date / Time', 'Sort By Address'); the order is named at the bottom centre of the list window. | opt: satellite telephone | sourced | low |
| ADD-204 | 02177-03b#s8-5-viewing-the-content-of-a-text-message | A message is opened with 'View', ENT or 'View Selected Message', and closed with 'Close' or 'Close Message'. | opt: satellite telephone | sourced | low |
| ADD-205 | 02177-03b#s8-5-managing-text-messages | 'MRK Read' (menu 'Mark Selected Message As Read') marks one message, 'Mark All New Messages As Read' all, after a question ('Yes', ENT). | opt: satellite telephone | sourced | low |
| ADD-206 | 02177-03b#s8-5-deleting-all-messages | 'Delete' (menu 'Delete Selected Message') deletes one message, 'Delete All Messages in List' all, after a question ('Yes', ENT). | opt: satellite telephone | sourced | low |

### Class B terrain warning

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| MAP-235 | 02177-03b#s5-8-dead-reckoning | With TAWS-B the annunciation in DR is `TAWS N/A` in an amber box on the PFD, as in the figure | opt: class B terrain warning | sourced | medium |
| TER-006 | 02177-03b#s6-3 | TAWS-B adds excessive descent rate, premature descent, negative climb rate and the five-hundred call to the forward looking alerts | opt: class B terrain warning | sourced | medium |
| TER-049 | 02177-03b#s6-3-terrain-page | Page title 'Map - TAWS-B' | opt: class B terrain warning | sourced | medium |
| TER-104 | 02177-03b#tab-6-17 | TAWS-B, excessive descent rate warning (EDR): "PULL UP", pop-up "PULL-UP", voice "Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-105 | 02177-03b#tab-6-17 | TAWS-B, reduced required terrain clearance warning (RTC): "PULL UP", "TERRAIN - PULL-UP", "Terrain, Terrain; Pull Up, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-106 | 02177-03b#tab-6-17 | TAWS-B, imminent line impact warning (ILI): "PULL UP", "WIRE AHEAD - PULL-UP", "Wire Ahead; Pull Up, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-107 | 02177-03b#tab-6-17 | TAWS-B, reduced required line clearance warning (RLC): "PULL UP", "WARNING - WIRE", "Wire, Wire; Pull Up, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-108 | 02177-03b#tab-6-17 | TAWS-B, imminent terrain impact warning (ITI): "PULL UP", "TERRAIN AHEAD - PULL-UP", "Terrain Ahead, Pull Up; Terrain Ahead, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-109 | 02177-03b#tab-6-17 | TAWS-B, reduced required obstacle clearance warning (ROC): "PULL UP", "OBSTACLE - PULL-UP", "Obstacle, Obstacle; Pull Up, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-110 | 02177-03b#tab-6-17 | TAWS-B, imminent obstacle impact warning (IOI): "PULL UP", "OBSTACLE AHEAD - PULL-UP", "Obstacle Ahead, Pull Up; Obstacle Ahead, Pull Up" | opt: class B terrain warning | sourced | medium |
| TER-111 | 02177-03b#tab-6-17 | TAWS-B, reduced required terrain clearance caution (RTC): "TERRAIN", "CAUTION - TERRAIN", "Caution, Terrain; Caution, Terrain" | opt: class B terrain warning | sourced | medium |
| TER-112 | 02177-03b#tab-6-17 | TAWS-B, imminent terrain impact caution (ITI): "TERRAIN", "TERRAIN AHEAD", "Terrain Ahead; Terrain Ahead" | opt: class B terrain warning | sourced | medium |
| TER-113 | 02177-03b#tab-6-17 | TAWS-B, reduced required line clearance caution (RLC): "TERRAIN", "CAUTION - WIRE", "Caution, Wire; Caution, Wire" | opt: class B terrain warning | sourced | medium |
| TER-114 | 02177-03b#tab-6-17 | TAWS-B, imminent line impact caution (ILI): "TERRAIN", "WIRE AHEAD", "Wire Ahead; Wire Ahead" | opt: class B terrain warning | sourced | medium |
| TER-115 | 02177-03b#tab-6-17 | TAWS-B, reduced required obstacle clearance caution (ROC): "TERRAIN", "CAUTION - OBSTACLE", "Caution, Obstacle; Caution, Obstacle" | opt: class B terrain warning | sourced | medium |
| TER-116 | 02177-03b#tab-6-17 | TAWS-B, imminent obstacle impact caution (IOI): "TERRAIN", "OBSTACLE AHEAD", "Obstacle Ahead; Obstacle Ahead" | opt: class B terrain warning | sourced | medium |
| TER-117 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | TAWS-B, premature descent alert caution (PDA): "TERRAIN", "TOO LOW - TERRAIN", "Too Low, Terrain" | opt: class B terrain warning | sourced | medium |
| TER-118 | 02177-03b#tab-6-17 | TAWS-B, altitude voice callout (VCO) "500": no annunciation, no pop-up, voice "Five-Hundred" | opt: class B terrain warning | sourced | medium |
| TER-119 | 02177-03b#tab-6-17 | TAWS-B, excessive descent rate caution (EDR): "TERRAIN", "SINK RATE", "Sink Rate" | opt: class B terrain warning | sourced | medium |
| TER-120 | 02177-03b#tab-6-17 | TAWS-B, negative climb rate caution (NCR): "TERRAIN", "DON'T SINK", "Don't Sink" | opt: class B terrain warning | sourced | medium |
| TER-121 | 02177-03b#s6-3-terrain-svt-and-taws-b-alerting-displays | TAWS-B warning plate "PULL UP": white letters on red; caution plate "TERRAIN": black letters on yellow | opt: class B terrain warning | sourced | medium |
| TER-129 | 02177-03b#s6-3-excessive-descent-rate-alert | Excessive descent rate alert (EDR): when closing on terrain too fast for the height above it | opt: class B terrain warning | sourced | medium |
| TER-130 | 02177-03b#s6-3-excessive-descent-rate-alert | EDR caution "SINK RATE" at or below this line (fpm, feet above terrain): 1300, 50; 1400, 140; 1700, 555; 2000, 975; 2300, 1390; 2400, 1500; 4900, 3060; 12000, 5500 (read off the curve) | opt: class B terrain warning | sourced | medium |
| TER-131 | 02177-03b#s6-3-additional-taws-b-alerting | EDR warning "PULL UP" at or below this line (fpm, feet above terrain): 1300, 50; 1400, 110; 1700, 445; 2000, 780; 2300, 1110; 2400, 1200; 4900, 2450; 12000, 4400 (read off the curve) | opt: class B terrain warning | sourced | medium |
| TER-132 | 02177-03b#s6-3-premature-descent-alerting | Premature descent alert (PDA): when the aircraft is much lower than a normal approach to a runway would have it | opt: class B terrain warning | sourced | medium |
| TER-133 | 02177-03b#s6-3-premature-descent-alerting | PDA works lower than 700 feet AGL, from 15 nm before the destination airport to 0.5 nm before the runway threshold | opt: class B terrain warning | sourced | medium |
| TER-134 | 02177-03b#s6-3-premature-descent-alerting | PDA line (NM to destination, feet above destination): 0.5, 0; 1, 121; 2, 205; 3, 264; 4, 310; 5, 350; 6, 362; 8, 390; 10, 423; 12, 467; 13, 497; 14, 540; 14.5, 571; 15, 700 (read off the curve); alert below it | opt: class B terrain warning | sourced | medium |
| TER-135 | 02177-03b#s6-3-negative-climb-rate-after-takeoff-alert-ncr | Negative climb rate after take-off alert (NCR): only when departing, height above terrain less than 700 feet, 5 nm or less from the departure airport, heading change less than 110 degrees from the departure heading | opt: class B terrain warning | sourced | medium |
| TER-136 | 02177-03b#s6-3-negative-climb-rate-after-takeoff-alert-ncr | NCR is triggered by altitude loss or by sink rate | opt: class B terrain warning | sourced | medium |
| TER-137 | 02177-03b#s6-3-negative-climb-rate-after-takeoff-alert-ncr | NCR altitude loss line: 10 ft at 50 ft above terrain, straight to 70 ft at 700 ft (read off the curve) | opt: class B terrain warning | sourced | medium |
| TER-138 | 02177-03b#s6-3-negative-climb-rate-after-takeoff-alert-ncr | NCR sink rate line: 65 fpm at 50 ft above terrain, straight to 500 fpm at 700 ft (read off the curve) | opt: class B terrain warning | sourced | medium |
| TER-139 | 02177-03b#s6-3-negative-climb-rate-after-takeoff-alert-ncr, 02046-02a#tab-6-19 | NCR voice: "Don't Sink" with the annunciations; the charts also name "Too Low, Terrain", which is another setting made at installation | opt: class B terrain warning | sourced | medium |
| TER-140 | 02177-03b#s6-3-five-hundred-voice-alert | "Five-hundred" call when the aircraft, coming down, has 500 feet left to the terrain or to the runway threshold | opt: class B terrain warning | sourced | medium |
| TER-141 | 02177-03b#s6-3-five-hundred-voice-alert | Within 5 nm of an airport the call refers to the elevation of the nearest runway threshold; more than 5 nm away to the terrain below (GPS altitude less terrain database) | opt: class B terrain warning | sourced | medium |
| TER-142 | 02177-03b#s6-3-five-hundred-voice-alert | The five-hundred call has no annunciation and no pop-up | opt: class B terrain warning | sourced | medium |
| TER-145 | 02177-03b#s6-3-inhibiting-alerting | While inhibited the annunciation "TAWS INH" stands on the PFD and the terrain page | opt: class B terrain warning | sourced | medium |
| TER-159 | 02177-03b#s6-3-taws-b | At power-up TAWS-B tests its annunciations and voices and ends with a voice alert | opt: class B terrain warning | sourced | medium |
| TER-160 | 02177-03b#s6-3-taws-b | Manual test: TAWS-B page, MENU, 'Test TAWS System', ENT; not available when the ground speed exceeds 30 knots | opt: class B terrain warning | sourced | medium |
| TER-161 | 02177-03b#s6-3-manually-testing-the-taws-b-system | TAWS-B, test in progress: "TAWS TEST", centre banner "TAWS TEST", no voice | opt: class B terrain warning | sourced | medium |
| TER-162 | 02177-03b#s6-3-manually-testing-the-taws-b-system | TAWS-B, test passed: no annunciation, voice "TAWS System Test OK" | opt: class B terrain warning | sourced | medium |
| TER-163 | 02177-03b#tab-6-19 | TAWS-B, FLTA alerting inhibited: "TAWS INH", no banner, no voice | opt: class B terrain warning | sourced | medium |
| TER-164 | 02177-03b#tab-6-19 | TAWS-B, no GPS position: "TAWS N/A", banner "NO GPS POSITION", voice "TAWS Not Available" | opt: class B terrain warning | sourced | medium |
| TER-165 | 02177-03b#tab-6-19 | TAWS-B, GPS signal excessively degraded or out of the database area: "TAWS N/A", no banner, voice "TAWS Not Available" | opt: class B terrain warning | sourced | medium |
| TER-166 | 02177-03b#s6-3-manually-testing-the-taws-b-system | TAWS-B, test failed, database missing or invalid, invalid software configuration or audio fault: "TAWS FAIL", banner "TAWS FAIL", voice "TAWS System Failure" | opt: class B terrain warning | sourced | medium |
| TER-167 | 02177-03b#tab-6-19 | MFD terrain or obstacle database missing or invalid while TAWS works with those of the PFD: banner "TERRAIN DATABASE FAILURE", no annunciation, no voice | opt: class B terrain warning | sourced | medium |
| TER-168 | 02177-03b#tab-6-19 | When the GPS signal or the database area is regained: voice "TAWS Available" | opt: class B terrain warning | sourced | medium |
| TER-169 | 02177-03b#s6-3-manually-testing-the-taws-b-system | Status plates "TAWS TEST" and "TAWS INH": black letters on white; "TAWS N/A" and "TAWS FAIL": black letters on yellow | opt: class B terrain warning | sourced | medium |

### Mode S traffic service

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| TFC-001 | 02177-03b#s6-4 | Any other traffic system or service that is installed switches this service (TIS) off; with an ADS-B in transponder it does not appear at all | opt: Mode S traffic service | sourced | medium |
| TFC-002 | 02177-03b#s6-4 | Traffic comes from terminal radar ground stations through the transponder and is updated every five seconds | opt: Mode S traffic service | sourced | medium |
| TFC-003 | 02177-03b#s6-4 | At most eight traffic symbols, for aircraft within 7.5 nm that are no more than 3000 feet lower or 3500 feet higher than own aircraft | opt: Mode S traffic service | sourced | medium |
| TFC-005 | 02177-03b#s6-4-traffic-display-symbology | TIS symbol, non-threat traffic: open white diamond | opt: Mode S traffic service | sourced | medium |
| TFC-006 | 02177-03b#s6-4-traffic-display-symbology | TIS symbol, traffic advisory (TA): solid amber/yellow disc | opt: Mode S traffic service | sourced | medium |
| TFC-007 | 02177-03b#s6-4-traffic-display-symbology | TIS symbol, traffic advisory off scale: half yellow, half black disc at the outer ring, at the bearing of the traffic | opt: Mode S traffic service | sourced | medium |
| TFC-008 | 02177-03b#s6-4-traffic-display-symbology | TIS: a line from the symbol shows the direction of movement to the nearest 45° | opt: Mode S traffic service | sourced | medium |
| TFC-009 | 02177-03b#s6-4-traffic-display-symbology | TIS: when a TA is too far out for a map, that map says so at its bottom left | opt: Mode S traffic service | sourced | medium |
| TFC-010 | 02177-03b#s6-4-traffic-display-symbology | TIS: traffic without bearing is written out, on the traffic page in the centre, on other maps in a banner at the bottom left | opt: Mode S traffic service | sourced | medium |
| TFC-011 | 02177-03b#s6-4-traffic-display-symbology | TIS: altitude difference in hundreds of feet, above the symbol when the traffic is higher, below it when lower | opt: Mode S traffic service | sourced | medium |
| TFC-012 | 02177-03b#s6-4-traffic-display-symbology | TIS: an up or down arrow to the right of the symbol for more than 500 fpm climb or descent | opt: Mode S traffic service | sourced | medium |
| TFC-013 | 02177-03b#s6-4-displaying-traffic-data | TIS can be shown on: PFD maps, navigation map, traffic page, 'Aux - Trip Planning', Nearest pages, 'FPL - Active Flight Plan' | opt: Mode S traffic service | sourced | medium |
| TFC-018 | 02177-03b#s6-4-customizing-traffic-display-on-the-map-navigation-map-page | TIS, 'Map Setup' (elsewhere printed 'Map Settings'), group 'Traffic', 'Traffic Mode': 'All Traffic' or 'TA Only' | opt: Mode S traffic service | sourced | medium |
| TFC-019 | 02177-03b#s6-4-customizing-traffic-display-on-the-map-navigation-map-page | TIS, 'Map Setup', group 'Traffic': 'Traffic' on/off, 'Traffic Symbols' maximum range, 'Traffic Labels' maximum range or off | opt: Mode S traffic service | sourced | medium |
| TFC-020 | 02177-03b#s6-4 | TIS on PFD maps: "Map/HSI", "Traffic" switches it on and off | opt: Mode S traffic service | sourced | medium |
| TFC-021 | 02177-03b#s6-4-map-traffic-map-page | TIS: the traffic page has a range of 2 to 12 nm with the joystick, shown by rings (figure: 2/6 and 6/12) | opt: Mode S traffic service | sourced | medium |
| TFC-022 | 02177-03b#s6-4-map-traffic-map-page | TIS goes to Standby by itself on the ground, and from Standby to Operating once airborne | opt: Mode S traffic service | sourced | medium |
| TFC-023 | 02177-03b#s6-4-displaying-traffic-on-the-map-traffic-map-page | TIS: "Operate" softkey (key 7), or MENU, 'Operate Mode' (shown in standby), ENT, starts the display of traffic | opt: Mode S traffic service | sourced | medium |
| TFC-024 | 02177-03b#s6-4-displaying-traffic-on-the-map-traffic-map-page | TIS page softkeys: "Standby" (6), "Operate" (7), "TNA Mute" (9), "Checklist" (12) | opt: Mode S traffic service | sourced | medium |
| TFC-025 | 02177-03b#s6-4-tis-alerts | TIS alert: when the number of TAs grows from one scan to the next a single "Traffic" is spoken; none while the number stays or falls | opt: Mode S traffic service | sourced | medium |
| TFC-026 | 02177-03b#s6-4-tis-alerts | TIS alert: 'TRAFFIC' to the right of the airspeed tape, flashing for five seconds, then steady until no TA is left | opt: Mode S traffic service | sourced | medium |
| TFC-027 | 02177-03b#s6-4-tis-alerts | TIS alert: the PFD inset map or HSI map opens by itself with traffic | opt: Mode S traffic service | sourced | medium |
| TFC-028 | 02177-03b#s6-4 | TIS non-bearing traffic is written as "TA 4.0NM +05↓": distance, altitude difference in hundreds, trend | opt: Mode S traffic service | sourced | medium |
| TFC-029 | 02177-03b#s6-4-tis-alerts | TIS: voice "TIS Not Available" when the service stops or no longer reaches the aircraft | opt: Mode S traffic service | sourced | medium |
| TFC-030 | 02177-03b#s6-4-muting-the-tis-not-available-voice-alert | TIS: "TNA Mute" softkey, or MENU, '"Not Available" Mute On' (shown when off), ENT, mutes that voice | opt: Mode S traffic service | sourced | medium |
| TFC-031 | 02177-03b#s6-4-muting-the-tis-not-available-voice-alert | TIS: the mute status stands on the traffic page, "TNA MUTE OFF" or on, in the upper right corner (figure and one sentence; another says upper left) | opt: Mode S traffic service | sourced | medium |
| TFC-032 | 02177-03b#s6-4-system-status | TIS tests itself at power-up; passed: Standby on the ground, Operating in the air; failed: a message in the centre of the traffic page | opt: Mode S traffic service | sourced | medium |
| TFC-033 | 02177-03b#tab-6-22 | TIS centre banner "NO DATA": nothing received from the transponder | opt: Mode S traffic service | sourced | medium |
| TFC-034 | 02177-03b#tab-6-22 | TIS centre banner "DATA FAILED": data come, but with a failure in the stream | opt: Mode S traffic service | sourced | medium |
| TFC-035 | 02177-03b#tab-6-22 | TIS centre banner "FAILED": the transponder has failed | opt: Mode S traffic service | sourced | medium |
| TFC-036 | 02177-03b#tab-6-22 | TIS centre banner "UNAVAILABLE": there is no service, or it does not reach the aircraft | opt: Mode S traffic service | sourced | medium |
| TFC-037 | 02177-03b#tab-6-22 | TIS mode "DATA FAILED": centre "TRFC FAIL", overlay icon crossed out | opt: Mode S traffic service | sourced | medium |
| TFC-038 | 02177-03b#tab-6-22 | TIS mode "NO DATA": centre "TRFC FAIL", overlay icon crossed out | opt: Mode S traffic service | sourced | medium |
| TFC-039 | 02177-03b#tab-6-22 | TIS mode "OPERATING": no centre banner, plain overlay icon | opt: Mode S traffic service | sourced | medium |
| TFC-040 | 02177-03b#tab-6-22 | TIS mode "OPERATING" with the service unavailable: centre "UNAVAILABLE" | opt: Mode S traffic service | sourced | medium |
| TFC-041 | 02177-03b#tab-6-22 | TIS mode "STANDBY": centre "STANDBY", overlay icon crossed out | opt: Mode S traffic service | sourced | medium |
| TFC-042 | 02177-03b#tab-6-22 | TIS mode "UNIT FAILED": centre "TRFC FAIL", overlay icon crossed out | opt: Mode S traffic service | sourced | medium |
| TFC-043 | 02177-03b#s6-4-switching-between-tis-modes | TIS: "Standby" and "Operate" softkeys, or MENU, 'Operate Mode' / 'Standby Mode' (the other one), ENT, switch the mode; it stands in the upper right corner | opt: Mode S traffic service | sourced | medium |
| TFC-044 | 02177-03b#tab-6-23 | TIS banner lower left "TA OFF SCALE": a TA is outside the selected range; removed when it comes within (on the traffic page a symbol instead) | opt: Mode S traffic service | sourced | medium |
| TFC-045 | 02177-03b#tab-6-23 | TIS banner lower left "TA X.X ± XX ↕": TA without bearing, distance in nm, altitude in hundreds of feet, trend (on the traffic page in the centre) | opt: Mode S traffic service | sourced | medium |
| TFC-046 | 02177-03b#tab-6-23 | TIS banner "AGE MM:SS": data not refreshed within 6 seconds; after another 6 seconds the traffic is removed | opt: Mode S traffic service | sourced | medium |
| TFC-047 | 02177-03b#tab-6-23 | TIS banner "TRFC COAST": 6 to 12 seconds since the last message | opt: Mode S traffic service | sourced | medium |
| TFC-048 | 02177-03b#tab-6-23 | TIS banner "TRFC RMVD": traffic removed, 12 to 60 seconds since the last message | opt: Mode S traffic service | sourced | medium |
| TFC-049 | 02177-03b#tab-6-23 | TIS banner "TRFC FAIL": traffic data have failed | opt: Mode S traffic service | sourced | medium |
| TFC-050 | 02177-03b#tab-6-23 | TIS banner "NO TRFC DATA": traffic has not been detected | opt: Mode S traffic service | sourced | medium |
| TFC-051 | 02177-03b#tab-6-23 | TIS banner "TRFC UNAVAIL": there is no service, or it does not reach the aircraft | opt: Mode S traffic service | sourced | medium |
| TFC-052 | 02177-03b#s6-4-switching-between-tis-modes | TIS banners are yellow letters on black; coast and age stand one over the other | opt: Mode S traffic service | sourced | medium |

### Active traffic system

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-013 | 02177-03b#s1-1-line-replaceable-units-lru | Active traffic advisory system independent of ground stations. | opt: active traffic system | sourced | high |
| TFC-053 | 02177-03b#s6-5 | The active traffic unit (TAS) interrogates transponders; an aircraft without an operating transponder is not seen | opt: active traffic system | sourced | medium |
| TFC-054 | 02177-03b#s6-5 | The unit tracks up to 45 aircraft with Mode A or C and up to 30 with Mode S; at most the 30 with the highest threat potential are shown | opt: active traffic system | sourced | medium |
| TFC-055 | 02177-03b#s6-5-tas-theory-of-operation | For each aircraft distance, relative bearing, and if reported altitude and vertical trend are derived; the closure rate to the closest point of approach decides on a TA | opt: active traffic system | sourced | medium |
| TFC-056 | 02177-03b#s6-5-traffic-surveillance-volume | Surveillance of the active unit: ±10,000 feet, up to 22 NM ahead, less to the sides and behind, less in dense traffic | opt: active traffic system | sourced | medium |
| TFC-057 | 02177-03b#s6-5-traffic-surveillance-volume | With an ADS-B in transponder the active unit's traffic is improved with position reports, traffic outside its range and ground station reports are added | opt: active traffic system | sourced | medium |
| TFC-058 | 02177-03b#s6-5-traffic-surveillance-volume | The active unit leaves out traffic that it takes to be on the ground; a Mode C aircraft below 300' AGL that does not climb counts as such. With ADS-B in such traffic is shown in SURF mode | opt: active traffic system | sourced | medium |
| TFC-059 | 02177-03b#s6-5-traffic-display-symbology | TAS symbol, non-threat traffic: open white diamond | opt: active traffic system | sourced | medium |
| TFC-060 | 02177-03b#tab-6-24 | TAS symbol, proximity advisory (PA): solid white diamond | opt: active traffic system | sourced | medium |
| TFC-061 | 02177-03b#s6-5-traffic-display-symbology | TAS symbol, traffic advisory (TA): solid yellow disc | opt: active traffic system | sourced | medium |
| TFC-062 | 02177-03b#s6-5-traffic-display-symbology | TAS symbol, traffic advisory off scale: half yellow, half black disc at the edge | opt: active traffic system | sourced | medium |
| TFC-063 | 02177-03b#s6-5-traffic-display-symbology | With a transponder that only sends ADS-B, directional symbols exist for TA, PA and other traffic: arrowheads in the direction of the track | opt: active traffic system | sourced | medium |
| TFC-081 | 02177-03b#s6-5-ta-alerting-conditions | TAS sensitivity level A up to a height of 2,000' AGL above the terrain; when that height is unknown, at ground speeds under 120 knots | opt: active traffic system | sourced | medium |
| TFC-082 | 02177-03b#s6-5-ta-alerting-conditions | TAS sensitivity level B in all other conditions | opt: active traffic system | sourced | medium |
| TFC-083 | 02177-03b#s6-5-ta-alerting-conditions | TAS level A, altitude known: TA in each of three cases. The closing rate leaves less than 20 seconds both vertically and horizontally; it leaves less than 20 seconds horizontally and the vertical separation is 600 feet or less; the range is 0.2 nm or less and the vertical separation 600 feet or less | opt: active traffic system | sourced | medium |
| TFC-084 | 02177-03b#s6-5-ta-alerting-conditions | TAS level A, altitude unknown: TA when less than 15 seconds of separation, or range within 0.2 NM | opt: active traffic system | sourced | medium |
| TFC-085 | 02177-03b#s6-5-ta-alerting-conditions | TAS level B, altitude known: TA in each of three cases. The closing rate leaves less than 30 seconds both vertically and horizontally; it leaves less than 30 seconds horizontally and the vertical separation is 800 feet or less; the range is 0.55 nm or less and the vertical separation 800 feet or less | opt: active traffic system | sourced | medium |
| TFC-086 | 02177-03b#s6-5-ta-alerting-conditions | TAS level B, altitude unknown: TA when less than 20 seconds of separation, or range within 0.55 NM | opt: active traffic system | sourced | medium |
| TFC-090 | 02177-03b#tab-6-28 | Voice distance (TAS): "Less than one mile", "One Mile" through "Ten Miles", "More than ten miles" | opt: active traffic system | sourced | medium |
| TFC-098 | 02177-03b#s6-5-system-test | Test voices with the transponder that only sends ADS-B: "TAS System Test Passed." or "TAS System Test Failed." | opt: active traffic system | sourced | medium |
| TFC-105 | 02177-03b#s6-5-operation | TAS goes from Standby to Operating eight seconds after take-off by itself | opt: active traffic system | sourced | medium |
| TFC-106 | 02177-03b#s6-5-operation | TAS goes from Operating to Standby 24 seconds after landing by itself | opt: active traffic system | sourced | medium |
| TFC-107 | 02177-03b#s6-5-operation | TAS is in Standby when power is applied on the ground; traffic and TAs need Operating | opt: active traffic system | sourced | medium |
| TFC-108 | 02177-03b#s6-5-changing-traffic-system-modes-on-the-map-traffic-map-page | TAS softkey "TAS OPER" (key 6): mode "OPERATING" | opt: active traffic system | sourced | medium |
| TFC-109 | 02177-03b#s6-5-changing-traffic-system-modes-on-the-map-traffic-map-page | TAS softkey "TAS STBY" (key 5): mode "STANDBY" | opt: active traffic system | sourced | medium |
| TFC-110 | 02177-03b#s6-5-changing-traffic-system-modes-on-the-map-traffic-map-page | TAS modes from the menu: MENU, the mode, ENT | opt: active traffic system | sourced | medium |
| TFC-130 | 02177-03b#s6-5-changing-the-display-range-on-the-map-traffic-map-page | Without ADS-B in the smallest range is 2 and 6 nm | opt: active traffic system | sourced | medium |
| TFC-144 | 02177-03b#s6-5-system-status | TAS mode "TEST": 'TEST MODE' in the centre, icon on other maps crossed out | opt: active traffic system | sourced | medium |
| TFC-145 | 02177-03b#s6-5-system-status | TAS mode "OPERATING": plain icon on other maps | opt: active traffic system | sourced | medium |
| TFC-146 | 02177-03b#s6-5-system-status | TAS mode "STANDBY": also in white in the centre; icon crossed out | opt: active traffic system | sourced | medium |
| TFC-147 | 02177-03b#s6-5-system-status | TAS mode "FAIL": icon crossed out; cause in the centre; Operating cannot be selected | opt: active traffic system | sourced | medium |
| TFC-148 | 02177-03b#tab-6-32 | TAS centre "NO DATA": nothing received from the unit | opt: active traffic system | sourced | medium |
| TFC-149 | 02177-03b#tab-6-32 | TAS centre "DATA FAILED": the unit reports a failure of its own | opt: active traffic system | sourced | medium |
| TFC-150 | 02177-03b#tab-6-32 | TAS centre "FAILED": data in a wrong format | opt: active traffic system | sourced | medium |
| TFC-151 | 02177-03b#tab-6-33 | TAS banner lower left "TA OFF SCALE": a TA outside the selected range; removed when it comes within | opt: active traffic system | sourced | medium |
| TFC-152 | 02177-03b#tab-6-33 | TAS banner "TA X.X ± XX ↕": TA without bearing | opt: active traffic system | sourced | medium |
| TFC-153 | 02177-03b#tab-6-33 | TAS banner "TRFC FAIL": the unit has failed | opt: active traffic system | sourced | medium |
| TFC-154 | 02177-03b#tab-6-33 | TAS banner "NO TRFC DATA": nothing received from the unit | opt: active traffic system | sourced | medium |
| TFC-164 | 02177-03b#s6-6-ads-b-with-tas | With an active traffic unit, traffic of both sources that matches is shown once with the better data; traffic that does not match is shown from each source, so one aircraft may appear twice | opt: active traffic system | sourced | medium |
| TFC-198 | 02177-03b#s6-6-ads-b-system-status | With the ADS-B in transponder installed, ADS-B traffic is still shown when the active traffic unit has failed | opt: active traffic system | sourced | medium |
| ANN-052 | 02177-03b#voice-alerts | Voice "Traffic, Traffic": a traffic advisory (TAS system). | opt: active traffic system | sourced | high |
| ANN-054 | 02177-03b#voice-alerts | Voice "TAS System Test Passed": the TAS system passed the self test. | opt: active traffic system | sourced | high |
| ANN-055 | 02177-03b#voice-alerts | Voice "TAS System Test Failed": the TAS system failed the self test. | opt: active traffic system | sourced | high |
| ANN-177 | 02177-03b#system-messages | System message 'GTS CONFIG – GTS config error. Config service req'd.': settings differ from those of the display. | opt: active traffic system | sourced | medium |
| ANN-178 | 02177-03b#system-messages | System message 'GTS MANIFEST – GTS software mismatch, communication halted.': wrong software. | opt: active traffic system | sourced | medium |

### Runway monitor

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-293 | 02177-03b#tab-1-5 | Group FPL: SurfaceWatch Setup. | opt: runway monitor | sourced | low |
| SYS-318 | 02177-03b#s1-4-restoring-system-setup-defaults | Setup 1, box 'SurfaceWatch': 'Alerts' On or Off (picture: On). | opt: runway monitor | sourced | low |
| ADD-028 | 02177-03b#s8-3 | Runway monitoring gives voice and visual annunciations against runway incursions and excursions, on the ground and in the air. | opt: runway monitor | sourced | low |
| ADD-029 | 02177-03b#s8-3 | It needs the taxi diagram database. | opt: runway monitor | sourced | low |
| ADD-030 | 02177-03b#s8-3 | It is not fully available in reversionary mode. | opt: runway monitor | sourced | low |
| ADD-031 | 02177-03b#s8-3 | When the flight plan is modified, the data entered by hand on the 'FPL - SurfaceWatch' page are cleared. | opt: runway monitor | sourced | low |
| ADD-032 | 02177-03b#s8-3-inhibiting-uninhibiting-surfacewatch | The alerts are switched 'on' or 'off' on 'Aux - System Setup 1', field 'Alerts' of the box 'SurfaceWatch', with the small FMS knob. | opt: runway monitor | sourced | low |
| ADD-033 | 02177-03b#s8-3-information-box | An information box on the flight display tells the aircraft's place relative to aprons, taxiways and runways; it has three parts: currently occupied, approaching, crossing runways. | opt: runway monitor | sourced | low |
| ADD-034 | 02177-03b#s8-3-information-box, 02177-03b#s8-4-chartview-optional-day-night-view-selecting-day-night-or-automatic-view | The information box stands at the left edge of the flight display, left of the airspeed tape, x 0 to 150, y 288 to 351 in display pixels (figure 8-4, crop scaled by 1.95). | opt: runway monitor | sourced | low |
| ADD-035 | 02177-03b#s8-3-currently-occupied | Occupied part: 'ON' with the apron, taxiway or runway; on and aligned with a runway also the remaining distance: figure 'ON/RMNG', 'RWY 01L', '1200FT' in a 150 x 62 px box. | opt: runway monitor | sourced | low |
| ADD-036 | 02177-03b#s8-3-currently-occupied | In the air on the way in to an airport: 'AIRBORNE TO' and the identifier of the destination. | opt: runway monitor | sourced | low |
| ADD-037 | 02177-03b#s8-3-currently-occupied | Areas the taxi diagram does not label are not named in the box. | opt: runway monitor | sourced | low |
| ADD-038 | 02177-03b#s8-3-approaching-component | Approaching part: 'APPROACHING' with the apron, taxiway or runway and the distance to the runway. | opt: runway monitor | sourced | low |
| ADD-039 | 02177-03b#s8-3-approaching-component | Taxiing toward an intersection of several taxiways: the identifiers are listed in order of nearness, with the distance to the nearest. | opt: runway monitor | sourced | low |
| ADD-040 | 02177-03b#s8-3-approaching-component | Taxiing across an intersection of several taxiways: 'CROSSING', without a distance. | opt: runway monitor | sourced | low |
| ADD-041 | 02177-03b#s8-3-crossing-runways | Crossing part: the taxiways and runways the aircraft will meet, nearest first, each with its distance; runways behind the aircraft are not shown; it appears together with the occupied part. | opt: runway monitor | sourced | low |
| ADD-042 | 02177-03b#s8-3-alerts | The alert annunciations stand in the central part of the flight display, each with its voice. | opt: runway monitor | sourced | low |
| ADD-043 | 02177-03b#tab-8-1 | Table 8-1: 'TWY TAKEOFF', voice "Taxiway": the takeoff is not on a runway. | opt: runway monitor | sourced | low |
| ADD-044 | 02177-03b#tab-8-1 | Table 8-1: 'RWY TOO SHORT', voice "Runway Too Short": for this takeoff or landing the crew entered a longer distance than the runway has. | opt: runway monitor | sourced | low |
| ADD-045 | 02177-03b#tab-8-1 | Table 8-1: 'CHECK RUNWAY', voice "Check Runway": the runway of this takeoff or landing is another than the crew entered. | opt: runway monitor | sourced | low |
| ADD-046 | 02177-03b#tab-8-1 | Table 8-1: 'NOT A RUNWAY', voice "Not a Runway": the landing is not on a runway. | opt: runway monitor | sourced | low |
| ADD-047 | 02177-03b#s8-3-alerts | Takeoff alerts are given only while the system takes the phase of flight to be takeoff. | opt: runway monitor | sourced | low |
| ADD-048 | 02177-03b#s8-3-taxiway-takeoff | The taxiway takeoff alert also comes when the aircraft is not lined up with any runway; the box then names the occupied area and, by heading, the next one with its distance (figure 8-5: 'ON', 'TWY C6', line, 'APPROACHING', 'TWY C', '540FT', 152 x 108 px). | opt: runway monitor | sourced | low |
| ADD-049 | 02177-03b#s8-3-runway-too-short | Runway too short on takeoff: judged by where the aircraft is while it rolls and by the takeoff distance that the setup page requires; the box shows the runway and the remaining length. | opt: runway monitor | sourced | low |
| ADD-050 | 02177-03b#s8-3-runway-too-short, 02177-03b#s8-3-landing-alerts-runway-too-short | The runway length on the setup page is always that of the runway entered there, whichever runway raised the alert. | opt: runway monitor | sourced | low |
| ADD-051 | 02177-03b#s8-3-check-runway | Check runway on takeoff: the runway is not the departure runway entered; the box names the occupied runway. | opt: runway monitor | sourced | low |
| ADD-052 | 02177-03b#s8-3-landing-alerts | Landing alerts are given only while the system takes the phase of flight to be on final, and are removed when the pilot begins a climb for a go-around. | opt: runway monitor | sourced | low |
| ADD-053 | 02177-03b#s8-3-taxiway-landing | Taxiway landing: the box shows the destination airport's identifier and 'APPROACHING TWY'. | opt: runway monitor | sourced | low |
| ADD-054 | 02177-03b#s8-3-landing-alerts-runway-too-short | Runway too short on landing: the box shows the destination airport's identifier and 'APPROACHING REMAINING' with the remaining length. | opt: runway monitor | sourced | low |
| ADD-055 | 02177-03b#s8-3-landing-alerts-check-runway | Check runway on landing: the box shows the destination airport's identifier, the runway the aircraft is aligned with and the distance to it. | opt: runway monitor | sourced | low |
| ADD-056 | 02177-03b#s8-3-surfacewatch-setup | The runway selected on the setup page is drawn in cyan on the airport diagram and outlined in cyan in the synthetic vision. | opt: runway monitor | sourced | low |
| ADD-057 | 02177-03b#s8-3-surfacewatch-setup | The page 'FPL - SurfaceWatch Setup' has the Map Opt softkey; the lower softkeys 'Traffic' and 'STRMSCP' do nothing there. | opt: runway monitor | sourced | low |
| ADD-058 | 02177-03b#s8-3-selecting-required-takeoff-landing-distance | The setup page has the boxes 'Origin' (fields 'Airport', 'Runway', 'Runway Length', 'REQD Takeoff DIS') and 'Destination' ('Airport', 'Landing Runway', 'Runway Length', 'REQD Landing DIS'), each filled with the FMS knobs. | opt: runway monitor | sourced | low |
| ADD-059 | 02177-03b#s8-3-selecting-origin-destination-runway | While the small FMS knob is turned over the runways, the map previews the one chosen. | opt: runway monitor | sourced | low |
| ADD-060 | 02177-03b#s8-3-selecting-required-takeoff-landing-distance | 'Runway Length' turns yellow (amber in the text, yellow in figure 8-7) when it is less than the required distance entered. | opt: runway monitor | sourced | low |
| ADD-061 | 02177-03b#s8-3-selecting-required-takeoff-landing-distance | Setup page places (873 x 682 px crop at display x 151, y 56): map x 0 to 588; box 'Origin' x 596 to 867, y 24 to 160; box 'Destination' x 596 to 867, y 184 to 320. | opt: runway monitor | sourced | low |
| ANN-243 | 02177-03b#system-messages | System message 'NO RUNWAY POSITION DATA – Inhibit SurfaceWatch. No runway position data.': inhibit the runway monitoring. | opt: runway monitor | sourced | medium |
| ANN-268 | 02177-03b#system-messages | System message 'SURFACEWATCH DISABLED – Too far north/south.': the runway monitoring is disabled. | opt: runway monitor | sourced | medium |
| ANN-269 | 02177-03b#system-messages | System message 'SURFACEWATCH FAIL – Invalid audio configuration.': failed: audio configuration. | opt: runway monitor | sourced | medium |
| ANN-270 | 02177-03b#system-messages | System message 'SURFACEWATCH FAIL – Invalid configurable alerts.': failed: configurable alerts. | opt: runway monitor | sourced | medium |
| ANN-271 | 02177-03b#system-messages | System message 'SURFACEWATCH FAIL – One or more inputs invalid.': failed: inputs. | opt: runway monitor | sourced | medium |
| ANN-272 | 02177-03b#system-messages | System message 'SURFACEWATCH INHIBITED – Surfacewatch inhibited.': inhibited by the crew. | opt: runway monitor | sourced | medium |

### Lightning detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-177 | 02177-03b#s1-4-pfd-softkeys | Lightning level, STRMSCP: adds or removes the lightning detector's data on the flight display's map; annunciator green on, gray off. | opt: lightning detector | sourced | low |
| SYS-233 | 02177-03b#s1-4-mfd-softkeys, 02177-03b#fig-6-74 | Map Opt level, slot 6 STRMSCP: the lightning detector's data on the navigation map. | opt: lightning detector | sourced | low |
| SYS-271 | 02177-03b#s1-4-selecting-a-page-using-the-knob | Group Map: Stormscope. | opt: lightning detector | sourced | low |
| MAP-076 | 02177-03b#s5-2-map-orientation | Page menu item `Clear Stormscope® Lightning`: subdued unless the lightning detector is installed | opt: lightning detector | sourced | medium |
| LTG-001 | 02177-03b#s6-2 | On-board lightning and data link lightning cannot be shown on the same map at the same time | opt: lightning detector | sourced | low |
| LTG-002 | 02177-03b#s6-2 | Symbol for a strike less than 6 seconds old: large bold yellow bolt with black edge | opt: lightning detector | sourced | low |
| LTG-003 | 02177-03b#tab-6-10 | Symbol for a strike between 6 and 60 seconds old: smaller yellow bolt | opt: lightning detector | sourced | low |
| LTG-004 | 02177-03b#tab-6-10 | Symbol for a strike between 1 and 2 minutes old: large yellow "+" | opt: lightning detector | sourced | low |
| LTG-005 | 02177-03b#tab-6-10 | Symbol for a strike between 2 and 3 minutes old: small yellow "+" (older ones are not in the table; reading: no symbol) | opt: lightning detector | derived | low |
| LTG-006 | 02177-03b#s6-2 | Pages that can show it: PFD inset and HSI map, 'Map - Stormscope®' page, navigation map, 'Aux - Trip Planning', 'Aux - Video', Nearest pages | opt: lightning detector | sourced | low |
| LTG-007 | 02177-03b#s6-2-using-the-stormscope-page | 'Map - Stormscope®' page: a page of the Map page group, selected with the FMS knobs, with few map details; it also shows the active flight plan | opt: lightning detector | sourced | low |
| LTG-008 | 02177-03b#s6-2-using-the-stormscope-page | Ranges of the page: 25 nm, 50 nm, 100 nm, 200 nm; joystick clockwise increases, counter-clockwise decreases | opt: lightning detector | sourced | low |
| LTG-009 | 02177-03b#s6-2-using-the-stormscope-page | Orientation of the page: the heading is up, or the track when no heading is valid; not selectable | opt: lightning detector | sourced | low |
| LTG-010 | 02177-03b#s6-2-using-the-stormscope-page | Upper right corner: the mode "CELL" or "STRIKE" and below it the strike rate per minute, e.g. "46" | opt: lightning detector | sourced | low |
| LTG-011 | 02177-03b#s6-2-adjusting-the-map-stormscope-page-range | Cell mode groups discharges into cells; strike mode shows the approximate place of each strike | opt: lightning detector | sourced | low |
| LTG-012 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Softkey "Mode" shows the softkeys "Cell", "Strike", "Back" | opt: lightning detector | sourced | low |
| LTG-013 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Softkey "Cell" selects cell mode; the box reads "CELL" | opt: lightning detector | sourced | low |
| LTG-014 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Softkey "Strike" selects strike mode; the box reads "STRIKE" | opt: lightning detector | sourced | low |
| LTG-015 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Softkey "Back" returns to the top level of the page | opt: lightning detector | sourced | low |
| LTG-016 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Page menu: the mode that would be selected, 'Cell Mode' or 'Strike Mode', is highlighted in cyan; ENT selects it and closes the menu; MENU, CLR or the FMS knob push close without change | opt: lightning detector | sourced | low |
| LTG-017 | 02177-03b#s6-2-additional-stormscope-displays | Navigation maps: with the overlay on and the range within its maximum, a lightning icon stands on the map (lower right on the navigation map) | opt: lightning detector | sourced | low |
| LTG-018 | 02177-03b#s6-2-selecting-cell-or-strike-mode-on-the-map-stormscope-page | Navigation map page: mode and strike rate in the upper right corner, e.g. "CELL" and "Rate 0" with a bolt icon | opt: lightning detector | sourced | low |
| LTG-019 | 02177-03b#s6-2-displaying-stormscope-information-on-mfd-navigation-maps | Navigation maps of the MFD: "Map Opt", "STRMSCP" switches the overlay on and off | opt: lightning detector | sourced | low |
| LTG-020 | 02177-03b#s6-2-setting-up-stormscope-options-on-the-map-navigation-map-page | 'Map Settings', group 'Weather': lightning On/Off | opt: lightning detector | sourced | low |
| LTG-021 | 02177-03b#s6-2-setting-up-stormscope-options-on-the-map-navigation-map-page | 'Map Settings', group 'Weather': maximum range for the lightning symbols; beyond it they are removed | opt: lightning detector | sourced | low |
| LTG-022 | 02177-03b#s6-2-selecting-the-cell-or-strike-mode-on-the-map-navigation-map | 'Map Settings', group 'Weather': mode Cell or Strike | opt: lightning detector | sourced | low |
| LTG-023 | 02177-03b#s6-2-displaying-stormscope-information-on-pfd-maps | PFD maps: "Map/HSI", "Lightning", "STRMSCP" | opt: lightning detector | sourced | low |
| LTG-024 | 02177-03b#s6-2-stormscope-abnormal-operations | Without heading the strikes and cells do not turn with the aircraft; they must be cleared by hand after each turn | opt: lightning detector | sourced | low |
| LTG-025 | 02177-03b#s6-2-stormscope-abnormal-operations | Clearing on any map clears the lightning data on all displays | opt: lightning detector | sourced | low |
| LTG-026 | 02177-03b#s6-2-stormscope-abnormal-operations | Clear on the lightning page: softkey "Clear", or MENU, 'Clear Lightning Data', ENT | opt: lightning detector | sourced | low |
| LTG-027 | 02177-03b#s6-2-manually-clearing-stormscope-data-on-the-map-navigation-map | Clear on the navigation map: MENU, 'Clear Stormscope® Lightning', ENT | opt: lightning detector | sourced | low |
| LTG-028 | 02177-03b#s6-2-system-status | Failure: an amber banner "STORMSCOPE FAILED" in the centre of the lightning page and a system message in the alerts window of the PFD | opt: lightning detector | sourced | low |
| ANN-267 | 02177-03b#system-messages | System message 'STRMSCP FAIL – Stormscope has failed.': the lightning detector has failed. | opt: lightning detector | sourced | medium |

### Satellite radio

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-284 | 02177-03b#tab-1-5 | Group Aux: XM Radio, one page with two titles: 'Aux - XM Radio' (Radio softkey) and 'Aux - XM Information' (Info softkey). | opt: satellite radio | sourced | low |
| CNS-187 | 02177-03b#s4-5-siriusxm-radio-entertainment | Satellite radio audio is heard by pilot and passengers; a plug in a music jack removes it from that input. | opt: satellite radio | sourced | low |
| ADD-218 | 02177-03b#s8-7 | The satellite radio receiver plays entertainment channels at any altitude over the continental United States. | opt: satellite radio | sourced | low |
| ADD-219 | 02177-03b#s8-7-activating-siriusxm-satellite-radio-services, 02177-03b#s8-7-activating-the-siriusxm-satellite-radio-services | The page 'Aux - XM Information' (softkey 'Info') shows 'Data Radio ID', 'Audio Radio ID', 'Data Signal Strength', 'Audio Signal Strength', 'Service Class' and the box 'Weather Products'. | opt: satellite radio | sourced | low |
| ADD-220 | 02177-03b#s8-7-activating-the-siriusxm-satellite-radio-services | Softkey 'Lock' completes the activation after a question ('Yes', ENT). | opt: satellite radio | sourced | low |
| ADD-221 | 02177-03b#s8-7 | Weather products, green square when active, empty when not: 'AIRMET', 'Canada', 'City Forecast', 'Cloud Tops', 'County Warnings', 'Cyclone', 'Echo Tops', 'Freezing Levels', 'Lightning', 'METAR', 'NEXRAD', 'Radar Coverage', 'Cell Movement', 'SIGMET', 'Surface Analysis', 'TAF', 'TFR', 'Winds Aloft', 'Icing/SLD', 'Turbulence', 'AIREPS', 'PIREPS'. | opt: satellite radio | sourced | low |
| ADD-222 | 02177-03b#s8-7-selecting-the-aux-xm-radio-page | The page 'Aux - XM Radio' (softkey 'Radio') has the boxes 'Active Channel', 'Channels' ('Channel', 'Name', 'Title', 'Category'; a white arrow marks the active one), 'Category' and 'Volume'. | opt: satellite radio | sourced | low |
| ADD-223 | 02177-03b#s8-7-selecting-the-aux-xm-radio-page | Its softkeys: 'Engine', 'Radio', 'Info', 'Channel', 'Category', 'Volume', 'Presets', 'Checklist'. | opt: satellite radio | sourced | low |
| ADD-224 | 02177-03b#s8-7-selecting-a-channel-from-the-channels-list | 'Channel' opens 'CH +', 'CH -' and 'Direct CH' (number softkeys, then ENT); the list can also be scrolled with the large FMS knob, ENT chooses. | opt: satellite radio | sourced | low |
| ADD-225 | 02177-03b#s8-7-category | 'Category' opens 'CAT +' and 'CAT -'; the field 'Category' lists 'All Categories', 'Pop', 'Rock', 'Hip-Hop/R&B', 'Dance/Electronic', 'Country', 'Christian', 'Jzz/Stndrd/Clscl', 'Family', 'Sports' and more, and 'Presets'. | opt: satellite radio | sourced | low |
| ADD-226 | 02177-03b#s8-7-setting-a-preset-channel-number | 15 presets: 'Presets' shows 'Preset 1' to 'Preset 5', 'More' the next five, twice; a preset softkey chooses, 'Set' stores the active channel there. | opt: satellite radio | sourced | low |
| ADD-227 | 02177-03b#s8-7-setting-a-preset-channel-number | 'Back', or 45 seconds without a softkey, return to the top level softkeys. | opt: satellite radio | sourced | low |
| ADD-228 | 02177-03b#s8-7-adjusting-the-volume | 'Volume' opens 'VOL -' and 'VOL +'; the volume is shown as a percentage with a bar of 21 cells; after a press the small FMS knob works too, as does the audio panel's volume knob with MUS1 or MUS2. | opt: satellite radio | sourced | low |
| ANN-131 | 02177-03b#system-messages | System message 'GDL69 CONFIG – GDL 69 config error. Config service req'd.': settings differ from the backup memory. | opt: satellite radio | sourced | medium |
| ANN-132 | 02177-03b#system-messages | System message 'GDL69 FAIL – GDL 69 has failed.': the receiver has failed. | opt: satellite radio | sourced | medium |
| ANN-133 | 02177-03b#system-messages | System message 'GDL69 MANIFEST – GDL software mismatch, communication halted.': wrong software. | opt: satellite radio | sourced | medium |
| DBM-030 | 02177-03b#tab-8-9 | Receiver message 'CHECK ANTENNA' on 'Aux - XM Information': antenna error. | opt: satellite radio | sourced | low |
| DBM-031 | 02177-03b#tab-8-9 | Receiver message 'UPDATING' on the information page: the receiver updates its encryption code. | opt: satellite radio | sourced | low |
| DBM-032 | 02177-03b#tab-8-9 | Receiver message 'NO SIGNAL' on the information page: the signal is too weak. | opt: satellite radio | sourced | low |
| DBM-033 | 02177-03b#tab-8-9 | Receiver message 'LOADING' on the radio page: channel audio or information is being acquired. | opt: satellite radio | sourced | low |
| DBM-034 | 02177-03b#tab-8-9 | Receiver message 'OFF AIR' on the radio page: the channel is not in service. | opt: satellite radio | sourced | low |
| DBM-035 | 02177-03b#tab-8-9 | Receiver message '--------' on the radio page: channel information is missing. | opt: satellite radio | sourced | low |
| DBM-036 | 02177-03b#tab-8-9 | Receiver message 'ACTIVATION REQUIRED' on the information page: the subscription is not activated. | opt: satellite radio | sourced | low |
| DBM-037 | 02177-03b#tab-8-9 | Receiver message 'DETECTING ACTIVATION' on the information page: the subscription is being activated. | opt: satellite radio | sourced | low |
| DBM-038 | 02177-03b#tab-8-9 | Receiver message 'WAITING FOR DATA...' on the information page: subscription confirmed, data are being loaded. | opt: satellite radio | sourced | low |

### Satellite weather

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-176 | 02177-03b#s1-4-pfd-softkeys | Lightning level, Datalink: chooses the data link source of lightning. | opt: satellite weather | sourced | low |
| WXR-165 | 02177-03b#s6-1-customizing-the-weather-data-link-page | With more than one source installed, the same maximum range counts for the comparable product of each source | opt: satellite weather | sourced | low |
| WXR-174 | 02177-03b#tab-6-4 | Settings shared between sources: radar with no radar coverage: "NEXRAD" (satellite radio) = "PRECIP" (satellite telephone) = "NEXRAD" (broadcast) | opt: satellite weather | sourced | low |
| WXR-175 | 02177-03b#tab-6-4 | Settings shared between sources: "CLD TOP" (satellite radio) = "IR SAT" (satellite telephone); broadcast: not available | opt: satellite weather | sourced | low |
| WXR-176 | 02177-03b#tab-6-4 | Settings shared between sources: "XM LTNG" = "DL LTNG"; broadcast: not available | opt: satellite weather | sourced | low |
| WXR-177 | 02177-03b#tab-6-4 | Settings shared between sources: "SIG/AIR" of all three | opt: satellite weather | sourced | low |
| WXR-178 | 02177-03b#tab-6-4 | Settings shared between sources: METARs of all three | opt: satellite weather | sourced | low |
| WXR-179 | 02177-03b#tab-6-4 | Settings shared between sources: winds aloft of all three | opt: satellite weather | sourced | low |
| WXR-180 | 02177-03b#tab-6-4 | Settings shared between sources: PIREPs of all three | opt: satellite weather | sourced | low |
| WXR-185 | 02177-03b#tab-6-5 | Data link lightning can be shown on: PFD maps, navigation map, Weather Data Link page, 'Aux - Trip Planning', Nearest pages, flight plan pages | opt: satellite weather | sourced | low |
| WXR-191 | 02177-03b#s6-1-weather-product-map-overlays | Winds aloft can be shown on the Weather Data Link page, and on the navigation map page only inside the vertical situation display (VSD) | opt: satellite weather | sourced | low |
| WXR-301 | 02177-03b#s6-1-data-link-lightning-siriusxm-garmin-connext | Data link lightning cannot be shown on a map together with lightning of an on-board detector; switching one on switches the other off | opt: satellite weather | derived | low |
| WXR-302 | 02177-03b#s6-1-data-link-lightning-siriusxm-garmin-connext | Data link lightning shows cloud-to-ground strikes only; one symbol stands for a strike within a two-kilometer region | opt: satellite weather | sourced | low |
| WXR-303 | 02177-03b#s6-1-data-link-lightning-siriusxm-garmin-connext | Data link lightning symbol: small yellow "+"; legend section "Lightning", row "Strike" | opt: satellite weather | sourced | low |
| WXR-304 | 02177-03b#s6-1-displaying-data-link-lightning-information-on-the-map | Path on the Weather Data Link page: "XM LTNG" or "DL LTNG"; on the navigation map "Map Opt", then the same key | opt: satellite weather | sourced | low |
| WXR-305 | 02177-03b#s6-1-displaying-data-link-lightning-information-on-pfd-maps | Path on PFD maps: "Map/HSI", "Lightning", "Datalink"; then "Back" | opt: satellite weather | sourced | low |
| WXR-366 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD on the navigation map: headwind and tailwind components aloft for the track and altitude of the aircraft, not for its speed; only with satellite radio or satellite telephone weather | opt: satellite weather | sourced | low |
| WXR-367 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD wind symbols: an arrow to the left is a headwind, an arrow to the right a tailwind | opt: satellite weather | sourced | low |
| WXR-368 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD wind component less than 5 knots: no symbol | opt: satellite weather | sourced | low |
| WXR-369 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD wind component 5 knots: arrow with one short barb | opt: satellite weather | sourced | low |
| WXR-370 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD wind component 10 knots: arrow with one long barb | opt: satellite weather | sourced | low |
| WXR-371 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | VSD wind component 50 knots: arrow with one filled triangle | opt: satellite weather | sourced | low |
| WXR-372 | 02177-03b#s6-1-displaying-the-winds-aloft-weather-product | The VSD shows the age of the winds aloft with the barb symbol and region, e.g. "US 11m" | opt: satellite weather | sourced | low |
| WXR-374 | 02177-03b#s6-1-enabling-disabling-winds-aloft-data-display-for-the-vsd | Winds in the VSD are on by default; 'Map Settings', group 'VSD', field Winds 'On'/'Off' | opt: satellite weather | sourced | low |

### Commercial charts

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-243 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10, 02177-03b#s8-4-chartview-softkeys-chart-options | CHRT Opt level, slot 3 All: entire chart. | opt: commercial charts | sourced | low |
| SYS-244 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10, 02177-03b#s8-4-chartview-softkeys-chart-options | CHRT Opt level, slot 4 Header: chart header. | opt: commercial charts | sourced | low |
| SYS-245 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10, 02177-03b#s8-4-chartview-softkeys-chart-options | CHRT Opt level, slot 5 Plan: approach plan view. | opt: commercial charts | sourced | low |
| SYS-246 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10, 02177-03b#s8-4-chartview-softkeys-chart-options | CHRT Opt level, slot 6 Profile: approach profile view. | opt: commercial charts | sourced | low |
| SYS-247 | 02177-03b#s1-4-mfd-softkeys, 02177-02a#fig-8-10, 02177-03b#s8-4-chartview-softkeys-chart-options | CHRT Opt level, slot 7 Minimums: approach minimums. | opt: commercial charts | sourced | low |
| ADD-063 | 02177-03b#s8-4, 02177-03b#s8-4-selecting-preferred-charts-source | The preferred charts source is chosen in the 'Chart Setup' window ('Preferred Charts Source': 'FliteCharts' or 'ChartView') when both databases are loaded; the window also tells the active source. | opt: commercial charts | sourced | low |
| ADD-108 | 02177-03b#s8-4-chartview-optional | The commercial charts look like that publisher's paper charts, in full colour; the aircraft is shown on airport diagrams and, on approach charts, in the plan view. | opt: commercial charts | sourced | low |
| ADD-109 | 02177-03b#s8-4-chartview-optional | The aircraft symbol is removed when it reaches the chart's boundary line or an inset box. | opt: commercial charts | sourced | low |
| ADD-110 | 02177-03b#s8-4-chartview-optional | Kinds: arrivals (STAR), departure procedures (DP), approaches (APR), airport diagrams (Info), NOTAMs. | opt: commercial charts | sourced | low |
| ADD-111 | 02177-03b#s8-4-chartview-softkeys-chart-options | The chart selection softkeys are the same nine as for the government charts and do the same. | opt: commercial charts | sourced | low |
| ADD-112 | 02177-03b#s8-4-chartview-softkeys | 'NOTAM' shows only NOTAMs that apply to the displayed chart, out of the chart database. | opt: commercial charts | sourced | low |
| ADD-113 | 02177-03b#s8-4-chartview-softkeys-chart-options | Chart option softkeys: 'ROT CCW', 'ROT CW' (90 degree steps), 'All', 'Header', 'Plan', 'Profile', 'Minimums', 'Fit WDTH', 'Full SCN', 'Back'. | opt: commercial charts | sourced | low |
| ADD-114 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'All' shows the complete approach chart. | opt: commercial charts | sourced | low |
| ADD-115 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'Header' shows the approach briefing strip. | opt: commercial charts | sourced | low |
| ADD-116 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'Plan' shows the plan view. | opt: commercial charts | sourced | low |
| ADD-117 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'Profile' shows the descent profile strip. | opt: commercial charts | sourced | low |
| ADD-118 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'Minimums' shows the strip with minimum descent altitude and visibility at the foot of the chart. | opt: commercial charts | sourced | low |
| ADD-119 | 02177-03b#s8-4-chartview-softkeys-chart-options | Softkey 'Fit WDTH' fits the chart to the screen's width after the scale was changed. | opt: commercial charts | sourced | low |
| ADD-120 | 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-a-chart | The aircraft is drawn only on a chart that is to scale and only while it is inside that chart; it is hidden while the 'Aircraft Not Shown' icon stands or the scale box says 'NOT TO SCALE'. | opt: commercial charts | sourced | low |
| ADD-121 | 02177-03b#s8-4-chartview-optional-terminal-procedures-charts-selecting-a-chart | The 'Charts' softkey changes between the chart and the page shown before. | opt: commercial charts | sourced | low |
| ADD-122 | 02177-03b#s8-4-chartview-optional-day-night-view-selecting-day-night-or-automatic-view, 02177-03b#s8-4-chartview-optional | Day/Auto/Night and the percentage work as for the government charts. | opt: commercial charts | sourced | low |
| DBM-024 | 02177-03b#tab-8-8 | Table 8-8: commercial charts, YYII, 14 days. | opt: commercial charts | sourced | low |
| DBM-048 | 02177-03b#loading-updated-databases | Commercial charts (14-day cycle) stop working 70 days after the expiration date if not updated. | opt: commercial charts | sourced | low |

### Electronic checklists

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ADD-254 | 02177-03b#s8-9 | The checklists are the aircraft maker's; the pilot cannot edit them. | opt: electronic checklists | sourced | low |
| ADD-255 | 02177-03b#s8-9 | New checklist files are installed from an SD card in the top slot at system start; the card may then be removed. | opt: electronic checklists | sourced | low |
| ADD-256 | 02177-03b#s8-9 | With an invalid or missing file the power-up page says 'Checklist File: Invalid' or 'Checklist File: N/A', and the Checklist softkey is not available. | opt: electronic checklists | sourced | low |
| ADD-257 | 02177-03b#s8-9-accessing-and-navigating-checklists | Checklists are reached with the 'Checklist' softkey from any page of the multi-function display, or with the large FMS knob as the last page group, whose only page is 'CHKLST - Checklist'; the group and its tab are there only when a checklist file is loaded. | opt: electronic checklists | sourced | low |
| ADD-258 | 02177-03b#s8-9-accessing-and-navigating-checklists | Softkey 'Group' puts the cursor on the group, a turn of the FMS knob and ENT choose it, and then the same choose one of its checklists; softkey 'Checklist' goes to the second step at once. | opt: electronic checklists | sourced | low |
| ADD-259 | 02177-03b#s8-9-accessing-and-navigating-checklists | When a checklist is opened its first item is selected: white text within a cyan box. | opt: electronic checklists | sourced | low |
| ADD-260 | 02177-03b#s8-9 | ENT or the 'Check' softkey checks the selected item: the line turns green, a check mark is placed in its box, and the next item is selected. | opt: electronic checklists | sourced | low |
| ADD-261 | 02177-03b#s8-9 | CLR or the 'Uncheck' softkey removes the check mark. | opt: electronic checklists | sourced | low |
| ADD-262 | 02177-03b#s8-9-accessing-emergency-procedures | Either FMS knob scrolls to any item. | opt: electronic checklists | sourced | low |
| ADD-263 | 02177-03b#fig-8-66 | With every item checked '*Checklist Finished*' stands in green at the bottom left of the window (figure 8-66 prints '* Checklist Finished *'). | opt: electronic checklists | sourced | low |
| ADD-264 | 02177-03b#s8-9-accessing-and-navigating-checklists, 02177-03b#s8-9-accessing-emergency-procedures | At the end of a checklist with an item left '* Checklist Not Finished *' stands there in amber. | opt: electronic checklists | sourced | low |
| ADD-265 | 02177-03b#s8-9-accessing-and-navigating-checklists, 02177-03b#s8-9-accessing-emergency-procedures | Behind the last item 'Go to Next Checklist?' is highlighted; ENT opens the next checklist. | opt: electronic checklists | sourced | low |
| ADD-266 | 02177-03b#s8-9-accessing-emergency-procedures | Softkey 'EMER' lets the crew choose from the emergency checklists, which work the same way, but that a push of the FMS knob checks the selected item too. | opt: electronic checklists | sourced | low |
| ADD-267 | 02177-03b#fig-8-64, 02177-03b#s8-9-accessing-and-navigating-checklists | Softkeys on the page 'CHKLST - Checklist': 'Group' in slot 3, 'Checklist' in slot 4, 'Check' in slot 6 ('Uncheck' on an item that is done and 'Open' on the question at the end), 'Return' in slot 7, 'Exit' in slot 11, 'EMER' in slot 12. | opt: electronic checklists | sourced | low |
| ADD-268 | 02177-03b#fig-8-64 | Figure 8-64 look: head box with 'Group' and 'Checklist' names in cyan; items white, the response joined by a dotted leader, an empty box at the left of each; the selected line framed in cyan. | opt: electronic checklists | sourced | low |
| ADD-309 | 02177-03b#s8-9 | A checklist file is text: `[Name]` begins a group and `[!Name]` the one group for an emergency, `= Name` a checklist, and any other line is an item with its response behind a vertical bar; `#` begins a remark. There is room for 8 groups, 64 checklists and 512 items, names of 32 letters, items of 40 and responses of 26, with two bytes for each letter. A file that is wrong in any line has no checklists, and what is said of it names the line | opt: electronic checklists | assumed | medium |
| ADD-310 | 02177-03b#s8-9 | The next checklist is that behind the present one in its group, and behind the last of a group the first of the next group. The way never leads into the emergency checklists or out of them, and where it ends the question is subdued | opt: electronic checklists | assumed | low |
| ADD-311 | 02177-02a#s8-12-accessing-emergency-procedures, 02177-02a#s8-12-accessing-and-navigating-checklists | 'Return' goes back from the emergency checklists to the place in the checklist from which the crew came, and is subdued elsewhere. 'Exit' leaves the page for the group of pages that was in view before | opt: electronic checklists | derived | low |
| ADD-312 | 02177-03b#s8-9-accessing-and-navigating-checklists | The groups and the checklists to choose from stand in a window under the field, ten at a time, with the present one highlighted. CLR and a push of the FMS knob close it and choose nothing. A checklist with more items than the page has lines moves with the cursor, beside a bar that shows which part is in sight | opt: electronic checklists | assumed | low |
| ADD-313 | 02177-03b#s8-9-accessing-and-navigating-checklists | The softkey opens the page with the cursor in the checklist. When the large knob has brought the page the cursor is not there until the knob is pushed, so that the knob can leave the group again; a further push takes it away | opt: electronic checklists | assumed | low |
| ADD-314 | 02177-03b#s8-9 | ENT on an item that is done leaves it done and goes on to the next one. The marks and the place in the checklist stay while other pages are in view | opt: electronic checklists | assumed | low |
| ADD-315 | 02177-03b#s8-9 | When a new flight begins no item is done, and the first checklist is open. A checklist that was finished begins anew when it is opened again, and one that is half done stays as it is | opt: electronic checklists | assumed | low |
| ADD-316 | 02177-03b#s8-9 | A checklist file of the user takes the place of the one that belongs to the program. If it cannot be used there are no checklists, and the log says why | opt: electronic checklists | assumed | medium |
| ADD-322 | 02177-03b#s8-9-accessing-and-navigating-checklists | The FPL key leads from the checklists to the flight plan and back again, and 'Exit' then still leads to the group of pages that was in view before the checklists | opt: electronic checklists | assumed | low |

### Video

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-287 | 02177-03b#tab-1-5 | Group Aux: Video. | opt: video | sourced | low |
| ADD-269 | 02177-03b#s8-10 | The deck can show up to two video inputs on the page 'Aux - Video'. | opt: video | sourced | low |
| ADD-270 | 02177-03b#s8-10 | Four modes: full screen, or split screen with the map, each of them with or without digital zoom. | opt: video | sourced | low |
| ADD-271 | 02177-03b#s8-10-video-setup | Page menu: 'Activate Video Window', 'Zoom Video In', 'Zoom Video Out', 'Hide Map', 'Decrease Contrast', 'Increase Contrast', 'Decrease Brightness', 'Increase Brightness' and further lines below; a chosen line closes the menu. | opt: video | sourced | low |
| ADD-272 | 02177-03b#s8-10-adjusting-the-video-settings | Softkey 'Setup' opens 'Contrast -', 'Contrast +', 'Bright -', 'Bright +', 'SAT -', 'SAT +', 'Reset', 'Back'; steps of five percent from 0 to 100%. | opt: video | sourced | low |
| ADD-273 | 02177-03b#s8-10-video-setup | 45 seconds without a softkey on the setup level return to the page's softkeys. | opt: video | sourced | low |
| ADD-274 | 02177-03b#s8-10-adjusting-the-video-settings | 'Reset' brings the default settings back. | opt: video | sourced | low |
| ADD-275 | 02177-03b#s8-10-display-selection | Softkey 'Hide Map' shows the video on the full screen, its mark turning from grey to green; again, the split screen returns. | opt: video | sourced | low |
| ADD-276 | 02177-03b#s8-10-zoom-range | 'Zoom +' and 'Zoom -' magnify between 1x and 10x. | opt: video | sourced | low |
| ADD-277 | 02177-03b#s8-10-zoom-range | In the split screen 'Map Actv' or 'Vid Actv' decides whether the range knob works the map's range or the video's zoom. | opt: video | sourced | low |
| ADD-278 | 02177-03b#s8-10-zoom-range | While zoomed a small window at the upper right shows the whole picture with a box around the part in view; the joystick moves it. | opt: video | sourced | low |
| ADD-279 | 02177-03b#s8-10 | Page softkeys: 'Map Opt', 'Setup', 'Zoom +', 'Zoom -', 'Map Actv' or 'Vid Actv', 'Hide Map', 'Checklist'. | opt: video | sourced | low |
| ADD-280 | 02177-03b#fig-8-68 | Split screen: video in the upper part at 4:3, map below it (figure 8-68). | opt: video | sourced | low |

### DME

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-191 | 02177-03b#s1-4-pfd-softkeys | PFD Opt level, DME: shows the 'DME Information' window. | opt: DME | sourced | low |
| PFD-113 | 02177-03b#s2-1-dme-information-window | 'DME Information' window above the bearing 1 window, left of the card: label, tuning mode (NAV1, NAV2, HOLD), frequency, distance. | opt: DME | sourced | high |
| PFD-114 | 02177-03b#s2-1-dme-information-window | DME signal invalid: distance shown as "– –.– NM". | opt: DME | sourced | high |
| PFD-115 | 02177-03b#s2-1-displaying-the-dme-information-window | DME softkey in the PFD Opt level shows and removes the DME window. | opt: DME | sourced | high |
| CNS-024 | 02177-03b#s4-1-audio-panel-controls | DME key: DME audio on or off. | opt: DME | sourced | medium |
| CNS-097 | 02177-03b#s4-3-adf-dme-tuning | DME tuning state (NAV1, NAV2 or HOLD) and its last frequency are restored at power-up. | opt: DME | sourced | medium |
| CNS-099 | 02177-03b#s4-3-adf-dme-tuning | DME frequency follows the paired NAV frequency by itself; only the NAV frequency is shown. | opt: DME | sourced | medium |
| CNS-113 | 02177-03b#s4-3-dme-tuning | DME mode NAV1: paired with the NAV1 frequency. | opt: DME | sourced | medium |
| CNS-114 | 02177-03b#s4-3-dme-tuning | DME mode NAV2: paired with the NAV2 frequency. | opt: DME | sourced | medium |
| CNS-115 | 02177-03b#s4-3-dme-tuning | DME mode HOLD: the DME keeps the NAV frequency that was selected last. | opt: DME | sourced | medium |
| CNS-116 | 02177-03b#s4-3-selecting-dme-transceiver-pairing | DME mode: small knob, then ENT; CLR or a push of the FMS knob before that restores the former mode. | opt: DME | sourced | medium |
| ANN-119 | 02177-03b#system-messages | System message 'DME CHECK RANGE – DME range disagreement. Check position sensors.': a DME receiver fails or disagrees. | opt: DME | sourced | medium |

### ADF

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| CNS-025 | 02177-03b#s4-1-audio-panel-controls | ADF key: ADF audio on or off. | opt: ADF | sourced | medium |
| CNS-102 | 02177-03b#s4-3-adf-tuning | ADF range 190.0 to 1799.5 kHz; 2182.0 kHz is not tuned. | opt: ADF | sourced | medium |
| CNS-103 | 02177-03b#s4-3-tuning-an-adf-frequency | ADF entry: small knob begins and changes a digit, large knob to the next digit, ENT completes. | opt: ADF | sourced | medium |
| CNS-104 | 02177-03b#s4-3-tuning-an-adf-frequency | ADF entry: CLR before completion restores the former frequency. | opt: ADF | sourced | medium |
| CNS-105 | 02177-03b#s4-3-tuning-an-adf-frequency | ADF: CLR while the cursor flashes sets the standby field to '0000.0'. | opt: ADF | sourced | medium |
| CNS-106 | 02177-03b#s4-3-transferring-the-active-and-standby-adf-frequencies | ADF: ENT with the cursor on the standby field exchanges active and standby. | opt: ADF | sourced | medium |
| CNS-107 | 02177-03b#s4-3-selecting-adf-receiver-mode | ADF mode ANT: no bearing pointer, best for listening. | opt: ADF | sourced | medium |
| CNS-108 | 02177-03b#s4-3-selecting-adf-receiver-mode | ADF mode ADF: pointer to the station. | opt: ADF | sourced | medium |
| CNS-109 | 02177-03b#s4-3-selecting-adf-receiver-mode | ADF mode ADF/BFO: pointer and a tone that confirms reception. | opt: ADF | sourced | medium |
| CNS-110 | 02177-03b#s4-3-selecting-adf-receiver-mode | ADF mode ANT/BFO: no pointer, a tone when a signal is received. | opt: ADF | sourced | medium |
| CNS-111 | 02177-03b#s4-3-selecting-an-adf-receiver-mode | ADF mode is chosen with the small knob in the mode field. | opt: ADF | sourced | medium |
| CNS-112 | 02177-03b#s4-3-selecting-an-adf-receiver-mode | ADF volume 0 to 100 %, default 50 %, small knob in the volume field. | opt: ADF | sourced | medium |

### ADF, DME

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-201 | 02177-03b#tab-1-3 | Top level, slot 7 ADF/DME (reads ADF or DME where only one of them is installed): opens the tuning window. | opt: ADF, DME | sourced | low |
| CNS-014 | 02177-03b#s4-1-pfd-controls-and-frequency-display | 'ADF/DME Tuning' window opens with the ADF/DME softkey; ENT confirms the DME pairing and tuning entries. | opt: ADF, DME | sourced | medium |
| CNS-098 | 02177-03b#s4-3-adf-dme-tuning | Softkey 7 reads ADF/DME, ADF or DME according to the equipment installed. | opt: ADF, DME | sourced | medium |
| CNS-100 | 02177-03b#s4-3-adf-dme-tuning | 'ADF/DME Tuning' window: active and standby ADF frequency, ADF mode, ADF volume, DME tuning mode. | opt: ADF, DME | sourced | medium |
| CNS-101 | 02177-03b#s4-3-adf-dme-tuning | The window opens with the cursor on the standby ADF frequency; the large knob goes to mode, volume and DME mode; a push of the FMS knob turns the cursor on and off. | opt: ADF, DME | sourced | medium |

### Airframes 182 and 206

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-429 | 02177-03b#tab-1-4 | GAL REM level, 64 GAL: sets fuel remaining to 64 gallons (types 182 and 206); it stands there instead of 35 GAL. | opt: airframes 182 and 206 | sourced | low |
| SYS-430 | 02177-03b#tab-1-4 | GAL REM level, 87 GAL: sets fuel remaining to 87 gallons (types 182 and 206); it stands there instead of 53 GAL. | opt: airframes 182 and 206 | sourced | low |
| AFC-231 | 02177-03b#tab-7-7 | Table 7-7: 'MINSPD' at 61 kias, protection at the stall warning (types 182 and 206). | opt: airframes 182 and 206 | sourced | high |
| AFC-236 | 02177-03b#tab-7-8 | Table 7-8: both at 61 kias (types 182 and 206). | opt: airframes 182 and 206 | sourced | high |
| ESP-035 | 02177-03b#s8-11-cessna-182-and-cessna-206 | Types 182 and 206: the low speed force begins half a second after the stall warning and ends with it. | opt: airframes 182 and 206 | sourced | high |

### Carbon monoxide detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-028 | 02177-03b#warning-annunciations | Warning 'CO LVL HIGH': repeating chime. | opt: carbon monoxide detector | sourced | high |
| ANN-086 | 02177-03b#system-messages | System message 'CO DET SRVC – The carbon monoxide detector needs service.': failure found; the detector may still work. | opt: carbon monoxide detector | sourced | medium |
| ANN-087 | 02177-03b#system-messages | System message 'CO DET FAIL – The carbon monoxide detector is inoperative.': the detector has failed. | opt: carbon monoxide detector | sourced | medium |

### Satellite weather or lightning detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-174 | 02177-03b#s1-4-pfd-softkeys, 02177-03b#fig-6-66 | Map/HSI level, slot 8 Lightning: opens the lightning keys; adds or removes SiriusXM or Connext lightning on the flight display's map according to the weather source. | opt: satellite weather or lightning detector | sourced | low |
| SYS-175 | 02177-03b#s1-4-pfd-softkeys | Lightning level, LTNG Off: disables lightning; annunciator green while lightning is off. | opt: satellite weather or lightning detector | sourced | low |
| SYS-425 | 02177-03b#tab-1-3 | Lightning level: LTNG Off in slot 1, Datalink in slot 2, STRMSCP in slot 3: the order of the table (our choice). No original shows this level. | opt: satellite weather or lightning detector | assumed | low |

### Vacuum-driven standby gyro

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| EIS-019 | 02177-03b#s3-1, 172sphus-05#fig-2-3 | Vacuum, label VAC: pressure of the standby vacuum pump; green band 4.5 to 5.5 inHg (Figure 3-3 has no numbers here). Not shown when the electronic standby instrument is installed ('Record of Revisions' of 02177-03b) | opt: vacuum-driven standby gyro | derived | medium |
| EIS-066 | 02177-03b#fig-3-3 | Vacuum: the scale runs from 3 to 7 inches of mercury (Figure 3-3 has no numbers here). | opt: vacuum-driven standby gyro | assumed | medium |
| ANN-035 | 02177-03b#caution-annunciations | Caution 'LOW VACUUM': single chime; only in aircraft without the electronic standby instrument. | opt: vacuum-driven standby gyro | sourced | high |

### Airport directory

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| WPT-028 | 02177-03b#s5-3-airport-information | `WPT - Airport Directory`: box with identifier, facility, city, usage, region at the upper left, map below it, and at the right a text box with scroll bar for the services of the airport | opt: airport directory | sourced | low |
| WPT-029 | 02177-03b#s5-3-airport-information | Only one of the two offered airport directories can be on the supplemental data card; the system does not take both | opt: airport directory | sourced | low |

### Terrain proximity

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| TER-004 | 02177-03b#s6-3 | Terrain proximity colours terrain and obstacles but never alerts | opt: terrain proximity | sourced | medium |
| TER-047 | 02177-03b#s6-3-terrain-page | Page title 'Map - Terrain Proximity' | opt: terrain proximity | sourced | medium |

### Airframe 182

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| AFC-092 | 02177-03b#tab-7-2 | Table 7-2: flight level change range 70 to 160 kts (type 182). | opt: airframe 182 | sourced | high |
| ESP-031 | 02177-03b#tab-8-5, 02177-03b#tab-8-6 | Tables 8-5 and 8-6, type 182: 19°, 24°, 14°; -17°, -22°, -12°. | opt: airframe 182 | sourced | high |

### Airframe 206

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| AFC-093 | 02177-03b#tab-7-2 | Table 7-2: flight level change range 80 to 160 kts (type 206). | opt: airframe 206 | sourced | high |
| ESP-032 | 02177-03b#tab-8-5, 02177-03b#tab-8-6 | Tables 8-5 and 8-6, type 206: 18°, 23°, 14°; -21°, -26°, -17°. | opt: airframe 206 | sourced | high |

### Propeller heat

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-036 | 02177-03b#caution-annunciations | Caution 'PROP HEAT': single chime. | opt: propeller heat | sourced | high |
| ANN-044 | 02177-03b#safe-annunciations | Safe annunciation 'PROP HEAT': green; no sound. | opt: propeller heat | sourced | high |

### Low bank mode

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-189 | 02177-03b#system-messages | System message 'LOW BANK ACTIVE – Disengage for approach.': low bank mode hinders the approach. | opt: low bank mode | sourced | medium |
| ANN-190 | 02177-03b#system-messages | System message 'LOW BANK ACTIVE – Disengage for RNP less than 1.0.': low bank mode hinders the approach. | opt: low bank mode | sourced | medium |

### ADF, DME, lightning detector, carbon monoxide detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-015 | 02177-03b#s1-1-line-replaceable-units-lru | Supported further equipment: ADF receiver, DME, lightning detector, carbon monoxide detector. | opt: ADF, DME, lightning detector, carbon monoxide detector | sourced | high |

### Radar altimeter

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| TFC-168 | 02177-03b#tab-6-35 | ATAS level 4, airport height unavailable, radar altitude 1500 feet or less: 30 sec, 400 feet, 0.20 NM | opt: radar altimeter | sourced | medium |

### Aileron trim servo

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-038 | 02177-03b#advisory-annunciations | Advisory 'AP AIL DISC': the autopilot no longer has the aileron trim; no sound. | opt: aileron trim servo | sourced | high |

### Second AHRS

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-067 | 02177-03b#system-messages | System message 'AHRS MAG DB – AHRS magnetic model database version mismatch.': the magnetic models of the first and second AHRS differ. | opt: second AHRS | sourced | medium |

### Data link

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| ANN-185 | 02177-03b#system-messages | System message 'INVALID ADM – Invalid ADM: ATN communication halted.': the data link is not configured. | opt: data link | sourced | medium |
