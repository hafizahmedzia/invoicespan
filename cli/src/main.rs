mod app;
mod commands;
mod guard;

fn main() -> std::process::ExitCode {
    guard::run(|| app::dispatch(std::env::args_os()))
}
