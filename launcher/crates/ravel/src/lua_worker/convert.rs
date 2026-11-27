//! The one converter between Lua values and JSON
//! (`docs/specs/lua-configuration.md`, *Conversion at the boundary*).
//!
//! It reads every key of a table with a raw traversal, never reads `#` and
//! never trusts the order of `pairs`. A refusal therefore happens on every run,
//! and two runs that hold equal values write equal bytes. Each refusal names
//! the location of its value, such as `result.args[2]`. Lua indices count from
//! 1, as the script wrote them.

use std::collections::{BTreeMap, HashSet};

use mlua::{Lua, Table, Value as Lua_};
use serde_json::{Map, Number, Value};

pub use crate::config_worker::depth::{MAX_DEPTH, Refused};

/// The values that the converter recognises by identity.
#[derive(Clone)]
pub struct Kit {
    /// `ravel.null`.
    pub null: Table,
    /// `ravel.prompt`.
    pub prompt: Table,
    /// The metatable of a joined argument.
    pub joined: Table,
    /// The metatable of a refusal.
    pub refusal: Table,
    /// The metatable of a decision, which only `ravel.decide` sets.
    pub decision: Table,
    /// The index of each decision's checked snapshot in the worker's state,
    /// by decision, with weak keys. A script never reaches this table, so
    /// `rawset` on a decision changes nothing that the run reads.
    pub decisions: Table,
    /// The marks of `ravel.array` and `ravel.object`, by table, with weak keys.
    pub marks: Table,
}

/// The type a place gives an empty table, or that a mark gives a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Array,
    Object,
}

impl Kit {
    /// The mark of `table`, if it has one.
    pub fn mark(&self, table: &Table) -> Option<Shape> {
        match self.marks.raw_get::<Lua_>(table.clone()).ok()? {
            Lua_::String(text) if text.as_bytes() == b"array".as_slice() => Some(Shape::Array),
            Lua_::String(text) if text.as_bytes() == b"object".as_slice() => Some(Shape::Object),
            _ => None,
        }
    }

    pub fn set_mark(&self, table: &Table, shape: Shape) -> mlua::Result<()> {
        let name = match shape {
            Shape::Array => "array",
            Shape::Object => "object",
        };
        self.marks.raw_set(table.clone(), name)
    }

    fn has_metatable(table: &Table, metatable: &Table) -> bool {
        table
            .metatable()
            .is_some_and(|found| found.to_pointer() == metatable.to_pointer())
    }

    pub fn is_null(&self, value: &Lua_) -> bool {
        matches!(value, Lua_::Table(table) if table.to_pointer() == self.null.to_pointer())
    }

    pub fn is_prompt(&self, value: &Lua_) -> bool {
        matches!(value, Lua_::Table(table) if table.to_pointer() == self.prompt.to_pointer())
    }

    pub fn is_joined(&self, value: &Lua_) -> bool {
        matches!(value, Lua_::Table(table) if Self::has_metatable(table, &self.joined))
    }

    pub fn is_refusal(&self, value: &Lua_) -> bool {
        matches!(value, Lua_::Table(table) if Self::has_metatable(table, &self.refusal))
    }

