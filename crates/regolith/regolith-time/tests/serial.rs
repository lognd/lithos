//! IC-TIME: serial-number ordering of `Instant` and `Ticks` over a `width`-bit counter
//! (lithos 4.10 IC-TIME, N14-L262; RFC 1982; quartzite 13.1).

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
fn wrap_property_exhaustive_width_8() {
    let max = u64::from(u8::MAX);
    for a in 0..=max {
        for d in 0..=max {
            let b = (a + d) & max;
            let lt = before(at(a), at(b), 8).unwrap();
            let gt = after(at(a), at(b), 8).unwrap();
            // (b - a) mod 2^8 in 1..=2^7 - 1
            assert_eq!(lt, (1..=127).contains(&d), "a={a} d={d}");
            assert_eq!(gt, d >= 129, "a={a} d={d}");
            assert_eq!(Ticks::<Tim2>::new(a).before(Ticks::new(b), 8).unwrap(), lt);
            assert_eq!(Ticks::<Tim2>::new(a).after(Ticks::new(b), 8).unwrap(), gt);
        }
    }
}

#[test]
fn wrap_property_sampled_widths_32_and_64() {
    for width in [32u8, 64] {
        let max = if width == 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        let half = 1u64 << (width - 1);
        let mut s = 1;
        for _ in 0..10_000 {
            let a = splitmix(&mut s) & max;
            let d = 1 + splitmix(&mut s) % (half - 1);
            let b = a.wrapping_add(d) & max;
            assert!(before(at(a), at(b), width).unwrap(), "a={a} d={d}");
            assert!(after(at(b), at(a), width).unwrap(), "a={a} d={d}");
            assert!(!before(at(b), at(a), width).unwrap(), "a={a} d={d}");
            assert_eq!(at(a).wrapping_add(Ticks::new(d), width).unwrap().ticks(), b);
            assert_eq!(at(b).since(at(a), width).unwrap().get(), d);
        }
    }
}

#[test]
fn equal_and_exact_half_are_unordered() {
    for (a, b) in [(5, 5), (0, 1 << 31), (1 << 31, 0)] {
        assert!(!before(at(a), at(b), 32).unwrap());
        assert!(!after(at(a), at(b), 32).unwrap());
    }
}

#[test]
fn width_one_orders_nothing_and_counts_reduce() {
    // 2^0 - 1 = 0: no difference is "before"
    assert!(!before(at(0), at(1), 1).unwrap());
    assert!(!before(at(1), at(0), 1).unwrap());
    assert_eq!(at(9).since(at(0), 3).unwrap().get(), 1);
}

#[test]
fn width_outside_1_to_64_is_refused() {
    for w in [0u8, 65, 255] {
        assert_eq!(
            before(at(1), at(2), w),
            Err(TimeError::WidthOutOfRange { width: w })
        );
        assert_eq!(
            TimeError::WidthOutOfRange { width: w }.code(),
            None,
            "no registered code"
        );
    }
}

#[test]
fn distance_is_the_shorter_way_round() {
    assert_eq!(at(250).dist(at(5), 8).unwrap().get(), 11);
    assert_eq!(at(5).dist(at(250), 8).unwrap().get(), 11);
}

#[test]
fn epoch_mismatch_is_r25216_for_every_comparison() {
    let a = at(1);
    let b = Instant::<Tim2>::new(2, EpochId(1));
    let want = TimeError::EpochMismatch {
        left: EpochId(0),
        right: EpochId(1),
    };
    assert_eq!(before(a, b, 8), Err(want));
    assert_eq!(after(a, b, 8), Err(want.swapped()));
    assert_eq!(a.since(b, 8), Err(want));
    assert_eq!(a.dist(b, 8), Err(want));
    assert_eq!(want.code(), Some("R25216 epoch_mismatch"));
    assert!(want.to_string().starts_with("R25216 epoch_mismatch: "));
}
