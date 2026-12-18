#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
//! The std helpers of lithos 14.5.4 and 4.12 against the real-number vectors and the stated laws.

use quartzite_mid::body::model::{
    Aw, PidCfg, PidState, SatFace, clarke_park, inv_park, pid_step, svm, wind,
};

const VECTORS: &str =
    include_str!("../../../../conformance/lithos/slice_bldc/_fixtures/helpers_vector_01.json");

/// A number of the vector file at Q`f`.
fn q(v: &serde_json::Value, f: u32) -> i64 {
    (v.as_f64().unwrap_or(0.0) * f64::from(1u32 << f)).round() as i64
}

fn rows(key: &str) -> Vec<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(VECTORS).expect("the vector file parses");
    v[key].as_array().expect("rows").clone()
}

const MAX_ERR_Q11: i64 = 4; // 4 / 2048 = 0.002

#[test]
fn clarke_park_matches_the_real_number_vectors() {
    for r in rows("clarke_park") {
        let theta = r["theta_u16"].as_u64().unwrap_or(0) as u16;
        let (d, qq) = clarke_park(q(&r["ia"], 11), q(&r["ib"], 11), theta);
        let (ed, eq) = (q(&r["dq"][0], 11), q(&r["dq"][1], 11));
        assert!((d - ed).abs() <= MAX_ERR_Q11, "d {d} vs {ed} at {r}");
        assert!((qq - eq).abs() <= MAX_ERR_Q11, "q {qq} vs {eq} at {r}");
    }
}

#[test]
fn inv_park_matches_the_real_number_vectors() {
    for r in rows("inv_park") {
        let theta = r["theta_u16"].as_u64().unwrap_or(0) as u16;
        let (a, b) = inv_park(q(&r["vd"], 11), q(&r["vq"], 11), theta);
        let (ea, eb) = (q(&r["ab"][0], 11), q(&r["ab"][1], 11));
        assert!((a - ea).abs() <= MAX_ERR_Q11, "alpha {a} vs {ea} at {r}");
        assert!((b - eb).abs() <= MAX_ERR_Q11, "beta {b} vs {eb} at {r}");
    }
}

#[test]
fn svm_matches_the_real_number_vectors_without_a_clamp() {
    for r in rows("svm") {
        let got = svm(q(&r["alpha"], 11), q(&r["beta"], 11));
        for (k, g) in got.iter().enumerate() {
            let want = q(&r["duty"][k], 15);
            // 32768 / 24 rounds to 1365: a relative 2.4e-4 of the (u + u0) term, plus the Q11 inputs
            assert!((g - want).abs() <= 40, "duty {k}: {g} vs {want} at {r}");
        }
    }
}

#[test]
fn wind_is_a_wrapping_multiply() {
    assert_eq!(wind(10_000, 7), 4_464);
    assert_eq!(wind(0xFFFF, 2), 0xFFFE);
}

/// Q15 of a real number.
fn g(x: f64) -> i64 {
    (x * 32768.0).round() as i64
}

fn cfg(aw: Aw) -> PidCfg {
    PidCfg {
        kp: g(0.8),
        ki_ts: g(0.5),
        kd_over_ts: 0,
        aw,
        lo: -2048,
        hi: 2048,
        b: 32768,
        c: 32768,
    }
}

#[test]
fn a_pid_step_runs_to_the_stated_values() {
    // e = 1.0 (2048): p = 0.8 -> 1638, then the integrator holds 0.5 (1024)
    let (c, mut st) = (cfg(Aw::Clamp), PidState::default());
    let c = PidCfg {
        hi: 24576,
        lo: -24576,
        ..c
    };
    assert_eq!(pid_step(&c, &mut st, 2048, SatFace::default(), 0), 1638);
    assert_eq!(st.i, 1024);
    // second step: u_raw = 1638 + 1024
    assert_eq!(pid_step(&c, &mut st, 2048, SatFace::default(), 0), 2662);
    assert_eq!(st.i, 2048);
}

#[test]
fn clamp_bounds_the_integrator_to_the_limits() {
    let c = cfg(Aw::Clamp);
    let mut st = PidState::default();
    for _ in 0..50 {
        pid_step(&c, &mut st, 4096, SatFace::default(), 0);
    }
    assert_eq!(st.i, 2048);
}

