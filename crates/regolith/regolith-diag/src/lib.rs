//! `regolith-diag` (layer L0): the code registry, the one text printer, the JSON stream object,
//! the edition RENUMBER table.
//!
//! Specified by lithos 14.1 (interface contract IC-DIAG, task T07); its edges are the rows of
//! lithos 14.2.2. Toolchain 0.1. Implemented so far: [`Code`]; [`Registry`] (from `CODES.md`);
//! [`Diagnostic`] with [`render_text`] and [`render_json`]; the exit classes of lithos 10.1; [`Symbol`].
//! Not yet: the RENUMBER table, the per-letter registry TOML of lithos 4.11.

mod exit;
mod level;
mod registry;
mod render;
mod symbol;

pub use exit::{ExitClass, exit_class, run_exit};
pub use level::{Emitter, KernelStep, Product, Severity, SpellingError, Tier};
pub use registry::{Registry, RegistryError, Row};
pub use render::{
    Diagnostic, FixIt, Replace, Span, Unregistered, render_json, render_json_line, render_text,
};
pub use symbol::Symbol;

use std::fmt;
use std::str::FromStr;

/// The code letter: the owner of a code block (lithos 14.1.7, CANON K30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Letter {
    /// Kernel (regolith) codes.
    R,
    /// Test, scenario and bench codes.
    T,
    /// Workspace, manifest and lock codes (`lithos` CLI).
    M,
    /// Producer and evidence-adapter codes.
    P,
    /// cuprite codes.
    C,
    /// quartzite codes.
    Q,
    /// galena codes.
    G,
    /// hematite codes.
    H,
    /// fluorite codes.
    F,
}

impl Letter {
    /// The letter of `c`, if it is one of the nine code letters.
    pub fn from_char(c: char) -> Option<Letter> {
        Some(match c {
            'R' => Letter::R,
            'T' => Letter::T,
            'M' => Letter::M,
            'P' => Letter::P,
            'C' => Letter::C,
            'Q' => Letter::Q,
            'G' => Letter::G,
            'H' => Letter::H,
            'F' => Letter::F,
            _ => return None,
        })
    }

    /// The letter as written in a code.
    pub fn as_char(self) -> char {
        match self {
            Letter::R => 'R',
            Letter::T => 'T',
            Letter::M => 'M',
            Letter::P => 'P',
            Letter::C => 'C',
            Letter::Q => 'Q',
            Letter::G => 'G',
            Letter::H => 'H',
            Letter::F => 'F',
        }
    }
}

/// A diagnostic code: a letter and five digits, the stage digit, two family digits and two
/// sequence digits (IC-DIAG). It prints as those six characters; spec text and user output never
/// print it without its slug (CANON K13), which is the printer's job, not this type's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code {
    letter: Letter,
    stage: u8,
    family: u8,
    seq: u8,
}

/// Why a string is not a [`Code`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeError(String);

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a code (a letter of RTMPCQGHF and five digits)",
            self.0
        )
    }
}

impl std::error::Error for CodeError {}

impl Code {
    /// The code letter.
    pub fn letter(self) -> Letter {
        self.letter
    }

    /// The stage digit, the first of the five digits (CANON K30).
    pub fn stage(self) -> u8 {
        self.stage
    }

    /// The two family digits.
    pub fn family(self) -> u8 {
        self.family
    }

    /// The two sequence digits.
    pub fn seq(self) -> u8 {
        self.seq
    }
}

impl FromStr for Code {
    type Err = CodeError;

    fn from_str(s: &str) -> Result<Code, CodeError> {
        let err = || CodeError(s.to_owned());
        let mut chars = s.chars();
        let letter = chars.next().and_then(Letter::from_char).ok_or_else(err)?;
        let digits: Vec<u8> = chars
            .map(|c| c.to_digit(10).and_then(|d| u8::try_from(d).ok()))
            .collect::<Option<_>>()
            .ok_or_else(err)?;
        let [stage, f1, f2, s1, s2] = digits[..] else {
            return Err(err());
        };
        Ok(Code {
            letter,
            stage,
            family: f1 * 10 + f2,
            seq: s1 * 10 + s2,
        })
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}{:02}{:02}",
            self.letter.as_char(),
            self.stage,
            self.family,
            self.seq
        )
    }
}
