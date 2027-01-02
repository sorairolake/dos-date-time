// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [Serde] support for [`Time`](super::Time).
//!
//! [Serde]: https://serde.rs/

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_test::Token;

    use super::super::Time;

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
    struct Test {
        time: Time,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
    struct TestOption {
        time: Option<Time>,
    }

    #[test]
    fn serde() {
        serde_test::assert_tokens(
            &Test { time: Time::MIN },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::U16(u16::MIN),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &Test { time: Time::MAX },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::U16(0b1011_1111_0111_1101),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn deserialize_error() {
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::BorrowedStr("Time"),
            ],
            r#"invalid type: string "Time", expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::Bool(bool::default()),
            ],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::I16(i16::MIN),
            ],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("time"),
                Token::U16(u16::MAX),
            ],
            "MS-DOS time is invalid",
        );
    }

    #[test]
    fn serde_optional() {
        serde_test::assert_tokens(
            &TestOption {
                time: Some(Time::MIN),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::U16(u16::MIN),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &TestOption {
                time: Some(Time::MAX),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::U16(0b1011_1111_0111_1101),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &TestOption { time: None },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::None,
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn deserialize_optional_error() {
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::BorrowedStr("Time"),
            ],
            r#"invalid type: string "Time", expected option"#,
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::BorrowedStr("Time"),
            ],
            r#"invalid type: string "Time", expected u16"#,
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::Bool(bool::default()),
            ],
            "invalid type: boolean `false`, expected u16",
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::I16(i16::MIN),
            ],
            "invalid value: integer `-32768`, expected u16",
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("time"),
                Token::Some,
                Token::U16(u16::MAX),
            ],
            "MS-DOS time is invalid",
        );
    }

    #[test]
    fn serialize_json() {
        assert_eq!(
            serde_json::to_string(&Test { time: Time::MIN }).unwrap(),
            r#"{"time":0}"#
        );
        assert_eq!(
            serde_json::to_string(&Test { time: Time::MAX }).unwrap(),
            r#"{"time":49021}"#
        );
    }

    #[test]
    fn serialize_optional_json() {
        assert_eq!(
            serde_json::to_string(&TestOption {
                time: Some(Time::MIN)
            })
            .unwrap(),
            r#"{"time":0}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption {
                time: Some(Time::MAX)
            })
            .unwrap(),
            r#"{"time":49021}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption { time: None }).unwrap(),
            r#"{"time":null}"#
        );
    }

    #[test]
    fn deserialize_json() {
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"time":0}"#).unwrap(),
            Test { time: Time::MIN }
        );
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"time":49021}"#).unwrap(),
            Test { time: Time::MAX }
        );
    }

    #[test]
    fn deserialize_json_error() {
        assert_eq!(serde_json::from_str::<Test>(r#"{"time":65535}"#).is_err());
    }

    #[test]
    fn deserialize_optional_json() {
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"time":0}"#).unwrap(),
            TestOption {
                time: Some(Time::MIN)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"time":49021}"#).unwrap(),
            TestOption {
                time: Some(Time::MAX)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"time":null}"#).unwrap(),
            TestOption { time: None }
        );
    }

    #[test]
    fn deserialize_optional_json_error() {
        assert_eq!(serde_json::from_str::<TestOption>(r#"{"time":65535}"#).is_err());
    }
}
