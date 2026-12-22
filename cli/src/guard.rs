use crate::commands::Output;
use std::{
    io::{self, Write},
    panic,
    process::ExitCode,
};

/// The command renders into memory. Never publish a partial response during unwinding.
pub(crate) fn run(command: impl FnOnce() -> Output + panic::UnwindSafe) -> ExitCode {
    panic::set_hook(Box::new(|_| {}));
    let result = panic::catch_unwind(|| {
        let response = command();
        if io::stderr()
            .lock()
            .write_all(response.stderr.as_bytes())
            .is_err()
            || io::stdout()
                .lock()
                .write_all(response.stdout.as_bytes())
                .is_err()
        {
            return 3;
        }
        response.exit
    });
    match result {
        Ok(code) => ExitCode::from(code),
        Err(payload) => {
            // Even a custom panic payload can itself panic on drop. We exit immediately.
            std::mem::forget(payload);
            let _ = io::stderr().lock().write_all(
                concat!(
                    "internal error in ispan ",
                    env!("CARGO_PKG_VERSION"),
                    "; please report\n"
                )
                .as_bytes(),
            );
            ExitCode::from(3)
        }
    }
}
