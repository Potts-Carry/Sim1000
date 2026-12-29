// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Holds every crate of pure logic and gives none of them an allocator, so that building it for a
//! bare processor fails as soon as one of them, or anything below it, uses `alloc` or `std`.
#![cfg_attr(target_os = "none", no_std)]

#[cfg(target_os = "none")]
mod bare;

use panel_link as _;
use sim1000_avionics as _;
