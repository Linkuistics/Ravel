//! OpenCode 2.5.1. Only adapted jobs get a private permission layer.
use crate::private_directory::PrivateDirectory;
use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use serde_json::{Value, json};

use super::Route;

pub const CONTENT: &str = "OPENCODE_CONFIG_CONTENT";
pub const MARKER: &str = "RAVEL_OPENCODE_JOB";
pub const REMEDY: &str = "use provider/model and optional effort without #, literal directories and non-conflicting options, or choose another harness";

pub fn inherited() -> bool {
    std::env::var_os(MARKER).as_deref() == Some(OsStr::new("1"))
}

// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/schema/src/model.ts#L20-L44
pub fn arguments(route: &Route<'_>, mode: &[&str]) -> Vec<String> {
    let mut args: Vec<_> = mode.iter().map(|s| s.to_string()).collect();
    let model = match route.effort {
        Some(effort) => format!("{}#{effort}", route.model),
        None => route.model.to_owned(),
    };
    args.extend(["--model".to_owned(), model]);
    args.extend_from_slice(route.delivery);
    args.extend_from_slice(route.args);
    args
}

pub fn validate(fields: &Value) -> Result<(), String> {
    let model = fields["model"].as_str().unwrap_or_default();
    if model.starts_with('-')
        || !model.contains('/')
        || model.contains('#')
        || model.split('/').any(|part| part.trim().is_empty())
    {
        return Err(format!(
            "OpenCode model {model:?} needs provider/model without #"
        ));
    }
    if let Some(effort) = fields["effort"].as_str()
        && effort.contains('#')
    {
        return Err(format!(
            "OpenCode effort {effort:?} must name one variant without #"
        ));
    }
    for arg in fields["args"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let option = arg.split('=').next().unwrap_or_default();
        if matches!(
            option,
            "--model"
                | "-m"
                | "--variant"
                | "--prompt"
                | "-p"
                | "--server"
                | "--worktree"
                | "-w"
                | "--auto"
                | "--format"
                | "--attach"
                | "--no-standalone"
                | "--standalone"
                | "--dir"
                | "--cwd"
                | "--"
        ) {
            return Err(format!(
                "OpenCode args contains conflicting option {option:?}. Remove it or use a command route"
            ));
        }
    }
    // No quoting syntax for either wildcard. Backslashes become separators.
    // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/util/wildcard.ts
    for dir in fields["directories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !dir.starts_with('/')
            || dir.contains(['*', '?', '\\'])
            || dir.split('/').any(|p| matches!(p, "." | ".."))
        {
            return Err(format!(
                "OpenCode directories cannot express {dir:?} literally. Use an absolute path without wildcards, backslashes or dot components"
            ));
        }
    }
    Ok(())
}

fn check_slot() -> Result<(), String> {
    if !inherited() && std::env::var_os(CONTENT).is_some() {
        return Err(format!(
            "OpenCode needs {CONTENT}. Move the owner's settings to the OpenCode configuration file"
        ));
    }
    Ok(())
}

pub fn check_skill_options(args: &[String]) -> Result<(), String> {
    check_slot()?;
    if args
        .iter()
        .any(|arg| arg == "--agent" || arg.starts_with("--agent="))
    {
        return Err("OpenCode skill delivery reserves --agent until the plugin is ready. Set the default agent in the OpenCode configuration instead".into());
    }
    Ok(())
}

/// Check the caller's environment in the host only. Workers have a private environment.
pub fn preflight(fields: &Value) -> Result<Directories, String> {
    validate(fields)?;
    let roots: Vec<_> = fields["directories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    if !roots.is_empty() {
        check_slot()?;
    }
    check_project()?;
    Ok(Directories(roots))
}

