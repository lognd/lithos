//! Stage 0: the board carry joined with the facts of the part it mounts (cuprite 7.12; package WP-F1).
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use regolith_carry::Carry;
use regolith_diag::Symbol;
use regolith_num::Exact;

use crate::facts::FactDb;
use crate::types::{FrontFailure, PinFact, UnusedMode};

/// An accepted `BoardNetlist@1` carry bound to the alias of its `use` line.
#[derive(Debug, Clone)]
pub struct Board {
    _private: (),
}

/// Bind an accepted carry: find the program's MCU and join each of its pins with the part facts.
///
/// # Errors
/// [`FrontFailure::User`] with `Q07009 hardware_absent` or `Q03501 pin_role_unavailable`;
/// `FrontDefect::Unsupported` for a carry field outside the slice subset.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
pub fn bind_board(alias: &Symbol, carry: &Carry, facts: &FactDb) -> Result<Board, FrontFailure> {
    todo!("IC-QZ bind_board")
}

impl Board {
    /// The alias of the `use` line.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn alias(&self) -> &Symbol {
        todo!("IC-QZ Board::alias")
    }
    /// The instance name of the program's MCU on the board, `u2`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn mcu(&self) -> &Symbol {
        todo!("IC-QZ Board::mcu")
    }
    /// The part identity of the MCU, `lib.st.stm32g474ceu6`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn mcu_identity(&self) -> &Symbol {
        todo!("IC-QZ Board::mcu_identity")
    }
    /// The MCU's member of a net, `board.<net>`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn pin(&self, net: &Symbol) -> Option<&PinFact> {
        todo!("IC-QZ Board::pin")
    }
    /// The board's `unused <mcu>: <mode>;` line.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn unused(&self) -> Option<UnusedMode> {
        todo!("IC-QZ Board::unused")
    }
    /// Whether the carry states a board identity (`identity` other than `none`).
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn has_identity(&self) -> bool {
        todo!("IC-QZ Board::has_identity")
    }
    /// The core clock of the MCU in a power mode, in Hz.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    pub fn sysclk_hz(&self, mode: &Symbol) -> Option<Exact> {
        todo!("IC-QZ Board::sysclk_hz")
    }
}
