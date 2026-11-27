//! Public configuration diagnostics through the real CLI in a private home,
//! with a Lua configuration script.

mod support;

use serde_json::json;
use support::lua::{UNPARSED, command, config, routed};
use support::{Sandbox, text};

const OWNER_TEXT: &str = "policy_owner policy.select policyCode";

#[test]
fn configuration_refusals_use_schema_two_and_preserve_owner_values() {
    for loader in [false, true] {
        let sandbox = Sandbox::new();
        let recorded = sandbox.recording("recording-agent");
        let refusal = format!(
            "ravel.refuse {{ code = {OWNER_TEXT:?}, message = {OWNER_TEXT:?}, remedy = {OWNER_TEXT:?} }}"
        );
        sandbox.personal_lua(&if loader {
            config(
                "",
                &format!(
                    "  load_context = function(request) return {refusal} end,\n  \
                     otherwise = function() error(\"never select\") end,\n"
                ),
            )
        } else {
            routed(&format!("function(request, context) return {refusal} end"))
        });
        let document = sandbox.start(&["--kind", OWNER_TEXT, "--json"]).refusal(3);
        assert_eq!(document["schemaVersion"], 2, "{document}");
        let error = &document["error"];
        assert_eq!(error["code"], "config_refused");
        assert_eq!(error["configCode"], OWNER_TEXT);
        assert!(error.get("policyCode").is_none());
        assert_eq!(error["remedy"], OWNER_TEXT);
        assert_eq!(error["input"], format!("--kind {OWNER_TEXT}"));
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .starts_with("the configuration script "),
            "{error}"
        );
        assert!(error["message"].as_str().unwrap().ends_with(OWNER_TEXT));
        if loader {
            // A Lua report names the field of the configuration table.
            assert_eq!(error["location"], "load_context", "{error}");
            assert_eq!(error["stage"], "context", "{error}");
        }
        assert!(recorded.argv().is_none());
        // The record of the fake stays in `TMPDIR`, and no file of Ravel does.
        let left: Vec<_> = std::fs::read_dir(&sandbox.tmp)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().starts_with("ravel-"))
            .collect();
        assert!(left.is_empty(), "{left:?}");

        let plain = sandbox.start(&["--kind", OWNER_TEXT]);
        assert_eq!(plain.code, Some(3));
        assert!(plain.stderr.contains("ravel: refused (config_refused,"));
        assert!(
            plain
                .stderr
                .contains(&format!("  config code: {OWNER_TEXT}\n"))
        );
    }
}

/// The Lua contract has no write to standard error, so this case checks the
/// prefix of the configuration's standard output only.
#[test]
fn notices_and_stream_prefixes_use_configuration_names_without_rewriting_output() {
    let sandbox = Sandbox::new();
    let recorded = sandbox.recording("recording-agent");
    let path = sandbox.personal_lua(&routed(&format!(
        "function(request, context) print({OWNER_TEXT:?}) return {} end",
        command("recording-agent", "{ ravel.prompt }")
    )));
    let report = sandbox.start(&["--kind", "check", "--json"]).report();
    assert_eq!(recorded.argv().unwrap(), ["p"]);
    assert_eq!(
        report["config"]["path"],
        text(&path.canonicalize().unwrap())
    );
    assert_eq!(report["configEnvironment"], json!([]));
    assert!(report["config"]["modules"].is_array());
    assert!(report.get("policy").is_none());
    assert!(report.get("policyEnvironment").is_none());
    assert_eq!(report["diagnostics"]["stdout"], format!("{OWNER_TEXT}\n"));
    let plain = sandbox.start(&["--kind", "check"]);
    assert_eq!(plain.code, Some(0), "{}", plain.stderr);
    assert_eq!(plain.stdout, "done");
    assert!(
        plain
            .stderr
            .contains(&format!("config stdout: {OWNER_TEXT}\n"))
    );
}

#[test]
fn entry_and_engine_refusals_use_configuration_codes() {
    for (source, expected) in [
        (None, "config_missing"),
        (Some(UNPARSED), "config_parse_failed"),
        (
            Some("return { contract = 1, version = \"v\" }"),
            "config_invalid",
        ),
        (
            Some("local missing = require \"missing\"\nreturn missing"),
            "config_import_failed",
        ),
    ] {
        let sandbox = Sandbox::new();
        if let Some(source) = source {
            sandbox.personal_lua(source);
        }
        let document = sandbox.start(&["--kind", "check", "--json"]).refusal(3);
        assert_eq!(document["schemaVersion"], 2);
        assert_eq!(document["error"]["code"], expected, "{document}");
    }
}