    /// The index of the snapshot of a decision that this evaluation made.
    pub fn decision(&self, value: &Lua_) -> Option<usize> {
        match value {
            Lua_::Table(table) if Self::has_metatable(table, &self.decision) => {
                match self.decisions.raw_get::<Lua_>(table.clone()).ok()? {
                    Lua_::Integer(index) => usize::try_from(index).ok(),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// What the converter may meet at a place, beyond plain data.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    /// The type an empty table takes here.
    pub empty: Option<Shape>,
    /// Whether `ravel.prompt` and a joined argument may stand here: only in the
    /// `args` of a command route.
    pub prompt: bool,
}

/// A short name of a Lua value's type, for a refusal.
pub fn type_name(value: &Lua_) -> &'static str {
    match value {
        Lua_::Nil => "nil",
        Lua_::Boolean(_) => "a boolean",
        Lua_::Integer(_) => "an integer",
        Lua_::Number(_) => "a float",
        Lua_::String(_) => "a string",
        Lua_::Table(_) => "a table",
        Lua_::Function(_) => "a function",
        Lua_::Thread(_) => "a thread",
        Lua_::LightUserData(_) | Lua_::UserData(_) => "a userdata",
        Lua_::Error(_) => "an error",
        _ => "another value",
    }
}

/// The JSON form of `value`, whose location is `root` in a refusal.
pub fn to_json(kit: &Kit, value: &Lua_, root: &str, place: Place) -> Result<Value, Refused> {
    let mut walk = Walk {
        kit,
        path: root.to_owned(),
        open: HashSet::new(),
    };
    walk.convert(value, place, 0)
}

struct Walk<'a> {
    kit: &'a Kit,
    path: String,
    /// The tables on the way down, to refuse a table that contains itself.
    open: HashSet<usize>,
}

impl Walk<'_> {
    fn refuse(&self, reason: impl Into<String>) -> Refused {
        Refused {
            path: self.path.clone(),
            reason: reason.into(),
        }
    }

    fn convert(&mut self, value: &Lua_, place: Place, depth: usize) -> Result<Value, Refused> {
        match value {
            Lua_::Boolean(flag) => Ok(Value::Bool(*flag)),
            Lua_::Integer(integer) => Ok(Value::from(*integer)),
            Lua_::Number(float) => Number::from_f64(*float)
                .map(Value::Number)
                .ok_or_else(|| self.refuse(format!("the float {float} is not finite"))),
            Lua_::String(text) => text
                .to_str()
                .map(|text| Value::String(text.to_owned()))
                .map_err(|_| self.refuse("the string is not UTF-8")),
            Lua_::Table(table) => {
                if self.kit.is_null(value) {
                    return Ok(Value::Null);
                }
                if self.kit.is_prompt(value) || self.kit.is_joined(value) {
                    if place.prompt {
                        return self.prompt_part(value);
                    }
                    return Err(self.refuse(
                        "ravel.prompt and a joined argument stand only in the args of a command route",
                    ));
                }
                if self.kit.is_refusal(value) {
                    return Err(self.refuse("a refusal is no data"));
                }
                self.table(table, place, depth)
            }
            other => Err(self.refuse(format!("{} cannot cross to JSON", type_name(other)))),
        }
    }

    /// `ravel.prompt` or a joined argument, as the selection document writes it.
    fn prompt_part(&self, value: &Lua_) -> Result<Value, Refused> {
        if self.kit.is_prompt(value) {
            return Ok(serde_json::json!({ "ravelPrompt": true }));
        }
        let Lua_::Table(table) = value else {
            return Err(self.refuse("a joined argument is a table"));
        };
        let parts = joined_parts(self.kit, table).map_err(|why| self.refuse(why))?;
        Ok(serde_json::json!({ "ravelJoin": parts }))
    }

    fn table(&mut self, table: &Table, place: Place, depth: usize) -> Result<Value, Refused> {
        if depth >= MAX_DEPTH {
            return Err(self.refuse(format!("the value nests deeper than {MAX_DEPTH} levels")));
        }
        let pointer = table.to_pointer() as usize;
        if !self.open.insert(pointer) {
            return Err(self.refuse("the table contains itself"));
        }
        let converted = self.entries(table, place, depth);
        self.open.remove(&pointer);
        converted
    }

    fn entries(&mut self, table: &Table, place: Place, depth: usize) -> Result<Value, Refused> {
        let mut integers: BTreeMap<i64, Lua_> = BTreeMap::new();
        let mut strings: BTreeMap<String, Lua_> = BTreeMap::new();
        for pair in table.pairs::<Lua_, Lua_>() {
            let (key, item) = pair.map_err(|error| self.refuse(error.to_string()))?;
            match key {
                Lua_::Integer(index) => {
                    integers.insert(index, item);
                }
                Lua_::String(text) => {
                    let text = text
                        .to_str()
                        .map_err(|_| self.refuse("a key is not UTF-8"))?
                        .to_owned();
                    strings.insert(text, item);
                }
                Lua_::Number(float) => {
                    return Err(self.refuse(format!("the float key {float} is no JSON key")));
                }
                other => {
                    return Err(self.refuse(format!("{} is no JSON key", type_name(&other))));
                }
            }
        }
        let mark = self.kit.mark(table);
        let shape = match (integers.is_empty(), strings.is_empty()) {
            (false, false) => {
                return Err(self.refuse("its keys mix integers and strings"));
            }
            (false, true) => Shape::Array,
            (true, false) => Shape::Object,
            (true, true) => mark.or(place.empty).ok_or_else(|| {
                self.refuse(
                    "an empty table needs a type: mark it with ravel.array() or ravel.object()",
                )
            })?,
        };
        if let Some(mark) = mark.filter(|mark| *mark != shape) {
            return Err(self.refuse(format!(
                "the table is marked as {} but holds the keys of {}",
                shape_name(mark),
                shape_name(shape)
            )));
        }
        // The prompt may stand in the elements of a place that allows it, the
        // `args` of a command route, and nowhere deeper.
        let inner = Place {
            empty: None,
            prompt: false,
        };
        let element = Place {
            empty: None,
            prompt: place.prompt,
        };
        match shape {
            Shape::Array => {
                let mut items = Vec::with_capacity(integers.len());
                for (expected, (index, item)) in (1i64..).zip(&integers) {
                    if *index != expected {
                        return Err(self.refuse(format!(
                            "its integer keys must run from 1 without a hole, but key {expected} \
                             is missing"
                        )));
                    }
                    let mark = self.path.len();
                    self.path.push_str(&format!("[{index}]"));
                    items.push(self.convert(item, element, depth + 1)?);
                    self.path.truncate(mark);
                }
                Ok(Value::Array(items))
            }
            Shape::Object => {
                let mut fields = Map::new();
                for (key, item) in &strings {
                    let mark = self.path.len();
                    self.path.push('.');
                    self.path.push_str(key);
                    fields.insert(key.clone(), self.convert(item, inner, depth + 1)?);
                    self.path.truncate(mark);
                }
                Ok(Value::Object(fields))
            }
        }
    }
}

fn shape_name(shape: Shape) -> &'static str {
    match shape {
        Shape::Array => "an array",
        Shape::Object => "an object",
    }
}

