//! The nesting bound of a value at the boundary
//! (`docs/specs/configuration-evaluation.md`, *Values at the boundary*). Each
//! language converts with a converter of its own, and every converter refuses
//! with [`Refused`] at the same depth.

use serde_json::Value;

/// How deep arrays and maps may nest. `serde_json` refuses to read a frame
/// nested past 128 levels, so a deeper value would break the protocol instead
/// of refusing at its location.
pub const MAX_DEPTH: usize = 100;

/// A value the converter refuses, with where it is and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The location, such as `result.args[2]`.
    pub path: String,
    pub reason: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

/// Refuse a JSON value that nests deeper than [`MAX_DEPTH`], at the location of
/// the first container past it. This is the bound of a converter for a value
/// that arrives as JSON, such as a file that `read_json` parsed.
pub fn check_depth(value: &Value, root: &str) -> Result<(), Refused> {
    fn walk(value: &Value, path: &mut String, depth: usize) -> Result<(), Refused> {
        let children: Box<dyn Iterator<Item = (String, &Value)>> = match value {
            Value::Array(items) => Box::new(
                items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| (format!("[{index}]"), item)),
            ),
            Value::Object(fields) => {
                Box::new(fields.iter().map(|(key, item)| (format!(".{key}"), item)))
            }
            _ => return Ok(()),
        };
        if depth >= MAX_DEPTH {
            return Err(Refused {
                path: path.clone(),
                reason: format!("the value nests deeper than {MAX_DEPTH} levels"),
            });
        }
        for (step, item) in children {
            let mark = path.len();
            path.push_str(&step);
            walk(item, path, depth + 1)?;
            path.truncate(mark);
        }
        Ok(())
    }
    walk(value, &mut root.to_owned(), 0)
}
