//! External custom-type fixture.
//!
//! Mirrors the UDL-based custom types from upstream
//! `fixtures/ext-types/custom-types` plus the `Url`/`Handle` custom types from
//! `examples/custom-types`: `Guid` can fail to lift, `ANestedGuid` wraps another
//! custom type, `Url` is a remote custom type (`url::Url` over `String`) and
//! `Ouid` is defined with `custom_newtype!`. `fixtures/ext-types/lib` imports
//! these types as external custom types.

use url::Url;

// A trivial guid, declared as `[Custom]` in the UDL.
pub struct Guid(pub String);

// A proc-macro custom type (not referenced in the UDL).
pub struct Ouid(pub String);
uniffi::custom_newtype!(Ouid, String);

// This error is represented in the UDL.
#[derive(Debug, thiserror::Error)]
pub enum GuidError {
    #[error("The Guid is too short")]
    TooShort,
}

// This error is not represented in the UDL: only used to prove that an
// unexpected error during lifting surfaces as a panic.
#[derive(Debug, thiserror::Error)]
pub enum InternalError {
    #[error("Something unexpected went wrong")]
    Unexpected,
}

uniffi::custom_type!(Guid, String, {
    try_lift: |val| {
        // A "fixture" rather than an "example", so freely do things that don't
        // make sense for real apps.
        if val.is_empty() {
            Err(GuidError::TooShort.into())
        } else if val == "unexpected" {
            Err(InternalError::Unexpected.into())
        } else if val == "panic" {
            panic!("guid value caused a panic!");
        } else {
            Ok(Guid(val))
        }
    },
    lower: |obj| obj.0,
});

pub struct ANestedGuid(pub Guid);
uniffi::custom_newtype!(ANestedGuid, Guid);

#[uniffi::export]
fn get_nested_guid(nguid: Option<ANestedGuid>) -> ANestedGuid {
    nguid.unwrap_or_else(|| ANestedGuid(Guid("ANestedGuid".to_string())))
}

// `Url` gets converted to a `String` to pass across the FFI. `remote` is
// required because `Url` comes from another crate, and it lets dependent
// crates re-use the conversion with `use_remote_type!`.
uniffi::custom_type!(Url, String, {
    remote,
    try_lift: |val| Ok(Url::parse(&val)?),
    lower: |obj| obj.into(),
});

pub struct Handle(pub i64);
uniffi::custom_type!(Handle, i64);

impl From<Handle> for i64 {
    fn from(val: Handle) -> Self {
        val.0
    }
}

impl From<i64> for Handle {
    fn from(val: i64) -> Self {
        Handle(val)
    }
}

pub struct GuidHelper {
    pub guid: Guid,
    pub guids: Vec<Guid>,
    pub maybe_guid: Option<Guid>,
}

fn get_guid(guid: Option<Guid>) -> Guid {
    // This function doesn't return a Result, so conversion errors are panics.
    match guid {
        Some(guid) => {
            assert!(
                !guid.0.is_empty(),
                "our custom type converter already checked!"
            );
            guid
        }
        None => Guid("NewGuid".to_string()),
    }
}

fn try_get_guid(guid: Option<Guid>) -> std::result::Result<Guid, GuidError> {
    // This function itself always returns Ok - it's declared as a Result
    // because the custom type converter might return Err while lifting.
    Ok(match guid {
        Some(guid) => {
            assert!(
                !guid.0.is_empty(),
                "our custom type converter failed to check for an empty GUID"
            );
            guid
        }
        None => Guid("NewGuid".to_string()),
    })
}

fn get_guid_helper(vals: Option<GuidHelper>) -> GuidHelper {
    match vals {
        None => GuidHelper {
            guid: Guid("first-guid".to_string()),
            guids: vec![
                Guid("second-guid".to_string()),
                Guid("third-guid".to_string()),
            ],
            maybe_guid: None,
        },
        Some(vals) => vals,
    }
}

pub trait GuidCallback {
    fn run(&self, arg: Guid) -> Guid;
}

pub fn run_callback(callback: Box<dyn GuidCallback>) -> Guid {
    callback.run(Guid("callback-test-payload".into()))
}

fn get_url(url: Url) -> Url {
    url
}

fn get_handle(handle: Handle) -> Handle {
    handle
}

#[uniffi::export]
pub fn get_ouid(ouid: Option<Ouid>) -> Ouid {
    ouid.unwrap_or_else(|| Ouid("Ouid".to_string()))
}

uniffi::include_scaffolding!("custom_types");
