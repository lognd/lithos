//! Shared helpers of the `quartzite-lir` tests (test plan v0 rows 1 to 9): corpus values to IC-LIR
//! types. Expected values come from the corpus files only; nothing here decides a rule.
#![allow(dead_code)]

use std::path::Path;

use quartzite_corpus::{self as corpus, Case, CaseKind};
use quartzite_lir::{ForeignSym, LirRule, LirTy, LirUnit, Symbol, parse_unit};

/// Every rule id, in order (29.5.1 Verifier).
pub const ALL_RULES: [LirRule; 15] = [
    LirRule::LV1,
    LirRule::LV2,
    LirRule::LV3,
    LirRule::LV4,
    LirRule::LV5,
    LirRule::LV6,
    LirRule::LV7,
    LirRule::LV8,
    LirRule::LV9,
    LirRule::LV10,
    LirRule::LV11,
    LirRule::LV12,
    LirRule::LV13,
    LirRule::LV14,
    LirRule::LV15,
];

/// `"LV12"` to [`LirRule::LV12`].
pub fn rule(s: &str) -> LirRule {
    let n: usize = s
        .strip_prefix("LV")
        .and_then(|d| d.parse().ok())
        .unwrap_or_else(|| panic!("corpus: rule `{s}` is not LV<n>"));
    assert!(
        (1..=15).contains(&n),
        "corpus: rule `{s}` is not LV1 to LV15"
    );
    ALL_RULES[n - 1]
}

/// A type spelling of the case files (29.5.7 `ty`).
pub fn ty(s: &str) -> LirTy {
    match s {
        "i1" => LirTy::I1,
        "i8" => LirTy::I8,
        "i16" => LirTy::I16,
        "i32" => LirTy::I32,
        "i64" => LirTy::I64,
        "f32" => LirTy::F32,
        "f64" => LirTy::F64,
        _ => panic!("corpus: `{s}` is not a type"),
    }
}

/// Parse one unit that the corpus states is canonical.
///
/// # Panics
/// When `parse_unit` refuses it.
pub fn parse(label: &str, bytes: &[u8]) -> LirUnit {
    parse_unit(bytes)
        .unwrap_or_else(|r| panic!("{label}: parse_unit refused a canonical unit: {r:?}"))
}

/// The units of a case directory, parsed, in `unit_order`.
pub fn parsed_units(case: &Case) -> Vec<LirUnit> {
    corpus::read_units(&case.path)
        .unwrap_or_else(|e| panic!("corpus: {e}"))
        .iter()
        .map(|(name, bytes)| {
            let u = parse(&format!("{}/{name}", case.name), bytes);
            assert_eq!(
                u.name,
                Symbol::new(name.as_str()),
                "corpus: {}: units/{name}.lir holds unit `{}`",
                case.name,
                u.name
            );
            u
        })
        .collect()
}

/// The 41.10a symbols of `build.toml`. A 41.10a symbol has `space_bits` 32 in this edition (29.5.1,
/// 29.5.7 `lir/build` row; decision N14-Q235).
pub fn foreign_syms(case_dir: &Path) -> Vec<ForeignSym> {
    let b = corpus::read_build(case_dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    b.foreign
        .iter()
        .map(|f| ForeignSym {
            sym: Symbol::new(f.sym.as_str()),
            params: f.params.iter().map(|p| ty(p)).collect(),
            result: f.result.as_deref().map(ty),
            space_bits: 32,
        })
        .collect()
}

/// The canonical units of the corpus as (label, bytes): `lir/accept`, `lir/build`, every
/// `lir/refuse` case but LV10's, `interp` and `e2e`.
pub fn canonical_units() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for c in corpus::cases(CaseKind::LirAccept) {
        let bytes = std::fs::read(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        out.push((format!("lir/accept/{}", c.name), bytes));
    }
    for kind in [
        CaseKind::LirBuild,
        CaseKind::LirRefuse,
        CaseKind::Interp,
        CaseKind::E2e,
    ] {
        for c in corpus::cases(kind) {
            if kind == CaseKind::LirRefuse && refuse_rule(&c) == LirRule::LV10 {
                continue;
            }
            for (name, bytes) in
                corpus::read_units(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"))
            {
                out.push((format!("{}/{}/{name}", kind.dir(), c.name), bytes));
            }
        }
    }
    out
}

/// The rule of a `lir/refuse` case.
pub fn refuse_rule(c: &Case) -> LirRule {
    let e = corpus::read_refuse_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let r = rule(&e.rule);
    assert!(
        c.name.starts_with(&format!("{}_", e.rule)),
        "corpus: refuse case `{}` is not named <{}>_<slug>",
        c.name,
        e.rule
    );
    r
}

/// A `lir/refuse` case of a whole-build clause (LV4, LV11, LV13) is named `<LVn>_build_<slug>`
/// (29.5.7 `lir/refuse` row).
pub fn is_whole_build_case(c: &Case) -> bool {
    c.name
        .split_once('_')
        .is_some_and(|(_, slug)| slug.starts_with("build_"))
}
