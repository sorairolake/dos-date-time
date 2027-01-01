// SPDX-FileCopyrightText: 2027 Shun Sakai
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [Serde] support for [`Date`](super::Date).
//!
//! [Serde]: https://serde.rs/

#[cfg(test)]
mod tests {
    #[cfg(feature = "std")]
    use proptest::prop_assert_eq;
    use serde::{Deserialize, Serialize};
    use serde_test::Token;
    #[cfg(feature = "std")]
    use test_strategy::proptest;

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
                date: Date::NT_TIME_EPOCH,
            },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::NewtypeStruct { name: "Date" },
                Token::U64(u64::MIN),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &Test {
                date: Date::UNIX_EPOCH,
            },
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::NewtypeStruct { name: "Date" },
                Token::U64(116_444_736_000_000_000),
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
                Token::NewtypeStruct { name: "Date" },
                Token::U64(u64::MAX),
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
            r#"invalid type: string "Date", expected tuple struct Date"#,
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::NewtypeStruct { name: "Date" },
                Token::Bool(bool::default()),
            ],
            "invalid type: boolean `false`, expected u64",
        );
        serde_test::assert_de_tokens_error::<Test>(
            &[
                Token::Struct {
                    name: "Test",
                    len: 1,
                },
                Token::Str("date"),
                Token::NewtypeStruct { name: "Date" },
                Token::I64(i64::MIN),
            ],
            "invalid value: integer `-9223372036854775808`, expected u64",
        );
    }

    #[test]
    fn serde_optional() {
        serde_test::assert_tokens(
            &TestOption {
                date: Some(Date::NT_TIME_EPOCH),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::NewtypeStruct { name: "Date" },
                Token::U64(u64::MIN),
                Token::StructEnd,
            ],
        );
        serde_test::assert_tokens(
            &TestOption {
                date: Some(Date::UNIX_EPOCH),
            },
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::NewtypeStruct { name: "Date" },
                Token::U64(116_444_736_000_000_000),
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
                Token::NewtypeStruct { name: "Date" },
                Token::U64(u64::MAX),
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
            r#"invalid type: string "Date", expected tuple struct Date"#,
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::NewtypeStruct { name: "Date" },
                Token::Bool(bool::default()),
            ],
            "invalid type: boolean `false`, expected u64",
        );
        serde_test::assert_de_tokens_error::<TestOption>(
            &[
                Token::Struct {
                    name: "TestOption",
                    len: 1,
                },
                Token::Str("date"),
                Token::Some,
                Token::NewtypeStruct { name: "Date" },
                Token::I64(i64::MIN),
            ],
            "invalid value: integer `-9223372036854775808`, expected u64",
        );
    }

    #[test]
    fn serialize_json() {
        assert_eq!(
            serde_json::to_string(&Test {
                date: Date::NT_TIME_EPOCH
            })
            .unwrap(),
            r#"{"date":0}"#
        );
        assert_eq!(
            serde_json::to_string(&Test {
                date: Date::UNIX_EPOCH
            })
            .unwrap(),
            r#"{"date":116444736000000000}"#
        );
        assert_eq!(
            serde_json::to_string(&Test {
                date: Date::MAX
            })
            .unwrap(),
            r#"{"date":18446744073709551615}"#
        );
    }

    #[cfg(feature = "std")]
    #[proptest]
    fn serialize_json_roundtrip(raw: u64) {
        let ft = Test {
            date: Date::new(raw),
        };
        let json = serde_json::to_string(&ft).unwrap();
        prop_assert_eq!(json, format!(r#"{{"date":{raw}}}"#));
    }

    #[test]
    fn serialize_optional_json() {
        assert_eq!(
            serde_json::to_string(&TestOption {
                date: Some(Date::NT_TIME_EPOCH)
            })
            .unwrap(),
            r#"{"date":0}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption {
                date: Some(Date::UNIX_EPOCH)
            })
            .unwrap(),
            r#"{"date":116444736000000000}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption {
                date: Some(Date::MAX)
            })
            .unwrap(),
            r#"{"date":18446744073709551615}"#
        );
        assert_eq!(
            serde_json::to_string(&TestOption { date: None }).unwrap(),
            r#"{"date":null}"#
        );
    }

    #[cfg(feature = "std")]
    #[proptest]
    fn serialize_optional_json_roundtrip(raw: Option<u64>) {
        let ft = TestOption {
            date: raw.map(Date::new),
        };
        let json = serde_json::to_string(&ft).unwrap();
        if let Some(r) = raw {
            prop_assert_eq!(json, format!(r#"{{"date":{r}}}"#));
        } else {
            prop_assert_eq!(json, r#"{"date":null}"#);
        }
    }

    #[test]
    fn deserialize_json() {
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":0}"#).unwrap(),
            Test {
                date: Date::NT_TIME_EPOCH
            }
        );
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":116444736000000000}"#).unwrap(),
            Test {
                date: Date::UNIX_EPOCH
            }
        );
        assert_eq!(
            serde_json::from_str::<Test>(r#"{"date":18446744073709551615}"#).unwrap(),
            Test {
                date: Date::MAX
            }
        );
    }

    #[cfg(feature = "std")]
    #[proptest]
    fn deserialize_json_roundtrip(raw: u64) {
        let json = format!(r#"{{"date":{raw}}}"#);
        let ft = serde_json::from_str::<Test>(&json).unwrap();
        prop_assert_eq!(ft.date, Date::new(raw));
    }

    #[test]
    fn deserialize_optional_json() {
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":0}"#).unwrap(),
            TestOption {
                date: Some(Date::NT_TIME_EPOCH)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":116444736000000000}"#).unwrap(),
            TestOption {
                date: Some(Date::UNIX_EPOCH)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":18446744073709551615}"#).unwrap(),
            TestOption {
                date: Some(Date::MAX)
            }
        );
        assert_eq!(
            serde_json::from_str::<TestOption>(r#"{"date":null}"#).unwrap(),
            TestOption { date: None }
        );
    }

    #[cfg(feature = "std")]
    #[proptest]
    fn deserialize_optional_json_roundtrip(raw: Option<u64>) {
        let json = if let Some(r) = raw {
            format!(r#"{{"date":{r}}}"#)
        } else {
            r#"{"date":null}"#.into()
        };
        let ft = serde_json::from_str::<TestOption>(&json).unwrap();
        prop_assert_eq!(ft.date, raw.map(Date::new));
    }
}
