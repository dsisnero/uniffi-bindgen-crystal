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

#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum ExternalKind {
    Alpha,
    Beta,
}

#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum ExternalRich {
    Empty,
    Value(u64),
    Pair { left: u32, right: String },
}

#[uniffi::export(with_foreign)]
pub trait ExternalTrait: Send + Sync {
    fn label(&self) -> String;
}

pub struct RustExternalTrait;

impl ExternalTrait for RustExternalTrait {
    fn label(&self) -> String {
        "rust-external".to_string()
    }
}

#[uniffi::export]
pub fn make_external_trait() -> Arc<dyn ExternalTrait> {
    Arc::new(RustExternalTrait)
}

#[uniffi::export]
pub fn make_external_kind() -> ExternalKind {
    ExternalKind::Beta
}

#[uniffi::export]
pub fn make_external_record(value: u32) -> ExternalRecord {
    ExternalRecord {
        value,
        label: format!("record-{value}"),
    }
}
