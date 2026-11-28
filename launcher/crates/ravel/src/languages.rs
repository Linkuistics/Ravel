//! The language registry: the one place outside a language's module that names
//! a configuration language (`docs/specs/configuration-evaluation.md`, *The
//! configuration languages*).
//!
//! Entry discovery, the conflict rule, the choice of a worker role, the
//! handshake and the notice read this table. No other shared code of the Ravel
//! CLI names a language.
//!
//! The Rhai module is declared here, behind the build feature `rhai`. A later
//! major removes it by deleting `src/rhai_worker/` and its tests, and by
//! changing its entry below to a retired format whose remedy names
//! `config.lua`.

use std::process::ExitCode;

use crate::authority::ConfigEntry;
use crate::choice::Choice;
use crate::config_worker::harness::RunSetup;
use crate::inputs::Inputs;
use crate::refusal::Failure;
use crate::skills::launch::Delivery;

#[cfg(feature = "rhai")]
#[path = "rhai_worker/mod.rs"]
pub mod rhai_worker;

/// Evaluate an entry in the worker of its language, judge the selection and
/// resolve the selected program.
pub type Choose = fn(Inputs, ConfigEntry, Option<Delivery>, &RunSetup) -> Result<Choice, Failure>;

/// The engine that evaluates an entry of an evaluated language: its worker
/// role and its evaluation. Two engines are equal when their roles are.
#[derive(Clone, Copy)]
pub struct Engine {
    /// The `arg0` that marks the worker role. `main` compares the whole of
    /// `argv[0]` to it, so a path that ends in this name is no role.
    pub arg0: &'static str,
    /// The worker role, which `main` runs for `arg0`. It never parses a command.
    pub role: fn() -> ExitCode,
    pub choose: Choose,
    /// What a missing default entry must hold, as the remedy of
    /// `config_missing` completes "write PATH …".
    pub entry_shape: &'static str,
    /// Whether the language reads the skill form and has the inspection
    /// commands. A language without it keeps the directory delivery of
    /// Ravel 2.0.0 (`docs/specs/skill-discovery.md`, *Status and ownership*).
    pub reads_skill_form: bool,
}

impl PartialEq for Engine {
    fn eq(&self, other: &Self) -> bool {
        self.arg0 == other.arg0
    }
}

impl Eq for Engine {}

impl std::fmt::Debug for Engine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Engine")
            .field("arg0", &self.arg0)
            .finish()
    }
}

/// The Lua engine.
const LUA: Engine = Engine {
    arg0: crate::lua_worker::ARG0,
    role: crate::lua_worker::role::run,
    choose: crate::choice::evaluate_and_resolve_lua,
    entry_shape: "as a Lua chunk that returns the configuration table, with contract, version \
                  and kinds",
    reads_skill_form: true,
};

/// The Rhai engine, from the Rhai module.
#[cfg(feature = "rhai")]
const RHAI: Engine = Engine {
    arg0: rhai_worker::ARG0,
    role: rhai_worker::role::run,
    choose: rhai_worker::choose::evaluate_and_resolve,
    entry_shape: rhai_worker::ENTRY_SHAPE,
    reads_skill_form: false,
};

/// Whether Ravel evaluates a format, or refuses it with a remedy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Evaluated(Engine),
    /// A retired format. The remedy is the remedy of `config_format_retired`.
    Retired {
        remedy: &'static str,
    },
}

/// One configuration format of the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub name: &'static str,
    pub status: Status,
    /// The basename of the default entry in `$HOME/.config/ravel`.
    pub default_entry: &'static str,
    /// The extensions that `--config` accepts for the format.
    pub extensions: &'static [&'static str],
}

/// The remedy of a retired format, which names the primary language.
#[cfg(feature = "rhai")]
const RETIRED_REMEDY: &str = "write config.lua (or keep a config.rhai) using chapter 4 of the \
     book, \"Write a configuration script\", and name a .lua or a .rhai file with --config PATH \
     if it is elsewhere";

/// The remedy of a retired format in a build without the Rhai module.
#[cfg(not(feature = "rhai"))]
const RETIRED_REMEDY: &str = "write config.lua using chapter 4 of the book, \"Write a \
     configuration script\", and name a .lua file with --config PATH if it is elsewhere";

/// Every format, in the order discovery probes the default entries: Lua, the
/// primary language, first.
pub const REGISTRY: &[Format] = &[
    Format {
        name: "lua",
        status: Status::Evaluated(LUA),
        default_entry: "config.lua",
        extensions: &["lua"],
    },
    #[cfg(feature = "rhai")]
    Format {
        name: "rhai",
        status: Status::Evaluated(RHAI),
        default_entry: "config.rhai",
        extensions: &["rhai"],
    },
    Format {
        name: "typescript",
        status: Status::Retired {
            remedy: RETIRED_REMEDY,
        },
        default_entry: "policy.ts",
        extensions: &["ts", "mts", "cts", "js", "mjs", "cjs"],
    },
];

/// The format whose extension `extension` is, if any.
pub fn by_extension(extension: &str) -> Option<&'static Format> {
    REGISTRY
        .iter()
        .find(|format| format.extensions.contains(&extension))
}

/// The evaluated formats, in probe order.
pub fn evaluated() -> impl Iterator<Item = &'static Format> {
    REGISTRY
        .iter()
        .filter(|format| matches!(format.status, Status::Evaluated(_)))
}

/// The retired formats.
pub fn retired() -> impl Iterator<Item = &'static Format> {
    REGISTRY
        .iter()
        .filter(|format| matches!(format.status, Status::Retired { .. }))
}

/// The extensions of the evaluated formats, as a remedy lists them: ".lua or
/// a .rhai".
pub fn evaluated_extensions() -> String {
    let all: Vec<String> = evaluated()
        .flat_map(|format| format.extensions.iter())
        .map(|extension| format!(".{extension}"))
        .collect();
    match all.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or a {last}", rest.join(", a ")),
        None => String::new(),
    }
}

/// The engine whose worker role `arg0` marks, if any.
pub fn role(arg0: &std::ffi::OsStr) -> Option<Engine> {
    evaluated().find_map(|format| match format.status {
        Status::Evaluated(engine) if arg0 == engine.arg0 => Some(engine),
        _ => None,
    })
}

/// The name of the evaluated format whose engine is `engine`.
pub fn name(engine: Engine) -> &'static str {
    evaluated()
        .find(|format| format.status == Status::Evaluated(engine))
        .map_or("unknown", |format| format.name)
}

/// The primary language's default entry, which a refusal names first.
pub fn primary() -> &'static Format {
    evaluated()
        .next()
        .expect("the registry holds an evaluated language")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_is_probed_first_and_each_extension_names_one_format() {
        assert_eq!(primary().default_entry, "config.lua");
        #[cfg(feature = "rhai")]
        assert_eq!(evaluated_extensions(), ".lua or a .rhai");
        #[cfg(not(feature = "rhai"))]
        assert_eq!(evaluated_extensions(), ".lua");
        for format in REGISTRY {
            for extension in format.extensions {
                assert_eq!(by_extension(extension), Some(format));
            }
        }
        assert_eq!(by_extension("txt"), None);
        assert_eq!(
            retired().map(|format| format.name).collect::<Vec<_>>(),
            ["typescript"]
        );
    }
}
