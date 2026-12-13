//! `lithos.lock` (CANON K21; text form lithos 10.1 Lock and lifecycle): the one lock type of the
//! workspace (N14-L213). This crate reads and prints it; `lithos-io` writes the file.

// The line grammars bind their fields by one-letter names in the order they are written.
#![allow(clippy::many_single_char_names)]

use regolith_diag::Diagnostic;
use regolith_hash::{Sha256, sha256};

use crate::error::diag;

/// `carry <K1 id> sha256:<K8 hash>` (`[locked]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LockedLine {
    /// The K1 carry id (no `#` key).
    pub id: String,
    /// The pinned K8 hash.
    pub hash: Sha256,
}

/// A `[packages]` line.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LockEntry {
    /// `<package> <version> sha256:<hash>[ path=<relative path>]`.
    Package {
        /// Package name.
        name: String,
        /// Version.
        version: String,
        /// Package hash.
        hash: Sha256,
        /// Relative path, for a path package.
        path: Option<String>,
    },
    /// `verified_against <package> <version> sha256:<hash> "<licensed edition, who, date>"`.
    VerifiedAgainst {
        /// Package name.
        package: String,
        /// Version.
        version: String,
        /// Package hash.
        hash: Sha256,
        /// The quoted note, without its quotes.
        note: String,
    },
}

/// `<engine id> <version> sha256:<hash> platform=<key>[ release]` (`[engines]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EngineLine {
    /// Engine id.
    pub id: String,
    /// Version.
    pub version: String,
    /// Executable hash.
    pub hash: Sha256,
    /// The `[toolchain] build` key of the host platform.
    pub platform: String,
    /// Whether this line carries the `release` mark.
    pub release: bool,
}

/// `remote = <uri>` (`[store]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoreLine {
    /// The remote URI.
    pub remote: String,
}

/// `<K1 board subject> <instance path> <reference> <uuid>` (`[refdes]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RefdesLine {
    /// Board subject, `cuprite:<board>@<rev>`.
    pub board: String,
    /// Instance path.
    pub instance: String,
    /// Reference designator.
    pub reference: String,
    /// UUID.
    pub uuid: String,
}

/// A `[computed]` line (advisory).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComputedLine {
    /// `ledger_index <store name> <seq> sha256:<index entry hash>`.
    LedgerIndex {
        /// Store name.
        store: String,
        /// Sequence number.
        seq: u64,
        /// Index entry hash.
        hash: Sha256,
    },
    /// `blob sha256:<hash> bytes=<n>`.
    Blob {
        /// Blob hash.
        hash: Sha256,
        /// Byte count.
        bytes: u64,
    },
    /// `graph <K1 id> -> <K1 id> sha256:<edge hash>`.
    Graph {
        /// From id.
        from: String,
        /// To id.
        to: String,
        /// Edge hash.
        hash: Sha256,
    },
}

/// The lock: `lithos-lock 1` and its six sections. `[refdes]` is held beside the five
/// sections IC-CARRY lists, since the 10.1 format has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lock {
    /// `[locked]`.
    pub locked: Vec<LockedLine>,
    /// `[packages]`.
    pub packages: Vec<LockEntry>,
    /// `[engines]`.
    pub engines: Vec<EngineLine>,
    /// `[store]`.
    pub store: Option<StoreLine>,
    /// `[refdes]`.
    pub refdes: Vec<RefdesLine>,
    /// `[computed]`.
    pub computed: Vec<ComputedLine>,
}

const SECTIONS: [&str; 6] = [
    "[locked]",
    "[packages]",
    "[engines]",
    "[store]",
    "[refdes]",
    "[computed]",
];

const MARKERS: [&str; 4] = ["<<<<<<<", "=======", ">>>>>>>", "|||||||"];

fn word(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_graphic() && c != b'"')
}

fn hash_of(s: &str) -> Option<Sha256> {
    let h = s.strip_prefix("sha256:")?;
    if h.len() != 64
        || !h
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return None;
    }
    Sha256::from_hex(h).ok()
}

fn count(s: &str) -> Option<u64> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) || !s.bytes().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    s.parse().ok()
}

impl LockedLine {
    fn parse(l: &str) -> Option<LockedLine> {
        let f: Vec<&str> = l.split(' ').collect();
        match f.as_slice() {
            ["carry", id, h] if word(id) && !id.contains('#') => Some(LockedLine {
                id: (*id).to_owned(),
                hash: hash_of(h)?,
            }),
            _ => None,
        }
    }
    fn print(&self) -> String {
        format!("carry {} {}", self.id, self.hash.to_prefixed())
    }
}

