// SPDX-FileCopyrightText: 2025 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The [MS-DOS date].
//!
//! [MS-DOS date]: https://learn.microsoft.com/en-us/windows/win32/sysinfo/ms-dos-date-and-time

mod cmp;
mod consts;
mod convert;
mod fmt;

use core::num::NonZero;

use crate::error::{DateRangeError, DateRangeErrorKind};

/// `Date` is a type that represents the [MS-DOS date].
///
/// This is a packed 16-bit unsigned integer value.
///
/// See the [format specification] for [Kaitai Struct] for more details on the
/// structure of the MS-DOS date.
///
/// # Layout
///
/// `Date` is guaranteed to have the same layout and bit validity as [`u16`]
/// with the exception that the all-zero bit pattern is invalid. `Option<Date>`
/// is guaranteed to be ABI-compatible with [`u16`], including in FFI.
///
/// Thanks to the [null pointer optimization], `Date` and `Option<Date>` are
/// guaranteed to have the same size and alignment:
///
/// ```
/// use dos_date_time::Date;
///
/// assert_eq!(size_of::<Date>(), size_of::<Option<Date>>());
/// assert_eq!(align_of::<Date>(), align_of::<Option<Date>>());
/// ```
///
/// [MS-DOS date]: https://learn.microsoft.com/en-us/windows/win32/sysinfo/ms-dos-date-and-time
/// [format specification]: https://formats.kaitai.io/dos_datetime/
/// [Kaitai Struct]: https://kaitai.io/
/// [null pointer optimization]: core::option#representation
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Date(NonZero<u16>);

impl Date {
    /// Creates a new `Date` with the given underlying [`u16`] value.
    ///
    /// Returns [`None`] if the given value is not a valid MS-DOS date.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::new(0b0000_0000_0010_0001), Some(Date::MIN));
    /// assert_eq!(Date::new(0b1111_1111_1001_1111), Some(Date::MAX));
    ///
    /// // The Day field is 0.
    /// assert_eq!(Date::new(0b0000_0000_0010_0000), None);
    /// ```
    #[must_use]
    pub fn new(date: u16) -> Option<Self> {
        let (year, month, day) = (
            // TODO: use `u16::widen()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154330>
            (1980 + (date >> 9)).into(),
            // TODO: use `u16::truncate()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154330>
            (((date >> 5) & 0x0F) as u8).try_into().ok()?,
            // TODO: use `u16::truncate()` when stable.
            //
            // - <https://github.com/rust-lang/rust/issues/154330>
            (date & 0x1F) as u8,
        );
        let date = time::Date::from_calendar_date(year, month, day).ok()?;
        Self::from_date(date).ok()
    }

