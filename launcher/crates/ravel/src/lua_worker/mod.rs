//! The Lua worker: Ravel's own binary in an internal role, the Lua engine behind
//! the private socket of the configuration worker
//! (`docs/specs/lua-configuration.md`, *The Lua worker*).
//!
//! The shared front (`config_worker::front`) launches the role through
//! `worker::supervise`, and `config_worker::serve` answers its host calls. The
//! role (`role`) is chosen by `arg0`. It reads one source from the evaluate
//! frame, and every module through the `import` host call, because it reads no
//! file. Its hello reports `language`, `luaVersion` and `mluaVersion`.
//!
//! The module owns the engine (`engine`), the converter (`convert`), the checks
//! of the configuration table and of routes (`routes`), the `ravel` table
//! (`ravel`), the kind that a model routes (`decide`) and the link to the front
//! (`link`). On GNU/Linux it also owns the `getrandom` that seeds a Lua state
//! at the glibc floor (`seed`).

mod convert;
mod decide;
mod engine;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod front;
mod link;
mod ravel;
pub mod role;
mod routes;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod seed;

/// What static inspection states of a decision: its default question, its
/// shortest deadline and the reserve of the whole deadline.
pub use decide::{DEFAULT_QUESTION, SHORTEST_MS, reserve_ms};

/// The `arg0` that marks the role. `main` compares the whole of `argv[0]` to
/// it, so a path that ends in this name is no role.
pub const ARG0: &str = "ravel-lua-config-worker";

/// The Lua release that `lua-src` 551.1.1 compiles, which `Cargo.toml` pins.
pub const LUA_VERSION: &str = "5.5.1";

/// The `mlua` release the worker is built with, which `Cargo.toml` pins.
pub const MLUA_VERSION: &str = "0.12.3";

/// How a report names the worker.
pub const WORKER: &str = "the Lua worker";

/// The instruction bound, counted for the whole evaluation.
pub const INSTRUCTIONS: u64 = 100_000_000;

/// How often the hook runs, in instructions. A cooperative script stops within
/// this many instructions of the stop flag.
pub const HOOK_EVERY: u32 = 1_000;

/// The name a report gives the instruction bound.
pub const INSTRUCTIONS_BOUND: &str = "instructions";

/// The depth of the base routes of one route table.
pub const BASE_DEPTH: usize = 8;

/// The depth of a chain of functions for one route value.
pub const FUNCTION_DEPTH: usize = 16;

/// The bound of a Lua engine limit, as the front reports it: its name, unit and
/// value. The heap bound is the shared one.
pub fn bound(name: &str) -> Option<(&'static str, &'static str, u64)> {
    match name {
        INSTRUCTIONS_BOUND => Some((INSTRUCTIONS_BOUND, "instructions", INSTRUCTIONS)),
        crate::config_worker::HEAP_BOUND => Some((
            crate::config_worker::HEAP_BOUND,
            "bytes",
            crate::config_worker::HEAP_BYTES,
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pinned_lua_release_is_the_one_the_worker_reports() {
        let manifest = include_str!("../../Cargo.toml");
        assert!(manifest.contains(&format!(
            "mlua = {{ version = \"={MLUA_VERSION}\", features = [\"lua55\", \"vendored\"] }}"
        )));
        assert!(manifest.contains("lua-src = \"=551.1.1\""));
        assert!(LUA_VERSION.starts_with("5.5."));
    }
}
