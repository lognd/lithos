//! `fn` body numbers (decisions N14-Q295 to N14-Q301, N14-L448; spec review D16 to D22): exact
//! rational scales, bare `/`, two-word accumulation, the `U` and `F` bounds, constant index,
//! `max` and `min`, and the findings. The vectors are the hand verification of the D16 review
//! (`clarke_park`, `inv_park`, `svm`) on the prelude of `examples/bldc_esc`.

use quartzite_front::items::fnbody::{FnRun, Opts, analyze};
use quartzite_front::items::fneval::eval_ir;

const PRELUDE: &str = include_str!("../../../../examples/bldc_esc/firmware/prelude.qz");

/// The kernel values of `quartzite-mid` `body/model.rs` at the angles the vectors use.
fn kernel(cos: bool, theta: u16) -> i128 {
    match (cos, theta) {
        (false, 0) | (true, 16384 | 49152) => 0,
        (true, 0) | (false, 16384) => 32768,
        (_, 8192) => 23171,
        (false, 49152) => -32768,
        (true, 10923) => 16383,
        (false, 10923) => 28379,
        other => panic!("no kernel value for {other:?}"),
    }
}

fn run(src: &str, name: &str, inputs: Option<Vec<i128>>) -> FnRun {
    let k: &dyn Fn(bool, u16) -> i128 = &kernel;
    let opts = Opts {
        inputs,
        kernel: Some(k),
    };
    analyze(src, &opts)
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no fn {name}"))
}

fn run_point(src: &str, name: &str, inputs: &[i128]) -> Vec<i128> {
    let r = run(src, name, Some(inputs.to_vec()));
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{name}: {:?} {:?}", r.diags, r.not_built));
    s.fields
        .iter()
        .map(|f| {
            assert_eq!(f.lo, f.hi, "{name}: a point input gives a point");
            f.lo
        })
        .collect()
}

fn frac(r: quartzite_front::Ratio) -> (i128, i128) {
    (r.num, r.den)
}

fn codes(r: &FnRun) -> Vec<&'static str> {
    r.diags.iter().map(|d| d.code).collect()
}

const A11: &str = "A<fixed<i16, frac: 11>>";

fn one(body: &str, params: &str, ret: &str) -> FnRun {
    let src = format!("fn f({params}) -> {ret} {{ {body} }}");
    run(&src, "f", None)
}

// ---------------------------------------------------------------- the three bodies

#[test]
fn clarke_park_summary_is_the_hand_verified_one() {
    let r = run(PRELUDE, "clarke_park", None);
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    assert_eq!(s.fields.len(), 2);
    for f in &s.fields {
        assert_eq!((f.lo, f.hi), (-32768, 32767));
        assert_eq!(frac(f.scale), (1, 2048));
        let b = f.bound.as_ref().expect("+/- auto result");
        assert_eq!(frac(b.c0), (13_881_688_067, 4_398_046_511_104));
        assert_eq!(b.coefs.len(), 2);
        assert_eq!(
            frac(b.coefs[0].1),
            (111_002_932_247_085, 70_368_744_177_664)
        );
        assert_eq!(frac(b.coefs[1].1), (40_629_893_102_125, 35_184_372_088_832));
    }
    // beta 48 bit; d and q 33 bit
    let w: Vec<u32> = s.wide.iter().map(|x| x.bits).collect();
    assert_eq!(w, vec![48, 33, 33]);
    assert_eq!(s.sats.len(), 2, "both `.sat` are live");
    assert_eq!((s.sats[0].lo, s.sats[0].hi), (-89524, 89524));
}

#[test]
fn inv_park_summary_is_the_hand_verified_one() {
    let r = run(PRELUDE, "inv_park", None);
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    assert_eq!(s.fields.len(), 2);
    for f in &s.fields {
        assert_eq!(frac(f.ferr), (9, 4096));
        assert!(f.bound.is_none());
    }
    assert_eq!(
        s.wide.iter().map(|x| x.bits).collect::<Vec<_>>(),
        vec![33, 33]
    );
    assert_eq!((s.sats[0].lo, s.sats[0].hi), (-65536, 65536));
}

