//! Custom types fixture: `uniffi::custom_newtype!` over primitives, both as
//! top-level values and as record fields.
//!
//! Mirrors the newtype subset of `uniffi-rs/examples/custom-types`; the Crystal
//! mapping is configured in `uniffi.toml`.

uniffi::setup_scaffolding!();

#[derive(Debug, Clone, PartialEq)]
pub struct UserId(pub i64);

uniffi::custom_newtype!(UserId, i64);

#[derive(Debug, Clone, PartialEq)]
pub struct Name(pub String);

uniffi::custom_newtype!(Name, String);

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct User {
    pub id: UserId,
    pub name: Name,
}

#[uniffi::export]
pub fn echo_user_id(id: UserId) -> UserId {
    id
}

#[uniffi::export]
pub fn make_user() -> User {
    User {
        id: UserId(42),
        name: Name("ada".to_string()),
    }
}

#[uniffi::export]
pub fn echo_user(user: User) -> User {
    user
}

#[uniffi::export]
pub fn echo_optional_user_id(id: Option<UserId>) -> Option<UserId> {
    id
}
