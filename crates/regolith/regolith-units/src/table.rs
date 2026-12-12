//! The unit table: load and merge, unit-expression parsing, exact conversion, kind ops.

use std::collections::BTreeMap;

use regolith_num::Exact;

use crate::{Base, Dim, KindId, Op, Quantity, Unit, UnitError};

/// SI prefixes (lithos 4.3): no `c`, `d`, `da` or `h`.
const SI_PREFIXES: [(char, i64); 13] = [
    ('y', -24),
    ('z', -21),
    ('a', -18),
    ('f', -15),
    ('p', -12),
    ('n', -9),
    ('u', -6),
    ('m', -3),
    ('k', 3),
    ('M', 6),
    ('G', 9),
    ('T', 12),
    ('P', 15),
];

const BINARY_PREFIXES: [(&str, u32); 4] = [("Ki", 10), ("Mi", 20), ("Gi", 30), ("Ti", 40)];

const KIND_FREE: KindId = KindId(0);

#[derive(Clone, Debug)]
struct Row {
    dim: Dim,
    scale: Exact,
    offset: Option<Exact>,
    kind: KindId,
    si: bool,
    binary: bool,
}

#[derive(Clone, Debug)]
struct KindInfo {
    name: String,
    dim: Option<Dim>,
    absolute: bool,
}

/// The one unit table (CANON K22): `data/units.toml` plus product fragments.
#[derive(Clone, Debug)]
pub struct UnitTable {
    rows: BTreeMap<String, Row>,
    kinds: Vec<KindInfo>,
    kind_names: BTreeMap<String, KindId>,
    ops: BTreeMap<(KindId, Op, KindId), KindId>,
}

/// A parsed unit expression before it becomes a [`Unit`].
struct Parsed {
    dim: Dim,
    scale: Exact,
    offset: Option<Exact>,
    kind: KindId,
    simple: bool,
}

/// The table failed to build (bad TOML, duplicate symbol, inconsistent kind); carries the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableError(pub String);

impl std::fmt::Display for TableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("unit table: ")?;
        f.write_str(&self.0)
    }
}

impl std::error::Error for TableError {}

fn table_err(m: impl Into<String>) -> TableError {
    TableError(m.into())
}

fn pow10(e: i64) -> Exact {
    let ten = Exact::from_int(10);
    let p = i32::try_from(e).expect("prefix exponent fits i32");
    ten.checked_pow_ratio(p, 1).expect("power of ten is exact")
}

/// `"1.5"` or `"a/b"` with `a`, `b` decimals.
fn parse_scale(s: &str) -> Option<Exact> {
    match s.split_once('/') {
        Some((a, b)) => Exact::from_decimal(a.trim())
            .ok()?
            .checked_div(&Exact::from_decimal(b.trim()).ok()?)
            .ok(),
        None => Exact::from_decimal(s.trim()).ok(),
    }
}

impl UnitTable {
    /// The core table text, `data/units.toml`; its first line is the `seeded_from` provenance.
    pub const CORE_TOML: &'static str = include_str!("../data/units.toml");

    /// The core table with no product fragment.
    ///
    /// # Errors
    /// As [`UnitTable::load`].
    pub fn core() -> Result<UnitTable, TableError> {
        UnitTable::load(UnitTable::CORE_TOML, &[])
    }

    /// Build the table from the core text and `(product letter, toml)` fragments, in order.
    ///
    /// # Errors
    /// Bad TOML or schema, a duplicate symbol, kind or kind-op row, a kind whose units disagree
    /// on dimension, or a `def` that does not resolve.
    pub fn load(core: &str, fragments: &[(&str, &str)]) -> Result<UnitTable, TableError> {
        let mut t = UnitTable {
            rows: BTreeMap::new(),
            kinds: vec![KindInfo {
                name: String::new(),
                dim: None,
                absolute: false,
            }],
            kind_names: BTreeMap::new(),
            ops: BTreeMap::new(),
        };
        t.merge("core", core)?;
        for (letter, text) in fragments {
            t.merge(letter, text)?;
        }
        Ok(t)
    }

