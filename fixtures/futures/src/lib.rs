//! Async fixture: Rust `async fn`s driven from Crystal fibers.
//!
//! Mirrors `uniffi-rs/examples/futures` with more return shapes.

uniffi::setup_scaffolding!();

use std::time::Duration;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum AsyncError {
    #[error("expected async failure: {message}")]
    Failed { message: String },
}

#[uniffi::export]
pub async fn async_add(a: u64, b: u64) -> u64 {
    a + b
}

#[uniffi::export]
pub async fn async_greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[uniffi::export]
pub async fn async_say_after(ms: u64, who: String) -> String {
    async_std::task::sleep(Duration::from_millis(ms)).await;
    format!("Hello, {who}!")
}

#[uniffi::export]
pub async fn async_maybe_fail(fail: bool) -> Result<u64, AsyncError> {
    if fail {
        Err(AsyncError::Failed {
            message: "boom".to_string(),
        })
    } else {
        Ok(7)
    }
}

#[uniffi::export]
pub async fn async_double(value: u32) -> u32 {
    value * 2
}