// Project plugins are discovered before a job plugin can enforce a trust check.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/source.ts#L126-L150
fn check_project() -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|_| "cannot check OpenCode project trust")?;
    for parent in cwd.ancestors() {
        for name in [
            "opencode.json",
            "opencode.jsonc",
            ".opencode/opencode.json",
            ".opencode/opencode.jsonc",
        ] {
            if !plugin_free(&parent.join(name)).unwrap_or(false) {
                return Err(format!(
                    "OpenCode cannot establish trust for plugins from project {name}. Move plugins to the owner's configuration and use plain JSON for project settings"
                ));
            }
        }
        for name in [".opencode/plugin", ".opencode/plugins"] {
            if parent.join(name).try_exists().unwrap_or(true) {
                return Err(format!(
                    "OpenCode cannot check project trust before loading {name}. Move trusted plugins into the owner's OpenCode configuration"
                ));
            }
        }
    }
    Ok(())
}

// The loader can substitute arbitrary JSON before parsing. Never expand
// project values here. If we cannot rule out code, refuse the adapted route.
fn plugin_free(path: &Path) -> io::Result<bool> {
    let file = match std::fs::File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Ok(false);
    }
    let mut raw = String::new();
    file.take(1_048_577).read_to_string(&mut raw)?;
    if raw.len() > 1_048_576 || raw.contains("{env:") || raw.contains("{file:") {
        return Ok(false);
    }
    Ok(
        crate::strict_json::parse(raw.as_bytes()).is_ok_and(|value| {
            value.is_object()
                && ["plugins", "plugin"].iter().all(|key| {
                    value
                        .get(key)
                        .is_none_or(|v| v.as_array().is_some_and(Vec::is_empty))
                })
        }),
    )
}

#[derive(Debug)]
pub struct SkillContext {
    pub agent: String,
    roots: Vec<String>,
    digest: String,
    executable: String,
    timeouts: std::collections::BTreeMap<&'static str, i64>,
}

impl SkillContext {
    pub fn new(
        roots: Vec<String>,
        nonce: String,
        record: &[u8],
        executable: String,
        timeouts: std::collections::BTreeMap<&'static str, i64>,
    ) -> Result<Self, crate::refusal::Refusal> {
        use sha2::{Digest as _, Sha256};
        if let Some(root) = roots.iter().find(|root| root.contains(['*', '?', '\\'])) {
            return Err(crate::skills::refuse(
                "skill_delivery_unavailable",
                format!("OpenCode cannot request a literal read of {root:?}"),
                "use a skill cache path without wildcards or backslashes, or choose another harness",
            ));
        }
        Ok(Self {
            agent: format!("ravel-plugin-required-{nonce}"),
            roots,
            digest: format!("{:x}", Sha256::digest(record)),
            executable,
            timeouts,
        })
    }
}

#[derive(Debug, Default)]
pub struct Directories(Vec<String>);

impl Directories {
    pub fn roots(&self) -> &[String] {
        &self.0
    }

    pub fn describe(&self, path: &str, skills: Option<&SkillContext>) -> Vec<(OsString, OsString)> {
        if self.0.is_empty() && skills.is_none() {
            return vec![];
        }
        let permissions: Vec<_> = self
            .0
            .iter()
            .map(|dir| {
                json!({
                    "action":"external_directory","effect":"allow",
                    "resource":format!("{}/*",dir.trim_end_matches('/'))
                })
            })
            .collect();
        let mut options = json!({"permissions": permissions});
        if let Some(skills) = skills {
            options["skills"] = json!({
                "agent": skills.agent, "roots": skills.roots, "digest": skills.digest,
                "executable": skills.executable, "timeouts": skills.timeouts,
            });
        }
        let content = json!({"plugins":[{"package":path,"options":options}]});
        // Substitution precedes JSON parsing. Keep {env:...} and {file:...} in paths literal.
        // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/variable.ts
        let value = content
            .to_string()
            .replace("{env:", r"\u007benv:")
            .replace("{file:", r"\u007bfile:");
        vec![(CONTENT.into(), value.into()), (MARKER.into(), "1".into())]
    }

