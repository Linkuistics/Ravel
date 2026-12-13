//! OpenCode 2.5.1 at the public command boundary, with no model connection.
mod support;

use serde_json::{Value, json};
use std::fs;
use support::lua::{config, refused};
use support::{FRONT, Sandbox, run, write};

const TASK: &str = "-/say \"☃\"  \n\n";
const OWNER: &str = "OPENCODE_CONFIG_CONTENT";
const MARKER: &str = "RAVEL_OPENCODE_JOB";
const ASK: &str =
    r#"{ harness="judge", provider="label", model="openai/test", args={"--agent","reader"} }"#;

fn sandbox(kinds: &str) -> Sandbox {
    let s = Sandbox::new();
    s.settings(r#"{"harnesses":{"oc":{"program":"oc","adapter":"opencode"},"judge":{"program":"judge","adapter":"opencode"}},"budgets":{"harnessRuns":2},"skills":{"schemaVersion":2,"defaults":false}}"#);
    s.personal_lua(&config(kinds, ""));
    s
}

fn decision(ask: &str) -> String {
    format!(
        r#"triage = ravel.decide {{
        ask={ask},
        choose={{
            quick={{route={{harness="oc",provider="label",model="claude-agent/opus"}},when="small"}},
            deep={{route={{harness="oc",provider="label",model="openai/other"}},when="large"}}
        }}, fallback="deep"
    }},"#
    )
}

fn invoke(s: &Sandbox, verb: &str) -> std::process::Command {
    let mut cmd = s.command();
    cmd.args([verb, "--json", "--kind", "triage"]);
    if verb != "inspect-config" {
        cmd.args(["--prompt", TASK]);
    }
    cmd
}

fn report(s: &Sandbox, verb: &str) -> Value {
    let result = run(&mut invoke(s, verb));
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    if verb == "start-session" {
        result.report()
    } else {
        serde_json::from_str(&result.stdout).unwrap()
    }
}

#[test]
fn mini_switches_family_by_model_only_and_preserves_the_prompt() {
    for model in ["openrouter/qwen/qwen3", "openrouter/deepseek/deepseek-v3"] {
        let s = sandbox(&format!(
            r#"triage={{harness="oc",provider="label",model="{model}",effort="high",args={{"--agent","two words",""}}}},"#
        ));
        let oc = s.recording("oc");
        let inspected = report(&s, "inspect-config");
        assert_eq!(inspected["kinds"][0]["route"]["model"], model);
        let preview = report(&s, "preview-session");
        assert_eq!(preview["prompt"][0]["text"], TASK);
        assert!(preview["delivery"].is_null());
        assert!(oc.argv().is_none());
        let notice = report(&s, "start-session");
        assert_eq!(notice["selection"]["args"], preview["commandLine"]["args"]);
        assert_eq!(notice["selection"]["adapter"], "opencode");
        assert!(!notice.to_string().contains("☃"));
        assert_eq!(
            oc.argv().unwrap(),
            [
                "mini",
                "--standalone",
                "--model",
                &format!("{model}#high"),
                "--agent",
                "two words",
                "",
                &format!("--prompt={TASK}")
            ]
        );
    }
}

fn event(kind: &str, id: &str, mut part: Value) -> String {
    part["sessionID"] = json!("s");
    part["messageID"] = json!(id);
    part["type"] = json!(match kind {
        "tool_use" => "tool".into(),
        _ => kind.replace('_', "-"),
    });
    format!(
        "{}\n",
        json!({"type":kind,"timestamp":1,"sessionID":"s","part":part})
    )
}

fn answer(id: &str) -> String {
    event("step_start", id, json!({}))
        + &event("reasoning", id, json!({"text":"deep"}))
        + &event("text", id, json!({"text":"{\"choice\":\"qui"}))
        + &event("text", id, json!({"text":"ck\",\"reason\":\"test\"}"}))
        + &event("step_finish", id, json!({"reason":"stop"}))
}