    fn merge(&mut self, origin: &str, text: &str) -> Result<(), TableError> {
        let doc: toml::Table = text
            .parse()
            .map_err(|e| table_err(format!("{origin}: {e}")))?;
        for key in doc.keys() {
            if !["kind", "unit", "kind_op"].contains(&key.as_str()) {
                return Err(table_err(format!("{origin}: unknown key {key:?}")));
            }
        }
        let rows = |k: &str| -> Result<Vec<toml::Table>, TableError> {
            match doc.get(k) {
                None => Ok(Vec::new()),
                Some(toml::Value::Array(a)) => a
                    .iter()
                    .map(|v| {
                        v.as_table()
                            .cloned()
                            .ok_or_else(|| table_err(format!("{origin}: {k} row is not a table")))
                    })
                    .collect(),
                Some(_) => Err(table_err(format!("{origin}: {k} is not an array"))),
            }
        };
        for r in rows("kind")? {
            self.kind_row(origin, &r)?;
        }
        for r in rows("unit")? {
            self.unit_row(origin, &r)?;
        }
        for r in rows("kind_op")? {
            self.kind_op_row(origin, &r)?;
        }
        Ok(())
    }

    fn intern_kind(&mut self, name: &str) -> KindId {
        if let Some(k) = self.kind_names.get(name) {
            return *k;
        }
        let id = KindId(u32::try_from(self.kinds.len()).expect("kind count fits u32"));
        self.kinds.push(KindInfo {
            name: name.to_owned(),
            dim: None,
            absolute: false,
        });
        self.kind_names.insert(name.to_owned(), id);
        id
    }

