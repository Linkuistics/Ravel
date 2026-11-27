//! The Lua side of the shared front: the [`Language`] of the Lua worker.

use crate::config_worker::front::Language;

use super::{ARG0, LUA_VERSION, MLUA_VERSION, WORKER};

/// The Lua worker, as the shared front launches and checks it.
pub const LANGUAGE: Language = Language {
    worker: WORKER,
    arg0: ARG0,
    rebuild: "reinstall ravel, and start the session again; the Lua worker is the ravel \
              binary itself, so it differs only when that file was replaced while ravel ran",
    runtime: &[
        ("language", "language", "lua"),
        ("luaVersion", "lua", LUA_VERSION),
        ("mluaVersion", "mlua", MLUA_VERSION),
    ],
    string: "a Lua string at the boundary",
    module_extension: "lua",
    adapters: true,
};
