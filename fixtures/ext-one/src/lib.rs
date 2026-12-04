//! External-type fixture, part one: types that another crate re-uses.

uniffi::setup_scaffolding!();

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct ExternalRecord {
    pub value: u32,
    pub label: String,
}

#[derive(uniffi::Object)]
pub struct ExternalObject {
    value: AtomicU32,
}

#[uniffi::export]
impl ExternalObject {
    #[uniffi::constructor]
    pub fn new(value: u32) -> Arc<Self> {
        Arc::new(Self {
            value: AtomicU32::new(value),
        })
    }

    pub fn value(&self) -> u32 {
        self.value.load(Ordering::SeqCst)
    }
}

#[uniffi::export]
pub fn make_external_record(value: u32) -> ExternalRecord {
    ExternalRecord {
        value,
        label: format!("record-{value}"),
    }
}
