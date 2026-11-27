//! The Rhai side of the shared front: the [`Language`] of the Rhai worker, and
//! the calls of `config_worker::front` with it. Every report keeps the words of
//! Ravel 2.0.0.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::config_worker::front::{self as shared, Language};
pub use crate::config_worker::front::{Admitted, Evaluated, Session};
use crate::limits::Limits;
use crate::refusal::{Failure, Refusal};
use crate::worker::Launch;

use super::{ARG0, RHAI_VERSION};

/// The Rhai worker, as the shared front launches and checks it.
pub const LANGUAGE: Language = Language {
    worker: "the Rhai worker",
    arg0: ARG0,
    rebuild: "reinstall ravel, and start the session again; the Rhai worker is the ravel \
              binary itself, so it differs only when that file was replaced while ravel ran",
    runtime: &[("rhaiVersion", "rhai", RHAI_VERSION)],
    string: "a Rhai string",
    module_extension: "rhai",
    adapters: false,
};

/// The program of the Rhai role: Ravel's own binary.
pub fn executable() -> Result<PathBuf, Refusal> {
    shared::executable(&LANGUAGE)
}

/// How to launch the Rhai role from `program`, with the whole environment it gets.
pub fn launch(program: &Path, environment: Vec<(OsString, OsString)>) -> Launch<'_> {
    shared::launch(&LANGUAGE, program, environment)
}

