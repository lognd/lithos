//! Levels, emitters, products and tiers: the small enums of IC-DIAG.

use std::fmt;
use std::str::FromStr;

/// Why a string is not one of the spellings of an enum of this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellingError {
    what: &'static str,
    got: String,
}

impl SpellingError {
    fn new(what: &'static str, got: &str) -> SpellingError {
        SpellingError {
            what,
            got: got.to_owned(),
        }
    }
}

impl fmt::Display for SpellingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not a {}", self.got, self.what)
    }
}

impl std::error::Error for SpellingError {}

/// An enum with one fixed spelling per variant: `as_str`, `FromStr` and `Display` from one table.
macro_rules! spelled {
    (
        $(#[$meta:meta])*
        pub enum $name:ident ($what:literal) {
            $( $(#[$vmeta:meta])* $variant:ident => $spelling:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl $name {
            /// Every variant with its spelling, in declaration order.
            pub const SPELLINGS: &'static [($name, &'static str)] =
                &[ $( ($name::$variant, $spelling), )+ ];

            /// The spelling.
            pub fn as_str(self) -> &'static str {
                Self::SPELLINGS
                    .iter()
                    .find(|(v, _)| *v == self)
                    .map_or("", |(_, s)| s)
            }
        }

        impl FromStr for $name {
            type Err = SpellingError;

            fn from_str(s: &str) -> Result<$name, SpellingError> {
                Self::SPELLINGS
                    .iter()
                    .find(|(_, t)| *t == s)
                    .map(|(v, _)| *v)
                    .ok_or_else(|| SpellingError::new($what, s))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

spelled! {
    /// A diagnostic level: `off | report | error`, never `warn` (IC-DIAG; lithos 13.11).
    pub enum Severity ("level (off, report, error)") {
        /// Switched off by a counted waiver: printed nowhere.
        Off => "off",
        /// Reported; does not refuse a plain `check`.
        Report => "report",
        /// Refuses.
        Error => "error",
    }
}

spelled! {
    /// The owner of a code block: a `CODES.md` section (lithos 14.1.7, CANON K30).
    pub enum Product ("product") {
        /// `Q` codes.
        Quartzite => "quartzite",
        /// `G` codes.
        Galena => "galena",
        /// `C` codes.
        Cuprite => "cuprite",
        /// `H` codes.
        Hematite => "hematite",
        /// `F` codes.
        Fluorite => "fluorite",
        /// `R` codes: the regolith kernel.
        Regolith => "regolith",
        /// `M` codes: the `lithos` tools and magnetite.
        Tools => "tools",
        /// `T` codes: testing, scenarios and the bench.
        Testing => "testing",
        /// `P` codes: producers and evidence adapters.
        Producers => "producers",
    }
}

spelled! {
    /// The kernel step of a `kernel(<step>)` emitter (lithos 11.11, `emitter`).
    pub enum KernelStep ("kernel step") {
        /// `R10xxx`.
        Syntax => "syntax",
        /// `R20xxx`.
        Names => "names",
        /// `R008xx`.
        CarryIo => "carry_io",
        /// `R25xxx`.
        TypeSpine => "type_spine",
        /// The relation-check `R26xxx` codes.
        RelationCheck => "relation_check",
        /// Every other `R26xxx` code.
        LedgerJoin => "ledger_join",
        /// The registry build.
        Registry => "registry",
        /// The conformance build.
        Conformance => "conformance",
    }
}

spelled! {
    /// The release tier that implements a check (lithos 1.4).
    pub enum Tier ("tier (v0, v0.5, v1)") {
        /// `v0`.
        V0 => "v0",
        /// `v0.5`.
        V05 => "v0.5",
        /// `v1`.
        V1 => "v1",
    }
}

impl Product {
    /// The product owning code letter `letter`.
    pub fn of_letter(letter: crate::Letter) -> Product {
        use crate::Letter;
        match letter {
            Letter::Q => Product::Quartzite,
            Letter::G => Product::Galena,
            Letter::C => Product::Cuprite,
            Letter::H => Product::Hematite,
            Letter::F => Product::Fluorite,
            Letter::R => Product::Regolith,
            Letter::M => Product::Tools,
            Letter::T => Product::Testing,
            Letter::P => Product::Producers,
        }
    }

    /// True for the five facet products, which emit their own codes.
    pub fn is_facet(self) -> bool {
        self < Product::Regolith
    }
}

/// Who emits a code (lithos 11.11, `emitter`; IC-DIAG `Row.emitter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Emitter {
    /// A facet product compiler.
    Product(Product),
    /// The kernel, at one step.
    Kernel(KernelStep),
    /// A producer or evidence adapter.
    Producer,
    /// `lithos test` or the bench runner.
    Runner,
    /// A `lithos` verb.
    Cli,
}

impl Emitter {
    /// The family default of `code` (lithos 11.11, `emitter` row): used when a row states none.
    pub fn default_for(code: crate::Code) -> Emitter {
        match Product::of_letter(code.letter()) {
            p if p.is_facet() => Emitter::Product(p),
            Product::Testing => Emitter::Runner,
            Product::Tools => Emitter::Cli,
            Product::Producers => Emitter::Producer,
            _ => Emitter::Kernel(kernel_step_of(code)),
        }
    }
}

/// The kernel step of an `R` code by the ranges of lithos 11.11.
fn kernel_step_of(code: crate::Code) -> KernelStep {
    let (stage, family, seq) = (code.stage(), code.family(), code.seq());
    let relation = family == 63 && matches!(seq, 20..=29 | 36 | 38..=40);
    match (stage, family / 10) {
        (1, 0) => KernelStep::Syntax,
        (2, 0) => KernelStep::Names,
        (2, 5) => KernelStep::TypeSpine,
        (2, 6) if relation => KernelStep::RelationCheck,
        (2, 6) => KernelStep::LedgerJoin,
        // R008xx; R0 outside it (carry and profile acceptance) has no family default in 11.11,
        // and its nearest step is carry_io.
        _ => KernelStep::CarryIo,
    }
}

impl FromStr for Emitter {
    type Err = SpellingError;

    fn from_str(s: &str) -> Result<Emitter, SpellingError> {
        let err = || SpellingError::new("emitter (lithos 11.11)", s);
        if let Some(step) = s.strip_prefix("kernel(").and_then(|r| r.strip_suffix(')')) {
            return step.parse().map(Emitter::Kernel).map_err(|_| err());
        }
        match s {
            "producer" => Ok(Emitter::Producer),
            "runner" => Ok(Emitter::Runner),
            "cli" => Ok(Emitter::Cli),
            _ => match s.parse::<Product>() {
                Ok(p) if p.is_facet() => Ok(Emitter::Product(p)),
                _ => Err(err()),
            },
        }
    }
}

impl fmt::Display for Emitter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Emitter::Product(p) => f.write_str(p.as_str()),
            Emitter::Kernel(step) => write!(f, "kernel({})", step.as_str()),
            Emitter::Producer => f.write_str("producer"),
            Emitter::Runner => f.write_str("runner"),
            Emitter::Cli => f.write_str("cli"),
        }
    }
}
