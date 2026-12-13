//! `regolith-sym` (layer L3): expression trees in canonical form, exact differentiation,
//! substitution, guarded rewrites, Euler-Lagrange, Hamilton, Legendre, first-order reduction,
//! linearisation with the trusted residual bound, `root_of`, fuel.
//!
//! Specified by lithos 4.9 (`sym`) and 4.10 (interface contract IC-SYM, task T12). Every
//! function is total: the fuel-taking ones stop with `R26340 sym_fuel_exceeded`, the others are
//! bounded by the size of their input. Toolchain 0.1.
//!
//! Local stand-ins until IC-STRUCT lands: [`Mat`] and [`Poly`] belong to `regolith-structured`
//! (4.10 shared types); they move there without a change of shape.

// math code names its quantities as the spec does (`f`, `z`, `a`, `b`, `c`, `d`)
#![allow(clippy::many_single_char_names)]

mod calc;
mod eval;
mod expr;
mod lin;
mod mech;

use std::fmt;

use regolith_num::Exact;

pub use calc::{Condition, Guarded, cancel, canonical, d, same_tree, subst};
pub use eval::{ad_forward, eval_band};
pub use expr::{Expr, Func, Node, Ratio, Sym};
pub use lin::{Linearization, Mat, Point, linearize};
pub use mech::{
    Eq, Hamiltonian, Lagrangian, OdeSystem, euler_lagrange, hamilton, legendre, to_first_order,
};

/// The work budget of a fuel-taking function (`policy { sym.fuel: n }`, lithos 4.9).
#[derive(Clone, Copy, Debug)]
pub struct Fuel {
    left: u64,
    limit: u64,
}

impl Fuel {
    /// A budget of `n` units (one unit is one node built or evaluated).
    pub fn new(n: u64) -> Fuel {
        Fuel { left: n, limit: n }
    }

    /// The budget of the internal calls that take none (bounded by their input instead).
    pub(crate) fn unlimited() -> Fuel {
        Fuel::new(u64::MAX)
    }

    /// The units left.
    pub fn left(&self) -> u64 {
        self.left
    }

    /// Spend `n` units.
    ///
    /// # Errors
    /// `SymError::Fuel` when fewer than `n` units are left (the budget is then empty).
    pub fn spend(&mut self, n: u64) -> Result<(), SymError> {
        if n > self.left {
            self.left = 0;
            return Err(SymError::Fuel { limit: self.limit });
        }
        self.left -= n;
        Ok(())
    }
}

/// A refusal of the symbolic toolbox; [`SymError::code`] is the diagnostic where one exists.
#[derive(Clone, Debug)]
pub enum SymError {
    /// The fuel ran out: `R26340 sym_fuel_exceeded`, never reclassified as a producer call.
    Fuel {
        /// The budget that was exceeded.
        limit: u64,
    },
    /// A closed algebraic chain or a DAE met by `to_first_order`: `R26339 dynamics_algebraic_loop`.
    AlgebraicLoop(String),
    /// A proof obligation the box does not discharge, e.g. `unproved: singular_hessian`.
    Unproved(&'static str),
    /// A symbol with no value or band.
    Unbound(String),
    /// The band engine refused an operand.
    Domain(String),
    /// Inputs of mismatched lengths or a form this tier does not handle.
    Shape(String),
}

impl SymError {
    /// The diagnostic code and slug, when the refusal has one.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            SymError::Fuel { .. } => Some("R26340 sym_fuel_exceeded"),
            SymError::AlgebraicLoop(_) => Some("R26339 dynamics_algebraic_loop"),
            _ => None,
        }
    }
}

impl fmt::Display for SymError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SymError::Fuel { limit } => {
                write!(f, "R26340 sym_fuel_exceeded: fuel {limit} exhausted")
            }
            SymError::AlgebraicLoop(m) => write!(f, "R26339 dynamics_algebraic_loop: {m}"),
            SymError::Unproved(r) => write!(f, "unproved: {r}"),
            SymError::Unbound(s) => write!(f, "symbol `{s}` has no value"),
            SymError::Domain(m) => write!(f, "operand outside domain: {m}"),
            SymError::Shape(m) => write!(f, "shape: {m}"),
        }
    }
}

impl std::error::Error for SymError {}

/// A polynomial `sum c_i x^i`, coefficients low to high (stand-in for IC-STRUCT `Poly<T>`).
#[derive(Clone, Debug)]
pub struct Poly<T> {
    /// The coefficients, low degree first.
    pub coeffs: Vec<T>,
}

/// The `index`-th real root of a polynomial, in increasing order: a value; its evaluation is
/// tier v0.5 (lithos 4.10).
#[derive(Clone, Debug)]
pub struct AlgebraicNumber {
    poly: Poly<Exact>,
    index: u32,
}

impl AlgebraicNumber {
    /// The defining polynomial, trailing zero coefficients removed.
    pub fn poly(&self) -> &Poly<Exact> {
        &self.poly
    }

    /// The root index.
    pub fn index(&self) -> u32 {
        self.index
    }
}

/// `root_of(p, index)` as a value (lithos 4.10; evaluation v0.5).
pub fn root_of(p: &Poly<Exact>, index: u32) -> AlgebraicNumber {
    let mut coeffs = p.coeffs.clone();
    while coeffs.last().is_some_and(Exact::is_zero) {
        coeffs.pop();
    }
    AlgebraicNumber {
        poly: Poly { coeffs },
        index,
    }
}