#[test]
fn only_completed_primary_text_chooses_a_route_and_account_values_stay_private() {
    let s = sandbox(&decision(ASK));
    let oc = s.recording("oc");
    let judge = s.deciding(
        "judge",
        r#"test "$OPENROUTER_API_KEY" = sentinel || exit 1
test -z "${RAVEL_OPENCODE_JOB+x}${OPENCODE_CONFIG_CONTENT+x}${RAVEL_SKILL_DELIVERY+x}" || exit 2
cat events"#,
    );
    let stream = event("step_start", "t", json!({}))
        + &event(
            "tool_use",
            "t",
            json!({"state":{"status":"completed","output":"deep"}}),
        )
        + &event("step_finish", "t", json!({"reason":"tool-calls"}))
        + &answer("m");
    s.file("events", &stream);
    let warnings = json!([{"code":"credential_override","names":["ANTHROPIC_API_KEY","CODEX_API_KEY","GEMINI_API_KEY","GOOGLE_API_KEY","KIMI_API_KEY","OPENROUTER_API_KEY"]},{"code":"service_selection","names":[]}]);
    for verb in ["inspect-config", "preview-session", "start-session"] {
        let mut cmd = invoke(&s, verb);
        for key in warnings[0]["names"].as_array().unwrap() {
            cmd.env(key.as_str().unwrap(), "sentinel");
        }
        cmd.env("KIMI_API_KEY", "");
        let result = run(&mut cmd);
        assert_eq!(result.code, Some(0), "{}", result.stderr);
        assert!(!result.stdout.contains("sentinel") && !result.stderr.contains("sentinel"));
        let doc = if verb == "start-session" {
            result.report()
        } else {
            serde_json::from_str(&result.stdout).unwrap()
        };
        if verb == "inspect-config" {
            assert_eq!(doc["kinds"][0]["ask"]["accountWarnings"], warnings);
            assert_eq!(doc["kinds"][0]["ask"]["args"], json!(["--agent", "reader"]));
            assert!(judge.argv().is_none());
        } else {
            let (d, route) = if verb == "start-session" {
                (&doc, "selection")
            } else {
                (&doc["evaluation"], "route")
            };
            assert_eq!(d["decision"]["choice"], "quick", "{d}");
            assert_eq!(d["harnessRuns"][0]["accountWarnings"], warnings);
            assert_eq!(d[route]["accountWarnings"], warnings);
            assert_eq!(
                judge.argv().unwrap(),
                [
                    "run",
                    "--standalone",
                    "--format",
                    "json",
                    "--model",
                    "openai/test",
                    "--agent",
                    "reader"
                ]
            );
            assert!(judge.stdin().ends_with(TASK));
        }
    }
    assert_eq!(
        oc.argv().unwrap(),
        [
            "mini",
            "--standalone",
            "--model",
            "claude-agent/opus",
            &format!("--prompt={TASK}")
        ]
    );
    let text = run(s.command().arg("inspect-config"));
    assert!(text.stdout.contains("service_selection"), "{}", text.stdout);
}

