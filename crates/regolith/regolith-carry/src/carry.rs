//! The `.lart` file: header, envelope, sections; `parse` (the acceptance matrix) and `print`.

use std::collections::BTreeMap;

use regolith_hash::Sha256;

use crate::error::{AcceptError, Refusal};
use crate::kinds::{KindRegistry, KindRole, KindRow};
use crate::value::{Value, is_key, parse_top};
use crate::{ProfileVersion, hashes};

/// The fixed header order (lithos 4.8; `adopted_from` and `rebound_from` follow `origin`,
/// `profile` follows `producer`, the envelope fields come last).
pub const HEADER_ORDER: [&str; 19] = [
    "kind",
    "subject",
    "role",
    "origin",
    "adopted_from",
    "rebound_from",
    "posture",
    "status",
    "claim_mode",
    "producer",
    "profile",
    "numeric_env",
    "platform_scope",
    "request_hash",
    "hash",
    "self_hash",
    "computed_from",
    "inputs",
    "captured_by",
];

const ENVELOPE: [&str; 3] = ["computed_from", "inputs", "captured_by"];

/// The section names, in file order.
pub const SECTION_ORDER: [&str; 6] = ["request", "values", "claims", "waivers", "custody", "notes"];

/// The inline body limit (CANON K21): the bytes of the hashed sections.
pub const INLINE_LIMIT: usize = 64 * 1024;

fn order_index(key: &str) -> Option<usize> {
    HEADER_ORDER.iter().position(|k| *k == key)
}

/// The header lines other than the envelope fields, in file order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    lines: Vec<(String, String)>,
}

impl Header {
    /// An empty header.
    pub fn new() -> Header {
        Header::default()
    }

    /// The text of a header line.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Set a header line: replaced in place, or inserted at its place in the fixed order (a
    /// key outside the order, a `Ledger@1` record field, goes last). The envelope fields are
    /// set through [`Carry::envelope_mut`]; `set` ignores them.
    pub fn set(&mut self, key: &str, text: &str) {
        if ENVELOPE.contains(&key) {
            return;
        }
        if let Some(slot) = self.lines.iter_mut().find(|(k, _)| k == key) {
            text.clone_into(&mut slot.1);
            return;
        }
        let at = match order_index(key) {
            Some(i) => self
                .lines
                .iter()
                .position(|(k, _)| order_index(k).is_none_or(|j| j > i))
                .unwrap_or(self.lines.len()),
            None => self.lines.len(),
        };
        self.lines.insert(at, (key.to_owned(), text.to_owned()));
    }

    /// Every line, in order.
    pub fn lines(&self) -> &[(String, String)] {
        &self.lines
    }
}

/// A reference to another carry, `<K1 id>@sha256:<hex>`, with the field paths a proof read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CarryRef {
    /// The K1 carry id.
    pub id: String,
    /// The K8 `hash` (an `Obligation@1` input: its `expr_hash`).
    pub hash: Sha256,
    /// `Proof@1.inputs` only: the sorted `---values` field paths read; `None` for all.
    pub fields: Option<Vec<String>>,
}

impl CarryRef {
    fn print(&self) -> String {
        let mut s = format!("{}@{}", self.id, self.hash.to_prefixed());
        if let Some(f) = &self.fields {
            s.push_str(" [");
            s.push_str(&f.join(", "));
            s.push(']');
        }
        s
    }
}

/// The envelope fields, outside `canonical_body` (CANON K8, K36).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Envelope {
    /// Value carries: the carries this one was computed from.
    pub computed_from: Option<Vec<CarryRef>>,
    /// `Proof@1`: the carries the proving stage read.
    pub inputs: Option<Vec<CarryRef>>,
    /// `Trace@1`: the run that captured it.
    pub captured_by: Option<CarryRef>,
}

/// A section: records `key: value`, keys sorted by bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    records: BTreeMap<String, Value>,
}

/// The `---request` section.
pub type Request = Section;

