// SPDX-FileCopyrightText: 2025 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error types for this crate.

mod date;
mod date_time;

pub use self::{
    date::{DateRangeError, DateRangeErrorKind},
    date_time::{DateTimeRangeError, DateTimeRangeErrorKind},
};
