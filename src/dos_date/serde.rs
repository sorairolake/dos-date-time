// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [Serde] support for [`Date`](super::Date).
//!
//! [Serde]: https://serde.rs/

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_test::Token;

    use super::super::Date;

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
    struct Test {
        date: Date,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
    struct TestOption {
        date: Option<Date>,
    }

    #[test]
    fn serde() {
        serde_test::assert_tokens(
            &Test {
                date: Date::MIN,
            },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::U16(0b0000_0000_0010_0001),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &Test {
                date: Date::MAX,
            },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::U16(0b1111_1111_1001_1111),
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
                Token::Str("date"),
                Token::BorrowedStr("Date"),
            ],
            r#"invalid type: string "Date", expected u16"#,
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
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
                Token::Str("date"),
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
                Token::Str("date"),
                Token::U16(u16::MAX),
            ],
            "invalid value: integer `-32768`, expected u16",
        );
    }

    #[test]
    fn serde_optional() {
        serde_test::assert_tokens(
            &TestOption {
                date: Some(Date::MIN),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::U16(0b0000_0000_0010_0001),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &TestOption {
                date: Some(Date::MAX),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::U16(0b1111_1111_1001_1111),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &TestOption { date: None },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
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
                Token::Str("date"),
                Token::BorrowedStr("Date"),
            ],
            r#"invalid type: string "Date", expected option"#,
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::BorrowedStr("Date"),
            ],
            r#"invalid type: string "Date", expected u16"#,
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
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
                Token::Str("date"),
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
                Token::Str("date"),
                Token::Some,
                Token::U16(u16::MAX),
            ],
            "invalid value: integer `-32768`, expected u16",
        );
    }

    #[test]
    fn serialize_json() {
        assert_eq!(
            serde_json::to_string(&Test {
                date: Date::MIN
            })
            .unwrap(),
            r#"{"date":33}"#
        );
        assert_eq!(
            serde_json::to_string(&Test {
                date: Date::MAX
            })
            .unwrap(),
            r#"{"date":65439}"#
        );
    }

    #[test]
    fn serialize_optional_json() {
        assert_eq!(
            serde_json::to_string(&TestOption {
                date: Some(Date::MIN)
            })
            .unwrap(),
            r#"{"date":33}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption {
                date: Some(Date::MAX)
            })
            .unwrap(),
            r#"{"date":65439}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption { date: None }).unwrap(),
            r#"{"date":null}"#
        );
    }

    #[test]
    fn deserialize_json() {
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":33}"#).unwrap(),
            Test {
                date: Date::MIN
            }
        );
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":65439}"#).unwrap(),
            Test {
                date: Date::MAX
            }
        );
    }

    #[test]
    fn deserialize_json_error() {
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":65535}"#).unwrap(),
            Test {
                date: Date::MIN
            }
        );
    }

    #[test]
    fn deserialize_optional_json() {
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":33}"#).unwrap(),
            TestOption {
                date: Some(Date::MIN)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":65439}"#).unwrap(),
            TestOption {
                date: Some(Date::MAX)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":null}"#).unwrap(),
            TestOption { date: None }
        );
    }

    #[test]
    fn deserialize_optional_json_error() {
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":65535}"#).unwrap(),
            TestOption {
                date: Some(Date::MIN)
            }
        );
    }
}