impl Section {
    /// An empty section.
    pub fn new() -> Section {
        Section::default()
    }
    /// Insert or replace a record.
    pub fn insert(&mut self, key: &str, v: Value) {
        self.records.insert(key.to_owned(), v);
    }
    /// A record.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.records.get(key)
    }
    /// Every record in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.records.iter()
    }
    /// The record count.
    pub fn len(&self) -> usize {
        self.records.len()
    }
    /// Whether the section has no record.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
    pub(crate) fn records(&self) -> &BTreeMap<String, Value> {
        &self.records
    }
    pub(crate) fn remove(&mut self, key: &str) -> Option<Value> {
        self.records.remove(key)
    }
}

/// A parsed carry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Carry {
    pub(crate) header: Header,
    pub(crate) envelope: Envelope,
    /// `request`, `values`, `claims`, `waivers`, `custody`, in that order.
    pub(crate) sections: [Option<Section>; 5],
    /// `---notes`: kept verbatim, never hashed, never read by a compiler.
    pub(crate) notes: Option<Vec<String>>,
}

/// The hashed sections by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionName {
    /// `---request`.
    Request,
    /// `---values`.
    Values,
    /// `---claims`.
    Claims,
    /// `---waivers`.
    Waivers,
    /// `---custody`.
    Custody,
}

impl SectionName {
    const ALL: [SectionName; 5] = [
        SectionName::Request,
        SectionName::Values,
        SectionName::Claims,
        SectionName::Waivers,
        SectionName::Custody,
    ];
    fn index(self) -> usize {
        self as usize
    }
    /// The name as spelled after `---` and in the projection.
    pub fn as_str(self) -> &'static str {
        SECTION_ORDER[self.index()]
    }
}

impl Carry {
    /// A carry from its parts (no check; [`parse`] is the acceptance check).
    pub fn new(header: Header, envelope: Envelope) -> Carry {
        Carry {
            header,
            envelope,
            sections: Default::default(),
            notes: None,
        }
    }
    /// The header.
    pub fn header(&self) -> &Header {
        &self.header
    }
    /// The header, mutable.
    pub fn header_mut(&mut self) -> &mut Header {
        &mut self.header
    }
    /// The envelope.
    pub fn envelope(&self) -> &Envelope {
        &self.envelope
    }
    /// The envelope, mutable.
    pub fn envelope_mut(&mut self) -> &mut Envelope {
        &mut self.envelope
    }
    /// A section.
    pub fn section(&self, s: SectionName) -> Option<&Section> {
        self.sections[s.index()].as_ref()
    }
    /// Set or clear a section (an empty section is cleared: there is no empty section).
    pub fn set_section(&mut self, s: SectionName, sec: Option<Section>) {
        self.sections[s.index()] = sec.filter(|x| !x.is_empty());
    }
    /// `---request`.
    pub fn request(&self) -> Option<&Section> {
        self.section(SectionName::Request)
    }
    /// `---values`.
    pub fn values(&self) -> Option<&Section> {
        self.section(SectionName::Values)
    }
    /// `---custody`.
    pub fn custody(&self) -> Option<&Section> {
        self.section(SectionName::Custody)
    }
    /// `---notes`, verbatim lines.
    pub fn notes(&self) -> Option<&[String]> {
        self.notes.as_deref()
    }
    /// Set the notes lines (none may start with `---`).
    pub fn set_notes(&mut self, lines: Option<Vec<String>>) {
        self.notes = lines.filter(|l| !l.is_empty());
    }
    /// The header `kind`.
    pub fn kind(&self) -> &str {
        self.header.get("kind").unwrap_or("")
    }
    /// The header `subject` (the K1 carry id).
    pub fn subject(&self) -> &str {
        self.header.get("subject").unwrap_or("")
    }
    /// The header `role`.
    pub fn role(&self) -> &str {
        self.header.get("role").unwrap_or("")
    }
    /// A `sha256:` header field.
    pub fn header_hash(&self, key: &str) -> Option<Sha256> {
        Sha256::from_hex(self.header.get(key)?.strip_prefix("sha256:")?).ok()
    }

