//! The `LIR@1` verifier (quartzite 29.5.1 Verifier, LV1 to LV15; 29.5.7 case forms). Test plan v0
//! rows 3, 4, 5.

mod common;

use std::collections::BTreeSet;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_lir::{LirRule, Refusal, Symbol, parse_unit, verify_all, verify_build, verify_unit};

fn show(rs: &[Refusal]) -> String {
    rs.iter()
        .map(|r| format!("{:?} in {}: {}", r.rule, r.unit, r.detail))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Row 3: every `lir/accept` unit verifies clean alone, and every `lir/build` build verifies clean.
#[test]
fn the_accept_corpus_verifies_clean() {
    let accept = corpus::cases(CaseKind::LirAccept);
    assert!(!accept.is_empty(), "corpus: lir/accept is empty");
    for c in &accept {
        let bytes = std::fs::read(&c.path).unwrap();
        let unit = common::parse(&c.name, &bytes);
        assert!(
            verify_unit(&unit).is_empty(),
            "{}: {}",
            c.name,
            show(&verify_unit(&unit))
        );
        let units = [unit];
        if let Err(rs) = verify_all(&units, &[]) {
            panic!("lir/accept/{}: {}", c.name, show(&rs));
        }
    }

    let builds = corpus::cases(CaseKind::LirBuild);
    assert!(
        builds.iter().any(|c| c.name == "skeleton"),
        "corpus: lir/build/skeleton is missing (test plan v0 A1)"
    );
    for c in &builds {
        let units = common::parsed_units(c);
        let foreign = common::foreign_syms(&c.path);
        match verify_all(&units, &foreign) {
            Ok(b) => {
                assert_eq!(
                    b.units(),
                    units.as_slice(),
                    "lir/build/{}: units changed",
                    c.name
                );
                assert_eq!(b.foreign(), foreign.as_slice(), "lir/build/{}", c.name);
            }
            Err(rs) => panic!("lir/build/{}: {}", c.name, show(&rs)),
        }
    }
}

/// Row 4: each rule LV1 to LV15 has a `lir/refuse` case, and each case's refusals name exactly its
/// one rule, in its one unit (29.5.7: a case that breaks two rules is malformed).
#[test]
fn each_lv_rule_has_one_refused_unit_naming_it() {
    let cases = corpus::cases(CaseKind::LirRefuse);
    let covered: BTreeSet<LirRule> = cases.iter().map(common::refuse_rule).collect();
    for r in common::ALL_RULES {
        assert!(covered.contains(&r), "corpus: no lir/refuse case for {r:?}");
    }

    for c in &cases {
        let expect = corpus::read_refuse_expect(&c.path).unwrap();
        let want = common::rule(&expect.rule);
        let want_unit = Symbol::new(expect.unit.as_str());
        let raw = corpus::read_units(&c.path).unwrap();
        assert!(
            raw.iter().any(|(n, _)| *n == expect.unit),
            "corpus: {}: expect.toml names unit `{}`, which the case lacks",
            c.name,
            expect.unit
        );

        if want == LirRule::LV10 {
            // LV10 is judged by parse_unit alone; every other unit of the case is canonical.
            for (name, bytes) in &raw {
                let got = parse_unit(bytes);
                if *name == expect.unit {
                    let r = got.expect_err(&format!("{}: parse_unit accepted it", c.name));
                    assert_eq!((r.rule, &r.unit), (LirRule::LV10, &want_unit), "{}", c.name);
                } else {
                    got.unwrap_or_else(|r| panic!("{}/{name}: {r:?}", c.name));
                }
            }
            continue;
        }

        let units = common::parsed_units(c);
        let foreign = common::foreign_syms(&c.path);
        let Err(refusals) = verify_all(&units, &foreign) else {
            panic!(
                "{}: verify_all accepted a build that breaks {want:?}",
                c.name
            )
        };
        assert!(!refusals.is_empty(), "{}: Err with no refusal", c.name);
        for r in &refusals {
            assert_eq!(r.rule, want, "{}: {}", c.name, show(&refusals));
            assert_eq!(r.unit, want_unit, "{}: {}", c.name, show(&refusals));
        }
    }
}

/// Row 5: the whole-build clauses of LV4, LV11 and LV13 (callee exists with the stated signature;
/// callers of a `noreturn` function; `addr` symbol exists with the stated `bits`) are decided by
/// `verify_build` over all units: each unit alone passes `verify_unit`.
#[test]
fn whole_build_clauses_of_lv4_lv11_lv13_are_decided_over_all_units() {
    let cases: Vec<_> = corpus::cases(CaseKind::LirRefuse)
        .into_iter()
        .filter(common::is_whole_build_case)
        .collect();
    let covered: BTreeSet<LirRule> = cases.iter().map(common::refuse_rule).collect();
    for r in [LirRule::LV4, LirRule::LV11, LirRule::LV13] {
        assert!(
            covered.contains(&r),
            "corpus: no lir/refuse/{r:?}_build_* case"
        );
    }
    for r in &covered {
        assert!(
            matches!(r, LirRule::LV4 | LirRule::LV11 | LirRule::LV13),
            "corpus: {r:?} has no whole-build clause (29.5.1 Verifier)"
        );
    }

    for c in &cases {
        let expect = corpus::read_refuse_expect(&c.path).unwrap();
        let want = common::rule(&expect.rule);
        let want_unit = Symbol::new(expect.unit.as_str());
        let units = common::parsed_units(c);
        assert!(
            units.len() >= 2,
            "corpus: {}: a whole-build case has two units",
            c.name
        );
        for u in &units {
            let rs = verify_unit(u);
            assert!(
                rs.is_empty(),
                "{}/{}: verify_unit: {}",
                c.name,
                u.name,
                show(&rs)
            );
        }
        let foreign = common::foreign_syms(&c.path);
        let rs = verify_build(&units, &foreign);
        assert!(
            !rs.is_empty(),
            "{}: verify_build accepted a build that breaks {want:?}",
            c.name
        );
        for r in &rs {
            assert_eq!(
                (r.rule, &r.unit),
                (want, &want_unit),
                "{}: {}",
                c.name,
                show(&rs)
            );
        }
        // verify_all gives the same refusals.
        let all =
            verify_all(&units, &foreign).expect_err(&format!("{}: verify_all accepted", c.name));
        assert_eq!(all, rs, "{}: verify_all differs from verify_build", c.name);
    }
}
