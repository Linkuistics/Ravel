//! The skill form: what one skill file says about itself. Its metadata, its
//! description and its hooks (docs/specs/skill-discovery.md#the-skill-form).
//!
//! This module reads the text of one skill file. It asks the caller about
//! each file that a hook names, so the checks of the source boundary stay with
//! the caller and a test can supply them.

use super::metadata::{self, Node};

/// The most characters that one description holds.
pub const DESCRIPTION_CHARS: usize = 1_536;

/// The most characters that one injected file holds.
pub const INJECT_CHARS: usize = 10_000;

/// The bounds of `timeoutMs` beside `run`, and its default, in milliseconds.
pub const TIMEOUT_MIN_MS: i64 = 1_000;
pub const TIMEOUT_MAX_MS: i64 = 60_000;
pub const TIMEOUT_DEFAULT_MS: i64 = 10_000;

/// The seven portable events, in the order of the spec, and whether a handler
/// of each adds context.
pub const EVENTS: [(&str, bool); 7] = [
    ("session-start", true),
    ("delegate-start", true),
    ("prompt", true),
    ("after-write", true),
    ("question", false),
    ("reply", false),
    ("delegate-reply", false),
];

/// Whether a `run` handler of `event` can block it: `question` and `reply`
/// (docs/specs/skill-discovery.md#blocks).
pub fn blocks(event: &str) -> bool {
    matches!(event, "question" | "reply")
}

/// The keys of the form. Every other key has no effect.
const KEYS: [&str; 3] = ["description", "hooks", "name"];

/// How a skill is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `NAME.md`: the file is the whole skill.
    File,
    /// `NAME/SKILL.md`: the directory holds the supporting resources.
    Directory,
}

impl Shape {
    pub fn as_str(self) -> &'static str {
        match self {
            Shape::File => "file",
            Shape::Directory => "directory",
        }
    }
}

/// Where a description comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Metadata,
    Paragraph,
}

impl Origin {
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::Metadata => "metadata",
            Origin::Paragraph => "first paragraph",
        }
    }
}

/// The handler of one event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handler {
    /// A file relative to the skill directory, whose text joins the context.
    Inject(String),
    /// A program relative to the skill directory, its arguments and its
    /// timeout in milliseconds.
    Run { argv: Vec<String>, timeout_ms: i64 },
}

/// One declared hook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hook {
    pub event: &'static str,
    pub handler: Handler,
}

impl Hook {
    /// Whether the handler can block its event: a `run` handler of
    /// `question` or `reply`. An `inject` handler never blocks.
    pub fn can_block(&self) -> bool {
        blocks(self.event) && matches!(self.handler, Handler::Run { .. })
    }
}

/// What a hook needs of a file of the skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// A regular UTF-8 file of at most [`INJECT_CHARS`] characters.
    Inject,
    /// A regular file with an executable bit.
    Program,
}

/// The facts of one skill file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub description: Option<(String, Origin)>,
    pub hooks: Vec<Hook>,
    /// The keys outside the form, in their written order.
    pub ignored: Vec<String>,
    /// Why the skill is invalid. Empty for a valid skill.
    pub problems: Vec<String>,
}

