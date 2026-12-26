use crate::{mac, runtime};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

const LIMIT: u64 = 65536;
unsafe extern "C" {
    fn onMain(request: *mut std::ffi::c_void);
}
struct Request {
    command: String,
    result: Result<String, String>,
}
#[unsafe(no_mangle)]
extern "C" fn retto_request(ptr: *mut Request) {
    // Only called by onMain, with the worker synchronously waiting on this stack frame.
    let request = unsafe { &mut *ptr };
    request.result = runtime::command(&request.command);
}
fn socket(dir: &Path) -> PathBuf {
    dir.join("retto.sock")
}
pub fn send(dir: &Path, command: &str) -> Result<String, String> {
    let mut stream = UnixStream::connect(socket(dir))
        .map_err(|e| format!("cannot reach Retto ({e}); start Retto first"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(command.as_bytes())
        .and_then(|_| stream.shutdown(Shutdown::Write))
        .map_err(|e| e.to_string())?;
    let mut response = String::new();
    stream
        .take(LIMIT)
        .read_to_string(&mut response)
        .map_err(|e| e.to_string())?;
    response
        .strip_prefix("ok:")
        .map(str::to_owned)
        .ok_or(response)
}
fn serve(mut stream: UnixStream) -> io::Result<()> {
    let deadline = Some(Duration::from_secs(2));
    stream.set_read_timeout(deadline)?;
    stream.set_write_timeout(deadline)?;
    let mut command = String::new();
    (&mut stream).take(1025).read_to_string(&mut command)?;
    if command.len() > 1024 {
        return stream.write_all(b"command too long");
    }
    let mut req = Request {
        command,
        result: Err("not ready".into()),
    };
    // onMain invokes retto_request synchronously before returning.
    unsafe { onMain(std::ptr::from_mut(&mut req).cast()) };
    let reply = match req.result {
        Ok(message) => write!(stream, "ok:{message}"),
        Err(reason) => stream.write_all(reason.as_bytes()),
    };
    drop(stream);
    if req.command == "stop" {
        mac::stop();
    }
    reply
}
pub fn listen(dir: &Path) -> io::Result<File> {
    fs::create_dir_all(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    let lock = File::create(dir.join("instance.lock"))?;
    lock.try_lock()
        .map_err(|_| io::Error::other("Retto already running"))?;
    let path = socket(dir);
    if let Err(e) = fs::remove_file(&path)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(e);
    }
    let listener = UnixListener::bind(path)?;
    thread::Builder::new()
        .name("commands".into())
        .spawn(move || {
            for stream in listener.incoming() {
                if let Err(e) = stream.and_then(serve) {
                    eprintln!("Retto IPC: {e}");
                }
            }
        })?;
    Ok(lock)
}
