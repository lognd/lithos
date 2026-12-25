//! Canonical JSON helpers shared by the two records (29.5.7 Record encoding): a reader of the
//! object, array and string subset that `regolith_hash::canonical_json` writes, and the field codecs
//! (integers as decimal strings, bytes as lower-case hex, the `bound`, `span` and `provenance` forms).

use std::collections::BTreeMap;

use quartzite_lir::{BoundKind, DataKind, SectionKind, SpanPos, Symbol, WindowKind};
use regolith_hash::{CanonValue, Sha256};

use crate::obj::{BlockEnd, Provenance};

pub(crate) type Map = BTreeMap<String, CanonValue>;

// ---------------------------------------------------------------------------------------------
// Writing.

pub(crate) fn s(x: impl Into<String>) -> CanonValue {
    CanonValue::String(x.into())
}

pub(crate) fn n(x: impl Into<i128>) -> CanonValue {
    CanonValue::String(x.into().to_string())
}

pub(crate) fn sym(x: &Symbol) -> CanonValue {
    s(x.as_str())
}

pub(crate) fn boolean(b: bool) -> CanonValue {
    s(if b { "true" } else { "false" })
}

/// One lowercase hex digit of the low four bits (infallible; no `fmt::Result` to drop).
fn nibble(v: u8) -> char {
    char::from(b"0123456789abcdef"[usize::from(v & 0x0f)])
}

pub(crate) fn hex(bytes: &[u8]) -> CanonValue {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(nibble(b >> 4));
        out.push(nibble(b & 0x0f));
    }
    s(out)
}

pub(crate) fn arr<T>(xs: &[T], f: impl Fn(&T) -> CanonValue) -> CanonValue {
    CanonValue::Array(xs.iter().map(f).collect())
}

pub(crate) fn obj<const K: usize>(fields: [(&str, Option<CanonValue>); K]) -> CanonValue {
    CanonValue::Object(
        fields
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k.to_owned(), v)))
            .collect(),
    )
}

pub(crate) fn data_kind_str(k: DataKind) -> &'static str {
    match k {
        DataKind::Rodata => "rodata",
        DataKind::Data => "data",
        DataKind::Bss => "bss",
        DataKind::Noinit => "noinit",
    }
}

pub(crate) fn section_kind_str(k: SectionKind) -> &'static str {
    match k {
        SectionKind::Vectors => "vectors",
        SectionKind::Code => "code",
        SectionKind::Rodata => "rodata",
        SectionKind::Data => "data",
        SectionKind::Bss => "bss",
        SectionKind::Noinit => "noinit",
    }
}

pub(crate) fn bound_str(b: &BoundKind) -> String {
    match b {
        BoundKind::Count(c) => c.to_string(),
        BoundKind::Unbounded => "unbounded".to_owned(),
        BoundKind::Extent { region, kind, step } => {
            format!("extent({region}.{}, {step})", data_kind_str(*kind))
        }
    }
}

pub(crate) fn span_str(p: &SpanPos) -> String {
    match p {
        SpanPos::Source { path, line, col } => format!("{path}:{line}:{col}"),
        SpanPos::Generated(g) => format!("generated({g})"),
    }
}

pub(crate) fn provenance_str(p: &Provenance) -> String {
    match p {
        Provenance::FirstParty => "first_party".to_owned(),
        Provenance::Foreign { block, sha256 } => format!("foreign({block}, {})", sha256.to_hex()),
    }
}

pub(crate) fn end_str(e: BlockEnd) -> &'static str {
    match e {
        BlockEnd::Fall => "fall",
        BlockEnd::Branch => "branch",
        BlockEnd::Ret => "ret",
        BlockEnd::Trap => "trap",
    }
}

pub(crate) fn window_kind_str(k: WindowKind) -> &'static str {
    match k {
        WindowKind::Sequence => "sequence",
        WindowKind::ConstTime => "const_time",
    }
}

// ---------------------------------------------------------------------------------------------
// Reading.