/// Read the text of a skill whose bare name is `bare`. `check` answers whether
/// a relative path of the skill directory meets a [`Need`], or why not.
pub fn read(
    text: &str,
    bare: &str,
    shape: Shape,
    check: &dyn Fn(&str, Need) -> Result<(), String>,
) -> Facts {
    let mut facts = Facts::default();
    let split = match metadata::split(text) {
        Ok(split) => split,
        Err(problem) => {
            facts.problems.push(problem);
            return facts;
        }
    };
    let pairs = match split.front.map(metadata::parse).transpose() {
        Ok(pairs) => pairs.unwrap_or_default(),
        Err(problem) => {
            facts.problems.push(problem);
            return facts;
        }
    };
    let mut described = None;
    for (key, value) in &pairs {
        match key.as_str() {
            "description" => match value.as_str() {
                Some(text) => described = Some(text.to_owned()),
                None => facts.problems.push(format!(
                    "has a description that is {}, not a string",
                    value.kind()
                )),
            },
            "name" => match value.as_str() {
                Some(name) if name == bare => {}
                Some(name) => facts.problems.push(format!(
                    "has the name {name:?}, which differs from its bare name {bare:?}"
                )),
                None => facts
                    .problems
                    .push(format!("has a name that is {}, not a string", value.kind())),
            },
            "hooks" => hooks(value, shape, check, &mut facts),
            other => facts.ignored.push(other.to_owned()),
        }
    }
    debug_assert!(
        KEYS.iter()
            .all(|key| !facts.ignored.iter().any(|k| k == key))
    );
    // A description key that is not a string makes the skill invalid, and the
    // first paragraph does not stand in for it.
    let has_key = pairs.iter().any(|(key, _)| key == "description");
    let (text, origin) = match described {
        Some(text) => (Some(text), Origin::Metadata),
        None if has_key => (None, Origin::Metadata),
        None => (first_paragraph(split.body), Origin::Paragraph),
    };
    match text.map(|text| collapse(&text)) {
        None if has_key => {}
        None => facts.problems.push(
            "has no description: give it a description key, or open its body with a paragraph"
                .to_owned(),
        ),
        Some(text) if text.is_empty() => facts.problems.push(format!(
            "has an empty description in its {}",
            origin.as_str()
        )),
        Some(text) if text.chars().count() > DESCRIPTION_CHARS => facts.problems.push(format!(
            "has a description of {} characters, more than the bound of {DESCRIPTION_CHARS}",
            text.chars().count()
        )),
        Some(text) => facts.description = Some((text, origin)),
    }
    facts
}

/// Check the `hooks` value of a skill.
fn hooks(
    value: &Node,
    shape: Shape,
    check: &dyn Fn(&str, Need) -> Result<(), String>,
    facts: &mut Facts,
) {
    if shape == Shape::File {
        facts.problems.push(
            "is a file skill with hooks; a file skill has no resources, so make it a directory \
             skill"
                .to_owned(),
        );
        return;
    }
    let Node::Mapping(events) = value else {
        facts.problems.push(format!(
            "has hooks that are a {}, not a mapping",
            value.kind()
        ));
        return;
    };
    for (event, handler) in events {
        let Some(&(event, context)) = EVENTS.iter().find(|(name, _)| name == event) else {
            facts.problems.push(format!(
                "has a hook for the unknown event {event:?}; the events are {}",
                EVENTS.map(|(name, _)| name).join(", ")
            ));
            continue;
        };
        match parse_handler(event, context, handler, check) {
            Ok(handler) => facts.hooks.push(Hook { event, handler }),
            Err(problem) => facts.problems.push(problem),
        }
    }
}

