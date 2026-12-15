//! Record values: maps, lists and the closed leaf list of CANON K8 (Canonical text and
//! projection). Reading is strict: any text that is not the one canonical spelling is refused,
//! so `print(parse(x)) == x` for every accepted `x`.

use std::collections::BTreeMap;

use regolith_hash::{CanonValue, Sha256};
use regolith_num::Exact;
use regolith_store::{BlobRef, Uri};

use crate::error::{AcceptError, Refusal};

/// The class of a leaf, decided by its first bytes (CANON K8, Leaves).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeafClass {
    /// `cn`.
    Number,
    /// `cn` glued to one unit symbol or a bracketed unit expression.
    Quantity,
    /// `<end>..=<end>`.
    Interval,
    /// `enclosure <interval>`.
    Enclosure,
    /// `0x` and lower-case hex.
    Bits,
    /// `YYYY-MM-DD` or `YYYY-MM-DDThh:mm:ssZ`.
    Date,
    /// A quoted string.
    Str,
    /// A word, enum word, K1 id, `sha256:<hex>`, `true`, `false`, `none`.
    Token,
    /// `token(value, ..)`.
    Call,
}

/// One leaf: its class and its canonical text (which is also its projection).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Leaf {
    class: LeafClass,
    text: String,
}

impl Leaf {
    /// The class.
    pub fn class(&self) -> LeafClass {
        self.class
    }

    /// The canonical text, byte for byte as in the file.
    pub fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn from_parts(class: LeafClass, text: &str) -> Leaf {
        Leaf {
            class,
            text: text.to_owned(),
        }
    }
}

/// A record value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// `{ k: v, .. }`, keys sorted by bytes.
    Map(BTreeMap<String, Value>),
    /// `[v, ..]`, order kept.
    List(Vec<Value>),
    /// One leaf.
    Leaf(Leaf),
}

type VResult<T> = Result<T, (Refusal, String)>;

impl Value {
    /// Read one value in canonical text.
    ///
    /// # Errors
    /// `R00804 record_order_invalid` for a non-canonical form, `R00805 number_not_exact`,
    /// `R00806 enclosure_malformed`; the line is 0.
    pub fn parse(text: &str) -> Result<Value, AcceptError> {
        parse_top(text).map_err(|(r, d)| AcceptError::new(r, 0, d))
    }

    /// The canonical text.
    pub fn print(&self) -> String {
        let mut s = String::new();
        self.print_into(&mut s);
        s
    }

    fn print_into(&self, out: &mut String) {
        match self {
            Value::Leaf(l) => out.push_str(&l.text),
            Value::List(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    v.print_into(out);
                }
                out.push(']');
            }
            Value::Map(m) => {
                if m.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{ ");
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(k);
                    out.push_str(": ");
                    v.print_into(out);
                }
                out.push_str(" }");
            }
        }
    }

    /// The projection PJ (CANON K8): map to object, list to array, leaf to its text.
    pub fn project(&self) -> CanonValue {
        match self {
            Value::Leaf(l) => CanonValue::String(l.text.clone()),
            Value::List(items) => CanonValue::Array(items.iter().map(Value::project).collect()),
            Value::Map(m) => {
                CanonValue::Object(m.iter().map(|(k, v)| (k.clone(), v.project())).collect())
            }
        }
    }

    /// The leaf, when this is one.
    pub fn as_leaf(&self) -> Option<&Leaf> {
        match self {
            Value::Leaf(l) => Some(l),
            _ => None,
        }
    }

    /// The map, when this is one.
    pub fn as_map(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Whether a map key `key` occurs anywhere in this value.
    pub fn has_key_deep(&self, key: &str) -> bool {
        match self {
            Value::Leaf(_) => false,
            Value::List(items) => items.iter().any(|v| v.has_key_deep(key)),
            Value::Map(m) => m.contains_key(key) || m.values().any(|v| v.has_key_deep(key)),
        }
    }

    /// Read a blob reference `{ bytes: <n>, sha256: sha256:<hex>, uri: "<uri>" }` (CANON K21;
    /// `uri` optional).
    pub fn as_blob_ref(&self) -> Option<BlobRef> {
        let m = self.as_map()?;
        if m.keys()
            .any(|k| !matches!(k.as_str(), "bytes" | "sha256" | "uri"))
        {
            return None;
        }
        let bytes = m.get("bytes")?.as_leaf()?;
        if bytes.class != LeafClass::Number {
            return None;
        }
        let bytes: u64 = bytes.text.parse().ok()?;
        let h = m.get("sha256")?.as_leaf()?;
        let sha256 = Sha256::from_hex(h.text.strip_prefix("sha256:")?).ok()?;
        let uri = match m.get("uri") {
            None => None,
            Some(u) => {
                let u = u.as_leaf()?;
                if u.class != LeafClass::Str {
                    return None;
                }
                Some(Uri::new(unquote(&u.text)?))
            }
        };
        Some(BlobRef { sha256, bytes, uri })
    }

    /// A leaf value from canonical leaf text.
    ///
    /// # Errors
    /// As [`Value::parse`].
    pub fn leaf(text: &str) -> Result<Value, AcceptError> {
        match Value::parse(text)? {
            v @ Value::Leaf(_) => Ok(v),
            _ => Err(AcceptError::new(
                Refusal::RecordOrderInvalid,
                0,
                "not a leaf",
            )),
        }
    }
}