    fn kind_row(&mut self, origin: &str, r: &toml::Table) -> Result<(), TableError> {
        let name = str_field(r, "name")
            .ok_or_else(|| table_err(format!("{origin}: kind row without name")))?;
        if self.kind_names.contains_key(name) {
            return Err(table_err(format!("{origin}: duplicate kind {name:?}")));
        }
        let dim = match str_field(r, "dim") {
            Some(e) => Some(
                self.parse_expr(e)
                    .map_err(|e| table_err(format!("{origin}: kind {name}: {e}")))?
                    .dim,
            ),
            None => None,
        };
        let absolute = r
            .get("absolute")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false);
        let id = self.intern_kind(name);
        let k = &mut self.kinds[id.0 as usize];
        k.dim = dim;
        k.absolute = absolute;
        Ok(())
    }

    fn unit_row(&mut self, origin: &str, r: &toml::Table) -> Result<(), TableError> {
        let sym = str_field(r, "symbol")
            .ok_or_else(|| table_err(format!("{origin}: unit row without symbol")))?;
        let e = |m: &str| table_err(format!("{origin}: unit {sym:?}: {m}"));
        if self.rows.contains_key(sym) {
            return Err(e("duplicate symbol"));
        }
        let mut scale = match str_field(r, "scale") {
            Some(s) => parse_scale(s).ok_or_else(|| e("bad scale"))?,
            None => Exact::one(),
        };
        if let Some(k) = r.get("pi") {
            let k = k
                .as_integer()
                .and_then(|k| i16::try_from(k).ok())
                .ok_or_else(|| e("bad pi"))?;
            scale = scale.checked_mul(&Exact::pi(k)).map_err(|_| e("bad pi"))?;
        }
        let dim = match (str_field(r, "base"), str_field(r, "def")) {
            (Some(b), None) => Dim::base(Base::from_name(b).ok_or_else(|| e("unknown base"))?),
            (None, Some(d)) => {
                let p = self.parse_expr(d).map_err(|x| e(&x.to_string()))?;
                scale = scale.checked_mul(&p.scale).map_err(|_| e("bad scale"))?;
                p.dim
            }
            _ => return Err(e("needs exactly one of base, def")),
        };
        let offset = match str_field(r, "offset") {
            Some(s) => Some(parse_scale(s).ok_or_else(|| e("bad offset"))?),
            None => None,
        };
        let kind = match str_field(r, "kind") {
            Some(k) => self.intern_kind(k),
            None => KIND_FREE,
        };
        if kind != KIND_FREE {
            let info = &mut self.kinds[kind.0 as usize];
            match info.dim {
                None => info.dim = Some(dim),
                Some(d) if d != dim => {
                    return Err(e(&format!("dimension differs from kind {:?}", info.name)));
                }
                Some(_) => {}
            }
        }
        let (si, binary) = match str_field(r, "prefixes") {
            Some("si") => (true, false),
            Some("si,binary") => (true, true),
            Some("none") => (false, false),
            _ => return Err(e("prefixes must be si, si,binary or none")),
        };
        self.rows.insert(
            sym.to_owned(),
            Row {
                dim,
                scale,
                offset,
                kind,
                si,
                binary,
            },
        );
        Ok(())
    }

    fn kind_op_row(&mut self, origin: &str, r: &toml::Table) -> Result<(), TableError> {
        let e = |m: &str| table_err(format!("{origin}: kind_op: {m}"));
        let kind = |f: &str| -> Result<KindId, TableError> {
            let n = str_field(r, f).ok_or_else(|| e(&format!("missing {f}")))?;
            self.kind_names
                .get(n)
                .copied()
                .ok_or_else(|| e(&format!("unknown kind {n:?}")))
        };
        let (a, b, res) = (kind("a")?, kind("b")?, kind("result")?);
        let op = match str_field(r, "op") {
            Some("add") => Op::Add,
            Some("sub") => Op::Sub,
            Some("mul") => Op::Mul,
            Some("div") => Op::Div,
            _ => return Err(e("op must be add, sub, mul or div")),
        };
        if self.ops.insert((a, op, b), res).is_some() {
            return Err(e("duplicate row"));
        }
        Ok(())
    }

    /// The kind named `name`.
    pub fn kind_id(&self, name: &str) -> Option<KindId> {
        self.kind_names.get(name).copied()
    }

    /// The kind of kind-free units (`V`, every compound).
    pub fn kind_free(&self) -> KindId {
        KIND_FREE
    }

    /// One symbol: whole symbol first, then a binary prefix on a binary symbol, then an SI
    /// prefix on an SI symbol (grammar.ebnf `<UNIT>`).
    fn resolve(&self, sym: &str) -> Option<Parsed> {
        let from_row = |r: &Row, factor: Exact| Parsed {
            dim: r.dim,
            scale: r
                .scale
                .checked_mul(&factor)
                .expect("prefix scale is rational"),
            offset: r.offset.clone(),
            kind: r.kind,
            simple: true,
        };
        if let Some(r) = self.rows.get(sym) {
            return Some(from_row(r, Exact::one()));
        }
        for (p, bits) in BINARY_PREFIXES {
            if let Some(rest) = sym.strip_prefix(p)
                && let Some(r) = self.rows.get(rest)
                && r.binary
            {
                let f = Exact::from_int(2)
                    .checked_pow_ratio(i32::try_from(bits).expect("small"), 1)
                    .expect("exact");
                return Some(from_row(r, f));
            }
        }
        let mut chars = sym.chars();
        let first = chars.next()?;
        let rest = chars.as_str();
        let (_, e) = SI_PREFIXES.iter().find(|(c, _)| *c == first)?;
        let r = self.rows.get(rest).filter(|r| r.si)?;
        Some(from_row(r, pow10(*e)))
    }

    fn parse_expr(&self, s: &str) -> Result<Parsed, UnitError> {
        let mut p = ExprParser {
            s: s.as_bytes(),
            i: 0,
            t: self,
            text: s,
        };
        let v = p.expr()?;
        if p.i != p.s.len() {
            return Err(p.err("trailing text"));
        }
        Ok(v)
    }

    /// Resolve a unit expression (`m`, `kg*m/s^2`, `V/Hz^(1/2)`, `Nm^3`). A single symbol keeps
    /// its kind and offset; a compound is kind-free and has no offset.
    ///
    /// # Errors
    /// `R25313 unit_unknown` for an unknown symbol, a malformed expression or an inexact scale.
    pub fn parse_unit(&self, s: &str) -> Result<Unit, UnitError> {
        let p = self.parse_expr(s)?;
        let (kind, offset) = if p.simple {
            (p.kind, p.offset)
        } else {
            (KIND_FREE, None)
        };
        Ok(Unit {
            symbol: s.to_owned(),
            dim: p.dim,
            scale: p.scale,
            offset,
            kind,
        })
    }

    /// Convert `q` to `to`, exactly. A kind-free target keeps the quantity's kind.
    ///
    /// # Errors
    /// `R25314 angle_exponent_mismatch` when the dimensions differ only in the angle exponent;
    /// `R25301 kind_mismatch` for any other dimension or kind difference; `R25313
    /// unit_unknown` when the result is not exact (mixed pi powers through an offset).
    pub fn convert(&self, q: &Quantity, to: &Unit) -> Result<Quantity, UnitError> {
        let from = q.unit();
        if from.dim != to.dim {
            let msg = format!("{} to {}", from.symbol, to.symbol);
            return Err(if from.dim.eq_but_angle(&to.dim) {
                UnitError::AngleExponentMismatch(msg)
            } else {
                UnitError::KindMismatch(msg)
            });
        }
        let kind = if to.kind == KIND_FREE {
            q.kind()
        } else if q.kind() == KIND_FREE || q.kind() == to.kind {
            to.kind
        } else {
            return Err(UnitError::KindMismatch(format!(
                "{} is {}, {} is {}",
                from.symbol,
                self.kinds[q.kind().0 as usize].name,
                to.symbol,
                self.kinds[to.kind.0 as usize].name
            )));
        };
        let inexact =
            |_| UnitError::Unknown(format!("{} to {}: not exact", from.symbol, to.symbol));
        let mut base = q.mag().checked_mul(&from.scale).map_err(inexact)?;
        if let Some(o) = &from.offset {
            base = base.checked_add(o).map_err(inexact)?;
        }
        if let Some(o) = &to.offset {
            base = base.checked_sub(o).map_err(inexact)?;
        }
        let mag = base.checked_div(&to.scale).map_err(inexact)?;
        Ok(Quantity {
            mag,
            unit: to.clone(),
            kind,
        })
    }

    /// The kind of `a op b`: a table row first. Without a row: an absolute operand is refused;
    /// `+`/`-` of one kind, or of a kind with the kind-free kind, keeps it; `*`/`/` is
    /// kind-free; two different kinds in a sum are refused.
    ///
    /// # Errors
    /// `R25303 absolute_in_delta_position`; `R25301 kind_mismatch` for a missing row.
    pub fn kind_op(&self, a: KindId, op: Op, b: KindId) -> Result<KindId, UnitError> {
        if let Some(r) = self.ops.get(&(a, op, b)) {
            return Ok(*r);
        }
        let info = |k: KindId| &self.kinds[k.0 as usize];
        let msg = || format!("{} {op:?} {}", info(a).name, info(b).name);
        if info(a).absolute || info(b).absolute {
            return Err(UnitError::AbsoluteInDeltaPosition(msg()));
        }
        match op {
            Op::Mul | Op::Div => Ok(KIND_FREE),
            Op::Add | Op::Sub if a == b || b == KIND_FREE => Ok(a),
            Op::Add | Op::Sub if a == KIND_FREE => Ok(b),
            Op::Add | Op::Sub => Err(UnitError::KindMismatch(msg())),
        }
    }
}