#[test]
fn back_calculation_stops_the_integrator_winding_up() {
    // e = 2.0 held against limits of 1.0: the integrator settles where
    // ki_ts * e + kb_ts * (u - u_raw) = 0, here at 1.4 (2867), and no further
    let c = cfg(Aw::BackCalc(g(0.5)));
    let mut st = PidState::default();
    let mut last = 0;
    for _ in 0..200 {
        let u = pid_step(&c, &mut st, 4096, SatFace::default(), 0);
        assert_eq!(u, 2048, "the output rides the limit");
        last = st.i;
    }
    assert!((last - 2867).abs() <= 3, "settled at {last}");
    // with a plain integrator (no windup law) the same error would run off; the bound above is
    // the property
    let wound = {
        let mut st = PidState::default();
        for _ in 0..200 {
            st.i += 2048;
        }
        st.i
    };
    assert!(wound > 100 * last);
}

const POS: SatFace = SatFace {
    saturated_pos: true,
    saturated_neg: false,
};
const NEG: SatFace = SatFace {
    saturated_pos: false,
    saturated_neg: true,
};
const BOTH: SatFace = SatFace {
    saturated_pos: true,
    saturated_neg: true,
};

#[test]
fn the_hold_stops_the_integrator_in_the_clamped_direction() {
    // lithos 4.12 step 7: saturated_pos and di > 0 gives di = 0
    let mut st = PidState::default();
    pid_step(&cfg(Aw::Clamp), &mut st, 100, POS, 0);
    assert_eq!(st.i, 0);
}

#[test]
fn the_hold_lets_the_integrator_unwind_against_the_clamp() {
    // saturated_pos and di < 0 is not held: i takes ki_ts * e = -50
    let mut st = PidState::default();
    pid_step(&cfg(Aw::Clamp), &mut st, -100, POS, 0);
    assert_eq!(st.i, -50);
}

#[test]
fn the_hold_at_the_bottom_stops_a_falling_integrator() {
    let mut st = PidState::default();
    pid_step(&cfg(Aw::Clamp), &mut st, -100, NEG, 0);
    assert_eq!(st.i, 0);
}

#[test]
fn error_reversal_with_both_flags_set_is_seen_by_the_integrator() {
    // N14-L601: with both set, di is held only when di * st.i >= 0 (st.i before the step);
    // cfg(Clamp): di = e / 2 exactly for even e
    let c = cfg(Aw::Clamp);
    let step = |i: i64, e: i64| {
        let mut st = PidState {
            i,
            ..PidState::default()
        };
        pid_step(&c, &mut st, e, BOTH, 0);
        st.i
    };
    assert_eq!(step(300, 100), 300, "H1: grows |i|, held");
    assert_eq!(step(300, -100), 250, "H2: shrinks |i|, seen at once");
    assert_eq!(step(-300, 100), -250, "H3");
    assert_eq!(step(-300, -100), -300, "H4: grows |i|, held");
    assert_eq!(step(0, 100), 0, "H5: i = 0 holds either sign");
    assert_eq!(step(0, -100), 0, "H5");
    // H6: crossing zero, the next step is held
    let mut st = PidState {
        i: 20,
        ..PidState::default()
    };
    pid_step(&c, &mut st, -100, BOTH, 0);
    assert_eq!(st.i, -30, "H6: 20 - 50, not held");
    pid_step(&c, &mut st, -100, BOTH, 0);
    assert_eq!(st.i, -30, "H6: (-50)(-30) > 0, held");
}

#[test]
fn error_reversal_resumes_once_the_flags_drop() {
    let c = cfg(Aw::Clamp);
    let mut st = PidState {
        i: 300,
        ..PidState::default()
    };
    // an error that grows |i| is held while flagged
    pid_step(&c, &mut st, 100, BOTH, 0);
    assert_eq!(st.i, 300);
    pid_step(&c, &mut st, -100, SatFace::default(), 0);
    assert_eq!(st.i, 250);
}

#[test]
fn the_face_adds_no_magnitude_to_the_back_calculation() {
    // the term acts on the controller's own limits (u - u_raw), never on the port's clamp
    let mut st = PidState::default();
    let u = pid_step(&cfg(Aw::BackCalc(g(0.5))), &mut st, -100, POS, 0);
    assert_eq!(u, -80);
    assert_eq!(st.i, -50);
}

#[test]
fn the_first_step_takes_no_derivative_kick() {
    let c = PidCfg {
        kd_over_ts: g(0.25),
        ..cfg(Aw::Clamp)
    };
    let mut st = PidState::default();
    // first step: e_d_prev is e_d, so d = 0: u = p only
    assert_eq!(pid_step(&c, &mut st, 2048, SatFace::default(), 0), 1638);
    // second: e rises by 1.0, d = 0.25 * 1.0 = 512; u = p(3.0) + i + d
    let u = pid_step(&c, &mut st, 4096, SatFace::default(), 0);
    assert_eq!(u, 2048);
}