/// The content of a string leaf with its escapes resolved.
pub fn unquote(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                _ => return None,
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Top,
    List,
    Map,
    Call,
}

struct P<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

pub(crate) fn parse_top(text: &str) -> VResult<Value> {
    let mut p = P {
        s: text,
        b: text.as_bytes(),
        i: 0,
    };
    let v = p.value(Ctx::Top)?;
    if p.i != p.b.len() {
        return Err(non_canonical(format!(
            "unexpected text after the value: {:?}",
            &text[p.i..]
        )));
    }
    Ok(v)
}

fn non_canonical(d: impl Into<String>) -> (Refusal, String) {
    (Refusal::RecordOrderInvalid, d.into())
}

/// `t` without its `[<n>]` index groups (an instance path such as `q[0]`, CANON K8); `None`
/// when a bracket is not a canonical index after a name.
fn unindexed(t: &str) -> Option<String> {
    let mut groups = t.split('[');
    let mut out = groups.next()?.to_owned();
    for group in groups {
        let (n, rest) = group.split_once(']')?;
        let canonical = !n.is_empty()
            && n.bytes().all(|c| c.is_ascii_digit())
            && (n == "0" || !n.starts_with('0'));
        let named = out
            .bytes()
            .last()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_');
        if !canonical || !named || !(rest.is_empty() || rest.starts_with('.')) {
            return None;
        }
        out.push_str(rest);
    }
    (!out.contains(']')).then_some(out)
}

/// A map key or record key: `[A-Za-z0-9_][A-Za-z0-9_.]*`, with `[<n>]` indexes.
pub(crate) fn is_key(k: &str) -> bool {
    let Some(k) = unindexed(k) else {
        return false;
    };
    let b = k.as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_alphanumeric() || b[0] == b'_')
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'.')
}

impl P<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn eat(&mut self, lit: &str) -> bool {
        if self.s[self.i..].starts_with(lit) {
            self.i += lit.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, lit: &str) -> VResult<()> {
        if self.eat(lit) {
            Ok(())
        } else {
            Err(non_canonical(format!(
                "expected {lit:?} at byte {}",
                self.i
            )))
        }
    }

    fn value(&mut self, ctx: Ctx) -> VResult<Value> {
        match self.peek() {
            None => Err(non_canonical("empty value")),
            Some(b'{') => self.map(),
            Some(b'[') => self.list(),
            Some(b'"') => self.string(),
            Some(_) => self.scalar(ctx),
        }
    }

