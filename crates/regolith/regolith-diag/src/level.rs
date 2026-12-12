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

/// A diagnostic level: `off | report | error`, never `warn` (IC-DIAG; lithos 13.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Switched off by a counted waiver: printed nowhere.
    Off,
    /// Reported; does not refuse a plain `check`.
    Report,
    /// Refuses.
    Error,
}

impl Severity {
    /// The level as printed.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Off => "off",
            Severity::Report => "report",
            Severity::Error => "error",
        }
    }
}

impl FromStr for Severity {
    type Err = SpellingError;

    fn from_str(s: &str) -> Result<Severity, SpellingError> {
        match s {
            "off" => Ok(Severity::Off),
            "report" => Ok(Severity::Report),
            "error" => Ok(Severity::Error),
            _ => Err(SpellingError::new("level (off, report, error)", s)),
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The owner of a code block: a `CODES.md` section (lithos 14.1.7, CANON K30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Product {
    /// `Q` codes.
    Quartzite,
    /// `G` codes.
    Galena,
    /// `C` codes.
    Cuprite,
    /// `H` codes.
    Hematite,
    /// `F` codes.
    Fluorite,
    /// `R` codes: the regolith kernel.
    Regolith,
    /// `M` codes: the `lithos` tools and magnetite.
    Tools,
    /// `T` codes: testing, scenarios and the bench.
    Testing,
    /// `P` codes: producers and evidence adapters.
    Producers,
}

impl Product {
    /// The section name in `CODES.md`.
    pub fn as_str(self) -> &'static str {
        match self {
            Product::Quartzite => "quartzite",
            Product::Galena => "galena",
            Product::Cuprite => "cuprite",
            Product::Hematite => "hematite",
            Product::Fluorite => "fluorite",
            Product::Regolith => "regolith",
            Product::Tools => "tools",
            Product::Testing => "testing",
            Product::Producers => "producers",
        }
    }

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
        matches!(
            self,
            Product::Quartzite
                | Product::Galena
                | Product::Cuprite
                | Product::Hematite
                | Product::Fluorite
        )
    }
}

impl FromStr for Product {
    type Err = SpellingError;

    fn from_str(s: &str) -> Result<Product, SpellingError> {
        Ok(match s {
            "quartzite" => Product::Quartzite,
            "galena" => Product::Galena,
            "cuprite" => Product::Cuprite,
            "hematite" => Product::Hematite,
            "fluorite" => Product::Fluorite,
            "regolith" => Product::Regolith,
            "tools" => Product::Tools,
            "testing" => Product::Testing,
            "producers" => Product::Producers,
            _ => return Err(SpellingError::new("product", s)),
        })
    }
}

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The kernel step of a `kernel(<step>)` emitter (lithos 11.11, `emitter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KernelStep {
    /// `R10xxx`.
    Syntax,
    /// `R20xxx`.
    Names,
    /// `R008xx`.
    CarryIo,
    /// `R25xxx`.
    TypeSpine,
    /// The relation-check `R26xxx` codes.
    RelationCheck,
    /// Every other `R26xxx` code.
    LedgerJoin,
    /// The registry build.
    Registry,
    /// The conformance build.
    Conformance,
}

impl KernelStep {
    /// The step as written inside `kernel(..)`.
    pub fn as_str(self) -> &'static str {
        match self {
            KernelStep::Syntax => "syntax",
            KernelStep::Names => "names",
            KernelStep::CarryIo => "carry_io",
            KernelStep::TypeSpine => "type_spine",
            KernelStep::RelationCheck => "relation_check",
            KernelStep::LedgerJoin => "ledger_join",
            KernelStep::Registry => "registry",
            KernelStep::Conformance => "conformance",
        }
    }

    fn parse(s: &str) -> Option<KernelStep> {
        Some(match s {
            "syntax" => KernelStep::Syntax,
            "names" => KernelStep::Names,
            "carry_io" => KernelStep::CarryIo,
            "type_spine" => KernelStep::TypeSpine,
            "relation_check" => KernelStep::RelationCheck,
            "ledger_join" => KernelStep::LedgerJoin,
            "registry" => KernelStep::Registry,
            "conformance" => KernelStep::Conformance,
            _ => return None,
        })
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
        use crate::Letter;
        let product = Product::of_letter(code.letter());
        if product.is_facet() {
            return Emitter::Product(product);
        }
        match code.letter() {
            Letter::T => Emitter::Runner,
            Letter::M => Emitter::Cli,
            Letter::P => Emitter::Producer,
            _ => Emitter::Kernel(kernel_step_of(code)),
        }
    }
}

/// The kernel step of an `R` code by the ranges of lithos 11.11.
fn kernel_step_of(code: crate::Code) -> KernelStep {
    let (stage, family, seq) = (code.stage(), code.family(), code.seq());
    match (stage, family / 10) {
        (1, 0) => KernelStep::Syntax,
        (2, 0) => KernelStep::Names,
        (0, 0) if family == 8 => KernelStep::CarryIo,
        (2, 5) => KernelStep::TypeSpine,
        (2, 6)
            if family == 63
                && ((20..=29).contains(&seq) || seq == 36 || (38..=40).contains(&seq)) =>
        {
            KernelStep::RelationCheck
        }
        (2, 6) => KernelStep::LedgerJoin,
        // R0 outside R008xx (carry and profile acceptance) has no family default in 11.11;
        // the nearest step is carry_io.
        _ => KernelStep::CarryIo,
    }
}

impl FromStr for Emitter {
    type Err = SpellingError;

    fn from_str(s: &str) -> Result<Emitter, SpellingError> {
        let err = || SpellingError::new("emitter (lithos 11.11)", s);
        if let Some(step) = s.strip_prefix("kernel(").and_then(|r| r.strip_suffix(')')) {
            return KernelStep::parse(step).map(Emitter::Kernel).ok_or_else(err);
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

/// The release tier that implements a check (lithos 1.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    /// `v0`.
    V0,
    /// `v0.5`.
    V05,
    /// `v1`.
    V1,
}

impl FromStr for Tier {
    type Err = SpellingError;

    fn from_str(s: &str) -> Result<Tier, SpellingError> {
        match s {
            "v0" => Ok(Tier::V0),
            "v0.5" => Ok(Tier::V05),
            "v1" => Ok(Tier::V1),
            _ => Err(SpellingError::new("tier (v0, v0.5, v1)", s)),
        }
    }
}
