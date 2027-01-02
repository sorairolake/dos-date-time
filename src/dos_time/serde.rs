// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [Serde] support for [`Time`](super::Time).
//!
//! [Serde]: https://serde.rs/

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use serde_test::Token;

    use super::super::Time;

    #[test]
    fn serde() {
        serde_test::assert_tokens(&Time::MIN, &[Token::U16(u16::MIN)]);
        serde_test::assert_tokens(&Time::MAX, &[Token::U16(0b1011_1111_0111_1101)]);
    }

    #[test]
    fn deserialize_error() {
        serde_test::assert_de_tokens_error::<Time>(
            &[Token::NewtypeStruct { name: "Time" }],
            r#"invalid type: newtype struct, expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Time>(
            &[Token::Bool(bool::default())],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Time>(
            &[Token::I16(i16::MIN)],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Time>(
            &[Token::U16(u16::MAX)],
            "MS-DOS time is invalid",
        );
    }

    #[test]
    fn serde_optional() {
        serde_test::assert_tokens(&Some(Time::MIN), &[Token::Some, Token::U16(u16::MIN)]);
        serde_test::assert_tokens(
            &Some(Time::MAX),
            &[Token::Some, Token::U16(0b1011_1111_0111_1101)],
        );
        serde_test::assert_tokens(&None::<Time>, &[Token::None]);
    }

    #[test]
    fn deserialize_optional_error() {
        serde_test::assert_de_tokens_error::<Option<Time>>(
            &[Token::NewtypeStruct { name: "Time" }],
            r#"invalid type: newtype struct, expected option"#,
        );
        serde_test::assert_de_tokens_error::<Option<Time>>(
            &[Token::Some, Token::NewtypeStruct { name: "Time" }],
            r#"invalid type: newtype struct, expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Option<Time>>(
            &[Token::Some, Token::Bool(bool::default())],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Option<Time>>(
            &[Token::Some, Token::I16(i16::MIN)],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Option<Time>>(
            &[Token::Some, Token::U16(u16::MAX)],
            "MS-DOS time is invalid",
        );
    }

    #[test]
    fn serialize_json() {
        assert_eq!(serde_json::to_string(&Time::MIN).unwrap(), "0");
        assert_eq!(serde_json::to_string(&Time::MAX).unwrap(), "49021");
    }

    #[test]
    fn serialize_optional_json() {
        assert_eq!(serde_json::to_string(&Some(Time::MIN)).unwrap(), "0");
        assert_eq!(serde_json::to_string(&Some(Time::MAX)).unwrap(), "49021");
        assert_eq!(serde_json::to_string(&None::<Time>).unwrap(), "null");
    }

    #[test]
    fn deserialize_json() {
        assert_eq!(serde_json::from_str::<Time>("0").unwrap(), Time::MIN);
        assert_eq!(serde_json::from_str::<Time>("49021").unwrap(), Time::MAX);
    }

    #[test]
    fn deserialize_json_error() {
        let err = serde_json::from_str::<Time>("65535").unwrap_err();
        assert!(err.is_data());
        assert!(err.to_string().contains("MS-DOS time is invalid"));
    }

    #[test]
    fn deserialize_optional_json() {
        assert_eq!(
            serde_json::from_str::<Option<Time>>("0").unwrap(),
            Some(Time::MIN)
        );
        assert_eq!(
            serde_json::from_str::<Option<Time>>("49021").unwrap(),
            Some(Time::MAX)
        );
        assert_eq!(
            serde_json::from_str::<Option<Time>>("null").unwrap(),
            None::<Time>
        );
    }

    #[test]
    fn deserialize_optional_json_error() {
        let err = serde_json::from_str::<Option<Time>>("65535").unwrap_err();
        assert!(err.is_data());
        assert!(err.to_string().contains("MS-DOS time is invalid"));
    }
}
