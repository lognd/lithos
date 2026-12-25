//! `quartzite-corpus`: dev-only reader of the toolchain corpus `conformance/quartzite/_toolchain/`
//! (quartzite 29.5.7 Corpus home and case forms; decision N14-L407). Never shipped; a dev-dependency of
//! the slice 1 tests only.
//!
//! It returns the case files as plain values (strings, bytes, hex strings left as written) and depends
//! on no quartzite crate: a dev-dependency may not depend on the crate under test (lithos 14.2.2), so
//! each test converts these values into IC-LIR and IC-OBJ types itself.
//!
//! Not in the 14.1.2 crate list: added by ticket ~ST200V7 as test infrastructure; a decision row is
//! owed (it matches the `quartzite-*` group pattern of 14.2.2, so the layer lint admits it).
//!
//! # Use
//! ```no_run
//! use quartzite_corpus::{CaseKind, cases, read_case, read_trace, read_units};
//! for case in cases(CaseKind::Interp) {
//!     let units = read_units(&case.path).unwrap(); // (name, bytes) in `unit_order`
//!     let run = read_case(&case.path).unwrap();    // `case.toml`
//!     let want = read_trace(&case.path).unwrap();  // `trace.txt` bytes
//!     # let _ = (units, run, want);
//! }
//! ```
//!
//! # Strictness
//! The readers are strict so that a corpus typo fails as a corpus defect, not as a pass:
//! - an unknown key in any TOML table of a case file is an error;
//! - every address and value string must be [`hex_u64`] form (`0x` and lower-case hex digits);
//! - byte strings (`writes.bytes`) must be an even number of lower-case hex digits;
//! - a `units/` file that `unit_order` does not name, or a named unit with no file, is an error;
//! - a `vectors.tsv` line must have exactly four tab-separated fields.
//!
//! Names starting with `.` (the `.gitkeep` markers) are never cases.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

/// The corpus root, `conformance/quartzite/_toolchain/` of the workspace.
pub fn root() -> PathBuf {
    repo_root().join("conformance/quartzite/_toolchain")
}

/// The kinds of toolchain case (29.5.7 table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaseKind {
    /// `lir/accept/<name>.lir`: one canonical unit that needs no other unit.
    LirAccept,
    /// `lir/build/<name>/`: `units/*.lir`, `build.toml`.
    LirBuild,
    /// `lir/refuse/<LVn>_<slug>/`: `units/*.lir`, `build.toml`, `expect.toml`.
    LirRefuse,
    /// `interp/<name>/`: `units/*.lir`, `build.toml`, `case.toml`, `trace.txt`.
    Interp,
    /// `e2e/<name>/`: an `interp` case plus `regions.toml` (hand-written units). A directory of `e2e/`
    /// that holds a `source.toml` is no case of this kind.
    E2e,
    /// `e2e/<name>/` built from source (decision N14-Q243): `source.toml`, `case.toml`, `trace.txt`
    /// (once accepted) and no `units/`, `build.toml` or `regions.toml`.
    E2eSource,
    /// `link/<name>/`: `objs/*.obj.json`, `regions.toml`, `expect.toml`.
    Link,
}

impl CaseKind {
    /// The directory under [`root`].
    pub fn dir(self) -> &'static str {
        match self {
            CaseKind::LirAccept => "lir/accept",
            CaseKind::LirBuild => "lir/build",
            CaseKind::LirRefuse => "lir/refuse",
            CaseKind::Interp => "interp",
            CaseKind::E2e | CaseKind::E2eSource => "e2e",
            CaseKind::Link => "link",
        }
    }
}

/// One case on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// Its kind.
    pub kind: CaseKind,
    /// The file stem (`LirAccept`) or the directory name.
    pub name: String,
    /// The `.lir` file (`LirAccept`) or the case directory.
    pub path: PathBuf,
}

