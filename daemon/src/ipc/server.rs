use crate::error::DaemonError;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;

pub fn start_server<P: AsRef<Path>, F: AsRef<Path>>(
    socket_path: P,
    fixture_path: F,
) -> Result<(), DaemonError> {
    let file = File::open(fixture_path.as_ref())?;
    let reader = BufReader::new(file);
    let path = socket_path.as_ref();

    if path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Socket path already exists: {}", path.display()),
        )
        .into());
    }

    let listener = UnixListener::bind(path)?;
    eprintln!("Wait client");

    let session_result: io::Result<()> = (|| {
        let (mut stream, _) = listener.accept()?;
        eprintln!("Client connected");

        for line_result in reader.lines() {
            let line = line_result?;
            stream.write_all(line.as_bytes())?;
            stream.write_all(b"\n")?;
        }
        stream.flush()
    })();

    drop(listener);
    let remove_result = fs::remove_file(path);
    // пиздец
    match (session_result, remove_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(session_err), Ok(())) => Err(session_err.into()),
        (Ok(()), Err(remove_err)) => Err(remove_err.into()),
        (Err(session_err), Err(remove_err)) => Err(io::Error::new(
            session_err.kind(),
            format!(
                "{}; also failed to remove socket file {}: {}",
                session_err,
                path.display(),
                remove_err
            ),
        )
        .into()),
    }
}
