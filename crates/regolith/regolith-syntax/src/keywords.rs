//! The keyword tables of `registry/keywords.tsv` (grammar.ebnf.md, Registry tables).

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// A product whose files the grammar parses; `kernel` words belong to all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Product {
    /// `.qz`, `.qzp`, `.qzf`.
    Quartzite,
    /// `.gln`.
    Galena,
    /// `.cup`, `.cupp`.
    Cuprite,
    /// `.hem`.
    Hematite,
    /// `.flu`.
    Fluorite,
}

impl Product {
    /// Every product.
    pub const ALL: [Self; 5] = [
        Self::Quartzite,
        Self::Galena,
        Self::Cuprite,
        Self::Hematite,
        Self::Fluorite,
    ];

    /// The product of a source file extension (without the dot).
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "qz" | "qzp" | "qzf" => Some(Self::Quartzite),
            "gln" => Some(Self::Galena),
            "cup" | "cupp" => Some(Self::Cuprite),
            "hem" => Some(Self::Hematite),
            "flu" => Some(Self::Fluorite),
            _ => None,
        }
    }

    /// The product's name as written in `keywords.tsv`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Quartzite => "quartzite",
            Self::Galena => "galena",
            Self::Cuprite => "cuprite",
            Self::Hematite => "hematite",
            Self::Fluorite => "fluorite",
        }
    }

    /// The product named `s` as written in `keywords.tsv` (`quartzite`).
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// The `position` column of a registry row that the parser reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    /// `<HEAD>`.
    Head,
    /// `<HEAD2>` (the word is the two words joined by one space).
    Head2,
    /// `<LEAD>`.
    Lead,
    /// `<CLAUSE>` (position `clause` or `callee`).
    Clause,
    /// `<QUAL>`.
    Qualifier,
}

impl Position {
    fn from_column(s: &str) -> Option<Self> {
        match s {
            "head" => Some(Self::Head),
            "head2" => Some(Self::Head2),
            "lead" => Some(Self::Lead),
            "clause" | "callee" => Some(Self::Clause),
            "qualifier" => Some(Self::Qualifier),
            _ => None,
        }
    }
}

/// One table row: product (`None` for kernel), word, position.
type Row = (Option<Product>, String, Position);

/// The registry tables, queried per product (kernel words count for every product).
#[derive(Debug, Clone, Default)]
pub struct KeywordTable {
    rows: HashSet<Row>,
    /// `near_miss` column: (row, the words blind readers wrote for it).
    near: Vec<(Row, Vec<String>)>,
    /// Heads whose `naming` is `nameless` or `either` (`<NAMELESS>`).
    nameless: HashSet<(Option<Product>, String)>,
    /// `body_kind` of `head` and `head2` rows; the first row of a word wins.
    body_kinds: HashMap<(Option<Product>, String), BodyKind>,
}

/// The `body_kind` column of a head row (grammar.ebnf.md Terminators; 3.1 principle 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKind {
    /// `record` or `-`: entries end with `,`, the last may omit it.
    Record,
    /// `statements`: every entry ends with `;`.
    Statements,
    /// `rows`: every `name: ..` line is a statement and ends with `;`.
    Rows,
    /// `code`: assignments end with `;`; a `key: value` entry is refused.
    Code,
}

impl BodyKind {
    /// The registry spelling.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Record => "record",
            Self::Statements => "statements",
            Self::Rows => "rows",
            Self::Code => "code",
        }
    }

    /// The terminator rule T wants for a non-declaration entry of this body.
    pub const fn terminator(self) -> char {
        match self {
            Self::Record => ',',
            _ => ';',
        }
    }
}

const BUILTIN_TSV: &str = include_str!("../../../../docs/spec/lithos/registry/keywords.tsv");