    /// Creates a new `Date` with the given underlying [`u16`] value.
    ///
    /// # Safety
    ///
    /// The given value must be a valid MS-DOS date.
    #[must_use]
    pub const unsafe fn new_unchecked(date: u16) -> Self {
        // SAFETY: this is guaranteed to be safe by the caller.
        let date = unsafe { NonZero::new_unchecked(date) };
        Self(date)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    /// Creates a new `Date` with the given [`time::Date`].
    ///
    /// # Errors
    ///
    /// Returns [`Err`] if `date` is an invalid as the MS-DOS date.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::{Date, time::macros::date};
    ///
    /// assert_eq!(Date::from_date(date!(1980-01-01)), Ok(Date::MIN));
    /// assert_eq!(Date::from_date(date!(2107-12-31)), Ok(Date::MAX));
    ///
    /// // Before `1980-01-01`.
    /// assert!(Date::from_date(date!(1979-12-31)).is_err());
    /// // After `2107-12-31`.
    /// assert!(Date::from_date(date!(2108-01-01)).is_err());
    /// ```
    pub fn from_date(date: time::Date) -> Result<Self, DateRangeError> {
        match date.year() {
            ..=1979 => Err(DateRangeErrorKind::Negative.into()),
            2108.. => Err(DateRangeErrorKind::Overflow.into()),
            year => {
                let (year, month, day) = (
                    // TODO: use `i32::strict_cast()` when stable.
                    //
                    // - <https://github.com/rust-lang/rust/issues/157388>
                    (year - 1980) as u16,
                    // TODO: use `u8::widen()` when stable.
                    //
                    // - <https://github.com/rust-lang/rust/issues/154330>
                    u16::from(u8::from(date.month())),
                    // TODO: use `u8::widen()` when stable.
                    //
                    // - <https://github.com/rust-lang/rust/issues/154330>
                    u16::from(date.day()),
                );
                let date = (year << 9) | (month << 5) | day;
                // SAFETY: `date` is a valid as the MS-DOS date.
                Ok(unsafe { Self::new_unchecked(date) })
            }
        }
    }

    /// Returns [`true`] if `self` is a valid MS-DOS date, and [`false`]
    /// otherwise.
    #[must_use]
    pub fn is_valid(self) -> bool {
        Self::new(self.to_raw()).is_some()
    }

    /// Returns this `Date` as the underlying [`u16`] value.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::MIN.to_raw(), 0b0000_0000_0010_0001);
    /// assert_eq!(Date::MAX.to_raw(), 0b1111_1111_1001_1111);
    /// ```
    #[must_use]
    pub const fn to_raw(self) -> u16 {
        self.0.get()
    }

    /// Gets the year of this `Date`.
    ///
    /// The returned value will always be in the range `1980..=2107`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::MIN.year(), 1980);
    /// assert_eq!(Date::MAX.year(), 2107);
    /// ```
    #[must_use]
    pub const fn year(self) -> u16 {
        1980 + (self.to_raw() >> 9)
    }

    /// Gets the month of this `Date`.
    ///
    /// The returned value will always be in the range `1..=12`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::MIN.month(), 1);
    /// assert_eq!(Date::MAX.month(), 12);
    /// ```
    #[must_use]
    pub const fn month(self) -> u8 {
        // TODO: use `u16::truncate()` when stable.
        //
        // - <https://github.com/rust-lang/rust/issues/154330>
        ((self.to_raw() >> 5) & 0x0F) as u8
    }

    /// Gets the day of this `Date`.
    ///
    /// The returned value will always be in the range `1..=31`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::MIN.day(), 1);
    /// assert_eq!(Date::MAX.day(), 31);
    /// ```
    #[must_use]
    pub const fn day(self) -> u8 {
        // TODO: use `u16::truncate()` when stable.
        //
        // - <https://github.com/rust-lang/rust/issues/154330>
        (self.to_raw() & 0x1F) as u8
    }
}

impl Default for Date {
    /// Returns the default value of `1980-01-01`.
    ///
    /// # Examples
    ///
    /// ```
    /// use dos_date_time::Date;
    ///
    /// assert_eq!(Date::default(), Date::MIN);
    /// ```
    fn default() -> Self {
        Self::MIN
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "std")]
    use std::{
        collections::hash_map::DefaultHasher,
        hash::{Hash, Hasher},
    };

    use time::macros::date;

    use super::*;

    #[test]
    fn size_of_date() {
        assert_eq!(size_of::<Date>(), size_of::<u16>());
        assert_eq!(size_of::<Option<Date>>(), size_of::<u16>());
    }

    #[test]
    fn align_of_date() {
        assert_eq!(align_of::<Date>(), align_of::<u16>());
        assert_eq!(align_of::<Option<Date>>(), align_of::<u16>());
    }

    #[test]
    fn clone() {
        assert_eq!(Date::MIN.clone(), Date::MIN);
    }

    #[test]
    fn copy() {
        let a = Date::MIN;
        let b = a;
        assert_eq!(a, b);
    }

    #[cfg(feature = "std")]
    #[test]
    fn hash() {
        assert_ne!(
            {
                let mut hasher = DefaultHasher::new();
                Date::MIN.hash(&mut hasher);
                hasher.finish()
            },
            {
                let mut hasher = DefaultHasher::new();
                Date::MAX.hash(&mut hasher);
                hasher.finish()
            }
        );
    }

    #[test]
    fn new() {
        assert_eq!(Date::new(0b0000_0000_0010_0001).unwrap(), Date::MIN);
        assert_eq!(Date::new(0b1111_1111_1001_1111).unwrap(), Date::MAX);
    }

    #[test]
    fn new_with_invalid_date() {
        // The Day field is 0.
        assert!(Date::new(0b0000_0000_0010_0000).is_none());
        // The Day field is 30, which is after the last day of February.
        assert!(Date::new(0b0000_0000_0101_1110).is_none());
        // The Month field is 0.
        assert!(Date::new(0b0000_0000_0000_0001).is_none());
        // The Month field is 13.
        assert!(Date::new(0b0000_0001_1010_0001).is_none());
    }

    #[test]
    fn new_unchecked() {
        assert_eq!(
            unsafe { Date::new_unchecked(0b0000_0000_0010_0001) },
            Date::MIN
        );
        assert_eq!(
            unsafe { Date::new_unchecked(0b1111_1111_1001_1111) },
            Date::MAX
        );
    }

