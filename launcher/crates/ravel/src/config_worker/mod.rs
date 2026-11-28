//! The configuration worker that every configuration language shares
//! (`docs/specs/configuration-evaluation.md`, *The configuration worker* and
//! *The bridge between the script and the CLI*).
//!
//! A language module owns its engine, its converter, its module loader and its
//! engine limits. It reaches the host capabilities only through the protocol
//! that this module serves. The front side (`front`) launches a worker role
//! through `worker::supervise`, and `serve` answers its host calls. The host
//! capabilities, the budgets, the harness runs and the heap bound know no
//! language.
//!
//! The wire protocol is length-prefixed JSON frames (`frame.rs`):
//!
//! | Frame | From | Fields |
//! |---|---|---|
//! | `hello` | worker | `protocol`, `packageVersion`, `buildId`, and the runtime fields that the language's `Language` names, such as `language`, `luaVersion` and `mluaVersion` |
//! | `evaluate` | front | `protocol`, `entry`, `source`, `request`, `bounds`, and `selectContext` when the front has a context to hand the selection step. Static inspection adds `mode` `inspect`, which only the Lua worker reads: it runs the load phase only |
//! | `host` | worker | `call` (`read_text`, `read_json`, `import`, `env`, `harnesses`, `remaining`, or `run_harness`), `phase`, and where the call was made: `file`, `line`, `column`. A read or an import adds `path`, a read also `maxBytes`, an import `from`, and `env` adds `name`. A harness run adds `harness`, `args`, and when the script gave them `stdin` and `timeoutMs`. The two discovery calls add nothing. |
//! | `reply` | front | The answer to one `host` frame: `status` `ok` with the value, or `error` with `code`, `message` and `name`. |
//! | `context` | worker | `value`: what `load_context` returned, or `oversize`: its encoded size when that passes the context budget |
//! | `delivered` | front | `context`: the context the selection step receives, with its measured sources |
//! | `selection` | worker | `version`: the configuration script's version. `result`: the JSON form of the selection, or under `mode` `inspect` the inspection document, whose `status` is `inspected` |
//! | `failure` | worker | `failure`: a [`ScriptFailure`] |
//!
//! A host function is a blocking call in the worker. The worker sends one `host`
//! or `context` frame and waits for the one answer, so no frame of the worker
//! is in flight while the front works. The result follows the reply to the
//! last call.

pub mod data;
pub mod depth;
pub mod discovery;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod front;
pub mod harness;
pub mod heap;
pub mod host;
pub mod reader;
pub mod serve;

use serde_json::{Value, json};

use crate::limits::Limits;

/// The heap bound of every worker: 1 GiB of live bytes. Its bound name in a
/// `memory_limit` failure is [`HEAP_BOUND`].
pub const HEAP_BYTES: u64 = 1024 * 1024 * 1024;

/// The name a report gives the heap bound, and its wire form.
pub const HEAP_BOUND: &str = "heap";

/// The version of the internal worker protocol.
pub const PROTOCOL: u64 = 1;

/// The digest of the crate sources this binary was built from (see build.rs).
pub const BUILD_ID: &str = env!("RAVEL_BUILD_ID");

/// The exit status of a role that refuses to start: input on the command line,
/// no socket at the channel descriptor, or a handshake that fails.
pub const EXIT_ROLE_REFUSED: u8 = 2;

/// The most modules a configuration script may import, besides the entry.
pub const MAX_MODULES: usize = 64;

/// The part of the evaluation a host call was made in, which is also the stage
/// of a refusal about the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The top level of the entry and of the modules it imports.
    Load,
    /// `load_context`.
    Context,
    /// `select`.
    Selection,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Load => "load",
            Phase::Context => "context",
            Phase::Selection => "selection",
        }
    }

    pub fn from_name(name: &str) -> Option<Phase> {
        [Phase::Load, Phase::Context, Phase::Selection]
            .into_iter()
            .find(|phase| phase.name() == name)
    }
}

/// The entry or a module, as Ravel measured it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// The canonical path.
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

impl Module {
    pub fn to_json(&self) -> Value {
        json!({ "name": self.name, "bytes": self.bytes, "sha256": self.sha256 })
    }
}

/// A measured read and the part of the evaluation that made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub phase: Phase,
    pub measured: crate::context::Measured,
}

impl Read {
    pub fn to_json(&self) -> Value {
        json!({
            "via": self.measured.via,
            "phase": self.phase.name(),
            "name": self.measured.name,
            "bytes": self.measured.bytes,
            "sha256": self.measured.sha256,
        })
    }
}

