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
    let mut out = Vec::new();
    write_value(value, &mut out);
    out
}

fn write_value(value: &CanonValue, out: &mut Vec<u8>) {
    match value {
        CanonValue::String(s) => write_string(s, out),
        CanonValue::Array(items) => {
            out.push(b'[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_value(v, out);
            }
            out.push(b']');
        }
        CanonValue::Object(map) => {
            // RFC 8785 3.2.3: keys ordered by their UTF-16 code units (byte order for ASCII).
            let mut keys: Vec<(&String, &CanonValue)> = map.iter().collect();
            keys.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            out.push(b'{');
            for (i, (k, v)) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_string(k, out);
                out.push(b':');
                write_value(v, out);
            }
            out.push(b'}');
        }
    }
}

/// RFC 8785 3.2.2.2 (the ECMAScript `JSON.stringify` string form).
fn write_string(s: &str, out: &mut Vec<u8>) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    out.push(b'"');
    for &b in s.as_bytes() {
        match b {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            0x08 => out.extend_from_slice(b"\\b"),
            0x0c => out.extend_from_slice(b"\\f"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x00..=0x1f => {
                out.extend_from_slice(b"\\u00");
                out.push(HEX[usize::from(b >> 4)]);
                out.push(HEX[usize::from(b & 0x0f)]);
            }
            _ => out.push(b),
        }
    }
    out.push(b'"');
}
