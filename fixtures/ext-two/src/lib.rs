//! External-type fixture, part two: re-uses record and object types from
//! `uniffi-fixture-ext-one` in its own interface.

uniffi::setup_scaffolding!();

use std::sync::Arc;

use uniffi_ext_one::{ExternalKind, ExternalObject, ExternalRecord, ExternalRich, ExternalTrait};

#[uniffi::export]
pub fn echo_external_record(value: ExternalRecord) -> ExternalRecord {
    value
}

#[uniffi::export]
pub fn echo_external_kind(kind: ExternalKind) -> ExternalKind {
    kind
}

#[uniffi::export]
pub fn external_kind_name(kind: ExternalKind) -> String {
    match kind {
        ExternalKind::Alpha => "alpha".to_string(),
        ExternalKind::Beta => "beta".to_string(),
    }
}

#[uniffi::export]
pub fn echo_external_rich(value: ExternalRich) -> ExternalRich {
    value
}

#[uniffi::export]
pub fn external_trait_label(value: Arc<dyn ExternalTrait>) -> String {
    value.label()
}

#[uniffi::export]
pub fn pass_external_trait(value: Arc<dyn ExternalTrait>) -> Arc<dyn ExternalTrait> {
    value
}

#[uniffi::export]
pub fn external_record_label(value: ExternalRecord) -> String {
    format!("{}:{}", value.label, value.value)
}

#[uniffi::export]
pub fn make_external_object(value: u32) -> Arc<ExternalObject> {
    ExternalObject::new(value)
}

#[uniffi::export]
pub fn external_object_value(object: Arc<ExternalObject>) -> u32 {
    object.value()
}
