//! RFC 8785 (JCS) canonical JSON over values with no number, bool or null (CANON K8 PJ).

use std::collections::BTreeMap;

/// A projected value: objects, arrays and strings only (CANON K8: no JSON number, `true`,
/// `false` or `null` is ever emitted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonValue {
    /// A JSON object; `canonical_json` orders its keys by UTF-16 code units (RFC 8785 3.2.3).
    Object(BTreeMap<String, CanonValue>),
    /// A JSON array, order kept.
    Array(Vec<CanonValue>),
    /// A JSON string.
    String(String),
}

/// The RFC 8785 serialisation of `value`: UTF-8, no whitespace, keys sorted, strings escaped
/// per RFC 8785 3.2.2.2.
pub fn canonical_json(value: &CanonValue) -> Vec<u8> {
    let _ = value;
    unimplemented!()
}
