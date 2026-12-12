//! The keyword tables of `registry/keywords.tsv` (grammar.ebnf.md, Registry tables).

use std::collections::HashSet;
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

    fn from_name(s: &str) -> Option<Self> {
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
}

const BUILTIN_TSV: &str = include_str!("../../../../docs/spec/lithos/registry/keywords.tsv");

impl KeywordTable {
    /// Load `keywords.tsv` text: a header row, then tab-separated rows whose columns 1, 2 and 4
    /// are product, word and position. Rows of other positions and malformed rows are skipped.
    pub fn from_tsv(tsv: &str) -> Self {
        let mut rows = HashSet::new();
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
            rows.insert((product, word, pos));
        }
        Self { rows }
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

    /// Number of rows loaded.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// True when no row was loaded.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}