/// Every case of a kind, sorted by name. An empty list is not an error.
///
/// `LirAccept` cases are the `*.lir` files of `lir/accept/`; every other kind's cases are the
/// subdirectories of its directory. Names starting with `.` are skipped.
///
/// # Panics
/// When the directory cannot be read (a corpus defect, not a test result), or an entry of
/// `lir/accept/` is neither a `.lir` file nor a dot file, or an entry of another kind's directory is
/// a file that is not a dot file.
pub fn cases(kind: CaseKind) -> Vec<Case> {
    let dir = root().join(kind.dir());
    let rd =
        fs::read_dir(&dir).unwrap_or_else(|e| panic!("corpus: cannot read {}: {e}", dir.display()));
    let mut out = Vec::new();
    for entry in rd {
        let entry = entry.unwrap_or_else(|e| panic!("corpus: {}: {e}", dir.display()));
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if kind == CaseKind::LirAccept {
            let Some(stem) = file_name.strip_suffix(".lir") else {
                panic!("corpus: {} is not a .lir file", path.display());
            };
            assert!(path.is_file(), "corpus: {} is not a file", path.display());
            out.push(Case {
                kind,
                name: stem.to_owned(),
                path,
            });
        } else {
            assert!(
                path.is_dir(),
                "corpus: {} is not a case directory",
                path.display()
            );
            let from_source = path.join("source.toml").exists();
            if (kind == CaseKind::E2e && from_source)
                || (kind == CaseKind::E2eSource && !from_source)
            {
                continue;
            }
            out.push(Case {
                kind,
                name: file_name,
                path,
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The case of that kind and name, when it exists.
///
/// # Panics
/// As [`cases`].
pub fn find(kind: CaseKind, name: &str) -> Option<Case> {
    cases(kind).into_iter().find(|c| c.name == name)
}

/// One `[[foreign]]` of `build.toml`: `{ sym, params, result }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignDecl {
    /// `sym`.
    pub sym: String,
    /// `params`: type spellings (`i32`, ..).
    pub params: Vec<String>,
    /// `result`: a type spelling; absent is `void`.
    pub result: Option<String>,
}

// frob:accept DUP002 because="BuildToml mirrors one stanza of a case file; its list fields match other records only in shape; drop when frob ~ZQQAAW6 ships"
/// `build.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildToml {
    /// `unit_order`: unit names; the `.lir` files are `units/<name>.lir`.
    pub unit_order: Vec<String>,
    /// `foreign`.
    pub foreign: Vec<ForeignDecl>,
}

/// `expect.toml` of a `lir/refuse` case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefuseExpect {
    /// `rule` (`LV12`).
    pub rule: String,
    /// `unit`.
    pub unit: String,
}

/// An extent of `[map] extents` or of a `link` expectation: hex strings as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtentHex {
    /// `lo`.
    pub lo: String,
    /// `hi`.
    pub hi: String,
    /// `load`.
    pub load: Option<String>,
}

/// `[map]` of `case.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapToml {
    /// `stack = [lo, hi]`.
    pub stack: (String, String),
    /// `symbols`: name to hex address value.
    pub symbols: BTreeMap<String, String>,
    /// `extents`: `"<region>.<kind>"` to extent.
    pub extents: BTreeMap<String, ExtentHex>,
}

/// One `writes` entry of a `[[foreign]]` of `case.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteHex {
    /// `addr`.
    pub addr: String,
    /// `bytes`: lower-case hex.
    pub bytes: String,
}

/// One `[[foreign]]` of `case.toml`, in call order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignScript {
    /// `sym`.
    pub sym: String,
    /// `result`.
    pub result: Option<String>,
    /// `writes`.
    pub writes: Vec<WriteHex>,
}

/// One `[[then]]` row of `case.toml`: an entry run of LI9, or `times` of them in a row (decision
/// N14-Q243).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThenRow {
    /// `entry`: a function `() -> void` of the build. Exactly one of `entry` and `vector` is present.
    pub entry: Option<String>,
    /// `vector`: the word index (from 0, word 0 is the stack pointer word) of the `vectors` item.
    pub vector: Option<u64>,
    /// `times`, default 1, at least 1.
    pub times: u64,
    /// `script`: the scripted loads of each of the `times` runs.
    pub script: Vec<String>,
    /// `waits` (LI8), default 0: the run states no `waits`.
    pub waits: u64,
}

/// `case.toml` (every address and value a hex string as in the trace text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseToml {
    /// `entry`.
    pub entry: String,
    /// `args`.
    pub args: Vec<String>,
    /// `ram`: `initialised` or `reset`.
    pub ram: String,
    /// `step_limit`.
    pub step_limit: u64,
    /// `script`.
    pub script: Vec<String>,
    /// `[map]`.
    pub map: MapToml,
    /// `[[foreign]]`.
    pub foreign: Vec<ForeignScript>,
    /// `waits` of the first run (LI8, decision N14-Q242); default 0: the run states none.
    pub waits: u64,
    /// `[[then]]`: the entry runs after the first run, in order (LI9).
    pub then: Vec<ThenRow>,
}

// frob:accept DUP002 because="SourceToml lists the sources, carries and facts of a case; the string lists share no behaviour; drop when frob ~ZQQAAW6 ships"
/// `source.toml` of a from-source `e2e` case (29.5.7; decision N14-Q243): what `qz::build_program`
/// is given. Every path is relative to the repository root, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceToml {
    /// `program`: the member name.
    pub program: String,
    /// `sources`: the `.qz` files.
    pub sources: Vec<String>,
    /// `carries`: the `.lart` carries.
    pub carries: Vec<String>,
    /// `facts`: the fact files (`.qzp`, `.qzf`).
    pub facts: Vec<String>,
}

// frob:accept DUP002 because="RegionHex is the text form of one region row; its string fields match unrelated records; drop when frob ~ZQQAAW6 ships"
/// One `[[region]]` of `regions.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionHex {
    /// `name`.
    pub name: String,
    /// `space`.
    pub space: String,
    /// `lo`.
    pub lo: String,
    /// `hi`.
    pub hi: String,
    /// `caps`.
    pub caps: Vec<String>,
}