/// Check the handler of `event`, whose output is context when `context` holds.
fn parse_handler(
    event: &str,
    context: bool,
    value: &Node,
    check: &dyn Fn(&str, Need) -> Result<(), String>,
) -> Result<Handler, String> {
    let at = format!("the hook {event:?}");
    let Node::Mapping(fields) = value else {
        return Err(format!("has {at} as {}, not a mapping", value.kind()));
    };
    let field = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, v)| v);
    let (inject, run) = (field("inject"), field("run"));
    let allowed: &[&str] = match (inject, run) {
        (Some(_), None) => &["inject"],
        (None, Some(_)) => &["run", "timeoutMs"],
        _ => {
            return Err(format!("has {at} without exactly one of inject and run"));
        }
    };
    if let Some((key, _)) = fields
        .iter()
        .find(|(key, _)| !allowed.contains(&key.as_str()))
    {
        return Err(format!(
            "has the unknown key {key:?} in {at}; it holds {}",
            allowed.join(" and ")
        ));
    }
    if let Some(path) = inject {
        if !context {
            return Err(format!(
                "has inject in {at}, but the event adds no context; use run"
            ));
        }
        let path = relative(path, &format!("the inject path of {at}"))?;
        check(&path, Need::Inject).map_err(|why| format!("has {at} whose file {path:?} {why}"))?;
        return Ok(Handler::Inject(path));
    }
    let Some(Node::Sequence(items)) = run else {
        return Err(format!(
            "has run in {at} as {}, not a sequence of strings",
            run.map_or_else(|| "a missing value".to_owned(), Node::kind)
        ));
    };
    let mut argv = Vec::with_capacity(items.len());
    for item in items {
        let Some(text) = item.as_str() else {
            return Err(format!(
                "has run in {at} with {}, not a string",
                item.kind()
            ));
        };
        argv.push(text.to_owned());
    }
    let Some(program) = argv.first() else {
        return Err(format!("has run in {at} without a program"));
    };
    let program = relative(
        &Node::Scalar {
            text: program.clone(),
            plain: false,
        },
        &format!("the program of {at}"),
    )?;
    check(&program, Need::Program)
        .map_err(|why| format!("has {at} whose program {program:?} {why}"))?;
    let timeout_ms = match field("timeoutMs") {
        None => TIMEOUT_DEFAULT_MS,
        Some(value) => value
            .as_integer()
            .filter(|ms| (TIMEOUT_MIN_MS..=TIMEOUT_MAX_MS).contains(ms))
            .ok_or_else(|| {
                format!(
                    "has timeoutMs in {at} that is not an integer from {TIMEOUT_MIN_MS} to \
                     {TIMEOUT_MAX_MS}"
                )
            })?,
    };
    Ok(Handler::Run { argv, timeout_ms })
}

/// A string that is a normalised path relative to the skill directory.
fn relative(value: &Node, what: &str) -> Result<String, String> {
    let Some(path) = value.as_str() else {
        return Err(format!("has {what} as {}, not a string", value.kind()));
    };
    let normalised = !path.is_empty()
        && !path.starts_with('/')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | ".."));
    if normalised {
        Ok(path.to_owned())
    } else {
        Err(format!(
            "has {what} {path:?}, which is not a path inside the skill directory without an \
             empty segment, \".\" or \"..\""
        ))
    }
}