fn str_field<'a>(r: &'a toml::Table, k: &str) -> Option<&'a str> {
    r.get(k).and_then(toml::Value::as_str)
}

/// `UNIT_EXPR := UNIT_TERM (/[*\/]/ UNIT_TERM)*`;
/// `UNIT_TERM := (UNIT | "1") [^-?[0-9]+ | ^([0-9]+/[0-9]+)] | "(" UNIT_EXPR ")"`.
struct ExprParser<'a> {
    s: &'a [u8],
    i: usize,
    t: &'a UnitTable,
    text: &'a str,
}

impl ExprParser<'_> {
    fn err(&self, m: &str) -> UnitError {
        UnitError::Unknown(format!("{:?}: {m}", self.text))
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn expr(&mut self) -> Result<Parsed, UnitError> {
        let mut acc = self.term()?;
        while let Some(c @ (b'*' | b'/')) = self.peek() {
            self.i += 1;
            let rhs = self.term()?;
            let (dim, scale) = if c == b'*' {
                (acc.dim.mul(&rhs.dim), acc.scale.checked_mul(&rhs.scale))
            } else {
                (acc.dim.div(&rhs.dim), acc.scale.checked_div(&rhs.scale))
            };
            acc = Parsed {
                dim: dim.ok_or_else(|| self.err("exponent overflow"))?,
                scale: scale.map_err(|_| self.err("scale not exact"))?,
                offset: None,
                kind: KIND_FREE,
                simple: false,
            };
        }
        Ok(acc)
    }

    /// `^-?[0-9]+` or `^([0-9]+/[0-9]+)` after the `^`; returns `(p, q)`.
    fn exponent(&mut self) -> Result<(i32, i32), UnitError> {
        let num = |p: &mut Self| -> Result<i32, UnitError> {
            let start = p.i;
            while p.peek().is_some_and(|c| c.is_ascii_digit()) {
                p.i += 1;
            }
            std::str::from_utf8(&p.s[start..p.i])
                .ok()
                .and_then(|t| t.parse().ok())
                .ok_or_else(|| p.err("bad exponent"))
        };
        if self.peek() == Some(b'(') {
            self.i += 1;
            let p = num(self)?;
            if self.peek() != Some(b'/') {
                return Err(self.err("bad exponent"));
            }
            self.i += 1;
            let q = num(self)?;
            if self.peek() != Some(b')') || q == 0 {
                return Err(self.err("bad exponent"));
            }
            self.i += 1;
            return Ok((p, q));
        }
        let neg = self.peek() == Some(b'-');
        if neg {
            self.i += 1;
        }
        let p = num(self)?;
        Ok((if neg { -p } else { p }, 1))
    }

    fn term(&mut self) -> Result<Parsed, UnitError> {
        if self.peek() == Some(b'(') {
            self.i += 1;
            let mut v = self.expr()?;
            if self.peek() != Some(b')') {
                return Err(self.err("missing )"));
            }
            self.i += 1;
            v.simple = false;
            return Ok(v);
        }
        let start = self.i;
        let base = if self.peek() == Some(b'1') {
            self.i += 1;
            Parsed {
                dim: Dim::dimensionless(),
                scale: Exact::one(),
                offset: None,
                kind: KIND_FREE,
                simple: false,
            }
        } else {
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_' || c == b'%')
            {
                self.i += 1;
            }
            if self.i == start {
                return Err(self.err("expected a unit"));
            }
            let sym =
                std::str::from_utf8(&self.s[start..self.i]).map_err(|_| self.err("not ASCII"))?;
            if self.peek() == Some(b'^') {
                // A whole symbol with its power (`Nm^3`) shadows symbol-then-power.
                let save = self.i;
                self.i += 1;
                let ok = self.exponent().is_ok();
                let whole = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
                if ok && let Some(p) = self.t.resolve(whole) {
                    return Ok(p);
                }
                self.i = save;
            }
            self.t
                .resolve(sym)
                .ok_or_else(|| UnitError::Unknown(format!("{sym:?}")))?
        };
        if self.peek() != Some(b'^') {
            return Ok(base);
        }
        self.i += 1;
        let (p, q) = self.exponent()?;
        let qu = u32::try_from(q).map_err(|_| self.err("bad exponent"))?;
        Ok(Parsed {
            dim: base
                .dim
                .pow(p, q)
                .ok_or_else(|| self.err("exponent overflow"))?,
            scale: base
                .scale
                .checked_pow_ratio(p, qu)
                .map_err(|_| self.err("scale not exact"))?,
            offset: None,
            kind: KIND_FREE,
            simple: false,
        })
    }
}
