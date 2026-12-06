mod capture;
mod ipc;
mod model;

use ipc::server::start_server;
use std::env;
use std::path::PathBuf;

fn main() {
    let runtime_dir = match env::var("XDG_RUNTIME_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            eprintln!("IPC server error: XDG_RUNTIME_DIR is not set");
            std::process::exit(1);
        }
    };

    let socket_path = runtime_dir.join("sniffctl_ipc_test.sock");

    if let Err(err) = start_server(&socket_path, "fixtures/events.ndjson") {
        eprintln!("IPC server error: {err}");
        std::process::exit(1);
    }
}
