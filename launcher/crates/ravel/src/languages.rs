//! The language registry: the one place outside a language's module that names
//! a configuration language (`docs/specs/configuration-evaluation.md`, *The
//! configuration languages*).
//!
//! Entry discovery, the conflict rule, the choice of a worker role, the
//! handshake and the notice read this table. No other shared code of the Ravel
//! CLI names a language.

/// The engine that evaluates an entry of an evaluated language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Lua,
    Rhai,
}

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
const RETIRED_REMEDY: &str = "write config.lua (or keep a config.rhai) using chapter 4 of the \
     book, \"Write a configuration script\", and name a .lua or a .rhai file with --config PATH \
     if it is elsewhere";

/// Every format, in the order discovery probes the default entries: Lua, the
/// primary language, first.
pub const REGISTRY: &[Format] = &[
    Format {
        name: "lua",
        status: Status::Evaluated(Engine::Lua),
        default_entry: "config.lua",
        extensions: &["lua"],
    },
    Format {
        name: "rhai",
        status: Status::Evaluated(Engine::Rhai),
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
        assert_eq!(evaluated_extensions(), ".lua or a .rhai");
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
