//! The Rhai worker: Ravel's own binary in an internal role, the strict Rhai
//! engine behind the private socket of the configuration worker
//! (`docs/specs/rhai-configuration.md`, *The Rhai worker*).
//!
//! The shared front (`config_worker::front`) launches the role through
//! `worker::supervise`. The role (`role`) is chosen by `arg0`, because it
//! accepts no command-line input. It reads one source from the evaluate frame,
//! because it reads no file. It speaks the protocol of `config_worker`, and its
//! hello reports `rhaiVersion`.
//!
//! The language registry (`languages`) declares this module behind the build
//! feature `rhai`, and names its role and its evaluation (`choose`). The
//! module also owns the judge of the Rhai result (`judge`).

mod bridge;
mod callbacks;
pub mod choose;
pub mod convert;
pub mod engine;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod front;
mod helpers;
mod judge;
mod locate;
mod pointer_calls;
mod resolver;
pub mod role;

pub use crate::config_worker::{
    BUILD_ID, Bounds, EXIT_ROLE_REFUSED, PROTOCOL, Phase, Reply, ScriptFailure,
};

/// The `arg0` that marks the role. The front sets it, and `main` compares the
/// whole of `argv[0]` to it, so a path that ends in this name is no role.
pub const ARG0: &str = "ravel-rhai-config-worker";

/// What a missing default entry must hold, as the remedy of `config_missing`
/// completes "write PATH …".
pub const ENTRY_SHAPE: &str = "defining SCHEMA_VERSION, VERSION and `fn select(request, context)`";

/// The Rhai release the worker is built with, which `Cargo.toml` pins.
pub const RHAI_VERSION: &str = "1.27.0";

/// An engine limit or the worker heap, one row of the table in the spec's
/// *The Rhai worker*. The worker names the row it hit, and the front turns
/// the name back into the bound the refusal reports, so both read this table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Operations,
    CallDepth,
    ExpressionDepth,
    StringSize,
    ArraySize,
    MapSize,
    Variables,
    ScriptFunctions,
    Heap,
}

impl Limit {
    pub const ALL: [Limit; 9] = [
        Limit::Operations,
        Limit::CallDepth,
        Limit::ExpressionDepth,
        Limit::StringSize,
        Limit::ArraySize,
        Limit::MapSize,
        Limit::Variables,
        Limit::ScriptFunctions,
        Limit::Heap,
    ];

    /// The name a report gives the bound, and the wire form.
    pub fn name(self) -> &'static str {
        match self {
            Limit::Operations => "operations",
            Limit::CallDepth => "call depth",
            Limit::ExpressionDepth => "expression depth",
            Limit::StringSize => "string size",
            Limit::ArraySize => "array size",
            Limit::MapSize => "map size",
            Limit::Variables => "variables",
            Limit::ScriptFunctions => "script functions",
            Limit::Heap => crate::config_worker::HEAP_BOUND,
        }
    }

    pub fn from_name(name: &str) -> Option<Limit> {
        Limit::ALL.into_iter().find(|limit| limit.name() == name)
    }

    pub fn unit(self) -> &'static str {
        match self {
            Limit::Operations => "operations",
            Limit::CallDepth | Limit::ExpressionDepth => "levels",
            Limit::StringSize | Limit::Heap => "bytes",
            Limit::ArraySize => "elements",
            Limit::MapSize => "properties",
            Limit::Variables => "variables",
            Limit::ScriptFunctions => "functions",
        }
    }

    /// The fixed value. The expression depth is the top-level one; a function
    /// body allows [`EXPRESSION_DEPTH_IN_FUNCTION`].
    pub fn value(self) -> u64 {
        match self {
            Limit::Operations => 100_000_000,
            Limit::CallDepth => 64,
            Limit::ExpressionDepth => 64,
            Limit::StringSize => 16 * 1024 * 1024,
            Limit::ArraySize | Limit::MapSize => 1_048_576,
            Limit::Variables => 16_384,
            Limit::ScriptFunctions => 4_096,
            Limit::Heap => crate::config_worker::HEAP_BYTES,
        }
    }
}

/// The expression depth that a function body allows.
pub const EXPRESSION_DEPTH_IN_FUNCTION: u64 = 32;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pinned_rhai_release_is_the_one_the_worker_reports() {
        let manifest = include_str!("../../Cargo.toml");
        assert!(
            manifest.contains(&format!("rhai = {{ version = \"={RHAI_VERSION}\"")),
            "Cargo.toml must pin rhai =={RHAI_VERSION} with the compact_str feature"
        );
        assert!(!manifest.contains("unchecked"));
    }

    #[test]
    fn every_limit_round_trips_through_its_name() {
        for limit in Limit::ALL {
            assert_eq!(Limit::from_name(limit.name()), Some(limit));
        }
        assert_eq!(Limit::from_name("nonsense"), None);
    }
}
