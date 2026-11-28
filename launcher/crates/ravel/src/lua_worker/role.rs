//! The worker side: Ravel's own binary in the internal role of the Lua worker.
//!
//! `main` enters here when `argv[0]` is [`ARG0`](super::ARG0). The role accepts
//! no command-line input and talks only over the socket at descriptor 3. Input
//! beyond `arg0`, a descriptor 3 that is no socket, or a handshake that fails
//! all exit with status 2. After it sends its one result, it exits.

use std::io::Write as _;
use std::mem::MaybeUninit;
use std::os::fd::FromRawFd as _;
use std::os::unix::net::UnixStream;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};

use super::engine::{self, Entry};
use super::link::{self, Link};
use super::{LUA_VERSION, MLUA_VERSION, WORKER};
use crate::config_worker::{
    BUILD_ID, Bounds, EXIT_ROLE_REFUSED, HEAP_BYTES, PROTOCOL, Reply, ScriptFailure, heap,
};
use crate::frame::{FRONT_FRAME_BYTES, read_frame, write_frame};
use crate::worker::CHANNEL_FD;

/// The stack of the thread that evaluates the script.
const STACK_BYTES: usize = 64 * 1024 * 1024;

/// Run the role, with the process's own command line and descriptors.
pub fn run() -> ExitCode {
    let outcome = if std::env::args_os().count() == 1 {
        serve()
    } else {
        Err("it accepts no command-line input".to_owned())
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            let _ = writeln!(std::io::stderr(), "ravel: internal role stopped: {reason}");
            ExitCode::from(EXIT_ROLE_REFUSED)
        }
    }
}

/// The role proper, once its command line is known to be empty.
fn serve() -> Result<(), String> {
    let channel = take_channel().ok_or("descriptor 3 is not the protocol socket")?;
    // Bound the heap before the first byte of the script arrives, so no script
    // code ever runs unbounded. Lua allocates through the same allocator.
    heap::arm(usize::try_from(HEAP_BYTES).unwrap_or(usize::MAX), WORKER);
    let hello = json!({
        "type": "hello",
        "protocol": PROTOCOL,
        "packageVersion": env!("CARGO_PKG_VERSION"),
        "buildId": BUILD_ID,
        "language": "lua",
        "luaVersion": LUA_VERSION,
        "mluaVersion": MLUA_VERSION,
    });
    write_frame(&channel, &hello)
        .map_err(|error| format!("the hello could not be sent: {error}"))?;
    let evaluate = read_frame(&channel, FRONT_FRAME_BYTES)
        .map_err(|error| format!("no evaluate frame arrived: {error}"))?;
    let evaluate = Evaluate::from_frame(&evaluate)
        .ok_or("the first frame is not a well-formed evaluate frame")?;
    let message_bytes = evaluate.bounds.message_bytes;
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let frames = watch(&channel, &stop)
        .map_err(|error| format!("the channel reader did not start: {error}"))?;
    let writer = channel
        .try_clone()
        .map_err(|error| format!("the channel could not be shared: {error}"))?;
    link::install(Link {
        channel: writer,
        frames: Mutex::new(frames),
        stop,
    });

    let reply = thread::Builder::new()
        .name("lua-config".into())
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let entry = Entry {
                name: &evaluate.entry,
                source: &evaluate.source,
            };
            engine::evaluate(
                &entry,
                &evaluate.request,
                evaluate.select_context.as_ref(),
                &evaluate.bounds,
                evaluate.inspect,
            )
        })
        .map_err(|error| format!("the evaluation thread did not start: {error}"))?
        .join()
        .map_err(|_| "the evaluation thread panicked".to_owned())?;
    write_frame(&channel, &bounded(reply, message_bytes))
        .map_err(|error| format!("the result could not be sent: {error}"))
}

/// Read every frame the front sends, and set the stop flag when it goes away.
/// The hook reads the flag, so a cooperative script stops within one hook
/// interval. A native call that does not yield is stopped by the kill that
/// follows the close.
fn watch(
    channel: &UnixStream,
    stop: &Arc<std::sync::atomic::AtomicBool>,
) -> std::io::Result<Receiver<Option<Value>>> {
    let reader = channel.try_clone()?;
    let stop = Arc::clone(stop);
    let (frames, received) = mpsc::channel();
    thread::Builder::new()
        .name("lua-watch".into())
        .spawn(move || {
            while let Ok(frame) = read_frame(&reader, FRONT_FRAME_BYTES) {
                if frames.send(Some(frame)).is_err() {
                    return;
                }
            }
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            let _ = frames.send(None);
        })
        .map(|_| received)
}

/// The reply as a frame, or the failure that its size makes of it: the front
/// reads no frame past the message bound.
fn bounded(reply: Reply, message_bytes: u64) -> Value {
    let frame = reply.to_frame();
    let size = serde_json::to_vec(&frame).map_or(u64::MAX, |bytes| bytes.len() as u64);
    if size <= message_bytes {
        return frame;
    }
    let mut failure = ScriptFailure::new(
        "message_too_large",
        "selection",
        format!("the selection encodes to {size} bytes, over the message bound of {message_bytes}"),
    );
    failure.actual = Some(size);
    Reply::Failure(failure).to_frame()
}

/// Descriptor 3 as the protocol channel, if it is a socket.
fn take_channel() -> Option<UnixStream> {
    let mut stat = MaybeUninit::<libc::stat>::zeroed();
    // SAFETY: `fstat` writes a `stat` through the pointer when it returns 0,
    // and does nothing to the descriptor.
    let known = unsafe { libc::fstat(CHANNEL_FD, stat.as_mut_ptr()) } == 0;
    // SAFETY: the structure is initialised exactly when `fstat` returned 0.
    if !known || unsafe { stat.assume_init() }.st_mode & libc::S_IFMT != libc::S_IFSOCK {
        return None;
    }
    // SAFETY: the front passes its end of the socket pair as descriptor 3 and
    // nothing in this process owns it, so this stream becomes its only owner.
    Some(unsafe { UnixStream::from_raw_fd(CHANNEL_FD) })
}

/// The decoded evaluate frame.
struct Evaluate {
    entry: String,
    source: String,
    request: Value,
    select_context: Option<Value>,
    bounds: Bounds,
    /// The member `mode` is `inspect`: run the load phase only, and describe
    /// the configuration table for static inspection.
    inspect: bool,
}

impl Evaluate {
    fn from_frame(frame: &Value) -> Option<Self> {
        let text = |field: &str| frame.get(field).and_then(Value::as_str).map(str::to_owned);
        if text("type")? != "evaluate" || frame.get("protocol")?.as_u64()? != PROTOCOL {
            return None;
        }
        let inspect = match frame.get("mode") {
            None => false,
            Some(mode) if mode == "inspect" => true,
            Some(_) => return None,
        };
        Some(Evaluate {
            entry: text("entry")?,
            source: text("source")?,
            request: frame.get("request")?.clone(),
            select_context: frame
                .get("selectContext")
                .filter(|value| !value.is_null())
                .cloned(),
            bounds: Bounds::from_json(frame.get("bounds")?).ok()?,
            inspect,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The role, run as an ignored test by the script that
    /// `fixtures::install_role` writes. Libtest owns `main`, so a unit fixture
    /// cannot reach the role through `argv[0]`.
    #[test]
    #[ignore = "process-isolated role, run only by fixtures::install_role"]
    fn role_fixture() {
        if let Err(reason) = serve() {
            eprintln!("role fixture stopped: {reason}");
            std::process::exit(i32::from(EXIT_ROLE_REFUSED));
        }
    }
}