/// `regions.toml` (29.5.7 Region table of a link).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionsToml {
    /// `arch`.
    pub arch: String,
    /// `unit_order`.
    pub unit_order: Vec<String>,
    /// `[[region]]`.
    pub regions: Vec<RegionHex>,
    /// `[place]`.
    pub place: BTreeMap<String, String>,
    /// `[stack] region`.
    pub stack_region: String,
    /// `[stack] size`.
    pub stack_size: String,
}

/// `expect.toml` of a `link` case: either the result or the one diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkExpect {
    /// `[symbols]`: name to hex address.
    pub symbols: BTreeMap<String, String>,
    /// `[extents]`: `"<region>.<kind>"` to extent.
    pub extents: BTreeMap<String, ExtentHex>,
    /// `not_placed`: section names.
    pub not_placed: Vec<String>,
    /// `code` and `slug` of the one diagnostic (`Q88003`, `region_capacity_exceeded`).
    pub diagnostic: Option<(String, String)>,
}

/// One line of `mc/<table>/vectors.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McVector {
    /// The 16-bit words.
    pub words: Vec<u16>,
    /// The table row name.
    pub row: String,
    /// `name=value` operands.
    pub operands: BTreeMap<String, i64>,
    /// The manual section.
    pub source: String,
}

// ---------------------------------------------------------------------------------------------
// TOML helpers (private).

/// A table being read: tracks which keys were taken so unknown keys can be refused.
struct Reader<'a> {
    what: String,
    table: &'a Table,
    seen: Vec<&'static str>,
}

impl<'a> Reader<'a> {
    fn new(what: impl Into<String>, table: &'a Table) -> Reader<'a> {
        Reader {
            what: what.into(),
            table,
            seen: Vec::new(),
        }
    }

    fn get(&mut self, key: &'static str) -> Option<&'a Value> {
        self.seen.push(key);
        self.table.get(key)
    }

    fn req(&mut self, key: &'static str) -> Result<&'a Value, String> {
        let what = self.what.clone();
        self.get(key)
            .ok_or_else(|| format!("{what}: missing key `{key}`"))
    }

    fn string(&mut self, key: &'static str) -> Result<String, String> {
        let v = self.req(key)?;
        as_string(v, &format!("{}.{key}", self.what))
    }

    fn opt_string(&mut self, key: &'static str) -> Result<Option<String>, String> {
        match self.get(key) {
            None => Ok(None),
            Some(v) => as_string(v, &format!("{}.{key}", self.what)).map(Some),
        }
    }

    fn strings(&mut self, key: &'static str) -> Result<Vec<String>, String> {
        let v = self.req(key)?;
        as_strings(v, &format!("{}.{key}", self.what))
    }

    fn opt_strings(&mut self, key: &'static str) -> Result<Vec<String>, String> {
        match self.get(key) {
            None => Ok(Vec::new()),
            Some(v) => as_strings(v, &format!("{}.{key}", self.what)),
        }
    }

    fn table(&mut self, key: &'static str) -> Result<&'a Table, String> {
        let v = self.req(key)?;
        v.as_table()
            .ok_or_else(|| format!("{}.{key}: not a table", self.what))
    }

    fn opt_count(&mut self, key: &'static str, default: u64) -> Result<u64, String> {
        match self.get(key) {
            None => Ok(default),
            Some(v) => v
                .as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .ok_or_else(|| format!("{}.{key}: not a non-negative integer", self.what)),
        }
    }

    fn opt_table(&mut self, key: &'static str) -> Result<Option<&'a Table>, String> {
        match self.get(key) {
            None => Ok(None),
            Some(v) => v
                .as_table()
                .map(Some)
                .ok_or_else(|| format!("{}.{key}: not a table", self.what)),
        }
    }

    fn opt_tables(&mut self, key: &'static str) -> Result<Vec<&'a Table>, String> {
        match self.get(key) {
            None => Ok(Vec::new()),
            Some(v) => as_tables(v, &format!("{}.{key}", self.what)),
        }
    }

    /// Refuse every key not taken.
    fn done(self) -> Result<(), String> {
        for k in self.table.keys() {
            if !self.seen.contains(&k.as_str()) {
                return Err(format!("{}: unknown key `{k}`", self.what));
            }
        }
        Ok(())
    }
}

fn as_string(v: &Value, what: &str) -> Result<String, String> {
    v.as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{what}: not a string"))
}

fn as_strings(v: &Value, what: &str) -> Result<Vec<String>, String> {
    let arr = v
        .as_array()
        .ok_or_else(|| format!("{what}: not an array"))?;
    arr.iter()
        .enumerate()
        .map(|(i, x)| as_string(x, &format!("{what}[{i}]")))
        .collect()
}

fn as_tables<'a>(v: &'a Value, what: &str) -> Result<Vec<&'a Table>, String> {
    let arr = v
        .as_array()
        .ok_or_else(|| format!("{what}: not an array"))?;
    arr.iter()
        .enumerate()
        .map(|(i, x)| {
            x.as_table()
                .ok_or_else(|| format!("{what}[{i}]: not a table"))
        })
        .collect()
}

fn check_hex(s: &str, what: &str) -> Result<(), String> {
    hex_u64(s).map(|_| ()).map_err(|e| format!("{what}: {e}"))
}

fn check_hex_bytes(s: &str, what: &str) -> Result<(), String> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!(
            "{what}: `{s}` is not an even number of lower-case hex digits"
        ));
    }
    Ok(())
}

fn string_map(t: &Table, what: &str, hex: bool) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for (k, v) in t {
        let w = format!("{what}.{k}");
        let s = as_string(v, &w)?;
        if hex {
            check_hex(&s, &w)?;
        }
        out.insert(k.clone(), s);
    }
    Ok(out)
}