    fn map(&mut self) -> VResult<Value> {
        self.i += 1;
        let mut m = BTreeMap::new();
        if self.eat("}") {
            return Ok(Value::Map(m));
        }
        self.expect(" ")?;
        let mut last: Option<String> = None;
        loop {
            let start = self.i;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || b"_.[]".contains(&c))
            {
                self.i += 1;
            }
            let key = &self.s[start..self.i];
            if !is_key(key) {
                return Err(non_canonical(format!("bad map key {key:?}")));
            }
            if let Some(prev) = &last
                && key.as_bytes() <= prev.as_bytes()
            {
                return Err(non_canonical(format!(
                    "map key {key:?} repeated or out of order after {prev:?}"
                )));
            }
            last = Some(key.to_owned());
            self.expect(": ")?;
            let v = self.value(Ctx::Map)?;
            m.insert(key.to_owned(), v);
            if self.eat(", ") {
                continue;
            }
            self.expect(" }")?;
            return Ok(Value::Map(m));
        }
    }

    fn list(&mut self) -> VResult<Value> {
        self.i += 1;
        let mut items = Vec::new();
        if self.eat("]") {
            return Ok(Value::List(items));
        }
        loop {
            items.push(self.value(Ctx::List)?);
            if self.eat(", ") {
                continue;
            }
            self.expect("]")?;
            return Ok(Value::List(items));
        }
    }

    fn string(&mut self) -> VResult<Value> {
        let start = self.i;
        self.i += 1;
        loop {
            match self.peek() {
                None => return Err(non_canonical("unterminated string")),
                Some(b'"') => {
                    self.i += 1;
                    break;
                }
                Some(b'\\') => match self.b.get(self.i + 1) {
                    Some(b'"' | b'\\' | b'n' | b't') => self.i += 2,
                    _ => {
                        return Err(non_canonical(
                            "a string escape other than \\\" \\\\ \\n \\t",
                        ));
                    }
                },
                Some(c) if c < 0x20 || c == 0x7f => {
                    return Err(non_canonical("a control byte in a string"));
                }
                Some(_) => self.i += 1,
            }
        }
        Ok(Value::Leaf(Leaf {
            class: LeafClass::Str,
            text: self.s[start..self.i].to_owned(),
        }))
    }

    fn scalar(&mut self, ctx: Ctx) -> VResult<Value> {
        let start = self.i;
        let mut depth = 0usize;
        while let Some(c) = self.peek() {
            if depth > 0 {
                if c == b']' {
                    depth -= 1;
                }
                self.i += 1;
                continue;
            }
            match c {
                b',' | b']' | b'}' | b')' => break,
                b' ' if ctx == Ctx::Map && self.b.get(self.i + 1) == Some(&b'}') => break,
                b'[' => {
                    depth += 1;
                    self.i += 1;
                }
                b'(' => return self.call(start),
                b'"' => return Err(non_canonical("a quote inside a bare leaf")),
                _ => self.i += 1,
            }
        }
        let text = &self.s[start..self.i];
        let class = classify(text)?;
        Ok(Value::Leaf(Leaf {
            class,
            text: text.to_owned(),
        }))
    }

    fn call(&mut self, start: usize) -> VResult<Value> {
        let head = &self.s[start..self.i];
        if !is_token(head) {
            return Err(non_canonical(format!("call head {head:?} is not a token")));
        }
        self.i += 1;
        if !self.eat(")") {
            loop {
                self.value(Ctx::Call)?;
                if self.eat(", ") {
                    continue;
                }
                self.expect(")")?;
                break;
            }
        }
        Ok(Value::Leaf(Leaf {
            class: LeafClass::Call,
            text: self.s[start..self.i].to_owned(),
        }))
    }
}

/// `[A-Za-z.][A-Za-z0-9_.:@#=/+-]*`, with `[<n>]` indexes.
pub(crate) fn is_token(t: &str) -> bool {
    let Some(t) = unindexed(t) else {
        return false;
    };
    let b = t.as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_alphabetic() || b[0] == b'.')
        && b.iter().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    b'_' | b'.' | b':' | b'@' | b'#' | b'=' | b'/' | b'+' | b'-'
                )
        })
}