impl KeywordTable {
    /// Load `keywords.tsv` text: a header row, then tab-separated rows whose columns 1, 2 and 4
    /// are product, word and position. Rows of other positions and malformed rows are skipped.
    pub fn from_tsv(tsv: &str) -> Self {
        let mut rows = HashSet::new();
        let mut near = Vec::new();
        let mut nameless = HashSet::new();
        let mut body_kinds = HashMap::new();
        for line in tsv.lines().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 4 {
                continue;
            }
            let product = if cols[0] == "kernel" {
                None
            } else if let Some(p) = Product::from_name(cols[0]) {
                Some(p)
            } else {
                continue;
            };
            let Some(pos) = Position::from_column(cols[3]) else {
                continue;
            };
            let word = cols[1].split_whitespace().collect::<Vec<_>>().join(" ");
            let misses: Vec<String> = cols
                .get(10)
                .map(|c| {
                    c.split('|')
                        .map(str::trim)
                        .filter(|w| !w.is_empty() && *w != "-")
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            if pos == Position::Head
                && matches!(cols.get(13).map(|c| c.trim()), Some("nameless" | "either"))
            {
                nameless.insert((product, word.clone()));
            }
            if matches!(pos, Position::Head | Position::Head2) {
                let kind = match cols.get(6).map(|c| c.trim()) {
                    Some("statements") => Some(BodyKind::Statements),
                    Some("rows") => Some(BodyKind::Rows),
                    Some("code") => Some(BodyKind::Code),
                    Some("record") => Some(BodyKind::Record),
                    _ => None,
                };
                if let Some(k) = kind {
                    body_kinds.entry((product, word.clone())).or_insert(k);
                }
            }
            if !misses.is_empty() {
                near.push(((product, word.clone(), pos), misses));
            }
            rows.insert((product, word, pos));
        }
        Self {
            rows,
            near,
            nameless,
            body_kinds,
        }
    }

    /// The body kind of head `word` (one word, or a `<HEAD2>` joined by one space) for
    /// `product`: its registered `body_kind`, the product row before the kernel row; `Record`
    /// when the row says `-` or there is no row.
    pub fn body_kind(&self, product: Product, word: &str) -> BodyKind {
        self.body_kinds
            .get(&(Some(product), word.to_owned()))
            .or_else(|| self.body_kinds.get(&(None, word.to_owned())))
            .copied()
            .unwrap_or(BodyKind::Record)
    }

    /// The table built into this crate from `docs/spec/lithos/registry/keywords.tsv`.
    pub fn builtin() -> &'static Self {
        static TABLE: OnceLock<KeywordTable> = OnceLock::new();
        TABLE.get_or_init(|| Self::from_tsv(BUILTIN_TSV))
    }

    /// True when `word` has a row at `pos` for `product` or for the kernel.
    pub fn has(&self, product: Product, word: &str, pos: Position) -> bool {
        self.rows.contains(&(Some(product), word.to_owned(), pos))
            || self.rows.contains(&(None, word.to_owned(), pos))
    }

    /// True when `word` is a `<HEAD>` of another product and not of `product`
    /// (`<FOREIGN_HEAD>`).
    pub fn is_foreign_head(&self, product: Product, word: &str) -> bool {
        !self.has(product, word, Position::Head)
            && Product::ALL.into_iter().filter(|p| *p != product).any(|p| {
                self.rows
                    .contains(&(Some(p), word.to_owned(), Position::Head))
            })
    }

    /// True when `word` is a `<NAMELESS>` head of `product` or the kernel.
    pub fn is_nameless(&self, product: Product, word: &str) -> bool {
        self.nameless.contains(&(Some(product), word.to_owned()))
            || self.nameless.contains(&(None, word.to_owned()))
    }

    /// True when `word` is the first word of a `<HEAD2>` of `product` or the kernel.
    pub fn is_head2_first(&self, product: Product, word: &str) -> bool {
        self.rows.iter().any(|(p, w, q)| {
            *q == Position::Head2
                && (p.is_none() || *p == Some(product))
                && w.split(' ').next() == Some(word)
        })
    }

    /// The registered words of `pos` that `word` is a near miss of (grammar.ebnf.md Refusals
    /// step 4): listed in a row's `near_miss` column, else within one edit (words of up to six
    /// letters) or two (longer), case ignored; words of one or two letters never take part. At
    /// most three, a word sharing the first two letters first, then alphabetical.
    pub fn near_misses(&self, product: Product, word: &str, pos: Position) -> Vec<String> {
        let ours = |p: &Option<Product>| p.is_none() || *p == Some(product);
        let mut out: Vec<String> = self
            .near
            .iter()
            .filter(|((p, _, q), misses)| ours(p) && *q == pos && misses.iter().any(|m| m == word))
            .map(|((_, w, _), _)| w.clone())
            .collect();
        if out.is_empty() && word.len() > 2 {
            let lw = word.to_ascii_lowercase();
            let max = if word.len() > 6 { 2 } else { 1 };
            out = self
                .rows
                .iter()
                .filter(|(p, w, q)| {
                    ours(p) && *q == pos && w.len() > 2 && !w.contains(' ') && w != word
                })
                .filter(|(_, w, _)| osa_distance(&lw, &w.to_ascii_lowercase()) <= max)
                .map(|(_, w, _)| w.clone())
                .collect();
        }
        out.sort();
        out.dedup();
        let pre: String = word
            .chars()
            .take(2)
            .collect::<String>()
            .to_ascii_lowercase();
        out.sort_by_key(|w| !w.to_ascii_lowercase().starts_with(&pre));
        out.truncate(3);
        out
    }

    /// Number of rows loaded.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// True when no row was loaded.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Optimal string alignment distance: insertion, deletion, substitution, adjacent transposition.
fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::BUILTIN_TSV;

    /// The `guess` column (tenth) of the row for `product` and `word`.
    fn guess_of(product: &str, word: &str) -> String {
        BUILTIN_TSV
            .lines()
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .find(|c| c.len() > 9 && c[0] == product && c[1] == word)
            .map_or_else(
                || panic!("no row for {product} {word}"),
                |c| c[9].to_owned(),
            )
    }

    #[test]
    fn the_state_bracket_words_same_and_cancelled_are_guessable() {
        assert_eq!(guess_of("quartzite", "same"), "guessable");
        assert_eq!(guess_of("quartzite", "cancelled"), "guessable");
    }
}