/// The effective bounds the configuration script reads in `request.limits`. The worker keeps
/// its own copy, so nothing the configuration script does can raise one. The harness-run
/// budget is the owner's setting, or the default of the spec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub selection_ms: u64,
    pub context_bytes: u64,
    pub source_bytes: u64,
    pub sources: u64,
    pub message_bytes: u64,
    pub diagnostics_bytes: u64,
    pub harness_runs: u64,
}

/// The names of the bounds as the configuration script and the wire know them, in the order
/// of [`Bounds::values`].
const BOUND_NAMES: [&str; 7] = [
    "selectionMs",
    "contextBytes",
    "sourceBytes",
    "sources",
    "messageBytes",
    "diagnosticsBytes",
    "harnessRuns",
];

impl Bounds {
    pub fn from_limits(limits: &Limits) -> Self {
        Bounds {
            selection_ms: limits.selection.value,
            context_bytes: limits.context.value,
            source_bytes: limits.source.value,
            sources: limits.sources.value,
            message_bytes: limits.message.value,
            diagnostics_bytes: limits.diagnostics.value,
            harness_runs: limits.budgets.harness_runs,
        }
    }

    fn values(self) -> [u64; 7] {
        [
            self.selection_ms,
            self.context_bytes,
            self.source_bytes,
            self.sources,
            self.message_bytes,
            self.diagnostics_bytes,
            self.harness_runs,
        ]
    }

    /// The `limits` map of the request, keyed by the JSON names of the 1.x
    /// contract.
    pub fn to_json(self) -> Value {
        let mut map = serde_json::Map::new();
        for (name, value) in BOUND_NAMES.into_iter().zip(self.values()) {
            map.insert(name.to_owned(), json!(value));
        }
        Value::Object(map)
    }

    pub fn from_json(value: &Value) -> Result<Self, String> {
        let object = value.as_object().ok_or("the bounds are not an object")?;
        if object.len() != BOUND_NAMES.len() {
            return Err(format!("the bounds must hold exactly {BOUND_NAMES:?}"));
        }
        let mut read = [0u64; 7];
        for (slot, name) in read.iter_mut().zip(BOUND_NAMES) {
            *slot = object
                .get(name)
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("the bound {name} is not a nonnegative integer"))?;
        }
        let [
            selection_ms,
            context_bytes,
            source_bytes,
            sources,
            message_bytes,
            diagnostics_bytes,
            harness_runs,
        ] = read;
        Ok(Bounds {
            selection_ms,
            context_bytes,
            source_bytes,
            sources,
            message_bytes,
            diagnostics_bytes,
            harness_runs,
        })
    }
}

/// Why the worker could not produce a selection: a stable code, with where it
/// happened. The seam leaf joins it to the refusal the spec names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptFailure {
    /// A code of the spec's table: `config_parse_failed`, `config_import_failed`,
    /// `config_invalid`, `unsupported_version`, `selection_threw`,
    /// `selection_malformed`, `context_loader_failed`, `context_invalid`,
    /// `context_too_large`, `host_request_invalid`, `source_too_large`,
    /// `too_many_sources`, `message_too_large`, `script_limit`, `memory_limit`,
    /// or `worker_failed`. The front raises some codes itself, when it ends the
    /// evaluation: the codes about a read, an import, the size of a context and
    /// a harness run (`harness_budget_exhausted`, `harness_cleanup_failed`).
    pub code: String,
    /// The stage of that code.
    pub stage: String,
    pub message: String,
    /// The entry or module the line and column are in.
    pub file: Option<String>,
    pub line: Option<u64>,
    pub column: Option<u64>,
    /// Where in a converted value the problem is, such as `result.args[2]`.
    pub path: Option<String>,
    /// The size a bound was exceeded at.
    pub actual: Option<u64>,
    /// For `script_limit` and `memory_limit`: the [`Limit::name`] that was hit.
    pub bound: Option<String>,
    /// For `source_too_large` and `too_many_sources`: the file that was read.
    pub source: Option<String>,
    /// For `source_too_large`: the `max_bytes` the read passed, if it passed one.
    pub max_bytes: Option<u64>,
    /// A remedy that depends on what happened, which only the worker knows,
    /// such as the outcome of a Lua decision (`decision_failed`) or the part of
    /// a route that an adapter cannot write (`route_unsupported`).
    pub remedy: Option<String>,
}

