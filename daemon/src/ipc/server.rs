use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
pub fn start_server<P: AsRef<Path>, F: AsRef<Path>>(
    socket_path: P,
    fixture_path: F,
) -> io::Result<()> {
    let file = File::open(fixture_path.as_ref())?;
    let reader = BufReader::new(file);
    let path = socket_path.as_ref();
    if path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Socket path already exists: {}", path.display()),
        ));
    }

    let listener = UnixListener::bind(path)?;
    eprintln!("Wait client");

    let (mut stream, _) = listener.accept()?;
    eprintln!("Client connected");
    /*
        let write_result = stream
            .write_all(b"Hello from Rust IPC\n")
            .and_then(|_| stream.flush());
    */
    let send_result: io::Result<()> = (|| {
        for line_result in reader.lines() {
            let line = line_result?;
            stream.write_all(line.as_bytes())?;
            stream.write_all(b"\n")?;
        }
        stream.flush()
    })();
    drop(stream);
    drop(listener);

    let remove_result = fs::remove_file(path);

    send_result?;
    remove_result
}
