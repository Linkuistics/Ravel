//! The support module of the Rhai tests. A Rhai test declares it in place of
//! the shared support module:
//!
//! ```ignore
//! #[path = "support/rhai.rs"]
//! mod support;
//! ```
//!
//! It holds the shared support of `mod.rs` and adds the Rhai helpers as
//! `support::rhai`. So the shared support module names no Rhai, and the
//! removal of the Rhai module deletes this file with the Rhai tests.
#![allow(dead_code)] // each integration binary uses its own subset

#[path = "mod.rs"]
mod shared;
pub use shared::*;

/// The sandbox helper for Rhai configuration scripts at the real CLI seam.
///
/// It adds to [`Sandbox`] the personal `config.rhai`, entries by relative path
/// and a harness that records the argument vector it was started with, so a
/// test can read what a route table selected.
pub mod rhai {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use super::{FRONT, Sandbox, write};

    /// The header every configuration script of these tests starts with: the two constants the
    /// contract needs.
    pub const HEADER: &str =
        "export const SCHEMA_VERSION = 4;\nexport const VERSION = \"rhai-seam-1\";\n";

    /// A `select` that routes to the plain fake harness with the prompt as its
    /// only argument.
    pub const ROUTED: &str = r#"export const SCHEMA_VERSION = 4;
export const VERSION = "rhai-seam-1";
fn select(request, context) {
    #{ status: "selected", program: "fake-agent", args: [request.prompt],
       provider: "fixture", model: "fixture", effort: "high", reason: "fixture route" }
}
"#;

    /// A configuration script that has `body` after the header.
    pub fn rhai_script(body: &str) -> String {
        format!("{HEADER}{body}\n")
    }

    /// A `select` that routes to the recording harness with `args`, a Rhai array
    /// expression, as its arguments.
    pub fn routing(args: &str) -> String {
        rhai_script(&format!(
            r#"fn select(request, context) {{
    #{{ status: "selected", program: "recording-agent", args: {args},
       provider: "fixture", model: "fixture", effort: "high", reason: "recorded" }}
}}"#
        ))
    }

    /// What the recording harness saw.
    pub struct Recorded {
        file: PathBuf,
    }

    impl Recorded {
        /// Each argument, one per line, or `None` when the harness never started.
        pub fn argv(&self) -> Option<Vec<String>> {
            fs::read_to_string(&self.file)
                .ok()
                .map(|text| text.lines().map(str::to_owned).collect())
        }
    }

    impl Sandbox {
        pub fn personal_rhai_path(&self) -> PathBuf {
            self.home.join(".config/ravel/config.rhai")
        }

        pub fn personal_rhai(&self, source: &str) -> PathBuf {
            let path = self.personal_rhai_path();
            write(&path, source);
            path
        }

        /// A harness named `recording-agent` on the private `PATH`. It writes its
        /// arguments, and then reports a result like `fake-agent`.
        pub fn recording_agent(&self) -> Recorded {
            let file = self.tmp.join("recording-agent.argv");
            let script = self.bin.join("recording-agent");
            write(
                &script,
                &format!(
                    "#!/bin/sh\nprintf '%s\\n' \"$@\" > {file:?}\nexec {FRONT:?} end-session done\n"
                ),
            );
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
            Recorded { file }
        }
    }

    /// The `arg0` of the worker role, which `ps` shows as its command.
    const WORKER_ARG0: &str = "ravel-rhai-config-worker";

    /// The pid of the worker that `front` launched, once it runs.
    pub fn worker_of(front: u32) -> i32 {
        super::worker_named(front, WORKER_ARG0)
    }

    /// Whether no process has the id `pid`.
    pub fn gone(pid: i32) -> bool {
        super::gone(pid)
    }
}
