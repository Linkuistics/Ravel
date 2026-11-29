//! The generated navigation: faithful projections of the guide and entries,
//! one result per card. Nothing here authors a predicate, a rating or a
//! summary; every projected passage is copied from its owner byte for byte.

use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

use crate::model::{anchors, key_slug, Answer, Entry, Guide, Problem};

/// The field vocabulary's revision, independent of any question revision.
pub const SCHEMA_REVISION: u32 = 1;
/// Bumped whenever a projection rule changes, so every view goes stale.
const PROJECTION_RULES: u32 = 2;

pub struct Catalogue {
    pub guide: Guide,
    /// Sorted by identity, which is the only stream order.
    pub entries: Vec<Entry>,
    pub digest: String,
}

/// Cross-entry checks the per-file parser cannot make: header/route
/// agreement against the vocabulary, question-revision bindings, identity and
/// alias collisions, link targets, candidate exposure and prerequisite cycles.
pub fn validate(
    guide: &Guide,
    entries: &[Entry],
    texts: &BTreeMap<String, String>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for e in entries {
        for name in std::iter::once(e.id.clone()).chain(e.aliases.iter().map(|a| key_slug(a))) {
            if let Some(other) = names.insert(name.clone(), e.id.clone()) {
                problems.push(Problem::new(
                    &e.file,
                    format!(
                        "exact key `{name}` is claimed by both `{other}` and `{}`",
                        e.id
                    ),
                ));
            }
        }
    }
    let by_id = |id: &str| entries.iter().find(|t| t.id == id);
    // The identity a link names: an entry file directly, or an exact-key
    // resource, which is generated and so resolves through the identities.
    let identity = |file: &str| -> Option<&Entry> {
        if let Some(id) = file
            .strip_prefix("entry-")
            .and_then(|f| f.strip_suffix(".md"))
        {
            return by_id(id);
        }
        let key = file.strip_prefix("key-")?.strip_suffix(".md")?;
        by_id(names.get(key)?)
    };
    for e in entries {
        let p = |m: String| Problem::new(&e.file, m);
        let routed: BTreeSet<&str> = e.routes.iter().map(|r| r.tag.as_str()).collect();
        let tagged: BTreeSet<&str> = e.entanglements.iter().map(String::as_str).collect();
        for t in tagged.difference(&routed) {
            problems.push(p(format!(
                "header tags `{t}` but no `### Route: {t}` section gives its predicate"
            )));
        }
        for t in routed.difference(&tagged) {
            problems.push(p(format!(
                "`### Route: {t}` is not among the header's entanglements"
            )));
        }
        for t in &e.entanglements {
            if guide.kind(t).is_none() {
                problems.push(p(format!("entanglement `{t}` is not a vocabulary key")));
            }
        }
        for r in &e.routes {
            if let Some(k) = guide.kind(&r.tag) {
                if r.question_revision != k.revision {
                    problems.push(p(format!(
                        "route `{}` binds question revision {} but the guide's question is at revision {}; advance the entry and repeat admission",
                        r.tag, r.question_revision, k.revision
                    )));
                }
            }
        }
        for s in &e.signals {
            if guide.kind(&s.key).is_none() {
                problems.push(p(format!(
                    "signal names `{}`, which is not a vocabulary key",
                    s.key
                )));
            }
        }
        for link in &e.links {
            let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
            if file.starts_with("key-") {
                if identity(file).is_none() {
                    problems.push(p(format!("link `{link}` names no entry identity or alias")));
                }
                continue;
            }
            let file = if file.is_empty() {
                e.file.as_str()
            } else {
                file
            };
            match texts.get(file) {
                None => problems.push(p(format!("link target `{link}` does not exist"))),
                Some(text) if !anchor.is_empty() && !anchors(text).contains(anchor) => {
                    problems.push(p(format!("link anchor `{link}` does not exist")));
                }
                Some(_) => {}
            }
        }
        // An active entry may name a candidate or retired identity only as a
        // labelled target reached through its exact-key notice (spec, Candidate
        // access is exact-key only).
        if e.is_active() {
            for r in &e.relations {
                for link in &r.target_links {
                    let file = link.split_once('#').map_or(link.as_str(), |(f, _)| f);
                    let Some(target) = identity(file) else {
                        continue;
                    };
                    if target.is_active() {
                        continue;
                    }
                    if file.starts_with("entry-") {
                        problems.push(p(format!(
                            "relation links `{file}`, which is {} and outside ordinary selection; link its exact-key notice `key-{}.md` instead",
                            target.lifecycle, target.id
                        )));
                    } else if !r.target.contains(&format!("({})", target.lifecycle)) {
                        problems.push(p(format!(
                            "relation target `{}` is {} but its cell does not label it `({})`",
                            target.id, target.lifecycle, target.lifecycle
                        )));
                    }
                }
            }
        }
    }
    // Prerequisite cycles are rejected at publication; an inseparable
    // composite is its own entry, not mutual `requires`.
    let mut requires: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for e in entries {
        for r in e.relations.iter().filter(|r| r.kind == "requires") {
            for link in &r.target_links {
                let file = link.split_once('#').map_or(link.as_str(), |(f, _)| f);
                if let Some(t) = identity(file) {
                    requires
                        .entry(e.id.as_str())
                        .or_default()
                        .insert(t.id.as_str());
                }
            }
        }
    }
    let mut reported = BTreeSet::new();
    for start in requires.keys() {
        let mut path = vec![*start];
        if let Some(cycle) = find_cycle(&requires, &mut path) {
            let mut members: Vec<&str> = cycle.clone();
            members.sort_unstable();
            if reported.insert(members) {
                let file = format!("entry-{start}.md");
                problems.push(Problem::new(
                    &file,
                    format!(
                        "`requires` relations form a prerequisite cycle: {}; a deliberately inseparable composite needs its own entry",
                        cycle.join(" → ")
                    ),
                ));
            }
        }
    }
    problems
}

