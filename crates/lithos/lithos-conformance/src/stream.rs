//! The NDJSON record stream of `--format json` (lithos 10.1, Machine output; decision Q160).
//!
//! Every non-blank line is one JSON object with `"v": 1`. An object with `code` is a diagnostic,
//! one with `summary` the summary, one with `verdict` a test verdict; any other `"v": 1` object
//! is kept as [`Record::Other`]. A line that does not decode is an error, never skipped: a
//! malformed stream must fail a case, not pass it.

use std::fmt;

use lithos_protocol::{Diagnostic, STREAM_VERSION, Summary, Verdict};
use serde_json::Value;

/// One object of the stream.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// A diagnostic object.
    Diagnostic(Diagnostic),
    /// The summary object.
    Summary(Summary),
    /// A test verdict object.
    Verdict(Verdict),
    /// Any other `"v": 1` object (a release summary, a kind this runner does not judge).
    Other(Value),
}

/// Why a stream is not a `"v": 1` NDJSON record stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamError(pub String);

impl fmt::Display for StreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StreamError {}

/// Decode one object into its typed record.
fn typed<T: serde::de::DeserializeOwned>(line: usize, value: Value) -> Result<T, StreamError> {
    serde_json::from_value(value).map_err(|e| StreamError(format!("line {line}: {e}")))
}

/// Parse a whole stream; blank lines are skipped.
///
/// # Errors
/// A line that is not UTF-8 JSON, not an object, not `"v": 1`, or an object whose marking key
/// (`code`, `summary`, `verdict`) is present but whose fields do not decode.
pub fn parse_stream(bytes: &[u8]) -> Result<Vec<Record>, StreamError> {
    let text = std::str::from_utf8(bytes).map_err(|e| StreamError(format!("not UTF-8: {e}")))?;
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let value: Value =
            serde_json::from_str(line).map_err(|e| StreamError(format!("line {n}: {e}")))?;
        let Value::Object(map) = &value else {
            return Err(StreamError(format!("line {n}: not a JSON object")));
        };
        if map.get("v").and_then(Value::as_u64) != Some(u64::from(STREAM_VERSION)) {
            return Err(StreamError(format!(
                "line {n}: missing or unknown \"v\" (want {STREAM_VERSION})"
            )));
        }
        let record = if map.contains_key("code") {
            Record::Diagnostic(typed(n, value)?)
        } else if map.contains_key("summary") {
            Record::Summary(typed(n, value)?)
        } else if map.contains_key("verdict") {
            Record::Verdict(typed(n, value)?)
        } else {
            Record::Other(value)
        };
        out.push(record);
    }
    Ok(out)
}
