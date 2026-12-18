//! The `unchecked claims:` line of `qz check` and `qz build` (decision N14-L475).
//!
//! `require`, `progress` and `variant` are read for their form and carried, never proved (D7). The
//! line says so with counts, and reads each name a claim observes against the names the program
//! and the board declare. A name that resolves to nothing is listed, not refused: the observable
//! names are the `interface` and `inputs` of the `Plant@1` carry (N14-Q285), which this toolchain
//! does not read, so the program alone cannot decide them.

use std::collections::BTreeSet;

use quartzite_front::{Board, FactDb, Items};
use regolith_diag::Symbol;

/// The names the program and the board declare: lets, tasks and their parameters, consts, layouts,
/// shared items, fns, then the board's nets, ports, rails and sense chains.
fn declared(items: &Items, board: &Board) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    out.extend(items.lets.iter().map(|x| x.name.to_string()));
    out.extend(items.consts.iter().map(|x| x.name.to_string()));
    out.extend(items.layouts.iter().map(|x| x.name.to_string()));
    out.extend(items.shared.iter().map(|x| x.name.to_string()));
    out.extend(items.fns.iter().map(|x| x.name.to_string()));
    for t in &items.tasks {
        out.insert(t.name.to_string());
        out.extend(t.params.iter().map(|p| p.name.to_string()));
    }
    out.extend(board.names().iter().map(ToString::to_string));
    out
}

/// The count of observed names and those of them that resolve to nothing, sorted.
fn unresolved_names(items: &Items, board: &Board, facts: &FactDb) -> (usize, BTreeSet<String>) {
    let known = declared(items, board);
    let observed: Vec<&Symbol> = items
        .requires
        .iter()
        .flat_map(|c| &c.observe)
        .chain(items.progress.iter().map(|c| &c.observable))
        .collect();
    let unresolved = observed
        .iter()
        .map(ToString::to_string)
        .filter(|n| !known.contains(n) && facts.peripheral(&Symbol::new(n)).is_none())
        .collect();
    (observed.len(), unresolved)
}

/// The `unchecked claims:` line for the claims of `items`, or `None` when it writes no
/// `require`, `progress` or `variant`. Fixed words; the exit code is not touched.
// frob:tests crates/quartzite/qz/tests/claims_line.rs::claims_are_counted_and_unresolved_names_are_listed_without_changing_the_exit
pub(crate) fn claims_line(items: &Items, board: &Board, facts: &FactDb) -> Option<String> {
    let (r, p, v) = (
        items.requires.len(),
        items.progress.len(),
        items.variants.len(),
    );
    if r + p + v == 0 {
        return None;
    }
    let (observed, unresolved) = unresolved_names(items, board, facts);
    let evidence = items
        .requires
        .iter()
        .filter(|c| c.evidence.is_some())
        .count();
    Some(render([r, p, v], observed, &unresolved, evidence))
}

/// The unchecked item the claims of `line` name for `--deny-unchecked` (N14-L502): the line up to
/// its first `;`, which is the count of claims read and not proved.
pub(crate) fn denied_item(line: &str) -> String {
    let head = line.split(';').next().unwrap_or(line);
    head.strip_prefix("unchecked claims: ")
        .map_or_else(|| head.to_owned(), |h| format!("unchecked claims ({h})"))
}

/// The words of the line: counts of `[require, progress, variant]` claims, observed names, the
/// unresolved ones and the evidence names.
fn render(
    counts: [usize; 3],
    observed: usize,
    unresolved: &BTreeSet<String>,
    evidence: usize,
) -> String {
    let [r, p, v] = counts;
    let mut s = format!(
        "unchecked claims: {r} require, {p} progress, {v} variant claims are read, not proved; \
         {observed} observed names, {} resolve to nothing in the program or the board (no Plant@1 \
         carry is read, so none is refused)",
        unresolved.len()
    );
    if !unresolved.is_empty() {
        s.push_str(": ");
        s.push_str(&unresolved.iter().cloned().collect::<Vec<_>>().join(", "));
    }
    if evidence > 0 {
        s.push_str("; ");
        s.push_str(&evidence.to_string());
        s.push_str(" evidence names are not checked");
    }
    s.push_str("; none of them changes the exit code");
    s
}
