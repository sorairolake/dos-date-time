// SPDX-FileCopyrightText: 2025 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Implementations of conversions between [`Date`] and other types.

#[cfg(feature = "jiff")]
use jiff::civil;

use super::Date;
use crate::error::{DateRangeError, InvalidDateError};

impl TryFrom<u16> for Date {
    type Error = InvalidDateError;

    fn try_from(date: u16) -> Result<Self, Self::Error> {
        Self::new(date).ok_or(InvalidDateError)
    }
}

impl TryFrom<time::Date> for Date {
    type Error = DateRangeError;

    /// Converts a [`time::Date`] to a `Date`.
    ///
    /// # Errors
    ///
    /// Returns [`Err`] if `date` is out of range for the MS-DOS date.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::{Date, time::macros::date};
    ///
    /// assert_eq!(Date::try_from(date!(1980-01-01)), Ok(Date::MIN));
    /// assert_eq!(Date::try_from(date!(2107-12-31)), Ok(Date::MAX));
    ///
    /// // Before `1980-01-01`.
    /// assert!(Date::try_from(date!(1979-12-31)).is_err());
    /// // After `2107-12-31`.
    /// assert!(Date::try_from(date!(2108-01-01)).is_err());
    /// ```
    fn try_from(date: time::Date) -> Result<Self, Self::Error> {
        Self::from_date(date)
    }
}

#[cfg(feature = "jiff")]
impl TryFrom<civil::Date> for Date {
    type Error = DateRangeError;

    /// Converts a [`civil::Date`] to a `Date`.
    ///
    /// # Errors
    ///
    /// Returns [`Err`] if `date` is out of range for the MS-DOS date.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::{Date, jiff::civil};
    ///
    /// assert_eq!(
    ///     Date::try_from("1980-01-01".parse::<civil::Date>().unwrap()),
    ///     Ok(Date::MIN)
    /// );
    /// assert_eq!(
    ///     Date::try_from("2107-12-31".parse::<civil::Date>().unwrap()),
    ///     Ok(Date::MAX)
    /// );
    ///
    /// // Before `1980-01-01`.
    /// assert!(Date::try_from("1979-12-31".parse::<civil::Date>().unwrap()).is_err());
    /// // After `2107-12-31`.
    /// assert!(Date::try_from("2108-01-01".parse::<civil::Date>().unwrap()).is_err());
    /// ```
    fn try_from(date: civil::Date) -> Result<Self, Self::Error> {
        let (year, month, day) = (
            // TODO: use `i16::widen()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154330>
            date.year().into(),
            // TODO: use `i8::strict_cast_unsigned()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154650>
            date.month().cast_unsigned().try_into().unwrap(),
            // TODO: use `i8::strict_cast_unsigned()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154650>
            date.day().cast_unsigned(),
        );
        let date = time::Date::from_calendar_date(year, month, day).unwrap();
        Self::from_date(date)
    }
}

impl From<Date> for u16 {
    fn from(date: Date) -> Self {
        date.to_raw()
    }
}

#[expect(clippy::fallible_impl_from)]
impl From<Date> for time::Date {
    /// Converts a `Date` to a [`time::Date`].
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::{Date, time::macros::date};
    ///
    /// assert_eq!(time::Date::from(Date::MIN), date!(1980-01-01));
    /// assert_eq!(time::Date::from(Date::MAX), date!(2107-12-31));
    /// ```
    fn from(date: Date) -> Self {
        let (year, month, day) = (
            date.year().into(),
            date.month().try_into().unwrap(),
            date.day(),
        );
        Self::from_calendar_date(year, month, day).unwrap()
    }
}

#[cfg(feature = "jiff")]
impl From<Date> for civil::Date {
    /// Converts a `Date` to a [`civil::Date`].
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::{Date, jiff::civil};
    ///
    /// assert_eq!(civil::Date::from(Date::MIN), "1980-01-01".parse().unwrap());
    /// assert_eq!(civil::Date::from(Date::MAX), "2107-12-31".parse().unwrap());
    /// ```
    fn from(date: Date) -> Self {
        let (year, month, day) = (
            // TODO: use `u16::strict_cast_signed()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154650>
            date.year().cast_signed(),
            // TODO: use `u8::strict_cast_signed()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154650>
            date.month().cast_signed(),
            // TODO: use `u8::strict_cast_signed()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154650>
            date.day().cast_signed(),
        );
        civil::date(year, month, day)
    }
}

#[cfg(test)]
mod tests {
    use time::macros::date;

    use super::*;
    use crate::error::DateRangeErrorKind;

    #[test]
    fn try_from_u16_to_date() {
        assert_eq!(Date::try_from(0b0000_0000_0010_0001).unwrap(), Date::MIN);
        assert_eq!(Date::try_from(0b1111_1111_1001_1111).unwrap(), Date::MAX);
    }

