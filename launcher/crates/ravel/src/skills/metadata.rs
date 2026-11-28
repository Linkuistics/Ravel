//! The metadata form of a skill: the optional front matter, read as one YAML
//! 1.2 document whose top level is a mapping
//! (docs/specs/skill-discovery.md#the-metadata-form).
//!
//! Ravel builds the value from the parser's events itself. It can then refuse
//! an anchor, an alias, a tag and a repeated key, which a general loader would
//! accept. A plain scalar takes its type from the YAML 1.2 core schema, so
//! `description: 12` is an integer and not a string
//! (https://yaml.org/spec/1.2.2/#1032-tag-resolution).

use saphyr_parser::{Event, Parser, ScalarStyle};

/// The most bytes that the front matter of one skill holds.
pub const FRONT_MATTER_BYTES: usize = 65_536;

/// A skill file split at its front matter.
#[derive(Debug, PartialEq, Eq)]
pub struct Split<'a> {
    /// The YAML text between the two marker lines, or `None` when the first
    /// line is not `---`.
    pub front: Option<&'a str>,
    /// The text after the closing marker line, or the whole file.
    pub body: &'a str,
}

/// Split `text` at its front matter. The first line `---` opens it, and the
/// next line `---` closes it. A line may end with `\r\n`.
pub fn split(text: &str) -> Result<Split<'_>, String> {
    let Some((first, rest)) = line(text) else {
        return Ok(Split {
            front: None,
            body: text,
        });
    };
    if first != "---" {
        return Ok(Split {
            front: None,
            body: text,
        });
    }
    let mut offset = 0;
    let mut remaining = rest;
    while let Some((current, after)) = line(remaining) {
        if current == "---" {
            return Ok(Split {
                front: Some(&rest[..offset]),
                body: after,
            });
        }
        offset += remaining.len() - after.len();
        remaining = after;
    }
    Err("opens front matter with --- but has no closing line ---".to_owned())
}

/// The first line of `text` without its line ending, and the text after it.
/// `None` for empty text.
fn line(text: &str) -> Option<(&str, &str)> {
    if text.is_empty() {
        return None;
    }
    let (line, rest) = match text.find('\n') {
        Some(end) => (&text[..end], &text[end + 1..]),
        None => (text, ""),
    };
    Some((line.strip_suffix('\r').unwrap_or(line), rest))
}

/// A YAML node of the front matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Scalar {
        text: String,
        /// Whether the scalar is plain, so that the core schema resolves its
        /// type. A quoted or block scalar is always a string.
        plain: bool,
    },
    Sequence(Vec<Node>),
    /// The pairs in their written order. No key repeats.
    Mapping(Vec<(String, Node)>),
}

impl Node {
    /// The string of a scalar that the core schema resolves to a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::Scalar { text, plain } if !plain || scalar_type(text) == "string" => Some(text),
            _ => None,
        }
    }

    /// The integer of a plain scalar that the core schema resolves to a
    /// decimal integer.
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Node::Scalar { text, plain: true } if scalar_type(text) == "integer" => {
                text.parse().ok()
            }
            _ => None,
        }
    }

    /// The YAML type of the node with its article, such as "an integer".
    pub fn kind(&self) -> String {
        let name = match self.type_name() {
            "null" => "null value",
            name => name,
        };
        let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        format!("{article} {name}")
    }

    /// The YAML type of the node, as a report names it.
    pub fn type_name(&self) -> &'static str {
        match self {
            Node::Scalar { plain: false, .. } => "string",
            Node::Scalar { text, plain: true } => scalar_type(text),
            Node::Sequence(_) => "sequence",
            Node::Mapping(_) => "mapping",
        }
    }
}

/// The core-schema type of a plain scalar: null, boolean, integer, float or
/// string. An octal or hexadecimal integer counts as an integer too.
fn scalar_type(text: &str) -> &'static str {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return "null",
        "true" | "True" | "TRUE" | "false" | "False" | "FALSE" => return "boolean",
        ".nan" | ".NaN" | ".NAN" => return "float",
        _ => {}
    }
    let unsigned = text
        .strip_prefix('+')
        .or_else(|| text.strip_prefix('-'))
        .unwrap_or(text);
    let digits = |text: &str, radix: u32| {
        !text.is_empty() && text.chars().all(|digit| digit.is_digit(radix))
    };
    if digits(unsigned, 10) {
        return "integer";
    }
    if unsigned.len() == text.len()
        && (text.strip_prefix("0o").is_some_and(|rest| digits(rest, 8))
            || text.strip_prefix("0x").is_some_and(|rest| digits(rest, 16)))
    {
        return "integer";
    }
    if matches!(unsigned, ".inf" | ".Inf" | ".INF") || float(unsigned) {
        return "float";
    }
    "string"
}