#[test]
fn svm_summary_is_the_hand_verified_one() {
    let r = run(PRELUDE, "svm", None);
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    let f = &s.fields;
    assert_eq!(
        f.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert_eq!((f[0].lo, f[0].hi), (-7826, 16018));
    assert_eq!((f[1].lo, f[1].hi), (-9825, 18017));
    assert_eq!((f[2].lo, f[2].hi), (-9825, 18017));
    assert_eq!(frac(f[0].ferr), (141_995, 2_147_483_648));
    assert_eq!(frac(f[1].ferr), (76_459, 1_073_741_824));
    assert_eq!(frac(f[2].ferr), (76_459, 1_073_741_824));
    assert_eq!(frac(f[0].scale), (1, 8192));
    // one two-word product (half_sqrt3 * beta, 47 bit); no clamp anywhere
    assert_eq!(s.wide.iter().map(|x| x.bits).collect::<Vec<_>>(), vec![47]);
    assert!(s.sats.is_empty());
}

#[test]
fn the_two_constants_are_rounded_once_to_31_bits() {
    let src = "const inv_sqrt3: fixed<i32, frac: 31> = (1 / sqrt(3)).to(fixed<i32, frac: 31>, .round);\n\
               const half_sqrt3: fixed<i32, frac: 31> = (sqrt(3) / 2).to(fixed<i32, frac: 31>, .round);\n\
               fn k() -> fixed<i32, frac: 31> { return inv_sqrt3; }\n\
               fn h() -> fixed<i32, frac: 31> { return half_sqrt3; }";
    let k = run(src, "k", None).summary.expect("k");
    assert_eq!(
        (k.fields[0].lo, k.fields[0].hi),
        (1_239_850_262, 1_239_850_262)
    );
    let h = run(src, "h", None).summary.expect("h");
    assert_eq!(
        (h.fields[0].lo, h.fields[0].hi),
        (1_859_775_393, 1_859_775_393)
    );
}

#[test]
fn rounding_a_square_root_is_decided_by_integer_comparison() {
    // sqrt(2) * 2^4 = 22.627..: floor 22, ceil 23, round 23, trunc 22
    for (w, want) in [("floor", 22), ("ceil", 23), ("round", 23), ("trunc", 22)] {
        let src = format!(
            "const c: fixed<i16, frac: 4> = sqrt(2).to(fixed<i16, frac: 4>, .{w});\n\
             fn k() -> fixed<i16, frac: 4> {{ return c; }}"
        );
        let s = run(&src, "k", None).summary.expect(w);
        assert_eq!(s.fields[0].lo, want, "{w}");
    }
    // a tie cannot occur for an irrational: -sqrt(2) mirrors it
    let src = "const c: fixed<i16, frac: 4> = (-sqrt(2)).to(fixed<i16, frac: 4>, .floor);\n\
               fn k() -> fixed<i16, frac: 4> { return c; }";
    assert_eq!(run(src, "k", None).summary.expect("k").fields[0].lo, -23);
}

// ---------------------------------------------------------------- vectors

#[test]
fn clarke_park_vectors() {
    for (ia, ib, th, want) in [
        (2048, -1024, 0, [2048, 0]),
        (2048, 2048, 0, [2048, 3547]),
        (1000, -500, 8192, [707, -707]),
        (32767, 32767, 10923, [32767, -3]),
    ] {
        let got = run_point(PRELUDE, "clarke_park", &[ia, ib, th]);
        assert_eq!(got, want, "({ia}, {ib}, {th})");
    }
}

#[test]
fn inv_park_vectors() {
    for (v, th, want) in [
        ([2048, 0], 16384, [0, 2048]),
        ([-2048, 1024], 49152, [1024, 2048]),
        ([24576, 24576], 8192, [0, 32767]),
    ] {
        let got = run_point(PRELUDE, "inv_park", &[v[0], v[1], th]);
        assert_eq!(got, want, "({v:?}, {th})");
    }
}

#[test]
fn svm_vectors() {
    for (ab, want) in [
        ([0, 0], [4096, 4096, 4096]),
        ([24576, 0], [7168, 1024, 1024]),
        ([2048, 2048], [4500, 4283, 3692]),
        ([-32768, 32767], [-2365, 10557, 1098]),
    ] {
        let got = run_point(PRELUDE, "svm", &ab);
        assert_eq!(got, want, "{ab:?}");
    }
}

// ---------------------------------------------------------------- bare `/` (D16)

#[test]
fn division_by_an_exact_constant_changes_only_the_scale() {
    let r = one(
        &format!("return (x / 2).to({A11}, .round);"),
        &format!("x: {A11}"),
        A11,
    );
    let s = r.summary.unwrap_or_else(|| panic!("{:?}", r.diags));
    // x / 2 has scale 2^-12 and the same mantissa; to 2^-11 is a shift of one
    assert_eq!((s.fields[0].lo, s.fields[0].hi), (-16384, 16384));
    assert_eq!(frac(s.fields[0].ferr), (1, 4096));
    assert!(s.fields[0].bound.is_none());
}

#[test]
fn division_by_a_runtime_value_is_q25304() {
    let r = one(
        &format!("return (x / y).to({A11}, .round);"),
        &format!("x: {A11}, y: {A11}"),
        A11,
    );
    assert_eq!(codes(&r), ["Q25304"]);
}

#[test]
fn division_by_an_inexact_constant_is_r25009_at_the_divisor() {
    let body = format!("return (x / sqrt(3)).to({A11}, .round);");
    let src = format!("fn f(x: {A11}) -> {A11} {{ {body} }}");
    let r = run(&src, "f", None);
    assert_eq!(codes(&r), ["R25009"]);
    let at = r.diags[0].at;
    assert_eq!(&src[at.0..at.1], "sqrt(3)");
}

#[test]
fn division_by_a_constant_zero_is_q45301() {
    let r = one(
        &format!("return (x / 0).to({A11}, .round);"),
        &format!("x: {A11}"),
        A11,
    );
    assert_eq!(codes(&r), ["Q45301"]);
}

#[test]
fn a_missing_rounding_word_is_r25009() {
    let r = one(
        &format!("return (x / 3).to({A11});"),
        &format!("x: {A11}"),
        A11,
    );
    assert_eq!(codes(&r), ["R25009"]);
}

// ---------------------------------------------------------------- units and stores (D17, D19)

#[test]
fn a_bare_literal_against_a_quantity_is_r25201() {
    let r = one("return x + 2;", &format!("x: {A11}"), A11);
    assert_eq!(codes(&r), ["R25201"]);
}

#[test]
fn a_sum_of_two_kinds_is_r25301() {
    let r = one(
        "return x + y;",
        &format!("x: {A11}, y: V<fixed<i16, frac: 11>>"),
        A11,
    );
    assert_eq!(codes(&r), ["R25301"]);
}

#[test]
fn equal_dimension_at_two_scales_is_q25505() {
    let r = one(
        "return x + y;",
        &format!("x: {A11}, y: A<fixed<i16, frac: 12>>"),
        A11,
    );
    assert_eq!(codes(&r), ["Q25505"]);
}

#[test]
fn narrowing_without_a_word_is_r25001() {
    let r = one(
        &format!("return (x * 2).to({A11});"),
        &format!("x: {A11}"),
        A11,
    );
    assert_eq!(codes(&r), ["R25001"]);
}

#[test]
fn a_store_finer_than_its_place_is_r25009() {
    let r = one("return x / 2;", &format!("x: {A11}"), A11);
    assert_eq!(codes(&r), ["R25009"]);
}

#[test]
fn a_contained_sat_is_removed_and_a_live_one_is_a_site() {
    let live = one(
        &format!("return (x * 2).to({A11}, .sat);"),
        &format!("x: {A11}"),
        A11,
    );
    assert_eq!(live.summary.expect("live").sats.len(), 1);
    let dead = one(
        &format!("return (x / 2).to({A11}, .round, .sat);"),
        &format!("x: {A11}"),
        A11,
    );
    assert!(dead.summary.expect("dead").sats.is_empty());
}

// ---------------------------------------------------------------- bounds (D20)

#[test]
fn a_bound_into_a_plain_result_is_r25401() {
    let r = one("return x;", &format!("x: {A11} +/- auto"), A11);
    assert_eq!(codes(&r), ["R25401"]);
}

#[test]
fn the_rounding_error_is_half_an_lsb_for_round_and_one_for_floor() {
    for (w, want) in [("round", (1, 4096)), ("floor", (1, 2048))] {
        let r = one(
            &format!("return (x / 2).to({A11}, .{w});"),
            &format!("x: {A11}"),
            A11,
        );
        assert_eq!(frac(r.summary.expect(w).fields[0].ferr), want, "{w}");
    }
}

#[test]
fn an_auto_parameter_into_an_auto_result_carries_its_coefficient() {
    let r = one(
        &format!("return (x + x).to({A11});"),
        &format!("x: {A11} +/- auto"),
        &format!("{A11} +/- auto"),
    );
    // x + x is out of range for the store: the form is checked, the range first
    assert_eq!(codes(&r), ["R25001"]);
}

#[test]
fn two_auto_parameters_sum_to_unit_coefficients() {
    let r = one(
        &format!("return (x + y).to({A11}, .sat);"),
        &format!("x: {A11} +/- auto, y: {A11} +/- auto"),
        &format!("{A11} +/- auto"),
    );
    let b = r.summary.expect("sum").fields[0]
        .bound
        .clone()
        .expect("bound");
    assert_eq!(frac(b.c0), (0, 1));
    assert_eq!(
        b.coefs.iter().map(|c| frac(c.1)).collect::<Vec<_>>(),
        [(1, 1), (1, 1)]
    );
}

// ---------------------------------------------------------------- index, max, min (D21)

#[test]
fn a_constant_index_out_of_range_is_q45302() {
    let src =
        "fn second(v: [2]V<fixed<i16, frac: 11>>) -> V<fixed<i16, frac: 11>> { return v[2]; }";
    let r = run(src, "second", None);
    assert_eq!(codes(&r), ["Q45302"]);
    let at = r.diags[0].at;
    assert_eq!(&src[at.0..at.1], "2");
    assert!(r.diags[0].args.contains(&("n", "2".to_owned())));
    let ok = "fn second(v: [2]V<fixed<i16, frac: 11>>) -> V<fixed<i16, frac: 11>> { return v[1]; }";
    assert!(run(ok, "second", None).summary.is_some());
}

#[test]
fn a_runtime_index_is_not_built() {
    let r = one(
        "return v[i];",
        "v: [2]V<fixed<i16, frac: 11>>, i: u8",
        "V<fixed<i16, frac: 11>>",
    );
    assert!(r.diags.is_empty());
    let (_, what) = r.not_built.expect("refused as not built");
    assert!(what.contains("constant index"), "{what}");
}

#[test]
fn max_and_min_take_the_largest_ends_and_need_one_scale() {
    let r = one(
        "return max(a, b, c) + min(a, b, c);",
        &format!("a: {A11}, b: {A11}, c: {A11}"),
        "A<fixed<i32, frac: 11>>",
    );
    let f = &r.summary.expect("max").fields[0];
    assert_eq!((f.lo, f.hi), (-65536, 65534));
}

#[test]
fn max_of_two_scales_is_q25505() {
    let bad = one(
        "return max(a, b);",
        &format!("a: {A11}, b: A<fixed<i16, frac: 12>>"),
        A11,
    );
    assert_eq!(codes(&bad), ["Q25505"]);
}

// ---------------------------------------------------------------- two words (D18)

#[test]
fn a_two_word_value_in_a_let_is_not_built_and_names_its_interval() {
    let r = one(
        "let t = a * cos(theta) + a * sin(theta); return t.to(A<fixed<i16, frac: 11>>, .round, .sat);",
        &format!("a: {A11}, theta: rot2<u16>"),
        A11,
    );
    assert!(r.diags.is_empty());
    let (_, what) = r.not_built.expect("refused as not built");
    assert!(
        what.contains("two words") && what.contains("33 bit"),
        "{what}"
    );
}

#[test]
fn a_product_of_one_word_values_beyond_i64_is_r25101() {
    // (2^31 - 1)^2 is inside 64 bits; the sum of five of them is not
    let t = "(a * a)";
    let body = format!(
        "return ({t} + {t} + {t} + {t} + {t} + {t} + {t} + {t} + {t}).to(fixed<i32, frac: 0>, .round);"
    );
    let r = one(&body, "a: fixed<i32, frac: 0>", "fixed<i32, frac: 0>");
    // 9 * 2^62 > 2^63
    assert_eq!(codes(&r), ["R25101"]);
}

// ---------------------------------------------------------------- the exported program (~8Y6ZQVX)

/// The program of a prelude fn, evaluated exactly at `inputs`, must be the point-mode result.
fn ir_at(name: &str, inputs: &[i128]) -> Vec<i128> {
    let s = run(PRELUDE, name, None)
        .summary
        .unwrap_or_else(|| panic!("{name} is not typed"));
    assert_eq!(s.ir.params.len(), inputs.len(), "{name}: scalar parameters");
    assert_eq!(
        s.ir.results.len(),
        s.fields.len(),
        "{name}: one node per field"
    );
    eval_ir(&s.ir, inputs, &kernel)
}

#[test]
fn the_exported_program_of_clarke_park_is_the_point_vectors() {
    for inp in [
        [2048, -1024, 0],
        [2048, 2048, 0],
        [1000, -500, 8192],
        [32767, 32767, 10923],
    ] {
        assert_eq!(
            ir_at("clarke_park", &inp),
            run_point(PRELUDE, "clarke_park", &inp),
            "{inp:?}"
        );
    }
}

#[test]
fn the_exported_program_of_inv_park_is_the_point_vectors() {
    for inp in [[2048, 0, 16384], [-2048, 1024, 49152], [24576, 24576, 8192]] {
        assert_eq!(
            ir_at("inv_park", &inp),
            run_point(PRELUDE, "inv_park", &inp),
            "{inp:?}"
        );
    }
}

#[test]
fn the_exported_program_of_svm_is_the_point_vectors() {
    for inp in [[0, 0], [24576, 0], [2048, 2048], [-32768, 32767]] {
        assert_eq!(
            ir_at("svm", &inp),
            run_point(PRELUDE, "svm", &inp),
            "{inp:?}"
        );
    }
}

/// An annotated `let` is typed like `return` (N14-L498): the same refusal and the same acceptance.
#[test]
fn an_annotated_let_is_typed_and_refused_like_return() {
    let ret = |body: &str, ty: &str| codes(&one(body, "x: pct<u16>", ty));
    // a decimal product keeps a scale finer than the type: R25009 either way
    assert_eq!(ret("return 0.1 * x;", "pct<u16>"), ["R25009"]);
    assert_eq!(
        ret("let y: pct<u16> = 0.1 * x; return y;", "pct<u16>"),
        ["R25009"]
    );
    // a wider interval in a narrower one: R25001 either way
    assert_eq!(ret("return x;", "Duty"), ["R25001"]);
    assert_eq!(ret("let y: Duty = x; return y;", "Duty"), ["R25001"]);
    // exact stores are accepted
    assert!(ret("let y: pct<u16> = x; return y;", "pct<u16>").is_empty());
    let duty = codes(&one("let y: Duty = x; return y;", "x: Duty", "Duty"));
    assert!(duty.is_empty(), "{duty:?}");
}
