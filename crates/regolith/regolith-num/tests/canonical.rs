//! IC-NUM CN: `Exact::to_canonical` / `Exact::from_canonical` (CANON K8, lithos 4.10).
//!
//! The full accept/refuse lists of `conformance/lithos/hash/vector_02_canonical.json` are run by
//! `regolith-hash/tests/vector_02.rs`; this file pins the IC-NUM contract on its own.

use regolith_num::{Exact, NumError};

fn x(p: i64, q: i64, k: i16) -> Exact {
    Exact::ratio(p, q)
        .unwrap()
        .checked_mul(&Exact::pi(k))
        .unwrap()
}

const ACCEPTED: &[(i64, i64, i16, &str)] = &[
    (1, 2, 0, "0.5"),
    (1, 3, 0, "1/3"),
    (-1, 4, 0, "-0.25"),
    (1, 12, 1, "1/12*pi^1"),
    (100, 1, 1, "100*pi^1"),
    (1, 1_000_000_000, 0, "0.000000001"),
    (0, 1, 0, "0"),
    (0, 1, 3, "0"),
    (-1, 3, -2, "-1/3*pi^-2"),
    (3, 2, -1, "1.5*pi^-1"),
    (22, 7, 0, "22/7"),
    (5963, 20, 0, "298.15"),
    (-7, 1, 0, "-7"),
];

const REFUSED: &[&str] = &[
    "0.50",
    "1/2",
    "5e-1",
    "+1",
    "01",
    ".5",
    "1.",
    "-0",
    "0.0",
    "2/4",
    "3/1",
    "1/3 ",
    "1 /3",
    "1*pi^0",
    "0*pi^1",
    "1*pi",
    "pi",
    "1/3*pi^+1",
    "1/3*pi^01",
    "1_000",
    "1E3",
    "0x10",
    "-1/-3",
    "1/0",
    "",
    "-",
    "1*pi^32768",
];

#[test]
fn cn_prints_the_one_spelling() {
    for &(p, q, k, want) in ACCEPTED {
        assert_eq!(x(p, q, k).to_canonical(), want);
    }
}

#[test]
fn cn_reads_accepted_spellings() {
    for &(p, q, k, s) in ACCEPTED {
        assert_eq!(Exact::from_canonical(s).unwrap(), x(p, q, k), "{s}");
    }
}

#[test]
fn cn_refuses_every_other_spelling() {
    for &bad in REFUSED {
        assert_eq!(
            Exact::from_canonical(bad),
            Err(NumError::NotCanonical(bad.to_owned())),
            "{bad:?}"
        );
    }
}

#[test]
fn cn_round_trips_a_big_numerator() {
    let big = "123456789012345678901234567890/11*pi^-5";
    assert_eq!(Exact::from_canonical(big).unwrap().to_canonical(), big);
}

#[test]
fn cn_round_trips_the_pi_power_edge() {
    let edge = Exact::from_canonical("-1/3*pi^-32768").unwrap();
    assert_eq!(edge.pi_pow(), i16::MIN);
    assert_eq!(edge.to_canonical(), "-1/3*pi^-32768");
}

#[test]
fn cn_round_trips_a_small_grid() {
    for p in -30..=30 {
        for q in 1..=30 {
            for k in [-3, 0, 2] {
                let v = x(p, q, k);
                let t = v.to_canonical();
                assert_eq!(Exact::from_canonical(&t).unwrap(), v, "{t}");
            }
        }
    }
}
