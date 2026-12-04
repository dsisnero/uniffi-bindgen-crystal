//! Port of `uniffi-rs/examples/arithmetic` to proc-macro mode.
//!
//! Upstream revision: mozilla/uniffi-rs@aba8ff347b15c3630a136ed56b3405e04ae8d129 (0.33.0)

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ArithmeticError {
    #[error("Integer overflow on an operation with {a} and {b}")]
    IntegerOverflow { a: u64, b: u64 },
}

#[uniffi::export]
fn add(a: u64, b: u64) -> Result<u64, ArithmeticError> {
    a.checked_add(b)
        .ok_or(ArithmeticError::IntegerOverflow { a, b })
}

#[uniffi::export]
fn sub(a: u64, b: u64) -> Result<u64, ArithmeticError> {
    a.checked_sub(b)
        .ok_or(ArithmeticError::IntegerOverflow { a, b })
}

#[uniffi::export]
fn div(dividend: u64, divisor: u64) -> u64 {
    if divisor == 0 {
        panic!("Can't divide by zero");
    }
    dividend / divisor
}

#[uniffi::export]
fn equal(a: u64, b: u64) -> bool {
    a == b
}

/// Not present upstream: characterization helper for the String wire format.
#[uniffi::export]
fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

/// Not present upstream: characterization helper for the Bytes wire format.
#[uniffi::export]
fn reverse_bytes(value: Vec<u8>) -> Vec<u8> {
    value.into_iter().rev().collect()
}
