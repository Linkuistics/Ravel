//! Regenerate and check the decomposition catalogue's navigation views.
//!
//! The catalogue's contract is `docs/specs/decomposition-catalogue.md`
//! (Navigation and generated views; Validation seams). Its reasoning is plain
//! Markdown and stays usable with this crate absent: the crate only projects
//! the guide and entries into one-result cards and refuses a view, header or
//! index that disagrees with them. Presence checks cannot decide that a
//! precondition is true or a contrast discriminating; that remains a semantic
//! admission read.

pub mod model;
pub mod views;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use model::Problem;
use model::{parse_entry, parse_guide, GUIDE};
use views::{digest_inputs, generate, is_generated, validate, Catalogue, RESULT_MARK};

/// The catalogue's home, relative to the design pack's folder, `skills/design/`.
pub const DEFAULT_DIR: &str = "plugins/design/craft/decomposition-design/references/catalogue";

#[derive(Debug)]
pub enum Failure {
    Io(PathBuf, io::Error),
    Problems(Vec<Problem>),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(p, e) => write!(f, "{}: {e}", p.display()),
            Self::Problems(ps) => {
                for p in ps {
                    writeln!(f, "{p}")?;
                }
                write!(f, "{} problem(s)", ps.len())
            }
        }
    }
}

fn read_dir(dir: &Path) -> Result<Files, Failure> {
    let mut files = BTreeMap::new();
    let listing = fs::read_dir(dir).map_err(|e| Failure::Io(dir.to_owned(), e))?;
    for item in listing {
        let item = item.map_err(|e| Failure::Io(dir.to_owned(), e))?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            let text = fs::read_to_string(item.path()).map_err(|e| Failure::Io(item.path(), e))?;
            files.insert(name, text);
        }
    }
    Ok(files)
}

/// Every `.md` file in the catalogue directory, by name.
pub type Files = BTreeMap<String, String>;

/// A parsed catalogue, the views its inputs produce, and what is on disk.
pub struct Built {
    pub catalogue: Catalogue,
    pub views: Files,
    pub files: Files,
}

/// Parse and validate the authored sources, producing the expected views.
pub fn build(dir: &Path) -> Result<Built, Failure> {
    let files = read_dir(dir)?;
    let sources: BTreeMap<String, String> = files
        .iter()
        .filter(|(n, _)| n.as_str() == GUIDE || (n.starts_with("entry-") && n.ends_with(".md")))
        .map(|(n, t)| (n.clone(), t.clone()))
        .collect();
    let mut problems = Vec::new();
    let guide = match sources.get(GUIDE) {
        None => {
            return Err(Failure::Problems(vec![Problem::new(
                GUIDE,
                "the catalogue has no guide",
            )]))
        }
        Some(t) => parse_guide(t).map_err(Failure::Problems)?,
    };
    let mut entries = Vec::new();
    for (name, text) in sources.iter().filter(|(n, _)| n.starts_with("entry-")) {
        match parse_entry(name, text) {
            Ok(e) => entries.push(e),
            Err(ps) => problems.extend(ps),
        }
    }
    problems.extend(validate(&guide, &entries, &files));
    if !problems.is_empty() {
        return Err(Failure::Problems(problems));
    }
    entries.sort_by(|a, b| a.id.cmp(&b.id));
    let catalogue = Catalogue {
        guide,
        entries,
        digest: digest_inputs(&sources),
    };
    let views = generate(&catalogue);
    Ok(Built {
        catalogue,
        views,
        files,
    })
}

/// Write the views, removing generated files the current inputs no longer
/// produce. Authored files are never touched.
pub fn write(dir: &Path) -> Result<usize, Failure> {
    let Built { views, files, .. } = build(dir)?;
    for name in files
        .keys()
        .filter(|n| is_generated(n) && !views.contains_key(*n))
    {
        let p = dir.join(name);
        fs::remove_file(&p).map_err(|e| Failure::Io(p, e))?;
    }
    for (name, text) in &views {
        let p = dir.join(name);
        if files.get(name) != Some(text) {
            fs::write(&p, text).map_err(|e| Failure::Io(p, e))?;
        }
    }
    Ok(views.len())
}

fn links(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("](").filter_map(move |(i, _)| {
        let rest = &text[i + 2..];
        rest.find(')').map(|e| &rest[..e])
    })
}

/// Check the views on disk against the authored sources. Structural defects
/// are named before the byte comparison, so a second result in one card or a
/// dangling cursor reads as what it is rather than as a bare mismatch.
pub fn check(dir: &Path) -> Result<usize, Failure> {
    let Built {
        catalogue,
        views,
        files,
    } = build(dir)?;
    let mut problems = Vec::new();
    for (name, text) in files.iter().filter(|(n, _)| is_generated(n)) {
        let p = |m: String| Problem::new(name, m);
        let results = text.lines().filter(|l| l.starts_with(RESULT_MARK)).count();
        let one = name.starts_with("card-") || name.starts_with("key-");
        if one && results != 1 {
            problems.push(p(format!(
                "a one-result resource exposes {results} results"
            )));
        }
        if !one && results != 0 {
            problems.push(p(format!(
                "a navigation page carries {results} entry results; it must contain no entry menu"
            )));
        }
        let stamp = format!("input-digest: {}", catalogue.digest);
        if !text.contains(&stamp) {
            problems.push(p(
                "stale view: its input digest is not the current one; regenerate".to_owned(),
            ));
        }
        for target in links(text) {
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            if file.is_empty() || file.contains("://") {
                continue;
            }
            match files.get(file) {
                None => problems.push(p(format!(
                    "stale cursor or broken link: `{target}` does not exist"
                ))),
                Some(t) if !anchor.is_empty() && !model::anchors(t).contains(anchor) => {
                    problems.push(p(format!("broken link: anchor `{target}` does not exist")));
                }
                Some(_) => {}
            }
        }
        match views.get(name) {
            None => problems.push(p(
                "stale view: the current inputs do not produce this file".to_owned()
            )),
            Some(expected) if expected != text => {
                let line = expected.lines().zip(text.lines()).position(|(a, b)| a != b);
                problems.push(p(format!(
                    "view disagrees with its entries or guide (first difference at line {}); regenerate",
                    line.map_or_else(|| "end".to_owned(), |l| (l + 1).to_string())
                )));
            }
            Some(_) => {}
        }
    }
    for name in views.keys().filter(|n| !files.contains_key(*n)) {
        problems.push(Problem::new(name, "missing view: regenerate"));
    }
    if problems.is_empty() {
        Ok(views.len())
    } else {
        Err(Failure::Problems(problems))
    }
}