#[test]
fn errors_incomplete_steps_extra_answers_and_output_overflow_cannot_choose() {
    let s = sandbox(&decision(ASK));
    s.recording("oc");
    s.deciding("judge", "cat events");
    let valid = answer("m");
    for (body, outcome) in [
        (valid.clone() + &answer("other"), "invalid_answer"),
        (
            event("step_start", "m", json!({}))
                + &event("step_finish", "m", json!({"reason":"stop"})),
            "failed",
        ),
        (
            event("step_start", "t", json!({}))
                + &event(
                    "tool_use",
                    "t",
                    json!({"state":{"status":"error","error":"denied"}}),
                )
                + &event("step_finish", "t", json!({"reason":"tool-calls"}))
                + &valid,
            "failed",
        ),
        (
            valid.replacen("\"sessionID\":\"s\"", "\"sessionID\":\"other\"", 1),
            "failed",
        ),
        (valid.replace("qui", " qui"), "invalid_answer"),
        (
            valid.replace("qui", "qui ").replace("ck", " ck"),
            "invalid_answer",
        ),
        (valid.replace("stop", "length"), "failed"),
        (
            valid.replace("qui", "deep\\\",\\\"choice\\\":\\\"qui"),
            "invalid_answer",
        ),
        (
            valid.clone() + r#"{"type":"background_wait","sessionID":"s","jobs":[1]}"# + "\n",
            "failed",
        ),
        (
            valid.replace("\"type\":\"reasoning\"", "\"type\":\"tool\""),
            "failed",
        ),
        (valid.replace("step_finish", "bogus"), "failed"),
        (
            valid.lines().take(4).collect::<Vec<_>>().join("\n") + "\n",
            "failed",
        ),
        (
            valid.clone() + "{\"type\":\"error\",\"sessionID\":\"s\"}\n",
            "failed",
        ),
        (valid.clone() + "trailing garbage\n", "failed"),
        (valid.clone() + &"x".repeat(1_048_577), "failed"),
    ] {
        s.file("events", &body);
        let d = report(&s, "start-session");
        assert_eq!(d["decision"]["outcome"], outcome, "{d}");
        assert_eq!(d["decision"]["choice"], "deep");
        if body.len() > 1_048_576 {
            assert_eq!(d["harnessRuns"][0]["status"], "output_limit");
        }
    }
}

