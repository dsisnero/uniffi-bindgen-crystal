//! Error types that are objects/traits rather than enums, mirroring
//! `uniffi-rs/fixtures/error-types`.

uniffi::setup_scaffolding!();

use std::sync::Arc;

#[derive(Debug, uniffi::Object)]
pub struct ObjectError {
    message: String,
}

#[uniffi::export]
impl ObjectError {
    pub fn message(&self) -> String {
        self.message.clone()
    }
}

impl std::fmt::Display for ObjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ObjectError({})", self.message)
    }
}

impl std::error::Error for ObjectError {}

#[uniffi::export]
pub fn fail_object(message: String) -> Result<(), Arc<ObjectError>> {
    Err(Arc::new(ObjectError { message }))
}

#[uniffi::export]
pub fn fail_object_direct(message: String) -> Result<(), ObjectError> {
    Err(ObjectError { message })
}
