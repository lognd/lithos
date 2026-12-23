//! What the ERC rows state about one board besides refusals (cuprite 7.5, decision N14-L507).
//!
//! A row that runs either refuses, proves, or leaves the board `unproved` (a fact it needs is
//! not stated), or finds no subject (the set it ranges over is empty). `cup check` prints the
//! first as `erc:E<n> unproved` and counts it unchecked; the last is `checked: no subject` only
//! when the subject set was computed from a complete netlist.

use cuprite_front::Board;

/// Rows and facts the ERC rows reported on one board. A row is named `E<n>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Erc {
    /// The subject sets were computed from the whole netlist: no `module` instance, no port of
    /// a proto the front does not read, no skipped row that could add a subject.
    pub complete: bool,
    /// `(row, why)`: the row could not prove the board for want of a fact (`missing_fact ..`).
    pub unproved: Vec<(String, String)>,
    /// Rows whose subject set is empty on this board.
    pub empty_subject: Vec<String>,
}

impl Erc {
    /// The row `row` is unproved on this board because `why`.
    pub fn unproved(&mut self, row: &str, why: &str) {
        self.unproved.push((row.to_owned(), why.to_owned()));
    }

    /// The row `row` has an empty subject on this board.
    pub fn empty_subject(&mut self, row: &str) {
        self.empty_subject.push(row.to_owned());
    }
}

/// Skipped names that state no part, net, port or pin: one of this list cannot add a subject.
/// The last four are facts an E3 or E4 pass could not read on a net it did see; they hide no
/// member (`pull_path`: a mated net adds no subject, decision N14-L799; `pull_part_unread` is not
/// here: an unread part is a possible subject). `rail_ground_reference` names a rail member whose
/// ground E12 could not read; it hides no member (decision N14-L903). Every other name (`module`,
/// `unconnected_pin_roles`, `carry`, `mech`, ..) is read as one that might, so it makes the
/// netlist incomplete (fail closed).
const SUBJECT_FREE: [&str; 23] = [
    "require",
    "edge",
    "leak_allowed",
    "assumed",
    "source",
    "parasitic",
    "supply_event",
    "testpoint",
    "arbitrated_by",
    "driver_contention",
    "rail_source",
    "pull_rise_time",
    "pull_supply_budget",
    "pull_sink_limit",
    "pull_path",
    "pull_source_limit",
    "rail_ground_reference",
    "join:E10_spi_mode",
    "join:E1_fpga_port_set",
    "join:E2_fpga_port_direction",
    "join:E3_fpga_port_direction",
    "join:E11_io_standard",
    "join:E3_program_select",
];

/// Whether the subject sets of the rows are computed from the complete netlist of `board`.
pub(crate) fn is_complete(board: &Board) -> bool {
    board.modules.is_empty()
        && board.module_insts.is_empty()
        && board
            .skipped
            .iter()
            .all(|s| SUBJECT_FREE.contains(&s.as_str()) || s.starts_with("sense_chain."))
}