    #[test]
    fn try_from_u16_to_date_with_invalid_date() {
        // The Day field is 0.
        assert_eq!(
            Date::try_from(0b0000_0000_0010_0000).unwrap_err(),
            InvalidDateError
        );
        // The Day field is 30, which is after the last day of February.
        assert_eq!(
            Date::try_from(0b0000_0000_0101_1110).unwrap_err(),
            InvalidDateError
        );
        // The Month field is 0.
        assert_eq!(
            Date::try_from(0b0000_0000_0000_0001).unwrap_err(),
            InvalidDateError
        );
        // The Month field is 13.
        assert_eq!(
            Date::try_from(0b0000_0001_1010_0001).unwrap_err(),
            InvalidDateError
        );
    }

    #[test]
    fn try_from_time_date_to_date_before_dos_date_epoch() {
        assert_eq!(
            Date::try_from(date!(1979-12-31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
        assert_eq!(
            Date::try_from(date!(1979-12-31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
    }

    #[test]
    fn try_from_time_date_to_date() {
        assert_eq!(Date::try_from(date!(1980-01-01)).unwrap(), Date::MIN);
        assert_eq!(Date::try_from(date!(1980-01-01)).unwrap(), Date::MIN);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            Date::try_from(date!(2002-11-26)).unwrap(),
            Date::new(0b0010_1101_0111_1010).unwrap()
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            Date::try_from(date!(2018-11-17)).unwrap(),
            Date::new(0b0100_1101_0111_0001).unwrap()
        );
        assert_eq!(Date::try_from(date!(2107-12-31)).unwrap(), Date::MAX);
        assert_eq!(Date::try_from(date!(2107-12-31)).unwrap(), Date::MAX);
    }

    #[test]
    fn try_from_time_date_to_date_with_too_big_date() {
        assert_eq!(
            Date::try_from(date!(2108-01-01)).unwrap_err(),
            DateRangeErrorKind::Overflow.into()
        );
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn try_from_jiff_civil_date_to_date_before_dos_date_epoch() {
        assert_eq!(
            Date::try_from(civil::date(1979, 12, 31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
        assert_eq!(
            Date::try_from(civil::date(1979, 12, 31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn try_from_jiff_civil_date_to_date() {
        assert_eq!(Date::try_from(civil::date(1980, 1, 1)).unwrap(), Date::MIN);
        assert_eq!(Date::try_from(civil::date(1980, 1, 1)).unwrap(), Date::MIN);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            Date::try_from(civil::date(2002, 11, 26)).unwrap(),
            Date::new(0b0010_1101_0111_1010).unwrap()
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            Date::try_from(civil::date(2018, 11, 17)).unwrap(),
            Date::new(0b0100_1101_0111_0001).unwrap()
        );
        assert_eq!(
            Date::try_from(civil::date(2107, 12, 31)).unwrap(),
            Date::MAX
        );
        assert_eq!(
            Date::try_from(civil::date(2107, 12, 31)).unwrap(),
            Date::MAX
        );
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn try_from_jiff_civil_date_to_date_with_too_big_date() {
        assert_eq!(
            Date::try_from(civil::date(2108, 1, 1)).unwrap_err(),
            DateRangeErrorKind::Overflow.into()
        );
    }

    #[test]
    fn from_date_to_u16() {
        assert_eq!(u16::from(Date::MIN), 0b0000_0000_0010_0001);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            u16::from(Date::new(0b0010_1101_0111_1010).unwrap()),
            0b0010_1101_0111_1010
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            u16::from(Date::new(0b0100_1101_0111_0001).unwrap()),
            0b0100_1101_0111_0001
        );
        assert_eq!(u16::from(Date::MAX), 0b1111_1111_1001_1111);
    }

    #[test]
    fn from_date_to_time_date() {
        assert_eq!(time::Date::from(Date::MIN), date!(1980-01-01));
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            time::Date::from(Date::new(0b0010_1101_0111_1010).unwrap()),
            date!(2002-11-26)
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            time::Date::from(Date::new(0b0100_1101_0111_0001).unwrap()),
            date!(2018-11-17)
        );
        assert_eq!(time::Date::from(Date::MAX), date!(2107-12-31));
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn from_date_to_jiff_civil_date() {
        assert_eq!(civil::Date::from(Date::MIN), civil::date(1980, 1, 1));
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            civil::Date::from(Date::new(0b0010_1101_0111_1010).unwrap()),
            civil::date(2002, 11, 26)
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            civil::Date::from(Date::new(0b0100_1101_0111_0001).unwrap()),
            civil::date(2018, 11, 17)
        );
        assert_eq!(civil::Date::from(Date::MAX), civil::date(2107, 12, 31));
    }
}