    /// Fill `hash` (every role but `gate`) and then `self_hash`.
    pub fn seal(&mut self) {
        if self.role() != "gate" {
            let h = hashes::hash(self);
            self.header.set("hash", &h.to_prefixed());
        }
        let s = hashes::self_hash(self);
        self.header.set("self_hash", &s.to_prefixed());
    }

    /// The request hash recomputed from this carry's own request, producer and numeric
    /// environment under `profile`; `None` without a producer line.
    pub fn recompute_request_hash(&self, profile: ProfileVersion) -> Option<Sha256> {
        let (id, ver) = self.header.get("producer")?.split_once(' ')?;
        let empty = Section::new();
        Some(hashes::request_hash(
            self.request().unwrap_or(&empty),
            &hashes::ProducerId::new(id, ver),
            &hashes::NumericEnv::new(self.header.get("numeric_env").unwrap_or("")),
            profile,
        ))
    }
}

/// Print options for the self-hash preimage.
pub(crate) struct PrintMode {
    pub notes: bool,
}

/// The canonical text of a carry (lithos 4.8 File layout).
pub fn print(c: &Carry) -> Vec<u8> {
    print_with(c, &PrintMode { notes: true }).into_bytes()
}

pub(crate) fn print_with(c: &Carry, mode: &PrintMode) -> String {
    let mut out = String::from("lart 1\n");
    for (k, v) in &c.header.lines {
        out.push_str(k);
        out.push_str(": ");
        out.push_str(v);
        out.push('\n');
    }
    let list = |l: &[CarryRef]| {
        let items: Vec<String> = l.iter().map(CarryRef::print).collect();
        format!("[{}]", items.join(", "))
    };
    let mut line = |k: &str, v: String| {
        out.push_str(k);
        out.push_str(": ");
        out.push_str(&v);
        out.push('\n');
    };
    if let Some(l) = &c.envelope.computed_from {
        line("computed_from", list(l));
    }
    if let Some(l) = &c.envelope.inputs {
        line("inputs", list(l));
    }
    if let Some(r) = &c.envelope.captured_by {
        line("captured_by", r.print());
    }
    for s in SectionName::ALL {
        if let Some(sec) = c.section(s) {
            out.push_str("---");
            out.push_str(s.as_str());
            out.push('\n');
            for (k, v) in sec.iter() {
                out.push_str(k);
                out.push_str(": ");
                out.push_str(&v.print());
                out.push('\n');
            }
        }
    }
    if mode.notes
        && let Some(n) = &c.notes
    {
        out.push_str("---notes\n");
        for l in n {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

fn err(r: Refusal, line: usize, d: impl Into<String>) -> AcceptError {
    AcceptError::new(r, line, d)
}

fn is_hash_text(t: &str) -> bool {
    t.strip_prefix("sha256:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    })
}

fn parse_ref_list(text: &str, with_fields: bool) -> Option<Vec<CarryRef>> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    let mut out: Vec<CarryRef> = Vec::new();
    if inner.is_empty() {
        return Some(out);
    }
    let mut rest = inner;
    loop {
        let (r, tail) = parse_ref(rest, with_fields)?;
        if let Some(prev) = out.last()
            && r.id.as_bytes() <= prev.id.as_bytes()
        {
            return None;
        }
        out.push(r);
        if tail.is_empty() {
            return Some(out);
        }
        rest = tail.strip_prefix(", ")?;
    }
}

fn parse_ref(text: &str, with_fields: bool) -> Option<(CarryRef, &str)> {
    let at = text.find("@sha256:")?;
    let id = &text[..at];
    if id.is_empty() || id.bytes().any(|c| !c.is_ascii_graphic() || c == b',') {
        return None;
    }
    let hex = text.get(at + 8..at + 8 + 64)?;
    let hash = Sha256::from_hex(hex).ok()?;
    if !is_hash_text(&format!("sha256:{hex}")) {
        return None;
    }
    let mut tail = &text[at + 8 + 64..];
    let mut fields = None;
    if with_fields && let Some(r) = tail.strip_prefix(" [") {
        let end = r.find(']')?;
        let fs: Vec<String> = r[..end].split(", ").map(str::to_owned).collect();
        if fs
            .iter()
            .any(|f| f.is_empty() || f.bytes().any(|c| !c.is_ascii_graphic() || c == b','))
            || fs.windows(2).any(|w| w[0] >= w[1])
        {
            return None;
        }
        fields = Some(fs);
        tail = &r[end + 1..];
    }
    Some((
        CarryRef {
            id: id.to_owned(),
            hash,
            fields,
        },
        tail,
    ))
}

fn producer_pinned(t: &str) -> bool {
    let Some((id, ver)) = t.split_once(' ') else {
        return false;
    };
    if id.is_empty() || !id.bytes().all(|c| c.is_ascii_graphic()) {
        return false;
    }
    let (core, extra) = match ver.find(['-', '+']) {
        Some(i) => (&ver[..i], Some(&ver[i + 1..])),
        None => (ver, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
        && extra.is_none_or(|e| {
            !e.is_empty()
                && e.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
        })
}

/// `any`, or a host triple `<arch>-<rest>` in lower case.
pub(crate) fn scope_ok(t: &str) -> bool {
    t == "any"
        || (t.contains('-')
            && !t.starts_with('-')
            && !t.ends_with('-')
            && t.bytes().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-' | b'.')
            }))
}
/// A header line: its line number, key and text.
type HeaderLine = (usize, String, String);

/// The lines of a carry file body, after the layout rules: UTF-8, `lart 1`, one final LF, no
/// blank line, CR, TAB or trailing space.
fn layout_lines(bytes: &[u8]) -> Result<Vec<&str>, AcceptError> {
    use Refusal as R;
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(err(R::RecordOrderInvalid, 0, "not UTF-8"));
    };
    let first = text.split('\n').next().unwrap_or("");
    if first != "lart 1" {
        return Err(err(
            R::FormatVersionUnsupported,
            1,
            format!("first line {first:?}, not \"lart 1\""),
        ));
    }
    let Some(body) = text.strip_suffix('\n') else {
        return Err(err(R::RecordOrderInvalid, 0, "no final LF"));
    };
    let lines: Vec<&str> = body.split('\n').collect();
    for (i, l) in lines.iter().enumerate() {
        let n = i + 1;
        if l.is_empty() {
            return Err(err(R::RecordOrderInvalid, n, "blank line"));
        }
        if l.contains('\r') || l.contains('\t') {
            return Err(err(R::RecordOrderInvalid, n, "CR or TAB"));
        }
        if l.ends_with(' ') {
            return Err(err(R::RecordOrderInvalid, n, "trailing space"));
        }
    }
    Ok(lines)
}
/// The line number of the header line `key`, 0 when absent.
fn header_line_no(raw: &[HeaderLine], key: &str) -> usize {
    raw.iter()
        .find(|(_, k, _)| k == key)
        .map_or(0, |(n, _, _)| *n)
}

/// The `key: text` header lines with their line numbers, and the index of the line after them.
fn header_lines(lines: &[&str]) -> Result<(Vec<HeaderLine>, usize), AcceptError> {
    use Refusal as R;
    let mut i = 1;
    let mut raw: Vec<HeaderLine> = Vec::new();
    while i < lines.len() && !lines[i].starts_with("---") {
        let n = i + 1;
        let Some((k, v)) = lines[i].split_once(": ") else {
            return Err(err(
                R::HeaderOrderInvalid,
                n,
                "a header line is `key: text`",
            ));
        };
        if !is_key(k)
            || v.is_empty()
            || v.starts_with(' ')
            || !v.bytes().all(|c| (0x20..0x7f).contains(&c))
        {
            return Err(err(
                R::HeaderOrderInvalid,
                n,
                format!("malformed header line {:?}", lines[i]),
            ));
        }
        raw.push((n, k.to_owned(), v.to_owned()));
        i += 1;
    }
    Ok((raw, i))
}

/// The header order rules: the fixed fields in order, free fields only after `self_hash` of a gate.
fn check_header_order(raw: &[HeaderLine], gate: bool) -> Result<(), AcceptError> {
    use Refusal as R;
    let mut last: Option<usize> = None;
    let mut seen_free: Vec<&str> = Vec::new();
    for (n, k, _) in raw {
        if let Some(ix) = order_index(k) {
            if !seen_free.is_empty() || last.is_some_and(|l| ix <= l) {
                return Err(err(
                    R::HeaderOrderInvalid,
                    *n,
                    format!("`{k}` repeated or out of order"),
                ));
            }
            last = Some(ix);
        } else {
            let after_self = last.is_some_and(|l| l >= order_index("self_hash").unwrap_or(0));
            if !gate || !after_self || seen_free.contains(&k.as_str()) {
                return Err(err(
                    R::HeaderOrderInvalid,
                    *n,
                    format!("header field `{k}` unknown, repeated or out of order"),
                ));
            }
            seen_free.push(k);
        }
    }
    Ok(())
}

/// The role matrix (2.4.2): the header fields a role requires and allows.
fn check_role_matrix(
    raw: &[HeaderLine],
    row: &KindRow,
    role: &str,
    kind: &str,
    gate: bool,
) -> Result<(), AcceptError> {
    use Refusal as R;
    let get = |key: &str| raw.iter().find(|(_, k, _)| k == key);
    let (required, allowed): (Vec<&str>, Vec<&str>) = if gate {
        (
            vec!["kind", "subject", "role", "request_hash", "self_hash"],
            vec![],
        )
    } else {
        let mut req = vec![
            "kind",
            "subject",
            "role",
            "origin",
            "posture",
            "status",
            "hash",
            "self_hash",
        ];
        let mut al = vec!["adopted_from", "rebound_from"];
        match role {
            "value" => {
                al.extend([
                    "claim_mode",
                    "producer",
                    "profile",
                    "numeric_env",
                    "platform_scope",
                    "request_hash",
                ]);
                if row.role() == KindRole::Value {
                    req.extend(["claim_mode", "request_hash"]);
                    al.push("computed_from");
                }
                if row.type_name() == "Trace" {
                    al.push("captured_by");
                }
            }
            "proof" => {
                req.push("request_hash");
                al.push("inputs");
            }
            _ => {}
        }
        (req, al)
    };
    for k in &required {
        if get(k).is_none() {
            return Err(err(
                R::HeaderOrderInvalid,
                0,
                format!("role {role} uses `{k}`, which is missing"),
            ));
        }
    }
    for (n, k, _) in raw {
        if order_index(k).is_some()
            && !required.contains(&k.as_str())
            && !allowed.contains(&k.as_str())
        {
            return Err(err(
                R::HeaderOrderInvalid,
                *n,
                format!("role {role} ({kind}) does not use `{k}`"),
            ));
        }
    }
    Ok(())
}

/// Read and accept a carry file: layout, header order and role matrix, kind, origin fields,
/// status, claim mode, producer pin, profile, platform scope, records and leaves, body size.
///
/// # Errors
/// The first refusal, `R00801`..`R00813` or `R26002 registry_mismatch`, with its line.
#[allow(clippy::too_many_lines)]
pub fn parse(
    bytes: &[u8],
    registry: &KindRegistry,
    profiles: &[ProfileVersion],
) -> Result<Carry, AcceptError> {
    use Refusal as R;
    let lines = layout_lines(bytes)?;

    // Header lines.
    let (raw, mut i) = header_lines(&lines)?;
    let role_text = raw
        .iter()
        .find(|(_, k, _)| k == "role")
        .map(|(_, _, v)| v.clone());
    let gate = role_text.as_deref() == Some("gate");
    check_header_order(&raw, gate)?;
    let get = |key: &str| {
        raw.iter()
            .find(|(_, k, _)| k == key)
            .map(|(n, _, v)| (*n, v.as_str()))
    };

    let Some((kn, kind)) = get("kind") else {
        return Err(err(R::HeaderOrderInvalid, 2, "no `kind` line"));
    };
    let row = registry.lookup(kind).map_err(|mut e| {
        e.line = kn;
        e
    })?;
    let Some(role) = role_text.as_deref() else {
        return Err(err(R::HeaderOrderInvalid, 0, "no `role` line"));
    };
    if !matches!(role, "value" | "intent" | "proof" | "gate") {
        return Err(err(
            R::HeaderOrderInvalid,
            header_line_no(&raw, "role"),
            format!("role {role:?}"),
        ));
    }
    let expect_role = match row.role() {
        KindRole::Value | KindRole::Ledger => "value",
        KindRole::Intent => "intent",
        KindRole::Proof => "proof",
        KindRole::Gate => "gate",
    };
    if role != expect_role {
        return Err(err(
            R::RegistryMismatch,
            header_line_no(&raw, "role"),
            format!("{kind} is registered with role {expect_role}, stored {role}"),
        ));
    }

    // The role matrix (2.4.2).
    check_role_matrix(&raw, row, role, kind, gate)?;

    // Field values.
    for k in ["request_hash", "hash", "self_hash"] {
        if let Some((n, v)) = get(k)
            && !is_hash_text(v)
        {
            return Err(err(
                R::RecordOrderInvalid,
                n,
                format!("`{k}` is not sha256:<64 lower-case hex>"),
            ));
        }
    }
    if !gate {
        let (on, origin) = get("origin").unwrap_or((0, ""));
        let need = match origin {
            "derived" | "authored" | "measured" => None,
            "adopted" => Some("adopted_from"),
            "rebound" => Some("rebound_from"),
            o => {
                return Err(err(
                    R::OriginFieldsMissing,
                    on,
                    format!(
                        "origin {o:?} is none of derived, authored, measured, adopted, rebound"
                    ),
                ));
            }
        };
        for k in ["adopted_from", "rebound_from"] {
            if get(k).is_some() && need != Some(k) {
                return Err(err(
                    R::HeaderOrderInvalid,
                    header_line_no(&raw, k),
                    format!("`{k}` with origin {origin}"),
                ));
            }
        }
        if let Some(k) = need
            && get(k).is_none()
        {
            return Err(err(
                R::OriginFieldsMissing,
                on,
                format!("origin {origin} without `{k}`"),
            ));
        }
        let (sn, status) = get("status").unwrap_or((0, ""));
        if !matches!(status, "ok" | "failed") {
            return Err(err(
                R::StatusInvalid,
                sn,
                format!("stored status {status:?}; only ok or failed are stored"),
            ));
        }
        if let Some((n, m)) = get("claim_mode")
            && !matches!(m, "solves" | "satisfies" | "describes")
        {
            return Err(err(R::ClaimModeInvalid, n, format!("claim mode {m:?}")));
        }
        match get("producer") {
            Some((n, p)) => {
                if !producer_pinned(p) {
                    return Err(err(
                        R::ProducerVersionUnpinned,
                        n,
                        format!("producer {p:?} has no exact version"),
                    ));
                }
            }
            None => {
                if role == "value"
                    && row.role() == KindRole::Value
                    && matches!(origin, "derived" | "rebound")
                {
                    return Err(err(
                        R::ProducerVersionUnpinned,
                        on,
                        format!("a {origin} value carry names no producer and version"),
                    ));
                }
            }
        }
    }
    if let Some((n, p)) = get("profile")
        && !profiles.iter().any(|x| x.0 == p)
    {
        return Err(err(
            R::ProfileVersionUnsupported,
            n,
            format!("profile {p:?} is not carried by this kernel"),
        ));
    }
    if let Some((n, s)) = get("platform_scope")
        && !scope_ok(s)
    {
        return Err(err(
            R::PlatformScopeMismatch,
            n,
            format!("platform scope {s:?} is neither `any` nor a host triple"),
        ));
    }

    // Envelope.
    let mut envelope = Envelope::default();
    if let Some((n, t)) = get("computed_from") {
        envelope.computed_from = Some(parse_ref_list(t, false).ok_or_else(|| {
            err(
                R::RecordOrderInvalid,
                n,
                "computed_from is not a sorted [<id>@sha256:<hex>, ..] list",
            )
        })?);
    }
    if let Some((n, t)) = get("inputs") {
        envelope.inputs = Some(parse_ref_list(t, true).ok_or_else(|| {
            err(
                R::RecordOrderInvalid,
                n,
                "inputs is not a sorted [<id>@sha256:<hex> [<path>, ..], ..] list",
            )
        })?);
    }
    if let Some((n, t)) = get("captured_by") {
        let Some((r, "")) = parse_ref(t, false) else {
            return Err(err(
                R::RecordOrderInvalid,
                n,
                "captured_by is not <id>@sha256:<hex>",
            ));
        };
        envelope.captured_by = Some(r);
    }
    let mut header = Header::new();
    for (_, k, v) in &raw {
        if !ENVELOPE.contains(&k.as_str()) {
            header.lines.push((k.clone(), v.clone()));
        }
    }

    // Sections.
    let mut carry = Carry::new(header, envelope);
    let mut last_sec: Option<usize> = None;
    let mut body_bytes = 0usize;
    while i < lines.len() {
        let n = i + 1;
        let name = &lines[i][3..];
        let Some(ix) = SECTION_ORDER.iter().position(|s| *s == name) else {
            return Err(err(
                R::RecordOrderInvalid,
                n,
                format!("unknown section `---{name}`"),
            ));
        };
        if last_sec.is_some_and(|l| ix <= l) {
            return Err(err(
                R::RecordOrderInvalid,
                n,
                format!("section `---{name}` repeated or out of order"),
            ));
        }
        last_sec = Some(ix);
        i += 1;
        let start = i;
        while i < lines.len() && !lines[i].starts_with("---") {
            i += 1;
        }
        if start == i {
            return Err(err(
                R::RecordOrderInvalid,
                n,
                format!("empty section `---{name}`"),
            ));
        }
        if name == "notes" {
            carry.notes = Some(lines[start..i].iter().map(|s| (*s).to_owned()).collect());
            continue;
        }
        let mut sec = Section::new();
        let mut prev: Option<&str> = None;
        for (j, l) in lines[start..i].iter().enumerate() {
            let ln = start + j + 1;
            body_bytes += l.len() + 1;
            let Some((k, v)) = l.split_once(": ") else {
                return Err(err(R::RecordOrderInvalid, ln, "a record is `key: value`"));
            };
            if !is_key(k) {
                return Err(err(R::RecordOrderInvalid, ln, format!("record key {k:?}")));
            }
            if prev.is_some_and(|p| k.as_bytes() <= p.as_bytes()) {
                return Err(err(
                    R::RecordOrderInvalid,
                    ln,
                    format!("record `{k}` repeated or out of order"),
                ));
            }
            prev = Some(k);
            let val = parse_top(v).map_err(|(r, d)| err(r, ln, d))?;
            sec.records.insert(k.to_owned(), val);
        }
        carry.sections[ix] = Some(sec);
    }
    if body_bytes > INLINE_LIMIT {
        return Err(err(
            R::RecordOrderInvalid,
            0,
            format!(
                "inline body of {body_bytes} bytes exceeds 64 KiB; store it as a blob (CANON K21)"
            ),
        ));
    }

    // Origin fields that live in sections.
    if !gate {
        match carry.header.get("origin") {
            Some("measured") => {
                if carry.custody().is_none_or(|c| c.get("signed_by").is_none()) {
                    return Err(err(
                        R::OriginFieldsMissing,
                        header_line_no(&raw, "origin"),
                        "origin measured without a ---custody section naming signed_by",
                    ));
                }
            }
            Some("authored") => {
                let has_source = [SectionName::Request, SectionName::Values].iter().any(|s| {
                    carry.section(*s).is_some_and(|sec| {
                        sec.get("source").is_some()
                            || sec.iter().any(|(_, v)| v.has_key_deep("source"))
                    })
                });
                if !has_source {
                    return Err(err(
                        R::OriginFieldsMissing,
                        header_line_no(&raw, "origin"),
                        "origin authored without any `source`",
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(carry)
}