    #[test]
    const fn new_unchecked_is_const_fn() {
        const _: Date = unsafe { Date::new_unchecked(0b0000_0000_0010_0001) };
    }

    #[test]
    fn from_date_before_dos_date_epoch() {
        assert_eq!(
            Date::from_date(date!(1979-12-31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
        assert_eq!(
            Date::from_date(date!(1979-12-31)).unwrap_err(),
            DateRangeErrorKind::Negative.into()
        );
    }

    #[test]
    fn from_date() {
        assert_eq!(Date::from_date(date!(1980-01-01)).unwrap(), Date::MIN);
        assert_eq!(Date::from_date(date!(1980-01-01)).unwrap(), Date::MIN);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            Date::from_date(date!(2002-11-26)).unwrap(),
            Date::new(0b0010_1101_0111_1010).unwrap()
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            Date::from_date(date!(2018-11-17)).unwrap(),
            Date::new(0b0100_1101_0111_0001).unwrap()
        );
        assert_eq!(Date::from_date(date!(2107-12-31)).unwrap(), Date::MAX);
        assert_eq!(Date::from_date(date!(2107-12-31)).unwrap(), Date::MAX);
    }

    #[test]
    fn from_date_with_too_big_date() {
        assert_eq!(
            Date::from_date(date!(2108-01-01)).unwrap_err(),
            DateRangeErrorKind::Overflow.into()
        );
    }

    #[test]
    fn is_valid() {
        assert!(Date::MIN.is_valid());
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert!(Date::new(0b0010_1101_0111_1010).unwrap().is_valid());
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert!(Date::new(0b0100_1101_0111_0001).unwrap().is_valid());
        assert!(Date::MAX.is_valid());
    }

    #[test]
    fn is_valid_with_invalid_date() {
        // The Day field is 0.
        assert!(!unsafe { Date::new_unchecked(0b0000_0000_0010_0000) }.is_valid());
        // The Day field is 30, which is after the last day of February.
        assert!(!unsafe { Date::new_unchecked(0b0000_0000_0101_1110) }.is_valid());
        // The Month field is 0.
        assert!(!unsafe { Date::new_unchecked(0b0000_0000_0000_0001) }.is_valid());
        // The Month field is 13.
        assert!(!unsafe { Date::new_unchecked(0b0000_0001_1010_0001) }.is_valid());
    }

    #[test]
    fn to_raw() {
        assert_eq!(Date::MIN.to_raw(), 0b0000_0000_0010_0001);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(
            Date::new(0b0010_1101_0111_1010).unwrap().to_raw(),
            0b0010_1101_0111_1010
        );
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(
            Date::new(0b0100_1101_0111_0001).unwrap().to_raw(),
            0b0100_1101_0111_0001
        );
        assert_eq!(Date::MAX.to_raw(), 0b1111_1111_1001_1111);
    }

    #[test]
    const fn to_raw_is_const_fn() {
        const _: u16 = Date::MIN.to_raw();
    }

    #[test]
    fn year() {
        assert_eq!(Date::MIN.year(), 1980);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(Date::new(0b0010_1101_0111_1010).unwrap().year(), 2002);
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(Date::new(0b0100_1101_0111_0001).unwrap().year(), 2018);
        assert_eq!(Date::MAX.year(), 2107);
    }

    #[test]
    const fn year_is_const_fn() {
        const _: u16 = Date::MIN.year();
    }

    #[test]
    fn month() {
        assert_eq!(Date::MIN.month(), 1);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(Date::new(0b0010_1101_0111_1010).unwrap().month(), 11);
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(Date::new(0b0100_1101_0111_0001).unwrap().month(), 11);
        assert_eq!(Date::MAX.month(), 12);
    }

    #[test]
    const fn month_is_const_fn() {
        const _: u8 = Date::MIN.month();
    }

    #[test]
    fn day() {
        assert_eq!(Date::MIN.day(), 1);
        // <https://devblogs.microsoft.com/oldnewthing/20030905-02/?p=42653>.
        assert_eq!(Date::new(0b0010_1101_0111_1010).unwrap().day(), 26);
        // <https://github.com/zip-rs/zip/blob/v0.6.4/src/types.rs#L553-L569>.
        assert_eq!(Date::new(0b0100_1101_0111_0001).unwrap().day(), 17);
        assert_eq!(Date::MAX.day(), 31);
    }

    #[test]
    const fn day_is_const_fn() {
        const _: u8 = Date::MIN.day();
    }

    #[test]
    fn default() {
        assert_eq!(Date::default(), Date::MIN);
    }
}