#[test]
fn settings_and_routes_refuse_unrepresentable_values_before_start() {
    for fields in [
        r#"model="bare""#,
        r#"model="/m""#,
        r#"model="p/""#,
        r#"model="p//m""#,
        r##"model="p/m#high""##,
        r##"model="p/m",effort="x#y""##,
        r#"model="p/m",directories={"/a?b"}"#,
        r#"model="p/m",args={"--model=other/m"}"#,
        r#"model="p/m",args={"--auto"}"#,
        r#"model="p/m",args={"--server=elsewhere"}"#,
        r#"model="p/m",args={"-p"}"#,
    ] {
        let route = format!(r#"{{harness="judge",provider="p",{fields}}}"#);
        for kinds in [format!("triage={route},"), decision(&route)] {
            let s = sandbox(&kinds);
            let judge = s.recording("judge");
            assert_eq!(
                report(&s, "inspect-config")["kinds"][0]["refusal"]["code"],
                "route_unsupported",
                "{fields}"
            );
            for verb in ["preview-session", "start-session"] {
                refused(&run(&mut invoke(&s, verb)), "route_unsupported");
            }
            assert!(judge.argv().is_none());
        }
    }
    let s = sandbox("");
    s.settings(r#"{"harnesses":{"oc":{"program":"oc","adapter":"open-code"}}}"#);
    let result = run(&mut invoke(&s, "inspect-config"));
    assert!(
        result.stderr.contains("settings_invalid") && result.stderr.contains("opencode"),
        "{}",
        result.stderr
    );
}

#[test]
fn a_selection_is_never_silently_downgraded_to_prompt_delivery() {
    let s = sandbox(r#"triage={harness="oc",provider="p",model="p/m",available={"team:guide"}},"#);
    write(
        &s.home.join(".config/ravel/skills/team/guide.md"),
        "An available guide.\n",
    );
    let oc = s.recording("oc");
    assert_eq!(
        report(&s, "inspect-config")["kinds"][0]["refusal"]["code"],
        "skill_delivery_unavailable"
    );
    refused(
        &run(&mut invoke(&s, "start-session")),
        "skill_delivery_unavailable",
    );
    assert!(oc.argv().is_none());
}

#[test]
fn headless_helper_preserves_raw_output_and_refuses_directory_requests() {
    let s = sandbox(
        r#"triage=function()
        local route={harness="judge",provider="p",model="service/a/b",effort="low"}
        local raw=ravel.run_harness{harness="judge",args=ravel.headless_args(route),stdin="raw"}
        assert(raw.stdout=="events\n")
        return {program="fake-agent",args={},provider="p",model="m",effort="e"}
    end,"#,
    );
    let judge = s.deciding("judge", "echo events");
    let d = report(&s, "start-session");
    assert_eq!(
        judge.argv().unwrap(),
        [
            "run",
            "--standalone",
            "--format",
            "json",
            "--model",
            "service/a/b#low"
        ]
    );
    assert!(d["harnessRuns"][0].get("accountWarnings").is_none());
    s.personal_lua(&config(
        r#"triage=function()
        ravel.headless_args{harness="judge",provider="p",model="p/m",directories={"/tmp"}}
    end,"#,
        "",
    ));
    let e = refused(
        &run(&mut invoke(&s, "start-session")),
        "host_request_invalid",
    );
    assert!(e.to_string().contains("ravel.decide"), "{e}");
}

#[test]
fn an_owner_layer_survives_unchanged_or_prevents_a_conflicting_job() {
    let s = sandbox("triage={harness='oc',provider='p',model='p/m'},");
    s.deciding(
        "oc",
        &format!(
            r#"test "$OPENCODE_CONFIG_CONTENT" = private-setting && test -z "${{RAVEL_OPENCODE_JOB+x}}" && exec {FRONT:?} end-session done"#
        ),
    );
    run(invoke(&s, "start-session").env(OWNER, "private-setting")).report();
    let route = r#"{harness="judge",provider="p",model="p/m",directories={"/a"}}"#;
    let judge = s.recording("judge");
    for kinds in [format!("triage={route},"), decision(route)] {
        s.personal_lua(&config(&kinds, ""));
        for verb in ["preview-session", "start-session"] {
            let e = refused(
                &run(invoke(&s, verb).env(OWNER, "private-setting")),
                "route_unsupported",
            );
            assert!(
                e.to_string().contains(OWNER) && !e.to_string().contains("private-setting"),
                "{e}"
            );
        }
    }
    assert!(judge.argv().is_none());
}

#[test]
fn nested_commands_granted_reads_and_decisions_never_inherit_the_parent_layer() {
    let s = sandbox(&format!(
        r#"
    parent={{harness="oc",provider="p",model="p/m",directories={{"/parent"}}}},
    child=function()
        assert(ravel.env("OPENCODE_CONFIG_CONTENT")==nil)
        local raw=ravel.run_harness{{harness="judge",args={{"raw"}}}}
        assert(raw.stdout=="clean")
        return {{program="judge",args={{"command"}},provider="p",model="m",effort="e"}}
    end,
    {}
    "#,
        decision(
            r#"{harness="judge",provider="p",model="p/m",directories={"/child, [x]","/other"}}"#
        )
    ));
    s.file("events", &answer("m"));
    s.deciding(
        "judge",
        &format!(
            r#"
        set -eu
        case "$1" in
          raw|command)
            test -z "${{RAVEL_OPENCODE_JOB+x}}${{OPENCODE_CONFIG_CONTENT+x}}"
            if test "$1" = raw; then printf clean; else exec {FRONT:?} end-session done; fi ;;
          run)
            test "$RAVEL_OPENCODE_JOB" = 1
            printf %s "$OPENCODE_CONFIG_CONTENT" > child-layer
            cat events ;;
        esac"#
        ),
    );
    s.deciding(
        "oc",
        &format!(
            r#"
        set -eu
        if test "$4" = p/m; then
            test "$RAVEL_OPENCODE_JOB" = 1
            printf %s "$OPENCODE_CONFIG_CONTENT" > parent-layer
            {FRONT:?} start-session --kind child --config-env OPENCODE_CONFIG_CONTENT --prompt p > child
            {FRONT:?} start-session --kind triage --prompt p > decision
            test "$RAVEL_OPENCODE_JOB" = 1
        else
            test -z "${{RAVEL_OPENCODE_JOB+x}}${{OPENCODE_CONFIG_CONTENT+x}}"
        fi
        exec {FRONT:?} end-session done"#
        ),
    );
    let result = s.run(&["--kind", "parent", "--prompt", "p"]);
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    for (file, roots) in [
        ("parent-layer", vec!["/parent/*"]),
        ("child-layer", vec!["/child, [x]/*", "/other/*"]),
    ] {
        let layer: Value = serde_json::from_slice(&fs::read(s.cwd.join(file)).unwrap()).unwrap();
        let plugin = &layer["plugins"][0];
        assert_eq!(
            plugin["options"]["permissions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|rule| rule["resource"].as_str().unwrap())
                .collect::<Vec<_>>(),
            roots
        );
        assert!(!std::path::Path::new(plugin["package"].as_str().unwrap()).exists());
    }
    for file in ["child", "decision"] {
        assert_eq!(fs::read_to_string(s.cwd.join(file)).unwrap(), "done");
    }
}

#[test]
fn a_marked_layer_is_hidden_even_from_granted_reads_and_without_a_new_layer() {
    let s = sandbox(
        r#"triage=function()
        assert(ravel.env("OPENCODE_CONFIG_CONTENT")==nil)
        return {harness="oc",provider="p",model="p/m"}
    end,"#,
    );
    s.deciding(
        "oc",
        &format!(
            r#"test -z "${{RAVEL_OPENCODE_JOB+x}}${{OPENCODE_CONFIG_CONTENT+x}}" && exec {FRONT:?} end-session done"#
        ),
    );
    run(invoke(&s, "start-session")
        .args(["--config-env", OWNER])
        .env(MARKER, "1")
        .env(OWNER, "private-setting"))
    .report();
}

#[test]
fn project_plugins_cannot_run_before_trust_is_established() {
    let s = sandbox(&decision(ASK));
    s.file(".opencode/plugins/untrusted.js", "throw Error('loaded')");
    let judge = s.recording("judge");
    for verb in ["preview-session", "start-session"] {
        let e = refused(&run(&mut invoke(&s, verb)), "route_unsupported");
        assert!(e.to_string().contains("trust"));
    }
    assert!(judge.argv().is_none());
}

#[test]
fn directory_defaults_leave_existing_denials_and_plugins_intact_and_clean_up_on_failure() {
    let s = sandbox(&decision(
        r#"{harness="judge",provider="p",model="service/id",directories={"/a, [1]","/blocked","/literal/{env:HOME}"}}"#,
    ));
    let node = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("node"))
        .find(|path| path.is_file())
        .unwrap();
    let owner = s.home.join(".config/opencode/opencode.json");
    let settings = r#"{"plugins":["owner"],"permissions":[{"action":"external_directory","resource":"/blocked/*","effect":"deny"}]}"#;
    write(&owner, settings);
    s.file(
        "opencode.json",
        r#"{"permissions":[{"action":"external_directory","resource":"/a, [1]/private/*","effect":"deny"}]}"#,
    );
    s.file(
        "load.mjs",
        r#"
        import fs from 'node:fs'
        import assert from 'node:assert/strict'
        const read = path => JSON.parse(fs.readFileSync(path))
        const owner=read(process.env.HOME+'/.config/opencode/opencode.json')
        const project=read('opencode.json')
        const raw=process.env.OPENCODE_CONFIG_CONTENT
        assert(!raw.includes('{env:'))
        const {plugins:[entry]}=JSON.parse(raw)
        assert.equal(fs.statSync(entry.package).mode & 0o777,0o700)
        const plugin=(await import(entry.package+'/'+read(entry.package+'/package.json').exports)).default
        const agent={id:'build',permissions:[...owner.permissions,...project.permissions]}
        await plugin.setup({options:entry.options,agent:{transform:fn=>fn({
            list:()=>[agent],update:(id,apply)=>{assert.equal(id,agent.id);apply(agent)}
        })}})
        const access = path => agent.permissions.findLast(r=>r.action==='external_directory' && path.startsWith(r.resource.slice(0,-1)))?.effect
        assert.equal(access('/blocked/file'),'deny')
        assert.equal(access('/a, [1]/private/file'),'deny')
        assert.equal(access('/a, [1]/file'),'allow')
        assert.equal(access('/a, [1]sibling/file'),undefined)
        assert.equal(access('/literal/{env:HOME}/file'),'allow')
        assert.deepEqual(owner.plugins,['owner'])
        fs.writeFileSync('loaded',entry.package)
    "#,
    );
    s.deciding("judge", &format!("{node:?} load.mjs 2>err && exit 7"));
    s.recording("oc");
    let d = report(&s, "start-session");
    assert_eq!(d["decision"]["outcome"], "failed");
    assert_eq!(
        d["harnessRuns"][0]["exitCode"],
        7,
        "{}",
        fs::read_to_string(s.cwd.join("err")).unwrap()
    );
    let dir = fs::read_to_string(s.cwd.join("loaded")).unwrap();
    assert!(!std::path::Path::new(&dir).exists());
    assert_eq!(fs::read_to_string(owner).unwrap(), settings);
}

#[test]
fn a_replaced_package_survives_and_cleanup_failure_wins_over_a_result() {
    let s = sandbox("triage={harness='oc',provider='p',model='p/m',directories={'/one'}},");
    s.deciding(
        "oc",
        &format!(
            r#"set -eu
        for path in "$TMPDIR"/ravel-opencode-*; do
            mv "$path" "$path.moved"
            mkdir "$path"
            echo untouched > "$path/replacement"
            printf %s "$path" > location
        done
        exec {FRONT:?} end-session done"#
        ),
    );
    let result = run(&mut invoke(&s, "start-session"));
    assert!(
        result.stdout.is_empty() && result.stderr.contains("session_cleanup_failed"),
        "{}",
        result.stderr
    );
    let dir = fs::read_to_string(s.cwd.join("location")).unwrap();
    assert_eq!(
        fs::read_to_string(std::path::Path::new(&dir).join("replacement")).unwrap(),
        "untouched\n"
    );
}

#[test]
fn configured_project_code_and_substitutions_are_checked_before_an_adapted_run() {
    for (name, content) in [
        ("opencode.json", r#"{"plugins":["./untrusted"]}"#),
        (".opencode/opencode.jsonc", r#"{"plugins":["./untrusted"]}"#),
        ("opencode.jsonc", r#"{"description":"{env:PROJECT}"}"#),
    ] {
        let s = sandbox(&decision(ASK));
        s.file(name, content);
        let judge = s.recording("judge");
        refused(&run(&mut invoke(&s, "start-session")), "route_unsupported");
        assert!(judge.argv().is_none());
    }
}

#[test]
fn an_unavailable_login_cannot_choose_even_with_a_complete_answer() {
    let s = sandbox(&decision(ASK));
    s.file("events", &answer("m"));
    s.deciding(
        "judge",
        "cat events; echo 'sign-in unavailable' >&2; exit 1",
    );
    s.recording("oc");
    let report = report(&s, "start-session");
    assert_eq!(report["decision"]["outcome"], "failed");
    assert_eq!(report["decision"]["choice"], "deep");
}

#[test]
fn preview_describes_the_private_layer_without_creating_a_package() {
    let s = sandbox("triage={harness='oc',provider='p',model='p/m',directories={'/one'}},");
    s.recording("oc");
    let p = report(&s, "preview-session");
    let vars = p["environment"]["set"].as_array().unwrap();
    assert!(
        vars.iter()
            .any(|v| v["name"] == MARKER && v["value"] == "1")
    );
    assert!(
        vars.iter()
            .any(|v| v["name"] == OWNER && v["value"].as_str().unwrap().contains("/one/*"))
    );
    assert_eq!(p["evaluation"]["route"]["directories"], json!(["/one"]));
    assert!(fs::read_dir(&s.tmp).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("ravel-opencode-")
    }));
}
