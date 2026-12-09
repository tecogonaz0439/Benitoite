//! Rust の二つの書き手が参照する標準表識別子。
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

const CATALOG: &[u8] =
    include_bytes!("../../formal-shared/Benitoite/Exchange/standard/catalog.json");

pub(crate) fn manifest() -> Result<Value, String> {
    serde_json::from_slice(CATALOG).map_err(|error| format!("standard catalog JSON: {error}"))
}

pub(super) fn identity() -> Result<Value, String> {
    let data = manifest()?;
    let revision = data
        .get("revision")
        .ok_or("standard catalog is missing revision")?;
    let profile = data
        .get("profile")
        .ok_or("standard catalog is missing profile")?;
    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(CATALOG) {
        write!(&mut digest, "{byte:02x}").map_err(|error| error.to_string())?;
    }
    Ok(json!({"revision":revision, "profile":profile, "digest":digest}))
}