/// `(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?`, without its sign.
fn float(text: &str) -> bool {
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], Some(&text[at + 1..])),
        None => (text, None),
    };
    let digits = |text: &str| text.chars().all(|digit| digit.is_ascii_digit());
    let mantissa_ok = match mantissa.split_once('.') {
        Some(("", fraction)) => !fraction.is_empty() && digits(fraction),
        Some((whole, fraction)) => !whole.is_empty() && digits(whole) && digits(fraction),
        None => !mantissa.is_empty() && digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|exponent| {
        let exponent = exponent
            .strip_prefix('+')
            .or_else(|| exponent.strip_prefix('-'))
            .unwrap_or(exponent);
        !exponent.is_empty() && digits(exponent)
    });
    mantissa_ok && exponent_ok
}

/// Read `front` as one YAML document whose top level is a mapping.
pub fn parse(front: &str) -> Result<Vec<(String, Node)>, String> {
    if front.len() > FRONT_MATTER_BYTES {
        return Err(format!(
            "has front matter of {} bytes, more than the bound of {FRONT_MATTER_BYTES} bytes",
            front.len()
        ));
    }
    let mut builder = Builder {
        stack: Vec::new(),
        root: None,
        documents: 0,
    };
    for event in Parser::new_from_str(front) {
        let (event, _) = event.map_err(|error| {
            let mark = error.marker();
            format!(
                "has front matter that is not YAML: {} at line {} column {} of the front matter",
                error.info(),
                mark.line(),
                mark.col() + 1
            )
        })?;
        builder.event(event)?;
    }
    match builder.root {
        Some(Node::Mapping(pairs)) => Ok(pairs),
        Some(node) => Err(format!(
            "has front matter whose top level is {}, not a mapping",
            node.kind()
        )),
        None => Err("has empty front matter, which is not a mapping".to_owned()),
    }
}

/// A node under construction: a sequence, or a mapping with its pending key.
enum Open {
    Sequence(Vec<Node>),
    Mapping {
        pairs: Vec<(String, Node)>,
        key: Option<String>,
    },
}

struct Builder {
    stack: Vec<Open>,
    root: Option<Node>,
    documents: usize,
}

impl Builder {
    fn event(&mut self, event: Event<'_>) -> Result<(), String> {
        match event {
            Event::Nothing | Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => Ok(()),
            Event::DocumentStart(_) => {
                self.documents += 1;
                if self.documents > 1 {
                    return Err("has front matter with more than one YAML document".to_owned());
                }
                Ok(())
            }
            Event::Alias(_) => Err("has front matter that uses an alias".to_owned()),
            Event::Scalar(text, style, anchor, tag) => {
                plain_node(anchor, tag.is_some())?;
                self.node(Node::Scalar {
                    text: text.into_owned(),
                    plain: style == ScalarStyle::Plain,
                })
            }
            Event::SequenceStart(anchor, tag) => {
                plain_node(anchor, tag.is_some())?;
                self.open(Open::Sequence(Vec::new()))
            }
            Event::MappingStart(anchor, tag) => {
                plain_node(anchor, tag.is_some())?;
                self.open(Open::Mapping {
                    pairs: Vec::new(),
                    key: None,
                })
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let node = match self.stack.pop() {
                    Some(Open::Sequence(items)) => Node::Sequence(items),
                    Some(Open::Mapping { pairs, .. }) => Node::Mapping(pairs),
                    None => return Err("has front matter that ends a node twice".to_owned()),
                };
                self.node(node)
            }
        }
    }

    /// A mapping in key position cannot become a key, so it refuses here.
    fn open(&mut self, open: Open) -> Result<(), String> {
        if let Some(Open::Mapping { key: None, .. }) = self.stack.last() {
            return Err("has front matter with a key that is not a scalar".to_owned());
        }
        self.stack.push(open);
        Ok(())
    }

    /// Place a complete node in its parent, or make it the root.
    fn node(&mut self, node: Node) -> Result<(), String> {
        match self.stack.last_mut() {
            None => {
                self.root = Some(node);
                Ok(())
            }
            Some(Open::Sequence(items)) => {
                items.push(node);
                Ok(())
            }
            Some(Open::Mapping { pairs, key }) => match key.take() {
                Some(name) => {
                    pairs.push((name, node));
                    Ok(())
                }
                None => {
                    let Node::Scalar { text, .. } = node else {
                        return Err("has front matter with a key that is not a scalar".to_owned());
                    };
                    if pairs.iter().any(|(known, _)| *known == text) {
                        return Err(format!("has front matter that repeats the key {text:?}"));
                    }
                    *key = Some(text);
                    Ok(())
                }
            },
        }
    }
}

