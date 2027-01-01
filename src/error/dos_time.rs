// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error types for [`Time`](crate::Time).

use core::{error::Error, fmt};

/// The error type indicating that a [`Time`](crate::Time) was invalid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidTimeError;

impl fmt::Display for InvalidTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MS-DOS time is invalid")
    }
}

impl Error for InvalidTimeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_invalid_time_error() {
        assert_eq!(InvalidTimeError.clone(), InvalidTimeError);
    }

    #[test]
    fn copy_invalid_time_error() {
        let a = InvalidTimeError;
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn debug_invalid_time_error() {
        assert_eq!(format!("{:?}", InvalidTimeError), "InvalidTimeError");
    }

    #[test]
    fn invalid_time_error_equality() {
        assert_eq!(InvalidTimeError, InvalidTimeError);
    }

    #[test]
    fn display_invalid_time_error() {
        assert_eq!(format!("{}", InvalidTimeError), "MS-DOS time is invalid");
    }

    #[test]
    fn source_invalid_time_error() {
        assert!(InvalidTimeError.source().is_none());
    }
}
