//! The NDJSON record stream of `--format json`.

use lithos_protocol::{Diagnostic, Summary, Verdict};

/// One object of the stream.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// A diagnostic.
    Diagnostic(Diagnostic),
    /// The summary.
    Summary(Summary),
    /// A test verdict.
    Verdict(Verdict),
    /// Any other `"v": 1` object.
    Other(serde_json::Value),
}

/// A stream that is not `"v": 1` NDJSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamError(pub String);

/// Parse a stream.
///
/// # Errors
/// A line that is not a `"v": 1` object of a known shape.
pub fn parse_stream(bytes: &[u8]) -> Result<Vec<Record>, StreamError> {
    todo!("{}", bytes.len())
}