/// Parse the object, array and string subset of JSON.
pub(crate) fn parse(bytes: &[u8]) -> Result<CanonValue, String> {
    let mut p = Parser { b: bytes, i: 0 };
    let v = p.value()?;
    p.ws();
    if p.i != bytes.len() {
        return Err(format!("trailing bytes at {}", p.i));
    }
    Ok(v)
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected `{}` at {}", char::from(c), self.i))
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.b.get(self.i).copied()
    }

    fn value(&mut self) -> Result<CanonValue, String> {
        match self.peek() {
            Some(b'{') => {
                self.i += 1;
                let mut m = Map::new();
                if self.peek() == Some(b'}') {
                    self.i += 1;
                    return Ok(CanonValue::Object(m));
                }
                loop {
                    let k = self.string()?;
                    self.eat(b':')?;
                    let v = self.value()?;
                    if m.insert(k.clone(), v).is_some() {
                        return Err(format!("duplicate key `{k}`"));
                    }
                    match self.peek() {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(CanonValue::Object(m));
                        }
                        _ => return Err(format!("expected `,` or `}}` at {}", self.i)),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut v = Vec::new();
                if self.peek() == Some(b']') {
                    self.i += 1;
                    return Ok(CanonValue::Array(v));
                }
                loop {
                    v.push(self.value()?);
                    match self.peek() {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(CanonValue::Array(v));
                        }
                        _ => return Err(format!("expected `,` or `]` at {}", self.i)),
                    }
                }
            }
            Some(b'"') => Ok(CanonValue::String(self.string()?)),
            _ => Err(format!(
                "expected an object, array or string at {} (no number, bool or null)",
                self.i
            )),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut out = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.i) else {
                return Err("unterminated string".to_owned());
            };
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let Some(&e) = self.b.get(self.i) else {
                        return Err("unterminated escape".to_owned());
                    };
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(0x08),
                        b'f' => out.push(0x0c),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let h = self
                                .b
                                .get(self.i..self.i + 4)
                                .and_then(|h| std::str::from_utf8(h).ok())
                                .and_then(|h| u32::from_str_radix(h, 16).ok())
                                .ok_or("bad \\u escape")?;
                            self.i += 4;
                            let ch = char::from_u32(h).ok_or("\\u escape is no scalar")?;
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return Err(format!("bad escape at {}", self.i)),
                    }
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "string is not UTF-8".to_owned())
    }
}

/// A record's fields, read one by one; every key must be read (no unknown field).
pub(crate) struct Fields {
    m: Map,
    what: &'static str,
}

impl Fields {
    pub(crate) fn of(v: CanonValue, what: &'static str) -> Result<Fields, String> {
        match v {
            CanonValue::Object(m) => Ok(Fields { m, what }),
            _ => Err(format!("{what}: expected an object")),
        }
    }

    pub(crate) fn opt(&mut self, k: &str) -> Option<CanonValue> {
        self.m.remove(k)
    }

    pub(crate) fn req(&mut self, k: &str) -> Result<CanonValue, String> {
        self.m
            .remove(k)
            .ok_or_else(|| format!("{}: missing key `{k}`", self.what))
    }

    pub(crate) fn str(&mut self, k: &str) -> Result<String, String> {
        let what = self.what;
        as_str(self.req(k)?).map_err(|e| format!("{what}.{k}: {e}"))
    }

    pub(crate) fn opt_str(&mut self, k: &str) -> Result<Option<String>, String> {
        let what = self.what;
        self.opt(k)
            .map(as_str)
            .transpose()
            .map_err(|e| format!("{what}.{k}: {e}"))
    }

    pub(crate) fn sym(&mut self, k: &str) -> Result<Symbol, String> {
        Ok(Symbol::new(self.str(k)?))
    }

    pub(crate) fn u64(&mut self, k: &str) -> Result<u64, String> {
        let what = self.what;
        dec_u64(&self.str(k)?).map_err(|e| format!("{what}.{k}: {e}"))
    }

    pub(crate) fn arr(&mut self, k: &str) -> Result<Vec<CanonValue>, String> {
        match self.req(k)? {
            CanonValue::Array(v) => Ok(v),
            _ => Err(format!("{}.{k}: expected an array", self.what)),
        }
    }

    pub(crate) fn done(self) -> Result<(), String> {
        match self.m.keys().next() {
            Some(k) => Err(format!("{}: unknown key `{k}`", self.what)),
            None => Ok(()),
        }
    }
}

pub(crate) fn as_str(v: CanonValue) -> Result<String, String> {
    match v {
        CanonValue::String(s) => Ok(s),
        _ => Err("expected a string".to_owned()),
    }
}

/// A decimal string in canonical form (no sign, no leading zero but `0`).
pub(crate) fn dec_u64(s: &str) -> Result<u64, String> {
    let ok =
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if !ok {
        return Err(format!("`{s}` is no canonical decimal"));
    }
    s.parse().map_err(|_| format!("`{s}` is out of range"))
}

pub(crate) fn dec_i64(s: &str) -> Result<i64, String> {
    match s.strip_prefix('-') {
        Some(m) if m != "0" => {
            let u = dec_u64(m)?;
            0i64.checked_sub_unsigned(u)
                .ok_or_else(|| format!("`{s}` is out of range"))
        }
        Some(_) => Err(format!("`{s}` is no canonical decimal")),
        None => i64::try_from(dec_u64(s)?).map_err(|_| format!("`{s}` is out of range")),
    }
}

