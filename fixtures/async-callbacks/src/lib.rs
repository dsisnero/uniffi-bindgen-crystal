//! Async foreign-call fixture: async trait/callback methods using Rust's
//! `ForeignFuture` contract.

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum AsyncCallbackError {
    #[error("failed: {message}")]
    Failed { message: String },
}

impl From<uniffi::UnexpectedUniFFICallbackError> for AsyncCallbackError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed {
            message: error.reason,
        }
    }
}

#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait AsyncAnswerer: Send + Sync {
    async fn answer(&self, value: u32) -> String;
    async fn fail(&self, message: String) -> Result<u32, AsyncCallbackError>;
    async fn nothing(&self, value: u32);
}

struct RustAsync;

#[async_trait::async_trait]
impl AsyncAnswerer for RustAsync {
    async fn answer(&self, value: u32) -> String {
        format!("rust:{value}")
    }

    async fn fail(&self, message: String) -> Result<u32, AsyncCallbackError> {
        Err(AsyncCallbackError::Failed { message })
    }

    async fn nothing(&self, _value: u32) {}
}

#[uniffi::export]
pub fn make_rust_async_answerer() -> std::sync::Arc<dyn AsyncAnswerer> {
    std::sync::Arc::new(RustAsync)
}

#[uniffi::export]
pub async fn call_async_answerer(
    answerer: std::sync::Arc<dyn AsyncAnswerer>,
    value: u32,
) -> String {
    answerer.answer(value).await
}

#[uniffi::export]
pub async fn call_async_nothing(answerer: std::sync::Arc<dyn AsyncAnswerer>, value: u32) {
    answerer.nothing(value).await
}

/// Abort a Rust future that is awaiting a Crystal method, exercising the
/// `ForeignFutureDroppedCallbackStruct` cancellation path.
#[uniffi::export]
pub async fn cancel_nothing(answerer: std::sync::Arc<dyn AsyncAnswerer>, delay_ms: u32) -> bool {
    use futures::future::{AbortHandle, Abortable};

    let (abort_handle, registration) = AbortHandle::new_pair();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1));
        abort_handle.abort();
    });

    let future = Abortable::new(answerer.nothing(delay_ms), registration);
    future.await.is_err()
}

#[uniffi::export]
pub async fn call_async_failing(
    answerer: std::sync::Arc<dyn AsyncAnswerer>,
    message: String,
) -> Result<u32, AsyncCallbackError> {
    answerer.fail(message).await
}