fn extent_map(t: &Table, what: &str) -> Result<BTreeMap<String, ExtentHex>, String> {
    let mut out = BTreeMap::new();
    for (k, v) in t {
        let w = format!("{what}.{k}");
        let et = v.as_table().ok_or_else(|| format!("{w}: not a table"))?;
        let mut r = Reader::new(w.clone(), et);
        let lo = r.string("lo")?;
        let hi = r.string("hi")?;
        let load = r.opt_string("load")?;
        r.done()?;
        check_hex(&lo, &format!("{w}.lo"))?;
        check_hex(&hi, &format!("{w}.hi"))?;
        if let Some(l) = &load {
            check_hex(l, &format!("{w}.load"))?;
        }
        out.insert(k.clone(), ExtentHex { lo, hi, load });
    }
    Ok(out)
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------------------------------------
// Public readers.

/// A TOML file as a table.
///
/// # Errors
/// A message naming the file when it cannot be read or parsed.
pub fn read_toml(path: &Path) -> Result<Table, String> {
    let bytes = read_file(path)?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str::<Table>(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The `units/<name>.lir` of a unit, relative to its case directory (host separators).
fn unit_file(name: &str) -> PathBuf {
    Path::new("units").join(format!("{name}.lir"))
}

/// The `units/*.lir` of a case directory as (unit name, bytes), in `build.toml` `unit_order`.
///
/// # Errors
/// A message when a unit of `unit_order` has no file or a file is in no `unit_order`.
pub fn read_units(case_dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let build = read_build(case_dir)?;
    let dir = case_dir.join("units");
    let mut on_disk = Vec::new();
    let rd = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Some(stem) = name.strip_suffix(".lir") else {
            return Err(format!("{}: `{name}` is not a .lir file", dir.display()));
        };
        on_disk.push(stem.to_owned());
    }
    for stem in &on_disk {
        if !build.unit_order.contains(stem) {
            return Err(format!(
                "{}: {} is in no unit_order",
                case_dir.display(),
                unit_file(stem).display()
            ));
        }
    }
    let mut out = Vec::new();
    for (i, name) in build.unit_order.iter().enumerate() {
        if build.unit_order[..i].contains(name) {
            return Err(format!(
                "{}: unit `{name}` is twice in unit_order",
                case_dir.display()
            ));
        }
        if !on_disk.contains(name) {
            return Err(format!(
                "{}: unit `{name}` of unit_order has no {}",
                case_dir.display(),
                unit_file(name).display()
            ));
        }
        let bytes = read_file(&dir.join(format!("{name}.lir")))?;
        out.push((name.clone(), bytes));
    }
    Ok(out)
}

/// `build.toml` of a case directory.
///
/// # Errors
/// A message when the file is missing or malformed.
pub fn read_build(case_dir: &Path) -> Result<BuildToml, String> {
    let path = case_dir.join("build.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    let mut r = Reader::new(what.clone(), &t);
    let unit_order = r.strings("unit_order")?;
    let mut foreign = Vec::new();
    for (i, ft) in r.opt_tables("foreign")?.into_iter().enumerate() {
        let mut fr = Reader::new(format!("{what}: foreign[{i}]"), ft);
        let sym = fr.string("sym")?;
        let params = fr.strings("params")?;
        let result = fr.opt_string("result")?;
        fr.done()?;
        foreign.push(ForeignDecl {
            sym,
            params,
            result,
        });
    }
    r.done()?;
    Ok(BuildToml {
        unit_order,
        foreign,
    })
}

/// `expect.toml` of a `lir/refuse` case.
///
/// # Errors
/// A message when the file is missing or malformed (`rule` must be `LV` and a decimal number).
pub fn read_refuse_expect(case_dir: &Path) -> Result<RefuseExpect, String> {
    let path = case_dir.join("expect.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    let mut r = Reader::new(what.clone(), &t);
    let rule = r.string("rule")?;
    let unit = r.string("unit")?;
    r.done()?;
    let ok = rule
        .strip_prefix("LV")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    if !ok {
        return Err(format!("{what}: rule `{rule}` is not LV<n>"));
    }
    Ok(RefuseExpect { rule, unit })
}

/// `case.toml` of an `interp` or `e2e` case.
///
/// # Errors
/// A message when the file is missing or malformed (`ram` must be `initialised` or `reset`; every
/// address and value must be [`hex_u64`] form).
pub fn read_case(case_dir: &Path) -> Result<CaseToml, String> {
    let path = case_dir.join("case.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    let mut r = Reader::new(what.clone(), &t);
    let entry = r.string("entry")?;
    let args = r.strings("args")?;
    for (i, a) in args.iter().enumerate() {
        check_hex(a, &format!("{what}: args[{i}]"))?;
    }
    let ram = r.string("ram")?;
    if ram != "initialised" && ram != "reset" {
        return Err(format!(
            "{what}: ram `{ram}` is not `initialised` or `reset`"
        ));
    }
    let step_limit = r
        .req("step_limit")?
        .as_integer()
        .and_then(|n| u64::try_from(n).ok())
        .ok_or_else(|| format!("{what}: step_limit is not a non-negative integer"))?;
    let script = r.strings("script")?;
    for (i, s) in script.iter().enumerate() {
        check_hex(s, &format!("{what}: script[{i}]"))?;
    }
    let map_t = r.table("map")?;
    let mut mr = Reader::new(format!("{what}: [map]"), map_t);
    let stack_v = mr.strings("stack")?;
    let stack = match stack_v.as_slice() {
        [lo, hi] => {
            check_hex(lo, &format!("{what}: map.stack[0]"))?;
            check_hex(hi, &format!("{what}: map.stack[1]"))?;
            (lo.clone(), hi.clone())
        }
        _ => return Err(format!("{what}: map.stack is not [lo, hi]")),
    };
    // A from-source case states only the rows a test compares (29.5.7): `symbols` and `extents` may
    // be absent, which is the empty table.
    let symbols = match mr.opt_table("symbols")? {
        Some(t) => string_map(t, &format!("{what}: map.symbols"), true)?,
        None => BTreeMap::new(),
    };
    let extents = match mr.opt_table("extents")? {
        Some(t) => extent_map(t, &format!("{what}: map.extents"))?,
        None => BTreeMap::new(),
    };
    mr.done()?;
    let waits = r.opt_count("waits", 0)?;
    let mut foreign = Vec::new();
    for (i, ft) in r.opt_tables("foreign")?.into_iter().enumerate() {
        let fw = format!("{what}: foreign[{i}]");
        let mut fr = Reader::new(fw.clone(), ft);
        let sym = fr.string("sym")?;
        let result = fr.opt_string("result")?;
        if let Some(v) = &result {
            check_hex(v, &format!("{fw}.result"))?;
        }
        let mut writes = Vec::new();
        for (j, wt) in fr.opt_tables("writes")?.into_iter().enumerate() {
            let ww = format!("{fw}.writes[{j}]");
            let mut wr = Reader::new(ww.clone(), wt);
            let addr = wr.string("addr")?;
            let bytes = wr.string("bytes")?;
            wr.done()?;
            check_hex(&addr, &format!("{ww}.addr"))?;
            check_hex_bytes(&bytes, &format!("{ww}.bytes"))?;
            writes.push(WriteHex { addr, bytes });
        }
        fr.done()?;
        foreign.push(ForeignScript {
            sym,
            result,
            writes,
        });
    }
    let then = read_then_rows(r.opt_tables("then")?, &what)?;
    r.done()?;
    Ok(CaseToml {
        entry,
        args,
        ram,
        step_limit,
        script,
        map: MapToml {
            stack,
            symbols,
            extents,
        },
        foreign,
        waits,
        then,
    })
}

/// The `[[then]]` rows of `case.toml`.
fn read_then_rows(tables: Vec<&Table>, what: &str) -> Result<Vec<ThenRow>, String> {
    let mut then = Vec::new();
    for (i, tt) in tables.into_iter().enumerate() {
        let tw = format!("{what}: then[{i}]");
        let mut tr = Reader::new(tw.clone(), tt);
        let entry = tr.opt_string("entry")?;
        let vector = match tr.get("vector") {
            None => None,
            Some(v) => Some(
                v.as_integer()
                    .and_then(|n| u64::try_from(n).ok())
                    .ok_or_else(|| format!("{tw}.vector: not a non-negative integer"))?,
            ),
        };
        let times = tr.opt_count("times", 1)?;
        let script = tr.opt_strings("script")?;
        let waits = tr.opt_count("waits", 0)?;
        tr.done()?;
        if entry.is_some() == vector.is_some() {
            return Err(format!("{tw}: exactly one of `entry` and `vector`"));
        }
        if times == 0 {
            return Err(format!("{tw}: times is at least 1"));
        }
        for (j, s) in script.iter().enumerate() {
            check_hex(s, &format!("{tw}.script[{j}]"))?;
        }
        then.push(ThenRow {
            entry,
            vector,
            times,
            script,
            waits,
        });
    }
    Ok(then)
}

/// `source.toml` of a from-source `e2e` case. Such a case has no `units/`, `build.toml` or
/// `regions.toml` (29.5.7); each is refused here, as is an empty `program`, `sources` or `facts`, and
/// a path that is not relative to the repository root with `/` separators (absolute, a drive, a `\`,
/// an empty, `.` or `..` component).
///
/// # Errors
/// A message when the file is missing or malformed, or the case holds a hand-written-build file.
pub fn read_source(case_dir: &Path) -> Result<SourceToml, String> {
    let path = case_dir.join("source.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    for f in ["units", "build.toml", "regions.toml"] {
        if case_dir.join(f).exists() {
            return Err(format!(
                "{}: a from-source case holds no `{f}`",
                case_dir.display()
            ));
        }
    }
    let mut r = Reader::new(what.clone(), &t);
    let program = r.string("program")?;
    let sources = r.strings("sources")?;
    let carries = r.opt_strings("carries")?;
    let facts = r.strings("facts")?;
    r.done()?;
    if program.is_empty() {
        return Err(format!("{what}: empty program"));
    }
    for (key, list) in [("sources", &sources), ("facts", &facts)] {
        if list.is_empty() {
            return Err(format!("{what}: `{key}` is empty"));
        }
    }
    for (key, list) in [
        ("sources", &sources),
        ("carries", &carries),
        ("facts", &facts),
    ] {
        for p in list {
            let bad = p.starts_with('/')
                || p.contains('\\')
                || p.contains(':')
                || p.split('/').any(|c| c.is_empty() || c == "." || c == "..");
            if bad {
                return Err(format!(
                    "{what}: {key} path `{p}` is not relative to the repository root"
                ));
            }
        }
    }
    Ok(SourceToml {
        program,
        sources,
        carries,
        facts,
    })
}

/// The repository root, against which the paths of a [`SourceToml`] are read.
///
/// Found at run time, never baked in at compile time: worktrees share one build directory, so a path
/// recorded by a build made in another (since removed) checkout would be stale here.
///
/// # Panics
/// When no ancestor of the working directory or of the test executable holds a workspace
/// `Cargo.toml` (fail closed, rather than read from a guessed place).
pub fn repo_root() -> PathBuf {
    use std::sync::OnceLock;
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
        starts
            .iter()
            .flatten()
            .find_map(|s| find_workspace_root(s))
            .unwrap_or_else(|| {
                panic!(
                    "quartzite-corpus: no workspace Cargo.toml (with [workspace]) above the working \
                     directory {:?} or the executable {:?}; run the tests from inside the checkout",
                    std::env::current_dir().ok(),
                    std::env::current_exe().ok()
                )
            })
    })
    .clone()
}

/// The nearest ancestor of `start` (itself included) whose `Cargo.toml` has a `[workspace]` table.
fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    find_workspace_root_with(start, &|d| fs::read_to_string(d.join("Cargo.toml")).ok())
}

/// [`find_workspace_root`] over `manifest`, which returns the `Cargo.toml` text of a directory.
fn find_workspace_root_with(
    start: &Path,
    manifest: &dyn Fn(&Path) -> Option<String>,
) -> Option<PathBuf> {
    start.ancestors().find_map(|d| {
        let table: Table = manifest(d)?.parse().ok()?;
        table.contains_key("workspace").then(|| d.to_path_buf())
    })
}

/// `trace.txt` of an `interp` or `e2e` case, as bytes.
///
/// # Errors
/// A message when the file is missing.
pub fn read_trace(case_dir: &Path) -> Result<Vec<u8>, String> {
    read_file(&case_dir.join("trace.txt"))
}

/// `regions.toml` of an `e2e` or `link` case.
///
/// # Errors
/// A message when the file is missing or malformed.
pub fn read_regions(case_dir: &Path) -> Result<RegionsToml, String> {
    let path = case_dir.join("regions.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    let mut r = Reader::new(what.clone(), &t);
    let arch = r.string("arch")?;
    let unit_order = r.strings("unit_order")?;
    let mut regions = Vec::new();
    for (i, rt) in r.opt_tables("region")?.into_iter().enumerate() {
        let rw = format!("{what}: region[{i}]");
        let mut rr = Reader::new(rw.clone(), rt);
        let name = rr.string("name")?;
        let space = rr.string("space")?;
        let lo = rr.string("lo")?;
        let hi = rr.string("hi")?;
        let caps = rr.opt_strings("caps")?;
        rr.done()?;
        check_hex(&lo, &format!("{rw}.lo"))?;
        check_hex(&hi, &format!("{rw}.hi"))?;
        regions.push(RegionHex {
            name,
            space,
            lo,
            hi,
            caps,
        });
    }
    let place = string_map(r.table("place")?, &format!("{what}: [place]"), false)?;
    let st = r.table("stack")?;
    let mut sr = Reader::new(format!("{what}: [stack]"), st);
    let stack_region = sr.string("region")?;
    let stack_size = sr.string("size")?;
    sr.done()?;
    check_hex(&stack_size, &format!("{what}: stack.size"))?;
    r.done()?;
    Ok(RegionsToml {
        arch,
        unit_order,
        regions,
        place,
        stack_region,
        stack_size,
    })
}

/// `objs/*.obj.json` of a `link` case as (file stem, bytes), sorted by file name. The stem is the
/// file name without `.obj.json`.
///
/// # Errors
/// A message when the directory cannot be read or holds a file that is not `*.obj.json`.
pub fn read_objs(case_dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let dir = case_dir.join("objs");
    let rd = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if !name.ends_with(".obj.json") {
            return Err(format!("{}: `{name}` is not *.obj.json", dir.display()));
        }
        names.push(name);
    }
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let bytes = read_file(&dir.join(&name))?;
        let stem = name.trim_end_matches(".obj.json").to_owned();
        out.push((stem, bytes));
    }
    Ok(out)
}

/// `expect.toml` of a `link` case.
///
/// `code` and `slug` are both present or both absent; when present the case expects that one
/// diagnostic, and `[symbols]`, `[extents]`, `not_placed` must be absent.
///
/// # Errors
/// A message when the file is missing or malformed.
pub fn read_link_expect(case_dir: &Path) -> Result<LinkExpect, String> {
    let path = case_dir.join("expect.toml");
    let t = read_toml(&path)?;
    let what = path.display().to_string();
    let mut r = Reader::new(what.clone(), &t);
    let symbols = match r.get("symbols") {
        None => BTreeMap::new(),
        Some(v) => {
            let st = v
                .as_table()
                .ok_or_else(|| format!("{what}: [symbols] is not a table"))?;
            string_map(st, &format!("{what}: [symbols]"), true)?
        }
    };
    let extents = match r.get("extents") {
        None => BTreeMap::new(),
        Some(v) => {
            let et = v
                .as_table()
                .ok_or_else(|| format!("{what}: [extents] is not a table"))?;
            extent_map(et, &format!("{what}: [extents]"))?
        }
    };
    let not_placed = r.opt_strings("not_placed")?;
    let code = r.opt_string("code")?;
    let slug = r.opt_string("slug")?;
    r.done()?;
    let diagnostic = match (code, slug) {
        (None, None) => None,
        (Some(c), Some(s)) => {
            if !symbols.is_empty() || !extents.is_empty() || !not_placed.is_empty() {
                return Err(format!(
                    "{what}: a diagnostic case states no symbols, extents or not_placed"
                ));
            }
            Some((c, s))
        }
        _ => return Err(format!("{what}: `code` and `slug` go together")),
    };
    Ok(LinkExpect {
        symbols,
        extents,
        not_placed,
        diagnostic,
    })
}

/// `mc/<table>/vectors.tsv`.
///
/// Each line: words (lower-case hex 16-bit words, 1 to 4 digits each, separated by one space), row
/// name, operands (`name=value` separated by `,`, decimal values with an optional `-`; may be empty),
/// manual section (non-empty). Exactly four fields separated by tabs; no header, no blank line.
///
/// # Errors
/// A message naming the line of a malformed row, or the file when it cannot be read.
pub fn read_vectors(table: &str) -> Result<Vec<McVector>, String> {
    let path = root().join("mc").join(table).join("vectors.tsv");
    let bytes = read_file(&path)?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let at = format!("{}:{}", path.display(), n + 1);
        let fields: Vec<&str> = line.split('\t').collect();
        let [words_f, row, ops_f, source] = fields.as_slice() else {
            return Err(format!("{at}: {} fields, want 4", fields.len()));
        };
        let mut words = Vec::new();
        for w in words_f.split(' ') {
            let ok = !w.is_empty()
                && w.len() <= 4
                && w.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
            if !ok {
                return Err(format!("{at}: word `{w}` is not lower-case hex"));
            }
            words.push(u16::from_str_radix(w, 16).map_err(|e| format!("{at}: {e}"))?);
        }
        if row.is_empty() {
            return Err(format!("{at}: empty row name"));
        }
        let mut operands = BTreeMap::new();
        if !ops_f.is_empty() {
            for pair in ops_f.split(',') {
                let Some((k, v)) = pair.split_once('=') else {
                    return Err(format!("{at}: operand `{pair}` is not name=value"));
                };
                if k.is_empty() {
                    return Err(format!("{at}: operand `{pair}` has no name"));
                }
                let v: i64 = v
                    .parse()
                    .map_err(|e| format!("{at}: operand `{pair}`: {e}"))?;
                if operands.insert(k.to_owned(), v).is_some() {
                    return Err(format!("{at}: operand `{k}` twice"));
                }
            }
        }
        if source.is_empty() {
            return Err(format!("{at}: empty source"));
        }
        out.push(McVector {
            words,
            row: (*row).to_owned(),
            operands,
            source: (*source).to_owned(),
        });
    }
    Ok(out)
}

