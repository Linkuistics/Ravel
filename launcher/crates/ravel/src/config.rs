//! The selected command that every configuration language returns, and the
//! refusal of a result over the protocol message bound.

use crate::limits::Limits;
use crate::refusal::{EXIT_REFUSED, Refusal, Stage};
use crate::selection::Marker;

/// The selected command: what `select` returned when it did not refuse. The
/// program and arguments are run as they are, each argument one whole word,
/// and the labels are the owner's for what they run.
#[derive(Debug)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub provider: String,
    pub model: String,
    /// The owner's effort label. A Lua harness route without an effort has
    /// none, and leaves it empty.
    pub effort: String,
    pub reason: String,
    /// The arguments with `<prompt>` in each place of the prompt, for the
    /// notice. Only a selection whose prompt Ravel places has them.
    pub shown: Option<Vec<String>>,
    /// The prompt markers that the arguments of a command route hold, each
    /// once, in the order of [`Marker`]. A harness route places its prompt
    /// through its adapter and holds none.
    pub markers: Vec<Marker>,
}

/// A result that exceeds the fixed protocol message bound is never truncated.
pub fn message_too_large(actual: Option<u64>, source: &str, limits: &Limits) -> Refusal {
    let bound = limits.message.value;
    let size = actual
        .map(|actual| format!("{actual} bytes"))
        .unwrap_or_else(|| "more".to_owned());
    Refusal::new(
        "message_too_large",
        Stage::Selection,
        EXIT_REFUSED,
        format!("the result of select in {source} encodes to {size} as a protocol message, over the fixed bound of {bound} bytes"),
        "return a smaller result, under 1 MiB of JSON with its arguments and the prompt among them; a harness can read a long prompt from a file an argument names; ravel never truncates a message to fit",
    ).source(source).bound(limits.message)
}
