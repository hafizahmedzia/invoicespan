pub mod check;
pub mod rules;
use std::path::{Path, PathBuf};
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Format {
    Text,
    Json,
}
fn cache() -> Option<PathBuf> {
    std::env::var_os("ISPAN_RULES_DIR").map(PathBuf::from)
}

pub(crate) struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit: u8,
}
impl Output {
    pub fn new(mut text: String, stderr: bool, exit: u8) -> Self {
        let exit = if text.is_empty() { 3 } else { exit };
        if !text.ends_with('\n') {
            text.push('\n')
        }
        let (stdout, stderr) = if stderr {
            (String::new(), text)
        } else {
            (text, String::new())
        };
        Self {
            stdout,
            stderr,
            exit,
        }
    }
}
fn problem(e: invoicespan_core::Problem) -> Output {
    Output::new(
        format!("error: {} ({})\nhint: {}", e.message, e.code, e.hint()),
        true,
        e.exit(),
    )
}