pub(crate) fn dec_u32(s: &str) -> Result<u32, String> {
    u32::try_from(dec_u64(s)?).map_err(|_| format!("`{s}` is out of range"))
}

pub(crate) fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!("`{s}` is no lower-case hex byte string"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

pub(crate) fn boolean_of(s: &str) -> Result<bool, String> {
    match s {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("`{s}` is no boolean")),
    }
}

// frob:accept DUP004 because="a string-to-enum table beside end_of; the match arms differ in spelling and target type, and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
pub(crate) fn data_kind_of(s: &str) -> Result<DataKind, String> {
    Ok(match s {
        "rodata" => DataKind::Rodata,
        "data" => DataKind::Data,
        "bss" => DataKind::Bss,
        "noinit" => DataKind::Noinit,
        _ => return Err(format!("`{s}` is no data kind")),
    })
}

pub(crate) fn section_kind_of(s: &str) -> Result<SectionKind, String> {
    Ok(match s {
        "vectors" => SectionKind::Vectors,
        "code" => SectionKind::Code,
        "rodata" => SectionKind::Rodata,
        "data" => SectionKind::Data,
        "bss" => SectionKind::Bss,
        "noinit" => SectionKind::Noinit,
        _ => return Err(format!("`{s}` is no section kind")),
    })
}

pub(crate) fn bound_of(s: &str) -> Result<BoundKind, String> {
    if s == "unbounded" {
        return Ok(BoundKind::Unbounded);
    }
    if let Some(rest) = s.strip_prefix("extent(").and_then(|r| r.strip_suffix(')')) {
        let (ext, step) = rest
            .split_once(", ")
            .ok_or_else(|| format!("`{s}` is no extent bound"))?;
        let (region, kind) = ext
            .rsplit_once('.')
            .ok_or_else(|| format!("`{s}` is no extent bound"))?;
        return Ok(BoundKind::Extent {
            region: Symbol::new(region),
            kind: data_kind_of(kind)?,
            step: dec_u64(step)?,
        });
    }
    Ok(BoundKind::Count(dec_u64(s)?))
}

pub(crate) fn span_of(s: &str) -> Result<SpanPos, String> {
    if let Some(g) = s
        .strip_prefix("generated(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return Ok(SpanPos::Generated(Symbol::new(g)));
    }
    let mut it = s.rsplitn(3, ':');
    let col = it.next().ok_or_else(|| format!("`{s}` is no span"))?;
    let line = it.next().ok_or_else(|| format!("`{s}` is no span"))?;
    let path = it.next().ok_or_else(|| format!("`{s}` is no span"))?;
    Ok(SpanPos::Source {
        path: path.to_owned(),
        line: dec_u32(line)?,
        col: dec_u32(col)?,
    })
}

pub(crate) fn provenance_of(s: &str) -> Result<Provenance, String> {
    if s == "first_party" {
        return Ok(Provenance::FirstParty);
    }
    let inner = s
        .strip_prefix("foreign(")
        .and_then(|r| r.strip_suffix(')'))
        .ok_or_else(|| format!("`{s}` is no provenance"))?;
    let (block, h) = inner
        .split_once(", ")
        .ok_or_else(|| format!("`{s}` is no provenance"))?;
    Ok(Provenance::Foreign {
        block: Symbol::new(block),
        sha256: Sha256::from_hex(h).map_err(|e| e.to_string())?,
    })
}

pub(crate) fn end_of(s: &str) -> Result<BlockEnd, String> {
    Ok(match s {
        "fall" => BlockEnd::Fall,
        "branch" => BlockEnd::Branch,
        "ret" => BlockEnd::Ret,
        "trap" => BlockEnd::Trap,
        _ => return Err(format!("`{s}` is no block end")),
    })
}

pub(crate) fn window_kind_of(s: &str) -> Result<WindowKind, String> {
    Ok(match s {
        "sequence" => WindowKind::Sequence,
        "const_time" => WindowKind::ConstTime,
        _ => return Err(format!("`{s}` is no window kind")),
    })
}

/// Read the `"v": "1"`, `"record": <name>` header.
pub(crate) fn header(f: &mut Fields, record: &str) -> Result<(), String> {
    let v = f.str("v")?;
    if v != "1" {
        return Err(format!("v is `{v}`, not `1`"));
    }
    let r = f.str("record")?;
    if r != record {
        return Err(format!("record is `{r}`, not `{record}`"));
    }
    Ok(())
}