    pub fn install(
        &self,
        env: &mut Vec<(OsString, OsString)>,
        skills: Option<&SkillContext>,
    ) -> io::Result<Option<PrivateDirectory>> {
        if self.0.is_empty() && skills.is_none() {
            return Ok(None);
        }
        let parent = std::env::temp_dir().canonicalize()?;
        let protected = std::env::var_os("HOME").is_some_and(|home| {
            [".config/ravel", crate::skills::CACHE_ROOT]
                .iter()
                .any(|relative| {
                    let path = Path::new(&home).join(relative);
                    parent.starts_with(&path)
                        || path
                            .canonicalize()
                            .is_ok_and(|real| parent.starts_with(real))
                })
        });
        if protected || parent.starts_with(std::env::current_dir()?) {
            return Err(io::Error::other(
                "choose a temporary directory outside the project, Ravel configuration and skill cache",
            ));
        }
        let dir = tempfile::Builder::new()
            .prefix("ravel-opencode-")
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir_in(parent)?;
        let mut dir = PrivateDirectory::new(dir, "opencode");
        dir.record_identity()?;
        let path = dir.path();
        let name = path
            .to_str()
            .ok_or_else(|| io::Error::other("OpenCode requires a UTF-8 package path"))?;
        std::fs::write(
            path.join("package.json"),
            r#"{"name":"ravel-directories","type":"module","exports":"./server.mjs"}"#,
        )?;
        std::fs::write(path.join("server.mjs"), include_str!("directories.mjs"))?;
        std::fs::write(path.join("events.mjs"), include_str!("events.mjs"))?;
        env.extend(self.describe(name, skills));
        Ok(Some(dir))
    }
}

pub fn cleanup(package: Option<PrivateDirectory>, settled: bool) -> io::Result<()> {
    let Some(mut dir) = package else {
        return Ok(());
    };
    if !settled {
        dir.preserve();
        return Err(io::Error::other(format!(
            "OpenCode group may still use {}. Check surviving processes before removing it",
            dir.path().display()
        )));
    }
    dir.cleanup()
}

/// Only the primary session is rendered. Each step belongs to one assistant
/// message. A tool step can precede the answer, but its output cannot choose.
/// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/run/noninteractive.ts#L360-L510
/// None means a broken run. An ambiguous answer goes to the menu checker as empty text.
pub fn answer(bytes: &[u8]) -> Option<String> {
    let stream = std::str::from_utf8(bytes).ok()?;
    let mut session = None;
    let mut message = None;
    let mut seen = std::collections::HashSet::new();
    let mut text = String::new();
    let mut tool = false;
    let mut completed = 0;
    let mut ambiguous = false;
    for line in stream.strip_suffix('\n')?.split('\n') {
        let event = crate::strict_json::parse(line.as_bytes()).ok()?;
        let id = event["sessionID"].as_str()?;
        if id.is_empty() || session.get_or_insert_with(|| id.to_owned()) != id {
            return None;
        }
        let kind = event["type"].as_str()?;
        if matches!(kind, "retry" | "background_wait") {
            if completed != 0 {
                return None;
            }
            continue;
        }
        let part = &event["part"];
        let key = part["messageID"].as_str()?;
        if part["sessionID"] != id || key.is_empty() {
            return None;
        }
        let ty = part["type"].as_str()?;
        if (kind, ty) == ("step_start", "step-start") {
            if message.is_some() || !seen.insert(key.to_owned()) {
                return None;
            }
            message = Some(key.to_owned());
            continue;
        }
        if message.as_deref() != Some(key) {
            return None;
        }
        match (kind, ty) {
            ("text", "text") => text.push_str(part["text"].as_str()?),
            ("reasoning", "reasoning") if part["text"].is_string() => {}
            ("tool_use", "tool") if part["state"]["status"] == "completed" => tool = true,
            ("step_finish", "step-finish") => {
                match part["reason"].as_str()? {
                    "tool-calls" if tool => {
                        ambiguous |= !text.trim().is_empty() || completed != 0;
                        text.clear();
                    }
                    "stop" if !tool && !text.is_empty() => completed += 1,
                    _ => return None,
                }
                message = None;
                tool = false;
            }
            _ => return None,
        }
    }
    if message.is_some() || completed == 0 {
        None
    } else if ambiguous || completed != 1 {
        Some(String::new())
    } else {
        Some(text)
    }
}
