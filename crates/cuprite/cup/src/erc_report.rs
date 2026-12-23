//! The erc rows a board reports unchecked, computed per board (cuprite 7.3 and 7.5, decision
//! N14-L507; rulings R1 and R2).
//!
//! The base is the rows with no running code. A row that runs can still leave the board
//! `unproved` (R1): it prints as `erc:E<n> unproved` and counts as unchecked, so
//! `--deny-unchecked` refuses it like any other. A row whose subject set is empty is
//! `checked: no subject` only when the subject set was computed from a complete netlist (R2);
//! on an incomplete netlist it stays unchecked. Unproved wins over everything: nothing here
//! turns an unchecked name into a checked one except that single, explicit case.

use std::collections::BTreeSet;

use cuprite_board::Erc;

/// What one board reports about its erc rows.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Report {
    /// Names of unchecked rows, sorted: `erc:E<n>` or `erc:E<n> unproved`.
    pub unchecked: Vec<String>,
    /// Rows checked with no subject, sorted: `erc:E<n>`.
    pub no_subject: Vec<String>,
    /// `erc:E<n>: <why>` for each unproved row, in report order.
    pub why: Vec<String>,
}

/// The report for `erc` over the rows `not_run` (names `erc:E<n>`) that have no code.
pub(crate) fn report(not_run: &[&str], erc: &Erc) -> Report {
    let mut unchecked: BTreeSet<String> = not_run.iter().map(|r| (*r).to_owned()).collect();
    let mut no_subject = BTreeSet::new();
    let mut why = Vec::new();
    let mut unproved = BTreeSet::new();
    for (row, reason) in &erc.unproved {
        let plain = format!("erc:{row}");
        unchecked.remove(&plain);
        unchecked.insert(format!("{plain} unproved"));
        why.push(format!("{plain}: {reason}"));
        unproved.insert(plain);
    }
    for row in &erc.empty_subject {
        let plain = format!("erc:{row}");
        if unproved.contains(&plain) || not_run.contains(&plain.as_str()) {
            continue;
        }
        if erc.complete {
            no_subject.insert(plain);
        } else {
            unchecked.insert(plain);
        }
    }
    Report {
        unchecked: unchecked.into_iter().collect(),
        no_subject: no_subject.into_iter().collect(),
        why,
    }
}

/// The `--deny-unchecked=own` gate (N14-L592, N14-L922): `Err` holds every name that is neither a
/// `join:` entry nor a `v0.5:` entry, in order; `Ok` is the pass line for stderr, which names the
/// open `join:` entries and the entries not run in this version (`none` for an empty list).
pub(crate) fn own_gate(subject: &str, names: &[String]) -> Result<String, Vec<String>> {
    let (mut joins, mut tiers, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    for n in names {
        if n.starts_with("join:") {
            joins.push(n.as_str());
        } else if n.starts_with("v0.5:") {
            tiers.push(n.as_str());
        } else {
            refused.push(n.clone());
        }
    }
    if !refused.is_empty() {
        return Err(refused);
    }
    let list = |l: &[&str]| {
        if l.is_empty() {
            "none".to_owned()
        } else {
            l.join(", ")
        }
    };
    Ok(format!(
        "{subject}: own gate passed; open join entries: {}; not run in this version: {}",
        list(&joins),
        list(&tiers)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: [&str; 3] = ["erc:E2", "erc:E5", "erc:E12"];

    fn erc(complete: bool) -> Erc {
        Erc {
            complete,
            ..Erc::default()
        }
    }

    #[test]
    fn nothing_reported_is_the_base_set() {
        let r = report(&BASE, &erc(true));
        assert_eq!(r.unchecked, ["erc:E12", "erc:E2", "erc:E5"]);
        assert!(r.no_subject.is_empty() && r.why.is_empty());
    }

    #[test]
    fn an_unproved_row_is_unchecked_and_named_unproved() {
        let mut e = erc(true);
        e.unproved("E11", "unproved: missing_fact j1.io_standard");
        let r = report(&BASE, &e);
        assert!(r.unchecked.contains(&"erc:E11 unproved".to_owned()));
        assert!(!r.unchecked.contains(&"erc:E11".to_owned()));
        assert_eq!(r.why, ["erc:E11: unproved: missing_fact j1.io_standard"]);
    }

    #[test]
    fn an_unproved_row_replaces_its_plain_entry() {
        let mut e = erc(true);
        e.unproved("E12", "missing_fact");
        let r = report(&BASE, &e);
        assert!(r.unchecked.contains(&"erc:E12 unproved".to_owned()));
        assert!(!r.unchecked.contains(&"erc:E12".to_owned()));
    }

    #[test]
    fn an_empty_subject_on_a_complete_netlist_is_checked_no_subject() {
        let mut e = erc(true);
        e.empty_subject("E15");
        let r = report(&BASE, &e);
        assert_eq!(r.no_subject, ["erc:E15"]);
        assert!(!r.unchecked.iter().any(|n| n.contains("E15")));
    }

    #[test]
    fn an_empty_subject_on_an_incomplete_netlist_is_unchecked() {
        let mut e = erc(false);
        e.empty_subject("E15");
        let r = report(&BASE, &e);
        assert!(r.no_subject.is_empty());
        assert!(r.unchecked.contains(&"erc:E15".to_owned()));
    }

    #[test]
    fn unproved_beats_an_empty_subject() {
        let mut e = erc(true);
        e.empty_subject("E11");
        e.unproved("E11", "missing_fact");
        let r = report(&BASE, &e);
        assert!(r.no_subject.is_empty());
        assert!(r.unchecked.contains(&"erc:E11 unproved".to_owned()));
    }

    #[test]
    fn a_row_with_no_code_is_never_no_subject() {
        let mut e = erc(true);
        e.empty_subject("E12");
        let r = report(&BASE, &e);
        assert!(r.no_subject.is_empty());
        assert!(r.unchecked.contains(&"erc:E12".to_owned()));
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn own_gate_passes_with_tier_names_and_prints_them() {
        let n = names(&["join:E13_firmware_pin_set", "v0.5:E17", "v0.5:E7_rise"]);
        let line = own_gate("sensor_board", &n).expect("only join and v0.5 entries remain");
        assert_eq!(
            line,
            "sensor_board: own gate passed; open join entries: join:E13_firmware_pin_set; not run in this version: v0.5:E17, v0.5:E7_rise"
        );
    }

    #[test]
    fn own_gate_refuses_an_erc_entry_and_names_only_the_refused() {
        let n = names(&["erc:E2", "join:E19_test_source", "v0.5:E17"]);
        assert_eq!(own_gate("b", &n), Err(names(&["erc:E2"])));
    }

    #[test]
    fn own_gate_prints_none_for_an_empty_list() {
        let line = own_gate("b", &[]).expect("nothing is open");
        assert_eq!(
            line,
            "b: own gate passed; open join entries: none; not run in this version: none"
        );
    }
}
