//! External-type fixture, part two: re-uses record and object types from
//! `uniffi-fixture-ext-one` in its own interface.

uniffi::setup_scaffolding!();

use std::sync::Arc;

use uniffi_ext_one::{ExternalObject, ExternalRecord};

#[uniffi::export]
pub fn echo_external_record(value: ExternalRecord) -> ExternalRecord {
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
