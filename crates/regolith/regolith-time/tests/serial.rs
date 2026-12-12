//! IC-TIME: serial-number ordering of `Instant` and `Ticks` (lithos 4.9, RFC 1982, quartzite 13.1).

use regolith_time::{Clock, ClockKind, EpochId, Instant, Ticks, TimeError, after, before};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Tim2;
impl Clock for Tim2 {
    const KIND: ClockKind = ClockKind::Monotonic;
}

fn at(ticks: u64) -> Instant<Tim2> {
    Instant::new(ticks, EpochId(0))
}

/// Deterministic 64-bit generator (splitmix64); no dependency.
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn wrap_property_exhaustive_u8() {
    let max = u64::from(u8::MAX);
    for a in 0..=max {
        for d in 0..=max {
            let b = (a + d) & max;
            let lt = before(at(a), at(b), max).unwrap();
            let gt = after(at(a), at(b), max).unwrap();
            assert_eq!(lt, (1..=127).contains(&d), "a={a} d={d}");
            assert_eq!(gt, d >= 129, "a={a} d={d}");
            assert_eq!(Ticks::<Tim2>::new(a).before(Ticks::new(b), max), lt);
            assert_eq!(Ticks::<Tim2>::new(a).after(Ticks::new(b), max), gt);
        }
    }
}

#[test]
fn wrap_property_sampled_u32_and_u64() {
    for max in [u64::from(u32::MAX), u64::MAX] {
        let half = max / 2;
        let mut s = 1;
        for _ in 0..10_000 {
            let a = splitmix(&mut s) & max;
            let d = 1 + splitmix(&mut s) % half;
            let b = a.wrapping_add(d) & max;
            assert!(before(at(a), at(b), max).unwrap(), "a={a} d={d}");
            assert!(after(at(b), at(a), max).unwrap(), "a={a} d={d}");
            assert!(!before(at(b), at(a), max).unwrap(), "a={a} d={d}");
            assert_eq!(at(a).wrapping_add(Ticks::new(d), max).ticks(), b);
            assert_eq!(at(b).since(at(a), max).unwrap().get(), d);
        }
    }
}

#[test]
fn equal_and_exact_half_are_unordered() {
    let max = u64::from(u32::MAX);
    for (a, b) in [(5, 5), (0, 1 << 31), (1 << 31, 0)] {
        assert!(!before(at(a), at(b), max).unwrap());
        assert!(!after(at(a), at(b), max).unwrap());
    }
}

#[test]
fn odd_modulus_is_antisymmetric() {
    let max = 4; // modulus 5, an auto-reload counter
    assert!(before(at(4), at(1), max).unwrap());
    assert!(!before(at(1), at(4), max).unwrap());
}

#[test]
fn zero_range_orders_nothing_and_counts_reduce() {
    assert!(!before(at(1), at(2), 0).unwrap());
    assert_eq!(at(9).since(at(0), 7).unwrap().get(), 1);
}

#[test]
fn distance_is_the_shorter_way_round() {
    let max = u64::from(u8::MAX);
    assert_eq!(at(250).dist(at(5), max).unwrap().get(), 11);
    assert_eq!(at(5).dist(at(250), max).unwrap().get(), 11);
}

#[test]
fn epoch_mismatch_is_r25216_for_every_comparison() {
    let a = at(1);
    let b = Instant::<Tim2>::new(2, EpochId(1));
    let want = TimeError::EpochMismatch {
        left: EpochId(0),
        right: EpochId(1),
    };
    assert_eq!(before(a, b, 255), Err(want));
    assert_eq!(after(a, b, 255), Err(want.swapped()));
    assert_eq!(a.since(b, 255), Err(want));
    assert_eq!(a.dist(b, 255), Err(want));
    assert_eq!(want.code(), "R25216 epoch_mismatch");
    assert!(want.to_string().starts_with("R25216 epoch_mismatch: "));
}