impl LockEntry {
    fn parse(l: &str) -> Option<LockEntry> {
        if let Some(rest) = l.strip_prefix("verified_against ") {
            let q = rest.find(" \"")?;
            let f: Vec<&str> = rest[..q].split(' ').collect();
            let note = rest[q + 2..].strip_suffix('"')?;
            if note.contains('"') || !note.bytes().all(|c| (0x20..0x7f).contains(&c)) {
                return None;
            }
            return match f.as_slice() {
                [p, v, h] if word(p) && word(v) => Some(LockEntry::VerifiedAgainst {
                    package: (*p).to_owned(),
                    version: (*v).to_owned(),
                    hash: hash_of(h)?,
                    note: note.to_owned(),
                }),
                _ => None,
            };
        }
        let f: Vec<&str> = l.split(' ').collect();
        let (n, v, h, path) = match f.as_slice() {
            [n, v, h] => (n, v, h, None),
            [n, v, h, p] => (n, v, h, Some(p.strip_prefix("path=").filter(|p| word(p))?)),
            _ => return None,
        };
        if !word(n) || !word(v) || *n == "verified_against" {
            return None;
        }
        Some(LockEntry::Package {
            name: (*n).to_owned(),
            version: (*v).to_owned(),
            hash: hash_of(h)?,
            path: path.map(str::to_owned),
        })
    }
    fn print(&self) -> String {
        match self {
            LockEntry::Package {
                name,
                version,
                hash,
                path,
            } => {
                let mut s = format!("{name} {version} {}", hash.to_prefixed());
                if let Some(p) = path {
                    s.push_str(" path=");
                    s.push_str(p);
                }
                s
            }
            LockEntry::VerifiedAgainst {
                package,
                version,
                hash,
                note,
            } => format!(
                "verified_against {package} {version} {} \"{note}\"",
                hash.to_prefixed()
            ),
        }
    }
}

impl EngineLine {
    fn parse(l: &str) -> Option<EngineLine> {
        let f: Vec<&str> = l.split(' ').collect();
        let (id, v, h, p, release) = match f.as_slice() {
            [id, v, h, p] => (id, v, h, p, false),
            [id, v, h, p, "release"] => (id, v, h, p, true),
            _ => return None,
        };
        let platform = p.strip_prefix("platform=").filter(|p| word(p))?;
        if !word(id) || !word(v) {
            return None;
        }
        Some(EngineLine {
            id: (*id).to_owned(),
            version: (*v).to_owned(),
            hash: hash_of(h)?,
            platform: platform.to_owned(),
            release,
        })
    }
    fn print(&self) -> String {
        format!(
            "{} {} {} platform={}{}",
            self.id,
            self.version,
            self.hash.to_prefixed(),
            self.platform,
            if self.release { " release" } else { "" }
        )
    }
}

impl StoreLine {
    fn parse(l: &str) -> Option<StoreLine> {
        let uri = l.strip_prefix("remote = ")?;
        word(uri).then(|| StoreLine {
            remote: uri.to_owned(),
        })
    }
    fn print(&self) -> String {
        format!("remote = {}", self.remote)
    }
}

impl RefdesLine {
    fn parse(l: &str) -> Option<RefdesLine> {
        let f: Vec<&str> = l.split(' ').collect();
        match f.as_slice() {
            [b, i, r, u] if [b, i, r, u].iter().all(|x| word(x)) => Some(RefdesLine {
                board: (*b).to_owned(),
                instance: (*i).to_owned(),
                reference: (*r).to_owned(),
                uuid: (*u).to_owned(),
            }),
            _ => None,
        }
    }
    fn print(&self) -> String {
        format!(
            "{} {} {} {}",
            self.board, self.instance, self.reference, self.uuid
        )
    }
}

impl ComputedLine {
    fn parse(l: &str) -> Option<ComputedLine> {
        let f: Vec<&str> = l.split(' ').collect();
        match f.as_slice() {
            ["ledger_index", s, n, h] if word(s) => Some(ComputedLine::LedgerIndex {
                store: (*s).to_owned(),
                seq: count(n)?,
                hash: hash_of(h)?,
            }),
            ["blob", h, b] => Some(ComputedLine::Blob {
                hash: hash_of(h)?,
                bytes: count(b.strip_prefix("bytes=")?)?,
            }),
            ["graph", a, "->", b, h] if word(a) && word(b) => Some(ComputedLine::Graph {
                from: (*a).to_owned(),
                to: (*b).to_owned(),
                hash: hash_of(h)?,
            }),
            _ => None,
        }
    }
    fn print(&self) -> String {
        match self {
            ComputedLine::LedgerIndex { store, seq, hash } => {
                format!("ledger_index {store} {seq} {}", hash.to_prefixed())
            }
            ComputedLine::Blob { hash, bytes } => {
                format!("blob {} bytes={bytes}", hash.to_prefixed())
            }
            ComputedLine::Graph { from, to, hash } => {
                format!("graph {from} -> {to} {}", hash.to_prefixed())
            }
        }
    }
}

fn mismatch(line: usize, what: impl Into<String>) -> Vec<Diagnostic> {
    vec![
        diag("M00101")
            .reason("malformed")
            .witness("line", line.to_string())
            .note(what.into()),
    ]
}

