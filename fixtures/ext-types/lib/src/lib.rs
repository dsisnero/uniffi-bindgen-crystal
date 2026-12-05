//! External-type fixture, consumer crate.
//!
//! Mirrors the relevant subset of upstream `fixtures/ext-types/lib`: a
//! `CombinedType` that mixes records/enums/interfaces from another crate with
//! external custom types (`Guid`, `Handle`) and a remote custom type (`Url`),
//! plus functions that pass those types in and out.

use std::sync::Arc;

use ext_types_custom::{ANestedGuid, Guid, Handle, Ouid};
use uniffi_one::{
    UniffiOneEnum, UniffiOneInterface, UniffiOneProcMacroType, UniffiOneType, UniffiOneUDLTrait,
};
use url::Url;

// Remote types require a macro call in the Rust source.
uniffi::use_remote_type!(ext_types_custom::Url);

pub struct CombinedType {
    pub uoe: UniffiOneEnum,
    pub uot: UniffiOneType,
    pub uots: Vec<UniffiOneType>,
    pub maybe_uot: Option<UniffiOneType>,

    pub guid: Guid,
    pub guids: Vec<Guid>,
    pub maybe_guid: Option<Guid>,

    pub url: Url,
    pub urls: Vec<Url>,
    pub maybe_url: Option<Url>,

    pub handle: Handle,
    pub handles: Vec<Handle>,
    pub maybe_handle: Option<Handle>,
}

fn get_combined_type(existing: Option<CombinedType>) -> CombinedType {
    existing.unwrap_or_else(|| CombinedType {
        uoe: UniffiOneEnum::One,
        uot: UniffiOneType {
            sval: "hello".to_string(),
        },
        uots: vec![
            UniffiOneType {
                sval: "first of many".to_string(),
            },
            UniffiOneType {
                sval: "second of many".to_string(),
            },
        ],
        maybe_uot: None,

        guid: Guid("a-guid".into()),
        guids: vec![Guid("b-guid".into()), Guid("c-guid".into())],
        maybe_guid: None,

        url: Url::parse("http://example.com/").unwrap(),
        urls: vec![],
        maybe_url: None,

        handle: Handle(123),
        handles: vec![Handle(1), Handle(2), Handle(3)],
        maybe_handle: Some(Handle(4)),
    })
}

fn get_url(url: Url) -> Url {
    url
}

fn get_urls(urls: Vec<Url>) -> Vec<Url> {
    urls
}

fn get_maybe_url(url: Option<Url>) -> Option<Url> {
    url
}

fn get_uniffi_one_type(t: UniffiOneType) -> UniffiOneType {
    t
}

fn get_uniffi_one_types(ts: Vec<UniffiOneType>) -> Vec<UniffiOneType> {
    ts
}

fn get_uniffi_one_enum(e: UniffiOneEnum) -> UniffiOneEnum {
    e
}

fn get_uniffi_one_interface() -> Arc<UniffiOneInterface> {
    Arc::new(UniffiOneInterface::new())
}

fn get_uniffi_one_proc_macro_type(t: UniffiOneProcMacroType) -> UniffiOneProcMacroType {
    t
}

fn get_uniffi_one_udl_trait(
    t: Option<Arc<dyn UniffiOneUDLTrait>>,
) -> Option<Arc<dyn UniffiOneUDLTrait>> {
    t
}

fn get_imported_guid(guid: Guid) -> Guid {
    guid
}

fn get_imported_handle(handle: Handle) -> Handle {
    handle
}

#[uniffi::export]
fn get_imported_ouid(ouid: Ouid) -> Ouid {
    ouid
}

#[uniffi::export]
fn get_nested_external_guid(nguid: Option<ANestedGuid>) -> ANestedGuid {
    nguid.unwrap_or_else(|| ANestedGuid(Guid("nested-external".to_string())))
}

uniffi::include_scaffolding!("ext_types_lib");
