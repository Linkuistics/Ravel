//! The sandbox helper for Lua configuration scripts at the real CLI seam.
//!
//! It adds to [`Sandbox`] the personal `config.lua`, the owner settings with
//! harness entries, and fake programs that record each argument and their
//! standard input, so a test can read the command line that an adapter built.
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use serde_json::Value;

use super::{FRONT, Sandbox, write};

/// The settings of a sandbox: the three supported harnesses, each a recording
/// fake on the private `PATH`.
pub const SETTINGS: &str = r#"{ "harnesses": {
  "claude": { "program": "claude", "adapter": "claude-code" },
  "codex": { "program": "codex", "adapter": "codex" },
  "gemini": { "program": "gemini", "adapter": "gemini-cli" },
  "plain": { "program": "plain-agent" }
} }"#;

/// What a recording fake saw.
pub struct Recorded {
    dir: PathBuf,
}

impl Recorded {
    /// Each argument exactly, or `None` when the program never started.
    pub fn argv(&self) -> Option<Vec<String>> {
        if !self.dir.join("started").exists() {
            return None;
        }
        let mut args = Vec::new();
        while let Ok(arg) = fs::read_to_string(self.dir.join(args.len().to_string())) {
            args.push(arg);
        }
        Some(args)
    }

    /// What the program read on standard input.
    pub fn stdin(&self) -> String {
        fs::read_to_string(self.dir.join("stdin")).unwrap_or_default()
    }
}

impl Sandbox {
    pub fn personal_lua_path(&self) -> PathBuf {
        self.home.join(".config/ravel/config.lua")
    }

    pub fn personal_lua(&self, source: &str) -> PathBuf {
        let path = self.personal_lua_path();
        write(&path, source);
        path
    }

    /// Write the owner settings.
    pub fn settings(&self, text: &str) {
        write(&self.home.join(".config/ravel/settings.json"), text);
    }

    /// A program named `name` on the private `PATH`. It records each argument
    /// to a numbered file, so that empty and multiline arguments survive, and
    /// its standard input. Then it reports the result `done`.
    pub fn recording(&self, name: &str) -> Recorded {
        let dir = self.tmp.join(format!("{name}.record"));
        fs::create_dir_all(&dir).unwrap();
        let script = self.bin.join(name);
        write(
            &script,
            &format!(
                "#!/bin/sh\n: > {dir:?}/started\ni=0\nfor arg in \"$@\"; do\n  printf '%s' \"$arg\" > \
                 {dir:?}/$i\n  i=$((i + 1))\ndone\ncat > {dir:?}/stdin\nexec {FRONT:?} end-session done\n"
            ),
        );
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        Recorded { dir }
    }

    /// A harness `name` for a harness run, on the private `PATH`. It records
    /// each argument and its standard input as [`Sandbox::recording`] does, then
    /// runs the shell `body`, such as one that prints a scripted answer or one
    /// that never exits.
    pub fn deciding(&self, name: &str, body: &str) -> Recorded {
        let dir = self.tmp.join(format!("{name}.record"));
        fs::create_dir_all(&dir).unwrap();
        let script = self.bin.join(name);
        write(
            &script,
            &format!(
                "#!/bin/sh\n: > {dir:?}/started\ni=0\nfor arg in \"$@\"; do\n  printf '%s' \"$arg\" > \
                 {dir:?}/$i\n  i=$((i + 1))\ndone\ncat > {dir:?}/stdin\n{body}\n"
            ),
        );
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        Recorded { dir }
    }
}

/// The pid of the Lua worker of `front`, once it runs.
pub fn worker_of(front: u32) -> i32 {
    super::worker_named(front, "ravel-lua-config-worker")
}

/// A configuration table with the given `kinds` body and extra fields.
pub fn config(kinds: &str, extra: &str) -> String {
    format!(
        "local claude = {{ harness = \"claude\", provider = \"anthropic\", model = \"m\" }}\n\
         return {{\n  contract = 1,\n  version = \"lua-seam-1\",\n  kinds = {{\n{kinds}\n  }},\n{extra}}}\n"
    )
}

/// The refusal error of a run that failed with exit 3.
pub fn refused(run: &super::Run, code: &str) -> Value {
    let document = run.refusal(3);
    assert_eq!(document["error"]["code"], code, "{document}");
    document["error"].clone()
}

/// A configuration script that cannot parse. A refusal before the worker
/// therefore proves that no worker evaluated the entry.
pub const UNPARSED: &str = "return {\n";

/// A command route to `program` with `args`, a Lua array expression. The
/// labels are fixed, and the reason is `fixture`.
pub fn command(program: &str, args: &str) -> String {
    format!(
        "{{ program = {program:?}, args = {args}, provider = \"fixture\", model = \"fixture\", \
         effort = \"high\", reason = \"fixture\" }}"
    )
}

/// A configuration that routes every kind to the route value `route`, through
/// `otherwise`.
pub fn routed(route: &str) -> String {
    config("", &format!("  otherwise = {route},\n"))
}
