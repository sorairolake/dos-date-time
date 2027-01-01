// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error types for [`Date`](crate::Date).

use core::{error::Error, fmt};

/// The error type indicating that a [`Date`](crate::Date) was invalid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidDateError;

impl fmt::Display for InvalidDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MS-DOS date is invalid")
    }
}

impl Error for InvalidDateError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_invalid_date_error() {
        assert_eq!(InvalidDateError.clone(), InvalidDateError);
    }

    #[test]
    fn copy_invalid_date_error() {
        let a = InvalidDateError;
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn debug_invalid_date_error() {
        assert_eq!(format!("{:?}", InvalidDateError), "InvalidDateError");
    }

    #[test]
    fn invalid_date_error_equality() {
        assert_eq!(InvalidDateError, InvalidDateError);
    }

    #[test]
    fn display_invalid_date_error() {
        assert_eq!(format!("{}", InvalidDateError), "MS-DOS date is invalid");
    }

    #[test]
    fn source_invalid_date_error() {
        assert!(InvalidDateError.source().is_none());
    }
}