/// Start the Rhai role, have it evaluate `entry` for `request`, and tear it
/// down, as `config_worker::front::evaluate` states.
pub fn evaluate(
    entry: &Admitted<'_>,
    request: &Value,
    select_context: Option<&Value>,
    launch: Launch<'_>,
    limits: &Limits,
    session: Session<'_>,
) -> Result<Evaluated, Failure> {
    shared::evaluate(
        &LANGUAGE,
        entry,
        request,
        select_context,
        launch,
        limits,
        session,
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use serde_json::json;

    use super::*;
    use crate::config_worker::harness::RunSetup;
    use crate::config_worker::serve::Judge;
    use crate::config_worker::{BUILD_ID, PROTOCOL, Reply};
    use crate::context::{Delivered, Measured};
    use crate::environment::Grants;
    use crate::refusal::{EXIT_WORKER, Stage};
    use crate::settings::{Directory, Settings};

    fn limits() -> Limits {
        Limits::read(None, None, &Settings::default()).unwrap()
    }

    /// A script that runs this test binary as the role. The fixture is the
    /// `role_fixture` test of `role`, which calls the same `serve` as the real
    /// binary. The environment is the supervision's own, empty but for `PATH`.
    fn role(dir: &Path) -> PathBuf {
        let script = dir.join("role.sh");
        fs::write(
            &script,
            format!(
                "#!/bin/sh\nexec '{}' --exact languages::rhai_worker::role::tests::role_fixture --ignored --nocapture\n",
                std::env::current_exe().unwrap().display()
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    fn request() -> Value {
        json!({
            "kind": "impl", "originalPrompt": "go", "prompt": "go", "cwd": "/work",
            "params": { "k": "v" }, "skills": null,
        })
    }

    fn unreadable(what: &str) -> Refusal {
        Refusal::new(
            "config_unreadable",
            Stage::Authority,
            3,
            format!("the entry {what}"),
            "read it",
        )
    }

    /// A judge for a test that never loads a context.
    fn no_loader(_: Value, _: Vec<Measured>) -> Result<Delivered, Refusal> {
        panic!("this test has no load_context");
    }

    static NO_GRANTS: std::sync::LazyLock<Grants> = std::sync::LazyLock::new(Grants::default);
    static NO_DIRECTORY: std::sync::LazyLock<Directory> =
        std::sync::LazyLock::new(Directory::default);
    static NO_SETUP: std::sync::LazyLock<RunSetup> = std::sync::LazyLock::new(RunSetup::default);

    fn session<'a>(cwd: &'a Path, judge: &'a mut Judge<'a>) -> Session<'a> {
        Session {
            cwd,
            grants: &NO_GRANTS,
            directory: &NO_DIRECTORY,
            caller: None,
            setup: &NO_SETUP,
            judge,
            reply_judge: &|_| Ok(()),
        }
    }

    fn run(source: &str, request: &Value) -> Result<Evaluated, Failure> {
        let dir = tempfile::tempdir().unwrap();
        let program = role(dir.path());
        let path = dir.path().join("policy.rhai");
        fs::write(&path, source).unwrap();
        let name = fs::canonicalize(&path).unwrap();
        let unreadable = |what: &str| unreadable(what);
        let entry = Admitted {
            name: name.to_str().unwrap(),
            unreadable: &unreadable,
        };
        let mut judge = no_loader;
        evaluate(
            &entry,
            request,
            None,
            launch(&program, Vec::new()),
            &limits(),
            session(dir.path(), &mut judge),
        )
    }

    #[test]
    fn one_conversation_runs_a_route_table_through_supervise() {
        let evaluated = run(
            r#"export const SCHEMA_VERSION = 4;
export const VERSION = "1";
const TABLE = #{ impl: ["--print", "--fast"] };
print("from the configuration script");
fn select(request, context) {
    debug("selecting");
    #{ status: "selected", program: "claude", args: global::TABLE[request.kind],
       reason: request.params.k }
}"#,
            &request(),
        )
        .unwrap();
        assert_eq!(
            evaluated.reply,
            Reply::Selection {
                version: "1".to_owned(),
                result: json!({
                    "status": "selected", "program": "claude",
                    "args": ["--print", "--fast"], "reason": "v",
                }),
            }
        );
        assert_eq!(evaluated.worker.build_id, BUILD_ID);
        assert_eq!(
            evaluated.worker.runtime,
            [("rhaiVersion", "1.27.0".to_owned())]
        );
        let stdout = String::from_utf8_lossy(&evaluated.diagnostics.stdout);
        let stderr = String::from_utf8_lossy(&evaluated.diagnostics.stderr);
        assert!(
            stdout.contains("from the configuration script\n"),
            "{stdout}"
        );
        assert!(
            stderr.contains("selecting") && !stdout.contains("selecting"),
            "{stderr}"
        );
    }

    #[test]
    fn a_real_worker_of_another_build_refuses_as_an_identity_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let program = role(dir.path());
        let entry = Admitted {
            name: "p.rhai",
            unreadable: &unreadable,
        };
        let environment = vec![(
            OsString::from("RAVEL_ROLE_FIXTURE_BUILD"),
            OsString::from("0".repeat(64)),
        )];
        let mut judge = no_loader;
        let failure = evaluate(
            &entry,
            &request(),
            None,
            launch(&program, environment),
            &limits(),
            session(dir.path(), &mut judge),
        )
        .unwrap_err();
        assert_eq!(failure.refusal.code, "worker_identity_mismatch");
        assert_eq!(failure.refusal.exit, EXIT_WORKER);
    }

    #[test]
    fn a_config_failure_is_a_reply_and_the_worker_is_reaped_either_way() {
        let evaluated = run(
            "export const SCHEMA_VERSION = 4;\nexport const VERSION = \"1\";\nfn select(request, context) { throw \"no\"; }",
            &request(),
        )
        .unwrap();
        match evaluated.reply {
            Reply::Failure(failure) => {
                assert_eq!(failure.code, "selection_threw");
                assert_eq!((failure.line, failure.column), (Some(3), Some(31)));
            }
            other => panic!("{other:?}"),
        }
        assert!(
            evaluated.operational.is_empty(),
            "{:?}",
            evaluated.operational
        );
    }

    #[test]
    fn a_worker_that_is_not_this_builds_pair_refuses_as_an_identity_mismatch() {
        let wrong = json!({
            "type": "hello", "protocol": PROTOCOL, "packageVersion": env!("CARGO_PKG_VERSION"),
            "buildId": "0".repeat(64), "rhaiVersion": RHAI_VERSION,
        });
        let refusal = shared::verify_hello(&LANGUAGE, &wrong, Path::new("/x")).unwrap_err();
        assert_eq!(refusal.code, "worker_identity_mismatch");
        assert_eq!(refusal.exit, EXIT_WORKER);
        for other in [json!({ "type": "evaluate" }), json!(3)] {
            assert_eq!(
                shared::verify_hello(&LANGUAGE, &other, Path::new("/x"))
                    .unwrap_err()
                    .code,
                "protocol_error"
            );
        }
    }

    /// What the launched image reports about itself, for the test below.
    #[test]
    #[ignore = "runs as a child of a supervising test"]
    fn image_probe() {
        println!(
            "argv0={} exe={}",
            std::env::args_os().next().unwrap().to_string_lossy(),
            std::fs::canonicalize(std::env::current_exe().unwrap())
                .unwrap()
                .display()
        );
    }

    /// `Command::arg0` with the program `executable` names runs this very
    /// image under the role's name. On Linux the program is `/proc/self/exe`
    /// and on macOS the canonical path, so this is the check for both.
    #[test]
    fn the_launch_runs_the_same_image_under_the_role_name() {
        use std::os::unix::process::CommandExt as _;
        use std::process::Command;
        let program = executable().unwrap();
        let output = Command::new(&program)
            .arg0(ARG0)
            .args([
                "--exact",
                "languages::rhai_worker::front::tests::image_probe",
            ])
            .args(["--ignored", "--nocapture"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let ours = fs::canonicalize(std::env::current_exe().unwrap()).unwrap();
        assert!(
            stdout.contains(&format!("argv0={ARG0} exe={}", ours.display())),
            "{stdout}"
        );
    }

    #[test]
    fn a_program_that_is_not_there_refuses_as_worker_missing() {
        let entry = Admitted {
            name: "p.rhai",
            unreadable: &unreadable,
        };
        let program = Path::new("/nonexistent/ravel");
        let mut judge = no_loader;
        let failure = evaluate(
            &entry,
            &request(),
            None,
            launch(program, Vec::new()),
            &limits(),
            session(Path::new("/"), &mut judge),
        )
        .unwrap_err();
        assert_eq!(failure.refusal.code, "worker_missing");
    }
}
