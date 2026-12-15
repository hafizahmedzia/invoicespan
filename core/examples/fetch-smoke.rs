//! P0-01 only. Run fetch and load in separate processes with a fresh cache.
//! These commands are deliberately outside the public CLI and library API.

#[path = "../src/engine/einvoice.rs"]
mod engine;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cache =
        PathBuf::from(std::env::var_os("ISPAN_RULES_DIR").ok_or("ISPAN_RULES_DIR required")?);
    if !cache.is_absolute() {
        return Err("use an absolute, isolated cache path".into());
    }
    match std::env::args().nth(1).as_deref() {
        Some("fetch") => engine::fetch(
            &cache,
            std::env::var_os("ISPAN_SMOKE_SOURCES").map(PathBuf::from),
        )?,
        Some("load") => engine::load(&cache)?,
        _ => return Err("expected fetch or load".into()),
    }
    Ok(())
}
