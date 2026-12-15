pub mod check;
pub mod rules;
use std::{io::Write, path::PathBuf};
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Format {
    Text,
    Json,
}
fn cache() -> Option<PathBuf> {
    std::env::var_os("ISPAN_RULES_DIR").map(PathBuf::from)
}
fn output(s: &str, stderr: bool, exit: u8) -> u8 {
    let line = format!("{}\n", s.trim_end());
    let result = if stderr {
        std::io::stderr().lock().write_all(line.as_bytes())
    } else {
        std::io::stdout().lock().write_all(line.as_bytes())
    };
    if result.is_err() || s.is_empty() {
        3
    } else {
        exit
    }
}
fn problem(e: invoicespan_core::Problem) -> u8 {
    output(
        &format!("error: {} ({})\nhint: {}", e.message, e.code, e.hint()),
        true,
        e.exit(),
    )
}