fn sorted(lines: &mut [String]) {
    lines.sort_unstable();
}

impl Lock {
    /// Read `lithos.lock` bytes; a function of the bytes only.
    ///
    /// # Errors
    /// `M00108 lock_conflict_markers` (one per marker line) when the file holds merge markers;
    /// otherwise `M00101 lock_mismatch` (reason `malformed`) for another format version, a
    /// missing or misplaced section header, an unsorted or repeated line, or a line outside its
    /// section's grammar.
    pub fn parse(bytes: &[u8]) -> Result<Lock, Vec<Diagnostic>> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Err(mismatch(0, "not UTF-8"));
        };
        let markers: Vec<Diagnostic> = text
            .split('\n')
            .enumerate()
            .filter(|(_, l)| MARKERS.iter().any(|m| l.starts_with(m)))
            .map(|(i, l)| {
                diag("M00108")
                    .witness("line", (i + 1).to_string())
                    .note(format!(
                        "conflict marker {:?}",
                        l.chars().take(7).collect::<String>()
                    ))
            })
            .collect();
        if !markers.is_empty() {
            return Err(markers);
        }
        let Some(body) = text.strip_suffix('\n') else {
            return Err(mismatch(0, "no final LF"));
        };
        let lines: Vec<&str> = body.split('\n').collect();
        if let Some((i, _)) = lines.iter().enumerate().find(|(_, l)| {
            l.is_empty()
                || l.contains('\r')
                || l.contains('\t')
                || l.ends_with(' ')
                || !l.is_ascii()
        }) {
            return Err(mismatch(
                i + 1,
                "blank line, CR, TAB, trailing space or non-ASCII",
            ));
        }
        if lines[0] != "lithos-lock 1" {
            return Err(mismatch(
                1,
                format!("format version {:?}, not \"lithos-lock 1\"", lines[0]),
            ));
        }
        let mut lock = Lock::default();
        let mut i = 1;
        for (si, header) in SECTIONS.iter().enumerate() {
            if lines.get(i) != Some(header) {
                return Err(mismatch(i + 1, format!("expected section {header}")));
            }
            i += 1;
            let mut prev: Option<&str> = None;
            while i < lines.len() && !lines[i].starts_with('[') {
                let l = lines[i];
                let n = i + 1;
                if prev.is_some_and(|p| l <= p) {
                    return Err(mismatch(n, format!("{header} lines unsorted or repeated")));
                }
                prev = Some(l);
                let ok = match si {
                    0 => LockedLine::parse(l).map(|x| lock.locked.push(x)),
                    1 => LockEntry::parse(l).map(|x| lock.packages.push(x)),
                    2 => EngineLine::parse(l).map(|x| lock.engines.push(x)),
                    3 if lock.store.is_none() => StoreLine::parse(l).map(|x| lock.store = Some(x)),
                    3 => None,
                    4 => RefdesLine::parse(l).map(|x| lock.refdes.push(x)),
                    _ => ComputedLine::parse(l).map(|x| lock.computed.push(x)),
                };
                if ok.is_none() {
                    return Err(mismatch(n, format!("{l:?} is not a {header} line")));
                }
                i += 1;
            }
        }
        if i != lines.len() {
            return Err(mismatch(i + 1, "text after [computed]"));
        }
        Ok(lock)
    }

    fn section_lines(&self) -> [Vec<String>; 6] {
        let mut s: [Vec<String>; 6] = [
            self.locked.iter().map(LockedLine::print).collect(),
            self.packages.iter().map(LockEntry::print).collect(),
            self.engines.iter().map(EngineLine::print).collect(),
            self.store.iter().map(StoreLine::print).collect(),
            self.refdes.iter().map(RefdesLine::print).collect(),
            self.computed.iter().map(ComputedLine::print).collect(),
        ];
        for v in &mut s {
            sorted(v);
        }
        s
    }

    /// The canonical text: sections in order, each sorted by bytes, one entry per line, an empty
    /// section as its header alone.
    pub fn print(&self) -> Vec<u8> {
        let mut out = String::from("lithos-lock 1\n");
        for (h, lines) in SECTIONS.iter().zip(self.section_lines()) {
            out.push_str(h);
            out.push('\n');
            for l in lines {
                out.push_str(&l);
                out.push('\n');
            }
        }
        out.into_bytes()
    }

    /// sha256 of the printed lines from `[locked]` through the line before `[computed]`, each
    /// LF-terminated (decision Q795).
    pub fn lock_hash(&self) -> Sha256 {
        let text = self.print();
        let s = std::str::from_utf8(&text).unwrap_or("");
        let start = s.find("[locked]\n").unwrap_or(0);
        let end = s.find("[computed]\n").unwrap_or(s.len());
        sha256(&text[start..end])
    }
}
