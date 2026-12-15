//! Deliberately panic after rendering but before publication, only in a test executable.
#[path = "../src/app.rs"]
mod app;
#[path = "../src/commands/mod.rs"]
mod commands;
#[path = "../src/guard.rs"]
mod guard;

use std::process::{Command, ExitCode};
const SENTINEL: &str = "XX00TEST_PANIC_PRIVATE";

fn main() -> ExitCode {
    if let Some(format) = std::env::args()
        .nth(1)
        .filter(|s| s == "text" || s == "json")
    {
        return guard::run(|| {
            let rendered = app::dispatch(
                [
                    "ispan",
                    "check",
                    "XX00TEST_PANIC_PRIVATE.xml",
                    "--profile",
                    "peppol",
                    "--format",
                    &format,
                ]
                .into_iter()
                .map(Into::into),
            );
            if rendered.stdout.is_empty() && rendered.stderr.is_empty() {
                return rendered;
            }
            panic!("{SENTINEL} {}{}", rendered.stdout, rendered.stderr)
        });
    }
    for format in ["text", "json"] {
        let result = Command::new(std::env::current_exe().unwrap())
            .arg(format)
            .env("RUST_BACKTRACE", "full")
            .env("RUST_LIB_BACKTRACE", "1")
            .output()
            .unwrap();
        let expected = concat!(
            "internal error in ispan ",
            env!("CARGO_PKG_VERSION"),
            "; please report\n"
        );
        assert_eq!(result.status.code(), Some(3));
        assert!(result.stdout.is_empty(), "unexpected stdout in {format}");
        assert!(
            result.stderr == expected.as_bytes(),
            "unexpected stderr in {format}"
        );
        println!("panic guard ({format}) passed");
    }
    ExitCode::SUCCESS
}
