mod capture;
mod error;
mod ipc;
mod model;

use error::DaemonError;
use ipc::server::start_server;
use std::env;
use std::path::PathBuf;

/// Runs the core daemon logic and propagates any unified DaemonError.
fn run() -> Result<(), DaemonError> {
    let runtime_dir = match env::var("XDG_RUNTIME_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            return Err(DaemonError::Config(
                "XDG_RUNTIME_DIR is not set or empty".to_string(),
            ));
        }
    };

    let socket_path = runtime_dir.join("sniffctl_ipc_test.sock");
    start_server(&socket_path, "fixtures/events.ndjson")?;

    Ok(())
}
fn main() {
    if let Err(err) = run() {
        eprintln!("Daemon error: {err}");
        std::process::exit(1);
    }
}