/// The parts of a joined argument, in order: strings and `{"ravelPrompt": true}`.
pub fn joined_parts(kit: &Kit, joined: &Table) -> Result<Vec<Value>, String> {
    let parts: Table = joined
        .raw_get("parts")
        .map_err(|_| "a joined argument has no parts".to_owned())?;
    let mut out = Vec::new();
    for index in 1..=parts.raw_len() {
        let part: Lua_ = parts.raw_get(index).map_err(|error| error.to_string())?;
        if kit.is_prompt(&part) {
            out.push(serde_json::json!({ "ravelPrompt": true }));
        } else if let Lua_::String(text) = part {
            let text = text
                .to_str()
                .map_err(|_| "a part of a joined argument is not UTF-8".to_owned())?;
            out.push(Value::String(text.to_owned()));
        } else {
            return Err(
                "a joined argument holds a part that is neither a string nor ravel.prompt"
                    .to_owned(),
            );
        }
    }
    Ok(out)
}

/// The Lua form of `value`. `null` becomes `ravel.null`, and every array and
/// object is marked, so that an empty one keeps its type.
pub fn from_json(lua: &Lua, kit: &Kit, value: &Value) -> mlua::Result<Lua_> {
    Ok(match value {
        Value::Null => Lua_::Table(kit.null.clone()),
        Value::Bool(flag) => Lua_::Boolean(*flag),
        Value::Number(number) => match number.as_i64() {
            Some(integer) => Lua_::Integer(integer),
            None => Lua_::Number(number.as_f64().unwrap_or(f64::NAN)),
        },
        Value::String(text) => Lua_::String(lua.create_string(text)?),
        Value::Array(items) => {
            let table = lua.create_table()?;
            for (index, item) in items.iter().enumerate() {
                table.raw_set(index + 1, from_json(lua, kit, item)?)?;
            }
            kit.set_mark(&table, Shape::Array)?;
            Lua_::Table(table)
        }
        Value::Object(fields) => {
            let table = lua.create_table()?;
            for (key, item) in fields {
                table.raw_set(key.as_str(), from_json(lua, kit, item)?)?;
            }
            kit.set_mark(&table, Shape::Object)?;
            Lua_::Table(table)
        }
    })
}