fn is_lower_hex(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    let day = |b: &[u8]| -> bool {
        let mo = u32::from(b[5] - b'0') * 10 + u32::from(b[6] - b'0');
        let d = u32::from(b[8] - b'0') * 10 + u32::from(b[9] - b'0');
        (1..=12).contains(&mo) && (1..=31).contains(&d)
    };
    match b.len() {
        10 => {
            digits(0..4) && b[4] == b'-' && digits(5..7) && b[7] == b'-' && digits(8..10) && day(b)
        }
        20 => {
            is_date(&s[..10])
                && b[10] == b'T'
                && digits(11..13)
                && b[13] == b':'
                && digits(14..16)
                && b[16] == b':'
                && digits(17..19)
                && b[19] == b'Z'
                && (b[11] - b'0') * 10 + (b[12] - b'0') < 24
                && (b[14] - b'0') * 10 + (b[15] - b'0') < 60
                && (b[17] - b'0') * 10 + (b[18] - b'0') < 60
        }
        _ => false,
    }
}

fn number_end(b: &[u8]) -> usize {
    let mut i = 0;
    let digits = |i: &mut usize| {
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
    };
    if b.first() == Some(&b'-') {
        i += 1;
    }
    digits(&mut i);
    if b.get(i) == Some(&b'.') {
        i += 1;
        digits(&mut i);
    }
    if b.get(i) == Some(&b'/') {
        i += 1;
        digits(&mut i);
    }
    if b[i..].starts_with(b"*pi^") {
        i += 4;
        if b.get(i) == Some(&b'-') {
            i += 1;
        }
        digits(&mut i);
    }
    i
}

fn is_unit(u: &str) -> bool {
    if let Some(inner) = u.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        return !inner.is_empty()
            && !inner.bytes().any(|c| matches!(c, b' ' | b'[' | b']'))
            && inner.bytes().all(|c| c.is_ascii_graphic());
    }
    !u.is_empty() && u.bytes().all(|c| c.is_ascii_alphabetic() || c == b'%')
}

/// A number or quantity: its exact value and its unit (`""` for a number).
fn num_unit(s: &str) -> Option<(Exact, &str)> {
    let end = number_end(s.as_bytes());
    let (num, unit) = s.split_at(end);
    let x = Exact::from_canonical(num).ok()?;
    if !unit.is_empty() && !is_unit(unit) {
        return None;
    }
    Some((x, unit))
}

/// An interval `<end>..=<end>`: both ends canonical, one unit, `lo <= hi`.
fn interval_ok(s: &str) -> bool {
    let Some((lo, hi)) = s.split_once("..=") else {
        return false;
    };
    match (num_unit(lo), num_unit(hi)) {
        (Some((a, ua)), Some((b, ub))) => ua == ub && a <= b,
        _ => false,
    }
}

fn classify(text: &str) -> VResult<LeafClass> {
    let b = text.as_bytes();
    if b.is_empty() {
        return Err(non_canonical("empty leaf"));
    }
    if let Some(rest) = text.strip_prefix("enclosure ") {
        return if interval_ok(rest) {
            Ok(LeafClass::Enclosure)
        } else {
            Err((
                Refusal::EnclosureMalformed,
                format!("enclosure {rest:?}: ends not canonical, units differ or lo > hi"),
            ))
        };
    }
    let starts_num =
        b[0].is_ascii_digit() || (b[0] == b'-' && b.get(1).is_some_and(u8::is_ascii_digit));
    if starts_num {
        if is_date(text) {
            return Ok(LeafClass::Date);
        }
        if let Some(hex) = text.strip_prefix("0x") {
            return if is_lower_hex(hex) {
                Ok(LeafClass::Bits)
            } else {
                Err((Refusal::NumberNotExact, format!("bits {text:?}")))
            };
        }
        if text.contains("..=") {
            return if interval_ok(text) {
                Ok(LeafClass::Interval)
            } else {
                Err((Refusal::NumberNotExact, format!("interval {text:?}")))
            };
        }
        return match num_unit(text) {
            Some((_, "")) => Ok(LeafClass::Number),
            Some(_) => Ok(LeafClass::Quantity),
            None => Err((
                Refusal::NumberNotExact,
                format!("number {text:?} is not in CN"),
            )),
        };
    }
    if is_token(text) {
        if let Some(h) = text.strip_prefix("sha256:")
            && (h.len() != 64 || !is_lower_hex(h))
        {
            return Err(non_canonical(format!(
                "{text:?} is not sha256:<64 lower-case hex>"
            )));
        }
        return Ok(LeafClass::Token);
    }
    Err(non_canonical(format!(
        "{text:?} is no leaf of the closed list"
    )))
}
