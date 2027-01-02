// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [Serde] support for [`Date`](super::Date).
//!
//! [Serde]: https://serde.rs/

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use serde_test::Token;

    use super::super::Date;

    #[test]
    fn serde() {
        serde_test::assert_tokens(&Date::MIN, &[Token::U16(0b0000_0000_0010_0001)]);
        serde_test::assert_tokens(&Date::MAX, &[Token::U16(0b1111_1111_1001_1111)]);
    }

    #[test]
    fn deserialize_error() {
        serde_test::assert_de_tokens_error::<Date>(
            &[Token::NewtypeStruct { name: "Date" }],
            r#"invalid type: newtype struct, expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Date>(
            &[Token::Bool(bool::default())],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Date>(
            &[Token::I16(i16::MIN)],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Date>(
            &[Token::U16(u16::MAX)],
            "MS-DOS date is invalid",
        );
    }

    #[test]
    fn serde_optional() {
        serde_test::assert_tokens(
            &Some(Date::MIN),
            &[Token::Some, Token::U16(0b0000_0000_0010_0001)],
        );
        serde_test::assert_tokens(
            &Some(Date::MAX),
            &[Token::Some, Token::U16(0b1111_1111_1001_1111)],
        );
        serde_test::assert_tokens(&None::<Date>, &[Token::None]);
    }

    #[test]
    fn deserialize_optional_error() {
        serde_test::assert_de_tokens_error::<Option<Date>>(
            &[Token::NewtypeStruct { name: "Date" }],
            r#"invalid type: newtype struct, expected option"#,
        );
        serde_test::assert_de_tokens_error::<Option<Date>>(
            &[Token::Some, Token::NewtypeStruct { name: "Date" }],
            r#"invalid type: newtype struct, expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Option<Date>>(
            &[Token::Some, Token::Bool(bool::default())],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Option<Date>>(
            &[Token::Some, Token::I16(i16::MIN)],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Option<Date>>(
            &[Token::Some, Token::U16(u16::MAX)],
            "MS-DOS date is invalid",
        );
    }

    #[test]
    fn serialize_json() {
        assert_eq!(serde_json::to_string(&Date::MIN).unwrap(), "33");
        assert_eq!(serde_json::to_string(&Date::MAX).unwrap(), "65439");
    }

    #[test]
    fn serialize_optional_json() {
        assert_eq!(serde_json::to_string(&Some(Date::MIN)).unwrap(), "33");
        assert_eq!(serde_json::to_string(&Some(Date::MAX)).unwrap(), "65439");
        assert_eq!(serde_json::to_string(&None::<Date>).unwrap(), "null");
    }

    #[test]
    fn deserialize_json() {
        assert_eq!(serde_json::from_str::<Date>("33").unwrap(), Date::MIN);
        assert_eq!(serde_json::from_str::<Date>("65439").unwrap(), Date::MAX);
    }

    #[test]
    fn deserialize_json_error() {
        let err = serde_json::from_str::<Date>("65535").unwrap_err();
        assert!(err.is_data());
        assert!(err.to_string().contains("MS-DOS date is invalid"));
    }

    #[test]
    fn deserialize_optional_json() {
        assert_eq!(
            serde_json::from_str::<Option<Date>>("33").unwrap(),
            Some(Date::MIN)
        );
        assert_eq!(
            serde_json::from_str::<Option<Date>>("65439").unwrap(),
            Some(Date::MAX)
        );
        assert_eq!(
            serde_json::from_str::<Option<Date>>("null").unwrap(),
            None::<Date>
        );
    }

    #[test]
    fn deserialize_optional_json_error() {
        let err = serde_json::from_str::<Option<Date>>("65535").unwrap_err();
        assert!(err.is_data());
        assert!(err.to_string().contains("MS-DOS date is invalid"));
    }
}