/// Parse a `0x..` hex string of the case files: `0x` and 1 to 16 lower-case hex digits.
///
/// # Errors
/// A message when `s` is not `0x` and hex digits.
pub fn hex_u64(s: &str) -> Result<u64, String> {
    let Some(d) = s.strip_prefix("0x") else {
        return Err(format!("`{s}` does not start with 0x"));
    };
    if d.is_empty() || d.len() > 16 || !d.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!("`{s}` is not 0x and 1 to 16 lower-case hex digits"));
    }
    u64::from_str_radix(d, 16).map_err(|e| format!("`{s}`: {e}"))
}

/// Decode a lower-case hex byte string (`writes.bytes`, a `hexbytes` of the text form).
///
/// # Errors
/// A message when `s` is not an even number of lower-case hex digits.
pub fn hex_bytes(s: &str) -> Result<Vec<u8>, String> {
    check_hex_bytes(s, "bytes")?;
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| format!("`{s}`: {e}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workspace_root_is_found_from_a_nested_dir_and_not_from_a_bare_one() {
        let nested = Path::new("/w/a/b");
        let none = |_: &Path| None;
        assert_eq!(find_workspace_root_with(nested, &none), None);
        let package_only =
            |d: &Path| (d == Path::new("/w")).then(|| "[package]\nname = \"x\"\n".to_string());
        assert_eq!(find_workspace_root_with(nested, &package_only), None);
        let workspace =
            |d: &Path| (d == Path::new("/w")).then(|| "[workspace]\nmembers = []\n".to_string());
        assert_eq!(
            find_workspace_root_with(nested, &workspace),
            Some(PathBuf::from("/w"))
        );
    }

    #[test]
    fn repo_root_is_this_checkout() {
        assert!(
            repo_root()
                .join("conformance/quartzite/_toolchain")
                .is_dir()
        );
    }

    #[test]
    fn hex_forms() {
        assert_eq!(hex_u64("0x2001fc00"), Ok(0x2001_fc00));
        assert_eq!(hex_u64("0x0"), Ok(0));
        assert!(hex_u64("2001").is_err());
        assert!(hex_u64("0x").is_err());
        assert!(hex_u64("0xABCD").is_err());
        assert_eq!(hex_bytes("00ff"), Ok(vec![0, 255]));
        assert!(hex_bytes("0f0").is_err());
    }

    #[test]
    fn the_skeleton_e2e_case_reads() {
        let c = find(CaseKind::E2e, "skeleton").expect("e2e/skeleton");
        let units = read_units(&c.path).unwrap();
        let names: Vec<&str> = units.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["startup", "app"]);
        let case = read_case(&c.path).unwrap();
        assert_eq!(case.entry, "reset");
        assert_eq!(case.ram, "initialised");
        assert_eq!(case.step_limit, 10000);
        assert_eq!(case.script, ["0x00000000", "0x00000001"]);
        assert_eq!(case.map.stack, ("0x2001fc00".into(), "0x20020000".into()));
        assert_eq!(case.map.symbols["tick"], "0x08000201");
        assert!(case.foreign.is_empty());
        let regions = read_regions(&c.path).unwrap();
        assert_eq!(regions.arch, "thumbv7em");
        assert_eq!(regions.regions.len(), 2);
        assert_eq!(regions.place["data_load"], "flash");
        assert_eq!(regions.stack_size, "0x400");
        assert!(read_trace(&c.path).unwrap().ends_with(b"end script_end\n"));
    }

    #[test]
    fn every_case_of_every_kind_reads() {
        for c in cases(CaseKind::LirAccept) {
            read_file(&c.path).unwrap();
        }
        for kind in [CaseKind::LirBuild, CaseKind::LirRefuse] {
            for c in cases(kind) {
                read_units(&c.path).unwrap();
            }
        }
        for c in cases(CaseKind::LirRefuse) {
            read_refuse_expect(&c.path).unwrap();
        }
        for kind in [CaseKind::Interp, CaseKind::E2e] {
            for c in cases(kind) {
                read_units(&c.path).unwrap();
                read_case(&c.path).unwrap();
                read_trace(&c.path).unwrap();
            }
        }
        for c in cases(CaseKind::E2e) {
            read_regions(&c.path).unwrap();
        }
        for c in cases(CaseKind::E2eSource) {
            read_source(&c.path).unwrap();
            read_case(&c.path).unwrap();
        }
        for c in cases(CaseKind::Link) {
            read_objs(&c.path).unwrap();
            read_regions(&c.path).unwrap();
            read_link_expect(&c.path).unwrap();
        }
        if root().join("mc/thumb/vectors.tsv").exists() {
            read_vectors("thumb").unwrap();
        }
    }
}
