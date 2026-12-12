//! The CANON K7 semantic-hash S-expression: the K7 Tag table leaves and nodes, the byte
//! encoding `enc` (S-Q281) and `hash = sha256(lp("lithos.k7.sexp") enc(root))`.

use std::fmt;

use crate::sha256::{Sha256, sha256};

/// The K7 domain tag.
pub const K7_DOMAIN_TAG: &str = "lithos.k7.sexp";

/// The leaf tags of the K7 Tag table; every other tag (including `rule:<production>`) is a node.
pub const LEAF_TAGS: [&str; 14] = [
    "num", "dim", "kind", "unit", "path", "name", "str", "bits", "kw", "op", "subject", "date",
    "nil", "tok",
];

/// Whether `tag` is a leaf tag of the K7 Tag table.
pub fn is_leaf_tag(tag: &str) -> bool {
    LEAF_TAGS.contains(&tag)
}

/// A K7 S-expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sexp {
    /// `enc = 0x4C lp(tag) lp(payload)`.
    Leaf {
        /// An ASCII leaf tag.
        tag: String,
        /// The payload, UTF-8 with no normalisation.
        payload: String,
    },
    /// `enc = 0x4E lp(tag) u64_le(n) enc(c1) .. enc(cn)`.
    Node {
        /// An ASCII node tag.
        tag: String,
        /// The children in source order.
        children: Vec<Sexp>,
    },
}

/// A text S-expression that does not read (the vector notation, `(bin (op "+") ..)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SexpTextError {
    /// Byte offset of the fault.
    pub at: usize,
    /// What was wrong.
    pub what: &'static str,
}

impl fmt::Display for SexpTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "s-expression text invalid at byte {}: {}",
            self.at, self.what
        )
    }
}

impl std::error::Error for SexpTextError {}

impl Sexp {
    /// A leaf.
    pub fn leaf(tag: &str, payload: &str) -> Sexp {
        Sexp::Leaf {
            tag: tag.to_owned(),
            payload: payload.to_owned(),
        }
    }

    /// A node.
    pub fn node(tag: &str, children: Vec<Sexp>) -> Sexp {
        Sexp::Node {
            tag: tag.to_owned(),
            children,
        }
    }

    /// The K7 byte encoding `enc`.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_into(&mut out);
        out
    }

    fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            Sexp::Leaf { tag, payload } => {
                out.push(0x4C);
                lp(tag.as_bytes(), out);
                lp(payload.as_bytes(), out);
            }
            Sexp::Node { tag, children } => {
                out.push(0x4E);
                lp(tag.as_bytes(), out);
                out.extend_from_slice(&(children.len() as u64).to_le_bytes());
                for c in children {
                    c.encode_into(out);
                }
            }
        }
    }

    /// The vector notation: a leaf `(tag "payload")` (`\"` and `\\` escaped; `nil` prints
    /// `(nil)`), a node `(tag c1 .. cn)` with single spaces.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.text_into(&mut out);
        out
    }

    fn text_into(&self, out: &mut String) {
        out.push('(');
        match self {
            Sexp::Leaf { tag, payload } => {
                out.push_str(tag);
                if !(tag == "nil" && payload.is_empty()) {
                    out.push_str(" \"");
                    for c in payload.chars() {
                        if c == '"' || c == '\\' {
                            out.push('\\');
                        }
                        out.push(c);
                    }
                    out.push('"');
                }
            }
            Sexp::Node { tag, children } => {
                out.push_str(tag);
                for c in children {
                    out.push(' ');
                    c.text_into(out);
                }
            }
        }
        out.push(')');
    }

    /// Read the vector notation (the inverse of `to_text`).
    ///
    /// # Errors
    /// `SexpTextError` for malformed text, a leaf tag used as a node or a node tag given a payload.
    pub fn parse_text(s: &str) -> Result<Sexp, SexpTextError> {
        let mut r = Reader {
            b: s.as_bytes(),
            i: 0,
        };
        let e = r.sexp()?;
        if r.i != r.b.len() {
            return Err(r.err("trailing text"));
        }
        Ok(e)
    }
}

/// CANON K7 (6): `sha256(lp("lithos.k7.sexp") enc(root))`.
pub fn k7_hash(root: &Sexp) -> Sha256 {
    let mut bytes = Vec::new();
    lp(K7_DOMAIN_TAG.as_bytes(), &mut bytes);
    root.encode_into(&mut bytes);
    sha256(&bytes)
}

/// `lp(b) = u64_le(len(b)) b`.
fn lp(b: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(&(b.len() as u64).to_le_bytes());
    out.extend_from_slice(b);
}

/// Reader of the vector notation: exactly the `to_text` spelling, nothing looser.
struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn err(&self, what: &'static str) -> SexpTextError {
        SexpTextError { at: self.i, what }
    }

    fn expect(&mut self, c: u8, what: &'static str) -> Result<(), SexpTextError> {
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.err(what))
        }
    }

    fn sexp(&mut self) -> Result<Sexp, SexpTextError> {
        self.expect(b'(', "expected '('")?;
        let start = self.i;
        while let Some(&c) = self.b.get(self.i) {
            if matches!(c, b' ' | b'(' | b')' | b'"') || !c.is_ascii_graphic() {
                break;
            }
            self.i += 1;
        }
        if self.i == start {
            return Err(self.err("empty tag"));
        }
        let tag = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| self.err("tag"))?;
        let tag = tag.to_owned();
        if is_leaf_tag(&tag) {
            if self.b.get(self.i) == Some(&b')') {
                if tag != "nil" {
                    return Err(self.err("leaf without payload"));
                }
                self.i += 1;
                return Ok(Sexp::leaf(&tag, ""));
            }
            self.expect(b' ', "expected ' '")?;
            let payload = self.string()?;
            if tag == "nil" && payload.is_empty() {
                return Err(self.err("an empty nil is written (nil)"));
            }
            self.expect(b')', "expected ')' after payload")?;
            return Ok(Sexp::Leaf { tag, payload });
        }
        let mut children = Vec::new();
        while self.b.get(self.i) == Some(&b' ') {
            self.i += 1;
            if self.b.get(self.i) != Some(&b'(') {
                return Err(self.err("node child must be an s-expression"));
            }
            children.push(self.sexp()?);
        }
        self.expect(b')', "expected ')'")?;
        Ok(Sexp::Node { tag, children })
    }

    fn string(&mut self) -> Result<String, SexpTextError> {
        self.expect(b'"', "expected '\"'")?;
        let mut out = Vec::new();
        loop {
            match self.b.get(self.i) {
                None => return Err(self.err("unterminated string")),
                Some(b'"') => {
                    self.i += 1;
                    break;
                }
                Some(b'\\') => {
                    match self.b.get(self.i + 1) {
                        Some(&c @ (b'"' | b'\\')) => out.push(c),
                        _ => return Err(self.err("bad escape")),
                    }
                    self.i += 2;
                }
                Some(&c) => {
                    out.push(c);
                    self.i += 1;
                }
            }
        }
        String::from_utf8(out).map_err(|_| self.err("payload not UTF-8"))
    }
}
