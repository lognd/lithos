//! The bit-identity golden corpus of profile v1 (lithos 4.7, gate 5): every member's output
//! bytes, as CN strings (CANON K8), must equal `tests/golden/profile_v1.txt` on every host.
//! `REGOLITH_PROFILE_BLESS=1` rewrites the file (a profile change is a new PROFILE string).

use std::fmt::Write as _;

use regolith_num::{Exact, Interval};
use regolith_profile::{
    Bound, Mat, Method, PROFILE, Table, bisect_monotone, constants, expm_van_loan, interpolate,
    quantile,
};
use regolith_uncertain::Dist;

fn i(n: i64) -> Exact {
    Exact::from_int(n)
}

fn q(n: i64, d: i64) -> Exact {
    Exact::ratio(n, d).unwrap()
}

fn cn_iv(x: &Interval<Exact>) -> String {
    format!("{} {}", x.lo().to_canonical(), x.hi().to_canonical())
}

fn expm_line(out: &mut String, name: &str, n: usize, a: Vec<Exact>, prec: u32) {
    let r = expm_van_loan(&Mat::new(n, n, a).unwrap(), prec);
    for (k, e) in r.entries().iter().enumerate() {
        writeln!(
            out,
            "expm {name} p{prec} [{}] {} {}",
            k,
            e.lo().to_exact().to_canonical(),
            e.hi().to_exact().to_canonical()
        )
        .unwrap();
    }
}

fn corpus() -> String {
    let mut out = String::new();
    writeln!(out, "profile {}", PROFILE.as_str()).unwrap();
    writeln!(out, "theta_13 {}", constants().theta_13.to_canonical()).unwrap();
    expm_line(&mut out, "one", 1, vec![i(1)], 64);
    expm_line(&mut out, "ten", 1, vec![i(10)], 64);
    let pi = Exact::pi(1);
    expm_line(&mut out, "rot_pi", 2, vec![i(0), -pi.clone(), pi, i(0)], 64);
    expm_line(&mut out, "mixed", 2, vec![i(1), i(2), q(1, 2), i(-1)], 53);
    let sq = |x: &Interval<Exact>| {
        let f = |v: &Exact| v.checked_mul(v).unwrap().checked_sub(&i(2)).unwrap();
        Interval::new(f(x.lo()), f(x.hi())).unwrap()
    };
    let r = bisect_monotone(
        &sq,
        Interval::new(i(1), i(2)).unwrap(),
        constants().op_point_split,
    )
    .unwrap();
    writeln!(out, "bisect sqrt2 {}", cn_iv(&r)).unwrap();
    let t = Table::new(
        vec![i(0), i(1), i(2)],
        vec![i(0), i(1), i(4)],
        Method::Linear,
        Some(Bound::Curvature(i(2))),
    )
    .unwrap();
    writeln!(
        out,
        "interp sq 1/3 {}",
        cn_iv(&interpolate(&t, &q(1, 3)).unwrap())
    )
    .unwrap();
    writeln!(
        out,
        "quantile uniform 1/3 {}",
        cn_iv(&quantile(&Dist::Uniform, q(1, 3)).unwrap())
    )
    .unwrap();
    out
}

#[test]
fn golden_corpus_is_bit_identical() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/profile_v1.txt");
    let got = corpus();
    if std::env::var_os("REGOLITH_PROFILE_BLESS").is_some() {
        std::fs::write(path, &got).unwrap();
    }
    let want = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    assert_eq!(got, want);
}