/// Refuse a node with an anchor or a tag. The parser numbers anchors from 1,
/// and 0 is no anchor.
fn plain_node(anchor: usize, tagged: bool) -> Result<(), String> {
    if anchor != 0 {
        return Err("has front matter that uses an anchor".to_owned());
    }
    if tagged {
        return Err("has front matter that uses a tag".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar(text: &str, plain: bool) -> Node {
        Node::Scalar {
            text: text.to_owned(),
            plain,
        }
    }

    #[test]
    fn a_file_without_an_opening_line_has_no_front_matter() {
        for text in ["", "# Title\n", "--- \nx\n---\n", "text\n---\n"] {
            assert_eq!(
                split(text).unwrap(),
                Split {
                    front: None,
                    body: text
                }
            );
        }
    }

    #[test]
    fn the_front_matter_ends_at_the_next_marker_line() {
        let split = split("---\r\na: 1\nb: 2\r\n---\r\n# Body\n").unwrap();
        assert_eq!(split.front, Some("a: 1\nb: 2\r\n"));
        assert_eq!(split.body, "# Body\n");
        assert_eq!(super::split("---\n---").unwrap().front, Some(""));
        assert!(
            super::split("---\na: 1\n")
                .unwrap_err()
                .contains("no closing line")
        );
    }

    #[test]
    fn a_mapping_keeps_its_order_and_each_scalar_its_style() {
        let pairs = parse(
            "description: >\n  Folded\n  text.\nname: x\nhooks:\n  reply:\n    run: [a, 'b']\n",
        )
        .unwrap();
        assert_eq!(
            pairs[0],
            ("description".into(), scalar("Folded text.\n", false))
        );
        assert_eq!(pairs[1], ("name".into(), scalar("x", true)));
        assert_eq!(
            pairs[2].1,
            Node::Mapping(vec![(
                "reply".into(),
                Node::Mapping(vec![(
                    "run".into(),
                    Node::Sequence(vec![scalar("a", true), scalar("b", false)])
                )])
            )])
        );
    }

    #[test]
    fn the_core_schema_types_each_plain_scalar() {
        for (text, kind) in [
            ("", "null"),
            ("~", "null"),
            ("NULL", "null"),
            ("True", "boolean"),
            ("false", "boolean"),
            ("12", "integer"),
            ("-3", "integer"),
            ("0o17", "integer"),
            ("0xFF", "integer"),
            ("1.5", "float"),
            (".5", "float"),
            ("1e3", "float"),
            ("-.inf", "float"),
            (".NaN", "float"),
            ("yes", "string"),
            ("1.2.3", "string"),
            ("0x", "string"),
            ("12a", "string"),
        ] {
            assert_eq!(scalar_type(text), kind, "{text:?}");
        }
        assert_eq!(scalar("12", false).as_str(), Some("12"));
        assert_eq!(scalar("12", true).as_str(), None);
        assert_eq!(scalar("12", true).as_integer(), Some(12));
        assert_eq!(scalar("12", false).as_integer(), None);
    }

    #[test]
    fn anchors_aliases_tags_repeated_keys_and_other_shapes_refuse() {
        for (front, what) in [
            ("a: &x 1\nb: *x\n", "anchor"),
            ("a: !!str 1\n", "tag"),
            ("a: !custom 1\n", "tag"),
            ("a: 1\na: 2\n", "repeats the key \"a\""),
            ("a: 1\n'a': 2\n", "repeats the key \"a\""),
            ("? [a]\n: 1\n", "not a scalar"),
            ("? {a: 1}\n: 1\n", "not a scalar"),
            ("- a\n", "a sequence, not a mapping"),
            ("text\n", "a string, not a mapping"),
            ("", "empty front matter"),
            ("a: [\n", "not YAML"),
            ("a: 1\n---\nb: 2\n", "more than one"),
        ] {
            let error = parse(front).unwrap_err();
            assert!(error.contains(what), "{front:?}: {error}");
        }
    }

    #[test]
    fn the_front_matter_bound_passes_at_its_value() {
        let at = format!("a: {}\n", "x".repeat(FRONT_MATTER_BYTES - 4));
        assert_eq!(at.len(), FRONT_MATTER_BYTES);
        assert!(parse(&at).is_ok());
        let over = format!("a: {}\n", "x".repeat(FRONT_MATTER_BYTES - 3));
        assert!(parse(&over).unwrap_err().contains("more than the bound"));
    }
}