/// The first paragraph of `body`, before the collapse of its white space. It
/// skips blank lines, ATX headings and HTML comments at the start of a line.
/// A run that opens as another block gives none.
pub fn first_paragraph(body: &str) -> Option<String> {
    let mut lines = body.lines().map(|line| line.trim_end_matches('\r'));
    let mut comment = false;
    let mut run: Vec<&str> = Vec::new();
    for line in lines.by_ref() {
        if comment {
            if let Some(end) = line.find("-->") {
                comment = false;
                let rest = &line[end + 3..];
                if !rest.trim().is_empty() {
                    run.push(rest);
                    break;
                }
            }
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.is_empty() || heading(trimmed) {
            continue;
        }
        if let Some(inside) = line.strip_prefix("<!--") {
            match inside.find("-->") {
                None => comment = true,
                Some(end) => {
                    let rest = &inside[end + 3..];
                    if !rest.trim().is_empty() {
                        run.push(rest);
                        break;
                    }
                }
            }
            continue;
        }
        run.push(line);
        break;
    }
    let opening = run.first()?.trim_start();
    if opens_other_block(opening) {
        return None;
    }
    for line in lines {
        if line.trim().is_empty() {
            break;
        }
        run.push(line);
    }
    Some(run.join("\n"))
}

/// An ATX heading: one to six `#`, then a space, a tab or the end.
fn heading(line: &str) -> bool {
    let hashes = line.bytes().take_while(|&byte| byte == b'#').count();
    (1..=6).contains(&hashes)
        && line[hashes..]
            .chars()
            .next()
            .is_none_or(|next| next == ' ' || next == '\t')
}

/// A code fence, a list item, a table row, a block quote or an HTML tag.
fn opens_other_block(line: &str) -> bool {
    if line.starts_with("```") || line.starts_with("~~~") {
        return true;
    }
    if line.starts_with('|') || line.starts_with('>') {
        return true;
    }
    let mut chars = line.chars();
    let first = chars.next();
    let second = chars.next();
    if matches!(first, Some('-' | '*' | '+')) && matches!(second, None | Some(' ' | '\t')) {
        return true;
    }
    if first == Some('<') && second.is_some_and(|next| next.is_ascii_alphabetic() || next == '/') {
        return true;
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) {
        let rest = &line[digits..];
        let mut rest = rest.chars();
        if matches!(rest.next(), Some('.' | ')')) && matches!(rest.next(), None | Some(' ' | '\t'))
        {
            return true;
        }
    }
    false
}

/// Collapse each run of white space to one space, and trim both ends.
pub fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str, _: Need) -> Result<(), String> {
        Ok(())
    }

    fn read_dir_skill(text: &str) -> Facts {
        read(text, "x", Shape::Directory, &none)
    }

    #[test]
    fn a_description_key_wins_over_the_first_paragraph() {
        let facts = read_dir_skill("---\ndescription: From the key.\n---\nFrom the body.\n");
        assert_eq!(
            facts.description,
            Some(("From the key.".into(), Origin::Metadata))
        );
        assert!(facts.problems.is_empty());
    }

    #[test]
    fn the_first_paragraph_follows_headings_and_comments_with_its_space_collapsed() {
        let text = "<!-- tc: on -->\n# Commit style\n\n<!--\nmulti\n-->\nUse this  when you\n  \
                    write a commit.\n\nLater text.\n";
        let facts = read(text, "x", Shape::File, &none);
        assert_eq!(
            facts.description,
            Some((
                "Use this when you write a commit.".into(),
                Origin::Paragraph
            ))
        );
    }

    #[test]
    fn a_folded_block_works_and_a_body_that_opens_another_block_gives_none() {
        let facts = read_dir_skill("---\ndescription: >-\n  Folded\n  words.\n---\n");
        assert_eq!(facts.description.unwrap().0, "Folded words.");
        for body in [
            "- item\n",
            "* item\n",
            "1. item\n",
            "```\ncode\n```\n",
            "| a | b |\n",
            "> quote\n",
            "<div>\n",
            "# Only a heading\n",
        ] {
            let facts = read(body, "x", Shape::File, &none);
            assert_eq!(facts.description, None, "{body:?}");
            assert!(facts.problems[0].contains("has no description"), "{body:?}");
        }
        assert_eq!(
            first_paragraph("-dash starts a word\n").as_deref(),
            Some("-dash starts a word")
        );
    }

    #[test]
    fn the_description_bound_passes_at_its_value() {
        let at = "é".repeat(DESCRIPTION_CHARS);
        assert!(read(&at, "x", Shape::File, &none).problems.is_empty());
        let over = "é".repeat(DESCRIPTION_CHARS + 1);
        let facts = read(&over, "x", Shape::File, &none);
        assert!(facts.problems[0].contains("1537 characters"));
        assert_eq!(facts.description, None);
    }

    #[test]
    fn keys_outside_the_form_change_nothing_and_a_wrong_name_or_type_refuses() {
        let facts = read_dir_skill(
            "---\nname: x\nharnesses: [claude]\npaths: [a]\ndisable-model-invocation: true\n\
             descripton: misspelt\n---\nThe paragraph.\n",
        );
        assert!(facts.problems.is_empty(), "{:?}", facts.problems);
        assert_eq!(
            facts.ignored,
            [
                "harnesses",
                "paths",
                "disable-model-invocation",
                "descripton"
            ]
        );
        assert_eq!(facts.description.unwrap().1, Origin::Paragraph);
        for (front, what) in [
            ("name: y", "differs from its bare name"),
            ("description: [a]", "a sequence, not a string"),
            ("description: 12", "an integer, not a string"),
            ("description:", "a null value, not a string"),
            ("name: 3", "an integer, not a string"),
        ] {
            let facts = read_dir_skill(&format!("---\n{front}\n---\nBody.\n"));
            assert!(
                facts.problems.iter().any(|problem| problem.contains(what)),
                "{front}: {:?}",
                facts.problems
            );
        }
    }

    #[test]
    fn valid_hooks_are_read_in_their_order() {
        let facts = read_dir_skill(
            "---\ndescription: d\nhooks:\n  session-start:\n    inject: rules/summary.md\n  \
             after-write:\n    run: [scripts/check, write]\n    timeoutMs: 1000\n  question:\n    \
             run: [scripts/ask]\n  reply:\n    run: [scripts/log]\n---\n",
        );
        assert!(facts.problems.is_empty(), "{:?}", facts.problems);
        assert_eq!(
            facts.hooks,
            [
                Hook {
                    event: "session-start",
                    handler: Handler::Inject("rules/summary.md".into())
                },
                Hook {
                    event: "after-write",
                    handler: Handler::Run {
                        argv: vec!["scripts/check".into(), "write".into()],
                        timeout_ms: 1000
                    }
                },
                Hook {
                    event: "question",
                    handler: Handler::Run {
                        argv: vec!["scripts/ask".into()],
                        timeout_ms: TIMEOUT_DEFAULT_MS
                    }
                },
                Hook {
                    event: "reply",
                    handler: Handler::Run {
                        argv: vec!["scripts/log".into()],
                        timeout_ms: TIMEOUT_DEFAULT_MS
                    }
                },
            ]
        );
        let blocking: Vec<bool> = facts.hooks.iter().map(Hook::can_block).collect();
        assert_eq!(blocking, [false, false, true, true]);
    }

    #[test]
    fn each_broken_hook_makes_the_skill_invalid() {
        let file = read(
            "---\ndescription: d\nhooks:\n  reply:\n    run: [a]\n---\n",
            "x",
            Shape::File,
            &none,
        );
        assert!(file.problems[0].contains("file skill with hooks"));
        for (hooks, what) in [
            ("reply:\n    inject: a.md", "adds no context"),
            ("question:\n    inject: a.md", "adds no context"),
            ("delegate-reply:\n    inject: a.md", "adds no context"),
            ("finish:\n    run: [a]", "unknown event"),
            ("prompt:\n    inject: a.md\n    run: [a]", "exactly one"),
            ("prompt: {}", "exactly one"),
            (
                "prompt:\n    inject: a.md\n    timeoutMs: 1000",
                "unknown key \"timeoutMs\"",
            ),
            (
                "prompt:\n    run: [a]\n    shell: true",
                "unknown key \"shell\"",
            ),
            ("prompt:\n    run: []", "without a program"),
            ("prompt:\n    run: a", "not a sequence"),
            ("prompt:\n    run: [a, 3]", "an integer, not a string"),
            ("prompt:\n    run: [a]\n    timeoutMs: 999", "timeoutMs"),
            ("prompt:\n    run: [a]\n    timeoutMs: 60001", "timeoutMs"),
            ("prompt:\n    run: [../a]", "inside the skill directory"),
            (
                "prompt:\n    inject: /etc/passwd",
                "inside the skill directory",
            ),
            ("prompt: inject", "not a mapping"),
        ] {
            let facts = read_dir_skill(&format!("---\ndescription: d\nhooks:\n  {hooks}\n---\n"));
            assert!(
                facts.problems.iter().any(|problem| problem.contains(what)),
                "{hooks}: {:?}",
                facts.problems
            );
        }
        let missing = |path: &str, need: Need| Err(format!("is missing ({path}, {need:?})"));
        let facts = read(
            "---\ndescription: d\nhooks:\n  prompt:\n    run: [bin/x]\n---\n",
            "x",
            Shape::Directory,
            &missing,
        );
        assert!(facts.problems[0].contains("is missing (bin/x, Program)"));
    }

    #[test]
    fn broken_front_matter_makes_the_skill_invalid() {
        let facts = read_dir_skill("---\ndescription: d\n");
        assert!(facts.problems[0].contains("no closing line"));
        let facts = read_dir_skill("---\na: &x 1\n---\nBody.\n");
        assert!(facts.problems[0].contains("anchor"));
    }
}