/// A `requires` cycle back to `path[0]`, depth-first.
fn find_cycle<'a>(
    graph: &BTreeMap<&'a str, BTreeSet<&'a str>>,
    path: &mut Vec<&'a str>,
) -> Option<Vec<&'a str>> {
    let here = *path.last()?;
    for &next in graph.get(here).into_iter().flatten() {
        if next == path[0] {
            let mut cycle = path.clone();
            cycle.push(next);
            return Some(cycle);
        }
        if !path.contains(&next) {
            path.push(next);
            if let Some(c) = find_cycle(graph, path) {
                return Some(c);
            }
            path.pop();
        }
    }
    None
}

pub fn digest_inputs(texts: &BTreeMap<String, String>) -> String {
    let mut h = Sha256::new();
    h.update(format!(
        "schema {SCHEMA_REVISION}; projection {PROJECTION_RULES}\n"
    ));
    for (name, text) in texts {
        h.update(format!("{name}\n{}\n", text.len()));
        h.update(text);
    }
    hex(&h.finalize()[..8])
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A card's file name: opaque, deterministic, and bound to the input digest,
/// so a cursor from older inputs names a file that no longer exists.
fn cursor(digest: &str, stream: &str, position: usize) -> String {
    let mut h = Sha256::new();
    h.update(format!("{digest}\n{stream}\n{position}"));
    format!("card-{}.md", hex(&h.finalize()[..8]))
}

fn banner(digest: &str, extra: &str) -> String {
    format!(
        "<!-- generated by `catalogue generate` from guide.md and entry-*.md; do not edit -->\n<!-- schema-revision: {SCHEMA_REVISION} · input-digest: {digest}{extra} -->\n\n"
    )
}

pub const RESULT_MARK: &str = "result:";

/// One stream: an identity-sorted chain of one-result cards.
struct Stream {
    id: String,
    title: String,
    /// Each item is the card body below the stream heading, containing
    /// exactly one `result:` line.
    items: Vec<String>,
    empty: String,
    /// Text appended verbatim to every card, empty ones included.
    footer: String,
}

fn render_stream(digest: &str, s: &Stream, out: &mut BTreeMap<String, String>) -> String {
    let n = s.items.len();
    let first = cursor(digest, &s.id, 0);
    if n == 0 {
        let mut c = banner(digest, &format!(" · stream: {} · empty", s.id));
        c.push_str(&format!(
            "# {} · no results\n\n{RESULT_MARK} none — {}\n\n",
            s.title, s.empty
        ));
        c.push_str(&s.footer);
        c.push_str("End of stream · 0 remaining.\n");
        out.insert(first.clone(), c);
        return first;
    }
    for (i, item) in s.items.iter().enumerate() {
        let mut c = banner(
            digest,
            &format!(" · stream: {} · position: {} of {n}", s.id, i + 1),
        );
        c.push_str(&format!("# {} · result {} of {n}\n\n", s.title, i + 1));
        c.push_str(item);
        c.push_str(&s.footer);
        if i + 1 < n {
            let next = cursor(digest, &s.id, i + 1);
            c.push_str(&format!(
                "Next: [{next}]({next}) · {} remaining after this card.\n",
                n - i - 1
            ));
        } else {
            c.push_str("End of stream · 0 remaining.\n");
        }
        out.insert(cursor(digest, &s.id, i), c);
    }
    first
}

/// Projected passages keep their words exactly; only an in-entry anchor link
/// is re-targeted at the entry file, since a card is a different document.
fn localise(text: &str, e: &Entry) -> String {
    text.replace("](#", &format!("]({}#", e.file))
}

fn identity_line(e: &Entry) -> String {
    format!(
        "{RESULT_MARK} `{}` · substantive revision {} · [{}]({}) · lifecycle {} · admission {}\n\n",
        e.id, e.revision, e.title, e.file, e.lifecycle, e.admission
    )
}

fn regroups(e: &Entry) -> String {
    let rows: Vec<String> = e
        .relations
        .iter()
        .filter(|r| r.is_regroup())
        .map(|r| localise(&r.row, e))
        .collect();
    if rows.is_empty() {
        return "### Regroup relations\n\nNone recorded in this entry.\n\n".to_owned();
    }
    format!(
        "### Regroup relations\n\n| Type | Target | Condition and reason |\n|---|---|---|\n{}\n\n",
        rows.join("\n")
    )
}

fn route_card(e: &Entry, tag: &str) -> String {
    let r = e
        .routes
        .iter()
        .find(|r| r.tag == tag)
        .map_or("", |r| r.text.as_str());
    format!(
        "{}### Route: {tag}\n\n{}\n\n### Boundary effect\n\n{}\n\n{}",
        identity_line(e),
        localise(r, e),
        localise(&e.boundary_effect, e),
        regroups(e)
    )
}

pub fn generate(c: &Catalogue) -> BTreeMap<String, String> {
    let (g, d) = (&c.guide, c.digest.as_str());
    let active: Vec<&Entry> = c.entries.iter().filter(|e| e.is_active()).collect();
    let fallback = format!("### Fallback\n\n{}\n\n", g.fallback);
    let mut out = BTreeMap::new();

    let mut index = banner(d, "");
    index.push_str("# Decomposition catalogue index\n\nClassify the entanglement with the definitions below, then open the kind-start card of each plausible kind in your recorded order. Read `guide.md` for the procedure. If no kind fits, record **unmapped**; it is a result, not a thirteenth kind.\n\n| Key | Classify here when… | Distinguish from… |\n|---|---|---|\n");
    for k in &g.kinds {
        index.push_str(&k.row);
        index.push('\n');
    }
    index.push_str("\nKind-start cards:\n\n");
    for k in &g.kinds {
        index.push_str(&format!("- [`{}`](kind-{}.md)\n", k.key, k.key));
    }
    out.insert("index.md".to_owned(), index);

    for k in &g.kinds {
        let question = format!(
            "Question `{}`, revision {}: {}\n\nObserve in the campaign: {}\n\n",
            k.key, k.revision, k.question, k.observe
        );
        let mut starts = Vec::new();
        for (label, observed) in [
            ("yes", Some(Answer::Yes)),
            ("no", Some(Answer::No)),
            ("unknown", None),
        ] {
            let items = active
                .iter()
                .filter(|e| {
                    e.routes
                        .iter()
                        .any(|r| r.tag == k.key && r.answer.admits(observed))
                })
                .map(|e| route_card(e, &k.key))
                .collect();
            let stream = Stream {
                id: format!("route/{}/{label}/q{}", k.key, k.revision),
                title: format!("`{}` · answer {label}", k.key),
                items,
                empty: format!("no active entry's `{}` route accepts this answer.", k.key),
                footer: format!("{question}{fallback}"),
            };
            let n = stream.items.len();
            starts.push((label, render_stream(d, &stream, &mut out), n));
        }
        let mut card = banner(d, "");
        card.push_str(&format!("# Kind `{}`\n\n| Key | Classify here when… | Distinguish from… |\n|---|---|---|\n{}\n\n{question}", k.key, k.row));
        card.push_str(&format!(
            "### Answer meanings\n\n{}\n\n### Streams\n\n",
            g.answers
        ));
        for (label, first, n) in starts {
            card.push_str(&format!(
                "- Answer {label}: [{first}]({first}) · {n} result(s)\n"
            ));
        }
        card.push('\n');
        card.push_str(&fallback);
        out.insert(format!("kind-{}.md", k.key), card);
    }

    // Signals: one card per exact (text, kind), entry links as provenance.
    let mut signals: BTreeMap<(String, String), Vec<&Entry>> = BTreeMap::new();
    for e in &active {
        for s in &e.signals {
            signals
                .entry((s.key.clone(), s.text.clone()))
                .or_default()
                .push(e);
        }
    }
    let signal_stream = Stream {
        id: "signals".to_owned(),
        title: "Signal".to_owned(),
        items: signals
            .iter()
            .map(|((key, text), es)| {
                let from: Vec<String> = es.iter().map(|e| format!("[`{}`]({})", e.id, e.file)).collect();
                format!(
                    "{RESULT_MARK} signal for [`{key}`](kind-{key}.md)\n\n{}\n\nA signal opens an inquiry into that kind, not a diagnosis. Provenance: {}.\n\n",
                    localise(text, es[0]),
                    from.join(", ")
                )
            })
            .collect(),
        empty: "no active entry records a signal.".to_owned(),
        footer: String::new(),
    };
    let inventory = Stream {
        id: "inventory".to_owned(),
        title: "Inventory".to_owned(),
        items: active.iter().map(|e| identity_line(e)).collect(),
        empty: "no active entry.".to_owned(),
        footer: String::new(),
    };
    let relations = Stream {
        id: "relations".to_owned(),
        title: "Relation".to_owned(),
        items: active
            .iter()
            .flat_map(|e| {
                e.relations.iter().map(move |r| {
                    format!(
                        "{RESULT_MARK} relation from [`{}`]({})\n\n| Type | Target | Condition and reason |\n|---|---|---|\n{}\n\nFollowing a target costs its own read; relations never apply a chain.\n\n",
                        e.id, e.file, localise(&r.row, e)
                    )
                })
            })
            .collect(),
        empty: "no active entry records a relation.".to_owned(),
        footer: String::new(),
    };
    let mut lookup = banner(d, "");
    lookup.push_str("# Opt-in lookup\n\nNot part of the default path: open only when deliberately requested. Each stream exposes one result per card; each card is one routing read (R). Exact keys resolve through `key-<id-or-alias>.md`; a missing key file is the charged empty notice.\n\n");
    for s in [&signal_stream, &inventory, &relations] {
        let n = s.items.len();
        let first = render_stream(d, s, &mut out);
        lookup.push_str(&format!(
            "- {}: [{first}]({first}) · {n} result(s)\n",
            s.title
        ));
    }
    out.insert("lookup.md".to_owned(), lookup);

    for e in &c.entries {
        let mut card = banner(d, "");
        if e.is_active() {
            card.push_str(&format!("# Exact key `{}`\n\n{}", e.id, identity_line(e)));
            for r in &e.routes {
                card.push_str(&format!(
                    "### Route: {}\n\n{}\n\n",
                    r.tag,
                    localise(&r.text, e)
                ));
            }
            card.push_str(&format!(
                "### Boundary effect\n\n{}\n\n{}{fallback}",
                localise(&e.boundary_effect, e),
                regroups(e)
            ));
            card.push_str("The full entry is one full read (F).\n");
        } else {
            card.push_str(&format!(
                "# Exact key `{}` · {} notice\n\n{RESULT_MARK} `{}` · substantive revision {} · lifecycle **{}** · admission {}\n\nThis identity is outside ordinary selection. A candidate is unadmitted synthesis; a retired entry keeps its identity for history. Read [{}]({}) only by deliberate request, as one full read (F) with capacity reserved. No other entry is substituted.\n",
                e.id, e.lifecycle, e.id, e.revision, e.lifecycle, e.admission, e.file, e.file
            ));
        }
        out.insert(format!("key-{}.md", e.id), card);
        for a in &e.aliases {
            let mut notice = banner(d, "");
            notice.push_str(&format!(
                "# Exact key `{}` · alias notice\n\n{RESULT_MARK} alias of `{}` · lifecycle {}\n\n“{a}” names the identity `{}`; open [key-{}.md](key-{}.md). An alias never substitutes a different contract.\n",
                key_slug(a), e.id, e.lifecycle, e.id, e.id, e.id
            ));
            out.insert(format!("key-{}.md", key_slug(a)), notice);
        }
    }
    out
}

/// Whether a file name belongs to the generated family, so that a stale view
/// left behind is reported rather than silently kept.
pub fn is_generated(name: &str) -> bool {
    name == "index.md"
        || name == "lookup.md"
        || (name.ends_with(".md")
            && (name.starts_with("kind-") || name.starts_with("key-") || name.starts_with("card-")))
}
