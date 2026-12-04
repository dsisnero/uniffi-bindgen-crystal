//! Compound-type fixture: records, flat/rich enums, optionals, sequences,
//! maps, sets, timestamps and durations.
//!
//! Mirrors the type coverage of `uniffi-rs/fixtures/coverall` and
//! `uniffi-rs/fixtures/chronological` without the object/callback surface.

uniffi::setup_scaffolding!();

use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime};

#[derive(uniffi::Record, Debug, PartialEq)]
pub struct Nested {
    pub value: u32,
    pub label: String,
}

#[derive(uniffi::Enum, Debug, PartialEq)]
pub enum FlatEnum {
    Alpha,
    Beta,
    Gamma,
}

#[derive(uniffi::Enum, Debug, PartialEq)]
pub enum RichEnum {
    Empty,
    Number(u64),
    Pair { a: String, b: u32 },
}

#[derive(uniffi::Record, Debug, PartialEq)]
pub struct AllTypes {
    pub bool_field: bool,
    pub u8_field: u8,
    pub i8_field: i8,
    pub u16_field: u16,
    pub i16_field: i16,
    pub u32_field: u32,
    pub i32_field: i32,
    pub u64_field: u64,
    pub i64_field: i64,
    pub f32_field: f32,
    pub f64_field: f64,
    pub string_field: String,
    pub bytes_field: Vec<u8>,
    pub opt_string: Option<String>,
    pub opt_nested: Option<Nested>,
    pub list: Vec<u32>,
    pub map: HashMap<String, u32>,
    pub set: HashSet<u32>,
    pub nested: Nested,
    pub flat: FlatEnum,
    pub rich: RichEnum,
    pub timestamp: SystemTime,
    pub duration: Duration,
}

#[uniffi::export]
pub fn make_all() -> AllTypes {
    AllTypes {
        bool_field: true,
        u8_field: 255,
        i8_field: -128,
        u16_field: 65535,
        i16_field: -32768,
        u32_field: 4_294_967_295,
        i32_field: -2_147_483_648,
        u64_field: 18_446_744_073_709_551_615,
        i64_field: -9_223_372_036_854_775_808,
        f32_field: 1.5,
        f64_field: -2.25,
        string_field: "héllo 🦀".to_string(),
        bytes_field: vec![0, 1, 2, 255],
        opt_string: Some("optional".to_string()),
        opt_nested: Some(Nested {
            value: 7,
            label: "nested".to_string(),
        }),
        list: vec![1, 2, 3],
        map: HashMap::from([("one".to_string(), 1), ("two".to_string(), 2)]),
        set: HashSet::from([10, 20]),
        nested: Nested {
            value: 42,
            label: "inner".to_string(),
        },
        flat: FlatEnum::Beta,
        rich: RichEnum::Pair {
            a: "a".to_string(),
            b: 2,
        },
        timestamp: SystemTime::UNIX_EPOCH + Duration::new(1_700_000_000, 123_456_789),
        duration: Duration::new(3_600, 500_000_000),
    }
}

#[uniffi::export]
pub fn roundtrip_all(value: AllTypes) -> AllTypes {
    value
}

#[uniffi::export]
pub fn echo_flat(value: FlatEnum) -> FlatEnum {
    value
}

#[uniffi::export]
pub fn echo_rich(value: RichEnum) -> RichEnum {
    value
}

#[uniffi::export]
pub fn echo_optional(value: Option<String>) -> Option<String> {
    value
}

#[uniffi::export]
pub fn echo_optional_nested(value: Option<Nested>) -> Option<Nested> {
    value
}

#[uniffi::export]
pub fn echo_sequence(value: Vec<u32>) -> Vec<u32> {
    value
}

#[uniffi::export]
pub fn echo_nested_sequence(value: Vec<Vec<String>>) -> Vec<Vec<String>> {
    value
}

#[uniffi::export]
pub fn echo_map(value: HashMap<String, u32>) -> HashMap<String, u32> {
    value
}

#[uniffi::export]
pub fn echo_set(value: HashSet<u32>) -> HashSet<u32> {
    value
}

#[uniffi::export]
pub fn echo_timestamp(value: SystemTime) -> SystemTime {
    value
}

#[uniffi::export]
pub fn echo_duration(value: Duration) -> Duration {
    value
}
