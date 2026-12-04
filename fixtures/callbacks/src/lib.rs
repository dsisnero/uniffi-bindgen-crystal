//! Callback-interface fixture: foreign implementations called from Rust,
//! including expected errors raised from Crystal and unexpected errors.
//!
//! Mirrors `uniffi-rs/examples/callbacks` minus the foreign trait interface.

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CallbackError {
    #[error("callback failed: {message}")]
    Failed { message: String },
}

impl From<uniffi::UnexpectedUniFFICallbackError> for CallbackError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed {
            message: error.reason,
        }
    }
}

#[uniffi::export(callback_interface)]
pub trait Answerer: Send + Sync {
    fn answer(&self) -> String;
    fn answer_or_fail(&self) -> Result<String, CallbackError>;
    fn double(&self, value: u32) -> u32;
}

#[uniffi::export]
pub fn call_answer(answerer: Box<dyn Answerer>) -> String {
    answerer.answer()
}

#[uniffi::export]
pub fn call_answer_or_fail(answerer: Box<dyn Answerer>) -> Result<String, CallbackError> {
    answerer.answer_or_fail()
}

#[uniffi::export]
pub fn call_double(answerer: Box<dyn Answerer>, value: u32) -> u32 {
    answerer.double(value)
}

/// Foreign-implementable trait interface: Rust returns implementations and
/// accepts Crystal ones.
#[uniffi::export(with_foreign)]
pub trait SimCard: Send + Sync {
    fn name(&self) -> String;
}

struct RustySim;

impl SimCard for RustySim {
    fn name(&self) -> String {
        "rusty!".to_string()
    }
}

#[uniffi::export]
pub fn get_sim_card() -> std::sync::Arc<dyn SimCard> {
    std::sync::Arc::new(RustySim)
}

#[uniffi::export]
pub fn call_sim_card(sim: std::sync::Arc<dyn SimCard>) -> String {
    sim.name()
}
