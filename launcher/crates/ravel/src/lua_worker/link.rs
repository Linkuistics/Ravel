//! The worker's side of the bridge to the Ravel CLI
//! (`docs/specs/configuration-evaluation.md`, *The bridge between the script and
//! the CLI*).
//!
//! A host function sends one frame over the private socket and blocks until the
//! answer arrives. The thread that reads the socket (`role`) hands each answer
//! over through a channel, and sets the stop flag when the front closes its end.
//!
//! An evaluation that must end, whatever the script does, ends here: [`end`]
//! writes the failure frame and exits the process. No Lua code runs after it,
//! so neither `pcall` nor a `__close` handler can catch it. That covers a
//! breach of the instruction bound, a malformed host request, a failed import
//! and a bound that the front enforces.

use std::io::Write as _;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;

use crate::config_worker::{Reply, ScriptFailure};
use crate::frame::write_frame;

/// The channel to the front.
pub struct Link {
    pub channel: UnixStream,
    /// What the reading thread got from the front: a frame, or `None` once the
    /// channel closed or broke.
    pub frames: Mutex<Receiver<Option<Value>>>,
    pub stop: Arc<AtomicBool>,
}

static LINK: OnceLock<Link> = OnceLock::new();

/// Install the link of this process. The role calls it once, before any script
/// code runs.
pub fn install(link: Link) {
    // A second link would mean a second evaluation in one worker, which the
    // role never starts.
    let _ = LINK.set(link);
}

/// Whether the front has gone away, so the evaluation must stop.
pub fn stopped() -> bool {
    LINK.get()
        .is_some_and(|link| link.stop.load(Ordering::Relaxed))
}

/// Send `request` and wait for the answer. When the front has gone away,
/// nobody waits for a result, and the worker exits.
pub fn ask(request: &Value) -> Result<Value, String> {
    let Some(link) = LINK.get() else {
        return Err("this worker has no Ravel CLI to ask".to_owned());
    };
    if write_frame(&link.channel, request).is_err() {
        quit();
    }
    let answer = link
        .frames
        .lock()
        .map_err(|_| "the channel reader failed".to_owned())?
        .recv();
    match answer {
        Ok(Some(answer)) => Ok(answer),
        Ok(None) | Err(_) => quit(),
    }
}

/// End the evaluation with `failure`: send it as the result, then exit. Without
/// a link there is no front to tell, and the failure becomes a panic.
pub fn end(failure: ScriptFailure) -> ! {
    match LINK.get() {
        Some(link) => {
            let _ = write_frame(&link.channel, &Reply::Failure(failure).to_frame());
            quit();
        }
        None => std::panic::panic_any(failure),
    }
}

/// Exit without running another line of the script. The output that `print`
/// wrote is flushed first, because the front reads it after the reply.
pub fn quit() -> ! {
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(0)
}
