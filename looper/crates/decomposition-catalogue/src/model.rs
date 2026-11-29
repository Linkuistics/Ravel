//! Parsing the two authored sources — `guide.md` and `entry-*.md` — into the
//! values the views project. Parsing never repairs: anything the schema needs
//! and cannot find becomes a [`Problem`], so a malformed entry is reported
//! rather than projected with a guess.

use std::collections::BTreeSet;

/// One schema defect, named by the file it was found in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub message: String,
}

impl Problem {
    pub fn new(file: &str, message: impl Into<String>) -> Self {
        Self {
            file: file.to_owned(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

pub const GUIDE: &str = "guide.md";

/// A vocabulary row, projected verbatim into the index and kind-start cards.
#[derive(Debug, Clone)]
pub struct Kind {
    pub key: String,
    pub row: String,
    pub revision: u32,
    pub question: String,
    pub observe: String,
}

#[derive(Debug, Clone)]
pub struct Guide {
    /// In the guide's table order, which is the index order.
    pub kinds: Vec<Kind>,
    pub answers: String,
    pub fallback: String,
}

impl Guide {
    pub fn kind(&self, key: &str) -> Option<&Kind> {
        self.kinds.iter().find(|k| k.key == key)
    }
}

fn region<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<!-- catalogue:{name} -->");
    let close = format!("<!-- /catalogue:{name} -->");
    let start = text.find(&open)? + open.len();
    let end = start + text[start..].find(&close)?;
    Some(text[start..end].trim())
}

fn cells(row: &str) -> Vec<String> {
    let inner = row.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_owned()).collect()
}

fn is_table_body(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|')
        && !t.starts_with("|---")
        && !t.starts_with("| Key")
        && !t.starts_with("| Type")
}

fn backticked(cell: &str) -> Option<String> {
    let c = cell.trim();
    (c.len() > 2 && c.starts_with('`') && c.ends_with('`')).then(|| c[1..c.len() - 1].to_owned())
}

pub fn parse_guide(text: &str) -> Result<Guide, Vec<Problem>> {
    let mut problems = Vec::new();
    let mut need = |name: &str| {
        let r = region(text, name);
        if r.is_none() {
            problems.push(Problem::new(
                GUIDE,
                format!("missing `catalogue:{name}` region"),
            ));
        }
        r.unwrap_or_default()
    };
    let vocabulary = need("vocabulary");
    let questions = need("questions");
    let answers = need("answers").to_owned();
    let fallback = need("fallback").to_owned();

    let mut kinds: Vec<Kind> = Vec::new();
    for line in vocabulary.lines().filter(|l| is_table_body(l)) {
        match backticked(&cells(line)[0]) {
            Some(key) if kinds.iter().any(|k| k.key == key) => {
                problems.push(Problem::new(
                    GUIDE,
                    format!("vocabulary key `{key}` repeated"),
                ));
            }
            Some(key) => kinds.push(Kind {
                key,
                row: line.trim().to_owned(),
                revision: 0,
                question: String::new(),
                observe: String::new(),
            }),
            None => problems.push(Problem::new(
                GUIDE,
                format!("vocabulary row without a key: {line}"),
            )),
        }
    }
    let mut asked = BTreeSet::new();
    for line in questions.lines().filter(|l| is_table_body(l)) {
        let c = cells(line);
        let Some(key) = c.first().and_then(|k| backticked(k)) else {
            problems.push(Problem::new(
                GUIDE,
                format!("question row without a key: {line}"),
            ));
            continue;
        };
        let Some(kind) = kinds.iter_mut().find(|k| k.key == key) else {
            problems.push(Problem::new(
                GUIDE,
                format!("question `{key}` has no vocabulary key"),
            ));
            continue;
        };
        let revision = c
            .get(1)
            .and_then(|r| r.parse::<u32>().ok())
            .filter(|r| *r > 0);
        match (revision, c.get(2), c.get(3)) {
            (Some(r), Some(q), Some(o)) if !q.is_empty() => {
                kind.revision = r;
                kind.question = q.clone();
                kind.observe = o.clone();
                asked.insert(key);
            }
            _ => problems.push(Problem::new(
                GUIDE,
                format!(
                    "question `{key}` needs a positive revision, a question and an observation"
                ),
            )),
        }
    }
    for k in &kinds {
        if !asked.contains(&k.key) {
            problems.push(Problem::new(
                GUIDE,
                format!("kind `{}` has no routing question", k.key),
            ));
        }
    }
    if kinds.len() != 12 {
        problems.push(Problem::new(
            GUIDE,
            format!(
                "the vocabulary is fixed at twelve kinds; found {}",
                kinds.len()
            ),
        ));
    }
    if problems.is_empty() {
        Ok(Guide {
            kinds,
            answers,
            fallback,
        })
    } else {
        Err(problems)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    Yes,
    No,
    Either,
}

impl Answer {
    fn parse(value: &str) -> Option<Self> {
        let word: String = value
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect();
        match word.as_str() {
            "yes" => Some(Self::Yes),
            "no" => Some(Self::No),
            "either" => Some(Self::Either),
            _ => None,
        }
    }

    /// Whether a route with this accepted answer belongs to the stream a
    /// reader follows after observing `observed` (`None` is unknown).
    pub fn admits(self, observed: Option<Answer>) -> bool {
        match observed {
            None => true,
            Some(o) => self == Self::Either || self == o,
        }
    }
}

/// One `### Route: <key>` record. `text` is the section body verbatim; it is
/// what every card projects, so no generator ever rewrites a predicate.
#[derive(Debug, Clone)]
pub struct Route {
    pub tag: String,
    pub text: String,
    pub answer: Answer,
    pub question_revision: u32,
}

#[derive(Debug, Clone)]
pub struct Signal {
    pub key: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Relation {
    pub kind: String,
    /// The typed role after the relation type, such as `regroup`.
    pub role: Option<String>,
    pub target: String,
    /// Relative link targets in the target cell, for typed graph checks.
    pub target_links: Vec<String>,
    pub row: String,
}

impl Relation {
    /// The guide's counter-move rule: an owed current-unit regroup is typed
    /// `alternative-to` with the `regroup` role, however its target is spelt
    /// or linked.
    pub fn is_regroup(&self) -> bool {
        self.kind == "alternative-to" && self.role.as_deref() == Some("regroup")
    }
}

/// The relation's type cell: a backticked type and an optional bare role.
fn type_cell(cell: &str) -> Option<(String, Option<String>)> {
    let rest = cell.trim().strip_prefix('`')?;
    let (kind, role) = rest.split_once('`')?;
    let role = role.trim();
    (!kind.is_empty()).then(|| (kind.to_owned(), (!role.is_empty()).then(|| role.to_owned())))
}

/// A cell's display text: link markup reduced to its label.
fn display(cell: &str) -> String {
    let mut out = String::new();
    let mut rest = cell.trim();
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after
            .find("](")
            .and_then(|j| after[j..].find(')').map(|k| (j, j + k)))
        {
            Some((j, k)) => {
                out.push_str(&after[..j]);
                rest = &after[k + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Conditional fields an entry declares in its `conditional` header, each with
/// the body marker that opens its paragraph (catalogue spec, Conditional and
/// optional fields).
pub const CONDITIONAL: [(&str, &str); 6] = [
    ("transition", "**Transition (conditional field).**"),
    ("replacement", "**Replacement (conditional field).**"),
    (
        "checkability",
        "**Verification benefit (conditional field).**",
    ),
    ("requirement", "**Requirement change (conditional field).**"),
    ("process", "**Process contract (conditional field).**"),
    ("retirement", "**Retirement (conditional field).**"),
];

#[derive(Debug, Clone)]
pub struct Entry {
    pub file: String,
    pub id: String,
    pub revision: u32,
    pub title: String,
    pub lifecycle: String,
    pub admission: String,
    pub conditional: Vec<String>,
    pub entanglements: Vec<String>,
    pub aliases: Vec<String>,
    pub routes: Vec<Route>,
    pub boundary_effect: String,
    pub signals: Vec<Signal>,
    pub relations: Vec<Relation>,
    /// Relative Markdown link targets, anchors included, for the link check.
    pub links: Vec<String>,
}

impl Entry {
    pub fn is_active(&self) -> bool {
        self.lifecycle == "active"
    }
}

const HEADER_KEYS: [&str; 11] = [
    "id",
    "substantive-revision",
    "title",
    "kind",
    "entanglements",
    "origin",
    "lifecycle",
    "trial",
    "admission",
    "aliases",
    "conditional",
];
const REQUIRED: [&str; 9] = [
    "id",
    "substantive-revision",
    "title",
    "kind",
    "entanglements",
    "origin",
    "lifecycle",
    "trial",
    "admission",
];
const ENUMS: [(&str, &[&str]); 5] = [
    (
        "kind",
        &[
            "redraw",
            "enabling",
            "re-conception",
            "requirement",
            "inverse",
            "process",
        ],
    ),
    ("origin", &["adapted", "practice-derived", "new-synthesis"]),
    (
        "lifecycle",
        &["candidate", "active", "deprecated", "superseded"],
    ),
    ("trial", &["untested", "exercised"]),
    (
        "admission",
        &["independent", "self-admitted", "unknown", "pending"],
    ),
];
/// The route record's labels, in the order the schema lists them.
const ROUTE_LABELS: [&str; 8] = [
    "Choose when",
    "Predicate origin",
    "Evidence",
    "Routing answer",
    "Question revision",
    "Routing rationale",
    "Origin",
    "Evidence",
];

fn list(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

/// `**Label:**` markers in `text`, with the byte range of each value.
fn labelled(text: &str) -> Vec<(String, String)> {
    let mut marks = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find("**") {
        let start = from + i;
        let rest = &text[start + 2..];
        match rest.find(":**") {
            Some(j) if !rest[..j].contains('*') && !rest[..j].contains('\n') => {
                marks.push((start, start + 2 + j + 3, rest[..j].to_owned()));
                from = start + 2 + j + 3;
            }
            _ => from = start + 2,
        }
    }
    let mut out = Vec::new();
    for (n, (_, value_start, label)) in marks.iter().enumerate() {
        let end = marks.get(n + 1).map_or(text.len(), |m| m.0);
        out.push((label.clone(), text[*value_start..end].trim().to_owned()));
    }
    out
}

fn markdown_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find("](") {
        let start = from + i + 2;
        let Some(len) = text[start..].find(')') else {
            break;
        };
        let target = &text[start..start + len];
        if !target.contains("://") && !target.starts_with("mailto:") {
            out.push(target.to_owned());
        }
        from = start + len;
    }
    out
}

pub fn parse_entry(file: &str, text: &str) -> Result<Entry, Vec<Problem>> {
    let mut problems = Vec::new();
    let mut fail = |m: String| problems.push(Problem::new(file, m));

    let Some(after) = text.strip_prefix("---\n") else {
        return Err(vec![Problem::new(
            file,
            "entry must start with a `---` header",
        )]);
    };
    let Some(end) = after.find("\n---\n") else {
        return Err(vec![Problem::new(
            file,
            "entry header is not closed by `---`",
        )]);
    };
    let (header, body) = (&after[..end], &after[end + 5..]);
    let mut fields: Vec<(String, String)> = Vec::new();
    for line in header.lines() {
        match line.split_once(':') {
            Some((k, v)) if HEADER_KEYS.contains(&k.trim()) => {
                if fields.iter().any(|(f, _)| f == k.trim()) {
                    fail(format!("header field `{}` repeated", k.trim()));
                }
                fields.push((k.trim().to_owned(), v.trim().to_owned()));
            }
            _ => fail(format!("unknown header line `{line}`")),
        }
    }
    let get = |k: &str| fields.iter().find(|(f, _)| f == k).map(|(_, v)| v.clone());
    for k in REQUIRED {
        if get(k).is_none_or(|v| v.is_empty()) {
            fail(format!("header field `{k}` is missing"));
        }
    }
    for (k, allowed) in ENUMS {
        if let Some(v) = get(k).filter(|v| !allowed.contains(&v.as_str())) {
            fail(format!(
                "header `{k}: {v}` is not one of {}",
                allowed.join(", ")
            ));
        }
    }
    let id = get("id").unwrap_or_default();
    if format!("entry-{id}.md") != file {
        fail(format!(
            "id `{id}` does not match file name; expected `entry-{id}.md`"
        ));
    }
    let revision = match get("substantive-revision").map(|r| r.parse::<u32>()) {
        Some(Ok(r)) if r > 0 => r,
        _ => {
            fail("`substantive-revision` must be a positive integer".to_owned());
            0
        }
    };
    let lifecycle = get("lifecycle").unwrap_or_default();
    let admission = get("admission").unwrap_or_default();
    if lifecycle == "candidate" && admission != "pending" {
        fail("a candidate has not completed admission; its `admission` is `pending`".to_owned());
    }
    if lifecycle != "candidate" && admission == "pending" {
        fail(format!(
            "a `{lifecycle}` entry has completed admission; record its independence"
        ));
    }
    let entanglements = list(&get("entanglements").unwrap_or_default());
    if entanglements.is_empty() {
        fail("`entanglements` names no vocabulary key".to_owned());
    }

    // Sections by heading. A route section ends at the next heading or at the
    // Boundary effect paragraph, which the schema places after the routes.
    let lines: Vec<&str> = body.lines().collect();
    let mut routes = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some(tag) = lines[i].strip_prefix("### Route: ") {
            let tag = tag.trim().to_owned();
            let mut j = i + 1;
            while j < lines.len()
                && !lines[j].starts_with('#')
                && !lines[j].starts_with("**Boundary effect:**")
            {
                j += 1;
            }
            let section = lines[i + 1..j].join("\n").trim().to_owned();
            let values = labelled(&section);
            let labels: Vec<&str> = values.iter().map(|(l, _)| l.as_str()).collect();
            if labels != ROUTE_LABELS {
                fail(format!("route `{tag}` must carry exactly these labelled fields in order: {}; found: {}", ROUTE_LABELS.join(", "), labels.join(", ")));
            }
            let value = |l: &str| values.iter().find(|(k, _)| k == l).map(|(_, v)| v.as_str());
            if values.iter().any(|(_, v)| v.is_empty()) {
                fail(format!("route `{tag}` has an empty field"));
            }
            let answer = value("Routing answer").and_then(Answer::parse);
            if answer.is_none() {
                fail(format!("route `{tag}` needs a routing answer of yes, no or either; a missing answer is invalid, not an exclusion"));
            }
            let question_revision = value("Question revision")
                .and_then(|v| v.trim_end_matches('.').trim().parse::<u32>().ok());
            if question_revision.is_none() {
                fail(format!("route `{tag}` needs a numeric question revision"));
            }
            if routes.iter().any(|r: &Route| r.tag == tag) {
                fail(format!("route `{tag}` repeated"));
            }
            routes.push(Route {
                tag,
                text: section,
                answer: answer.unwrap_or(Answer::Either),
                question_revision: question_revision.unwrap_or(0),
            });
            i = j;
        } else {
            i += 1;
        }
    }

    let boundary_effect = lines
        .iter()
        .position(|l| l.starts_with("**Boundary effect:**"))
        .map(|s| {
            let e = lines[s..]
                .iter()
                .position(|l| l.trim().is_empty())
                .map_or(lines.len(), |n| s + n);
            lines[s..e].join("\n")
        })
        .unwrap_or_default();
    if boundary_effect
        .trim_start_matches("**Boundary effect:**")
        .trim()
        .is_empty()
    {
        fail("Selection needs a non-empty `**Boundary effect:**` paragraph".to_owned());
    }

    let mut signals = Vec::new();
    if let Some(s) = lines.iter().position(|l| l.trim() == "**Signals:**") {
        let mut k = s + 1;
        while k < lines.len() && lines[k].trim().is_empty() {
            k += 1;
        }
        while k < lines.len() && lines[k].starts_with("- ") {
            let mut item = vec![lines[k]];
            k += 1;
            while k < lines.len() && lines[k].starts_with("  ") {
                item.push(lines[k]);
                k += 1;
            }
            let item = item.join("\n");
            let rest = item.trim_start_matches("- ");
            match rest
                .split_once(':')
                .and_then(|(key, _)| backticked(key).map(|k| (k, key.len())))
            {
                Some((key, _)) => signals.push(Signal {
                    key,
                    text: item.clone(),
                }),
                None => fail(format!(
                    "signal must begin with the vocabulary key it can indicate: {item}"
                )),
            }
        }
    }
    if signals.is_empty() {
        fail("Selection needs a `**Signals:**` list".to_owned());
    }

    let mut relations = Vec::new();
    if let Some(s) = lines.iter().position(|l| l.trim() == "## Relations") {
        for line in lines[s + 1..].iter().take_while(|l| !l.starts_with("## ")) {
            if is_table_body(line) {
                let c = cells(line);
                match (c.first().and_then(|t| type_cell(t)), c.get(1)) {
                    (Some((kind, role)), Some(target)) if c.len() == 3 => {
                        relations.push(Relation {
                            kind,
                            role,
                            target: target.clone(),
                            target_links: markdown_links(target),
                            row: line.trim().to_owned(),
                        })
                    }
                    _ => fail(format!(
                        "relation row needs `type`, target and condition: {line}"
                    )),
                }
            }
        }
    } else {
        fail("entry needs a `## Relations` section".to_owned());
    }
    const TYPES: [&str; 8] = [
        "alternative-to",
        "inverse-of",
        "requires",
        "enables",
        "creates-need-for",
        "specialises",
        "composes-with",
        "conflicts-with",
    ];
    for r in &relations {
        if !TYPES.contains(&r.kind.as_str()) {
            fail(format!(
                "relation type `{}` is not a catalogue relation",
                r.kind
            ));
        }
        match r.role.as_deref() {
            Some("regroup") if r.kind == "alternative-to" => {}
            Some(role) => fail(format!(
                "relation role `{role}` is not a catalogue role; only `alternative-to` takes `regroup`"
            )),
            None if r.kind == "alternative-to" && display(&r.target).starts_with("Regroup") => {
                fail(format!(
                    "`alternative-to` target `{}` reads as a regroup but is not typed `regroup`; type its role, or name it without implying one",
                    r.target
                ));
            }
            None => {}
        }
    }

    // Conditional fields: each declaration has its marked paragraph, each
    // marked paragraph is declared, and header-determined triggers declare.
    let conditional = list(&get("conditional").unwrap_or_default());
    let paragraph = |marker: &str| -> Option<String> {
        let s = lines.iter().position(|l| l.starts_with(marker))?;
        let e = lines[s..]
            .iter()
            .position(|l| l.trim().is_empty())
            .map_or(lines.len(), |n| s + n);
        Some(lines[s..e].join("\n"))
    };
    for name in &conditional {
        if !CONDITIONAL.iter().any(|(n, _)| n == name) {
            fail(format!(
                "`conditional: {name}` is not a conditional field; use {}",
                CONDITIONAL.map(|(n, _)| n).join(", ")
            ));
        }
    }
    let move_kind = get("kind").unwrap_or_default();
    let mut triggered: Vec<(&str, String)> = Vec::new();
    if move_kind == "process" || move_kind == "requirement" {
        triggered.push((
            if move_kind == "process" {
                "process"
            } else {
                "requirement"
            },
            format!("kind `{move_kind}`"),
        ));
    }
    if lifecycle == "deprecated" || lifecycle == "superseded" {
        triggered.push(("retirement", format!("lifecycle `{lifecycle}`")));
    }
    for (name, why) in &triggered {
        if !conditional.iter().any(|c| c == name) {
            fail(format!(
                "{why} makes the `{name}` conditional field mandatory; declare it in `conditional`"
            ));
        }
    }
    for (name, marker) in CONDITIONAL {
        let declared = conditional.iter().any(|c| c == name);
        match paragraph(marker) {
            Some(_) if !declared => fail(format!(
                "`{marker}` appears but `conditional` does not declare `{name}`"
            )),
            Some(p) if p.trim_start_matches(marker).trim().is_empty() => {
                fail(format!("declared conditional field `{name}` is empty"));
            }
            None if declared => fail(format!(
                "`conditional` declares `{name}` but no paragraph opens with `{marker}`"
            )),
            Some(p)
                if name == "retirement"
                    && lifecycle == "superseded"
                    && !markdown_links(&p)
                        .iter()
                        .any(|l| l.starts_with("entry-") || l.starts_with("key-")) =>
            {
                fail(
                    "a superseded entry's retirement field must link its replacement identity"
                        .to_owned(),
                );
            }
            _ => {}
        }
    }

    // Admission independence: the header projects it, Evidence records it.
    // Both must say the same thing.
    let evidence: Vec<&str> = lines
        .iter()
        .skip_while(|l| l.trim() != "## Evidence")
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .copied()
        .collect();
    let evidence = evidence.join("\n");
    let recorded: Vec<String> = evidence
        .match_indices("Independence: **")
        .map(|(i, m)| {
            let v = &evidence[i + m.len()..];
            v[..v.find("**").unwrap_or(v.len())].to_owned()
        })
        .collect();
    match recorded.as_slice() {
        [v] if *v == admission => {}
        [v] => fail(format!(
            "header `admission: {admission}` disagrees with the Evidence record `Independence: **{v}**`"
        )),
        _ => fail(format!(
            "Evidence must record admission independence once as `Independence: **<value>**`; found {}",
            recorded.len()
        )),
    }
    for section in [
        "## Selection",
        "## Application",
        "## Result",
        "## Check and recovery",
        "## Evidence",
        "## Examples",
    ] {
        if !lines.iter().any(|l| l.trim() == section) {
            fail(format!("entry needs a `{section}` section"));
        }
    }

    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Entry {
        file: file.to_owned(),
        id,
        revision,
        title: get("title").unwrap_or_default(),
        lifecycle,
        admission,
        conditional,
        entanglements,
        aliases: list(&get("aliases").unwrap_or_default()),
        routes,
        boundary_effect,
        signals,
        relations,
        links: markdown_links(body),
    })
}

/// A heading's anchor as common Markdown renderers derive it, plus explicit
/// `<a id="…">` anchors.
pub fn anchors(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix('#') {
            let h = h.trim_start_matches('#').trim();
            let slug: String = h
                .to_lowercase()
                .chars()
                .filter_map(|c| match c {
                    ' ' => Some('-'),
                    c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                    _ => None,
                })
                .collect();
            out.insert(slug);
        }
        let mut from = 0;
        while let Some(i) = line[from..].find("<a id=\"") {
            let s = from + i + 7;
            if let Some(e) = line[s..].find('"') {
                out.insert(line[s..s + e].to_owned());
                from = s + e;
            } else {
                break;
            }
        }
    }
    out
}

/// The exact-key file name an alias resolves through.
pub fn key_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_admits_every_answer_and_a_known_answer_admits_either() {
        assert!(Answer::Yes.admits(None));
        assert!(Answer::No.admits(None));
        assert!(Answer::Either.admits(Some(Answer::Yes)));
        assert!(Answer::Either.admits(Some(Answer::No)));
        assert!(Answer::Yes.admits(Some(Answer::Yes)));
        assert!(!Answer::Yes.admits(Some(Answer::No)));
        assert!(!Answer::No.admits(Some(Answer::Yes)));
    }

    #[test]
    fn labelled_fields_split_on_bold_labels_only() {
        let v = labelled("**A:** one **B:** two\n**C:** three `**x**`");
        let labels: Vec<_> = v.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["A", "B", "C"]);
        assert_eq!(v[1].1, "two");
    }

    #[test]
    fn slugs_match_heading_anchors() {
        let a = anchors("## Check and recovery\n### Counter-moves\n<a id=\"conditions\"></a>");
        assert!(a.contains("check-and-recovery"));
        assert!(a.contains("counter-moves"));
        assert!(a.contains("conditions"));
        assert_eq!(
            key_slug("functional core imperative shell"),
            "functional-core-imperative-shell"
        );
    }
}
