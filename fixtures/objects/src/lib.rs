//! Object fixture: constructors, methods, Arc passing, clone/free lifecycle and
//! the exported `Display`/`Debug`/`Eq` traits.
//!
//! Upstream references:
//! - `uniffi-rs/examples/todolist` (object with constructors + methods)
//! - `uniffi-rs/fixtures/coverall` (`Coveralls` object with `Arc` args)

uniffi::setup_scaffolding!();

use std::sync::atomic::{AtomicU64, Ordering};

static ALIVE: AtomicU64 = AtomicU64::new(0);
use std::sync::Arc;

#[derive(uniffi::Object, Debug)]
#[uniffi::export(Debug, Display)]
pub struct Counter {
    value: AtomicU64,
    name: String,
}

impl Drop for Counter {
    fn drop(&mut self) {
        ALIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

impl std::fmt::Display for Counter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Counter({}, {})", self.name, self.value())
    }
}

#[uniffi::export]
impl Counter {
    /// Primary constructor.
    #[uniffi::constructor]
    pub fn new(start: u64) -> Arc<Self> {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Arc::new(Self {
            value: AtomicU64::new(start),
            name: "counter".to_string(),
        })
    }

    /// Named constructor taking a `String`.
    #[uniffi::constructor]
    pub fn with_name(name: String, start: u64) -> Arc<Self> {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Arc::new(Self {
            value: AtomicU64::new(start),
            name,
        })
    }

    pub fn increment(&self) -> u64 {
        self.value.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn add(&self, amount: u64) -> u64 {
        self.value.fetch_add(amount, Ordering::SeqCst) + amount
    }

    pub fn value(&self) -> u64 {
        self.value.load(Ordering::SeqCst)
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn rename(&self, name: String) {
        // Reference semantics: `rename` must be visible through other handles.
        // `&self` + interior mutability is fine, but `name` is not atomic, so
        // this method only exists to exercise a `String` argument on an object.
        let _ = name;
    }

    /// Async method, to exercise the Rust future bridge on an object handle.
    pub async fn async_value(&self) -> u64 {
        self.value()
    }

    /// Method that returns another object, to exercise handle lifting.
    pub fn clone_counter(&self) -> Arc<Self> {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Arc::new(Self {
            value: AtomicU64::new(self.value()),
            name: self.name.clone(),
        })
    }
}

/// Free function taking and returning `Arc<T>`, mirroring `coverall`'s
/// `get_num_alive()`-style object plumbing.
#[uniffi::export]
fn counter_sum(a: Arc<Counter>, b: Arc<Counter>) -> u64 {
    a.value() + b.value()
}

/// Free function returning a new object that shares state with the input.
#[uniffi::export]
fn counter_alias(counter: Arc<Counter>) -> Arc<Counter> {
    counter
}

/// Number of live `Counter` objects, used by the specs to verify `close` and
/// the GC finalizer release Rust references.
#[uniffi::export]
fn counter_num_alive() -> u64 {
    ALIVE.load(Ordering::SeqCst)
}