impl ScriptFailure {
    pub fn new(code: &str, stage: &str, message: impl Into<String>) -> Self {
        ScriptFailure {
            code: code.to_owned(),
            stage: stage.to_owned(),
            message: message.into(),
            file: None,
            line: None,
            column: None,
            path: None,
            actual: None,
            bound: None,
            source: None,
            max_bytes: None,
            remedy: None,
        }
    }

    /// Name the bound that was hit, such as `operations` or `heap`.
    pub fn bound(mut self, name: &str) -> Self {
        self.bound = Some(name.to_owned());
        self
    }

    /// Name the position of the failure. A language whose failures carry no
    /// position never calls it, so a build of Lua alone leaves it unused.
    #[allow(dead_code)]
    pub fn at(mut self, file: &str, line: Option<u64>, column: Option<u64>) -> Self {
        self.file = Some(file.to_owned());
        self.line = line;
        self.column = column;
        self
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn to_json(&self) -> Value {
        let mut map = serde_json::Map::new();
        map.insert("code".into(), json!(self.code));
        map.insert("stage".into(), json!(self.stage));
        map.insert("message".into(), json!(self.message));
        for (name, value) in [
            ("file", &self.file),
            ("path", &self.path),
            ("bound", &self.bound),
            ("source", &self.source),
            ("remedy", &self.remedy),
        ] {
            if let Some(value) = value {
                map.insert(name.into(), json!(value));
            }
        }
        for (name, value) in [
            ("line", self.line),
            ("column", self.column),
            ("actual", self.actual),
            ("maxBytes", self.max_bytes),
        ] {
            if let Some(value) = value {
                map.insert(name.into(), json!(value));
            }
        }
        Value::Object(map)
    }

    pub fn from_json(value: &Value) -> Option<Self> {
        let text = |field: &str| value.get(field).and_then(Value::as_str).map(str::to_owned);
        let number = |field: &str| value.get(field).and_then(Value::as_u64);
        Some(ScriptFailure {
            code: text("code")?,
            stage: text("stage")?,
            message: text("message")?,
            file: text("file"),
            line: number("line"),
            column: number("column"),
            path: text("path"),
            actual: number("actual"),
            bound: text("bound"),
            source: text("source"),
            max_bytes: number("maxBytes"),
            remedy: text("remedy"),
        })
    }
}

/// What the worker reports once it has evaluated the entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// What `select` returned, with the `VERSION` the configuration script declared. The
    /// result is JSON, `null` for `()`. Judging it is the front's.
    Selection {
        version: String,
        result: Value,
    },
    Failure(ScriptFailure),
}

impl Reply {
    pub fn to_frame(&self) -> Value {
        match self {
            Reply::Selection { version, result } => {
                json!({ "type": "selection", "version": version, "result": result })
            }
            Reply::Failure(failure) => json!({ "type": "failure", "failure": failure.to_json() }),
        }
    }

    pub fn from_frame(frame: &Value) -> Option<Self> {
        match frame.get("type").and_then(Value::as_str)? {
            "selection" => Some(Reply::Selection {
                version: frame.get("version")?.as_str()?.to_owned(),
                result: frame.get("result")?.clone(),
            }),
            "failure" => ScriptFailure::from_json(frame.get("failure")?).map(Reply::Failure),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::HARNESS_RUNS_DEFAULT;

    #[test]
    fn bounds_round_trip_through_their_wire_form() {
        let bounds = Bounds {
            selection_ms: 30_000,
            context_bytes: 262_144,
            source_bytes: 65_536,
            sources: 256,
            message_bytes: 1_048_576,
            diagnostics_bytes: 262_144,
            harness_runs: HARNESS_RUNS_DEFAULT,
        };
        assert_eq!(Bounds::from_json(&bounds.to_json()), Ok(bounds));
        assert!(Bounds::from_json(&json!({})).is_err());
    }

    #[test]
    fn a_reply_round_trips_through_its_frame() {
        let selection = Reply::Selection {
            version: "1".to_owned(),
            result: json!({ "status": "selected" }),
        };
        assert_eq!(Reply::from_frame(&selection.to_frame()), Some(selection));
        let failure = Reply::Failure(
            ScriptFailure::new("selection_threw", "selection", "boom").at("p.lua", Some(3), None),
        );
        assert_eq!(Reply::from_frame(&failure.to_frame()), Some(failure));
        let mut remedied = ScriptFailure::new("decision_failed", "selection", "no entry");
        remedied.remedy = Some("give the decision a fallback".to_owned());
        let failure = Reply::Failure(remedied);
        assert_eq!(Reply::from_frame(&failure.to_frame()), Some(failure));
        assert_eq!(Reply::from_frame(&json!({ "type": "other" })), None);
    }
}
