//! IC-TIME: `ClockTree` over `Band<Hz>`, events, windows, masks, holds and waveform records
//! (lithos 4.9, 4.10 IC-TIME, N14-L262).

use std::sync::OnceLock;

use regolith_num::{Exact, Interval};
use regolith_time::{
    Clock, ClockKind, ClockSource, ClockTree, ClockTreeError, DerivedClock, EpochId, Event, Hold,
    Hz, Instant, Mask, TimeError, Waveform, WaveformError, Window,
};
use regolith_uncertain::{Band, Source, SourceId};
use regolith_units::{Unit, UnitTable};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Tim2;
impl Clock for Tim2 {
    const KIND: ClockKind = ClockKind::Monotonic;
}

fn u(s: &str) -> Unit {
    static T: OnceLock<UnitTable> = OnceLock::new();
    T.get_or_init(|| UnitTable::core().unwrap())
        .parse_unit(s)
        .unwrap()
}

fn int(v: i64) -> Exact {
    Exact::from_int(v)
}

/// A crystal `nominal +/- tol` in `unit`, one design source named after the clock.
fn xtal(name: &str, nominal: i64, tol: i64, unit: &str) -> Band<Hz> {
    Band::from_source(
        int(nominal),
        &Source::design_box(SourceId::new("board", name), int(tol)),
        &u(unit),
    )
}

fn source(name: &str, nominal: i64, tol: i64) -> ClockSource {
    ClockSource {
        name: name.to_owned(),
        kind: ClockKind::Monotonic,
        hz: xtal(name, nominal, tol, "Hz"),
    }
}

fn derived(name: &str, parent: &str, num: i64, den: i64) -> DerivedClock {
    DerivedClock {
        name: name.to_owned(),
        parent: parent.to_owned(),
        ratio: Exact::ratio(num, den).unwrap(),
    }
}

#[test]
fn derived_rate_is_a_band_carrying_the_source_through_the_ratios() {
    // Listed child-first: order does not matter.
    let tree = ClockTree::new(
        vec![source("hse", 8_000_000, 1_000)],
        vec![derived("apb", "pll", 1, 4), derived("pll", "hse", 21, 1)],
    )
    .unwrap();
    let apb = tree.rate("apb").unwrap();
    let w = apb.wc();
    assert_eq!(w.lo(), &int(41_994_750));
    assert_eq!(w.hi(), &int(42_005_250));
    assert_eq!(apb.nominal(), int(42_000_000));
    // the crystal stays a named source, so two clocks of one crystal cancel
    let hse = tree.rate("hse").unwrap();
    assert_eq!(apb.coefficient(&SourceId::new("board", "hse")), int(5_250));
    let ratio = apb.sub(&hse.scale(&Exact::ratio(21, 4).unwrap())).unwrap();
    assert_eq!(ratio.wc().lo(), &int(0));
    assert_eq!(ratio.wc().hi(), &int(0));
    assert_eq!(apb.dim(), u("Hz").dim());
    assert_eq!(tree.kind("apb"), Some(ClockKind::Monotonic));
    assert!(tree.rate("nope").is_err());
    assert_eq!(tree.sources().len(), 1);
    assert_eq!(tree.derived().len(), 2);
}

#[test]
fn a_source_in_megahertz_is_held_in_hertz() {
    let s = ClockSource {
        name: "hse".to_owned(),
        kind: ClockKind::Monotonic,
        hz: xtal("hse", 8, 0, "MHz"),
    };
    let tree = ClockTree::new(vec![s], vec![]).unwrap();
    assert_eq!(tree.rate("hse").unwrap().nominal(), int(8_000_000));
}

#[test]
fn a_source_that_is_not_a_frequency_is_refused() {
    let mk = |unit: &str| ClockSource {
        name: "x".to_owned(),
        kind: ClockKind::Monotonic,
        hz: xtal("x", 8, 0, unit),
    };
    let e = ClockTree::new(vec![mk("V")], vec![]).unwrap_err();
    assert!(matches!(e, ClockTreeError::NotFrequency { .. }), "{e:?}");
    assert_eq!(e.code(), Some("R25301 kind_mismatch"));
    let e = ClockTree::new(vec![mk("rad/s")], vec![]).unwrap_err();
    assert_eq!(e.code(), Some("R25314 angle_exponent_mismatch"));
}

#[test]
fn a_malformed_tree_is_refused() {
    let s = || vec![source("hse", 2, 1)];
    let err = |d| ClockTree::new(s(), d).unwrap_err();
    assert_eq!(
        err(vec![derived("hse", "hse", 1, 1)]),
        ClockTreeError::Duplicate("hse".to_owned())
    );
    assert_eq!(
        err(vec![derived("a", "x", 1, 1)]),
        ClockTreeError::UnknownParent("x".to_owned())
    );
    assert!(matches!(
        err(vec![derived("a", "b", 1, 1), derived("b", "a", 1, 1)]),
        ClockTreeError::Cycle(_)
    ));
    assert_eq!(
        err(vec![derived("a", "hse", 0, 1)]),
        ClockTreeError::NonPositive("a".to_owned())
    );
    // a band that reaches zero is not a frequency
    assert_eq!(
        ClockTree::new(vec![source("z", 1, 1)], vec![]).unwrap_err(),
        ClockTreeError::NonPositive("z".to_owned())
    );
}

fn at(t: u64) -> Instant<Tim2> {
    Instant::new(t, EpochId(0))
}

#[test]
fn a_window_is_half_open_across_the_wrap() {
    let w = Window::new(at(250), at(4)).unwrap();
    assert_eq!((w.open.ticks(), w.close.ticks()), (250, 4));
    for (t, inside) in [(249, false), (250, true), (0, true), (3, true), (4, false)] {
        assert_eq!(w.contains(at(t), 8).unwrap(), inside, "t={t}");
    }
    assert_eq!(w.len(8).unwrap().get(), 10);
    let other = Instant::<Tim2>::new(250, EpochId(1));
    assert!(w.contains(other, 8).is_err());
    assert!(matches!(
        Window::new(at(1), other),
        Err(TimeError::EpochMismatch { .. })
    ));
    assert!(Window::new(at(7), at(7)).unwrap().is_empty());
}

#[test]
fn a_mask_is_ascending_disjoint_windows() {
    let w = |a, b| Window::new(at(a), at(b)).unwrap();
    let m = Mask::new(vec![w(0, 2), w(5, 6)], 8).unwrap();
    assert_eq!(m.windows.len(), 2);
    let hits: Vec<bool> = (0..7).map(|t| m.masks(at(t), 8).unwrap()).collect();
    assert_eq!(hits, [true, true, false, false, false, true, false]);
    // touching windows are disjoint (half-open)
    assert!(Mask::new(vec![w(0, 2), w(2, 3)], 8).is_ok());
    assert_eq!(
        Mask::new(vec![w(0, 3), w(2, 4)], 8).unwrap_err(),
        TimeError::MaskUnordered { index: 1 }
    );
    // ascending is measured forward from the first open, so a mask may cross the wrap
    assert!(Mask::new(vec![w(250, 252), w(0, 2)], 8).is_ok());
    // but the last window may not come round onto the first
    assert_eq!(
        Mask::new(vec![w(0, 2), w(250, 4)], 8).unwrap_err(),
        TimeError::MaskUnordered { index: 1 }
    );
}

#[test]
fn an_event_is_an_instant_and_its_source() {
    let e = Event {
        at: at(42),
        source: "uart1.rx".to_owned(),
    };
    assert_eq!(e.at.ticks(), 42);
    assert_eq!(e.source, "uart1.rx");
}

fn ivs(pairs: &[(i64, i64)]) -> Vec<Interval<Exact>> {
    pairs
        .iter()
        .map(|&(a, b)| Interval::new(int(a), int(b)).unwrap())
        .collect()
}

#[test]
fn a_waveform_has_strictly_ascending_times_and_one_value_per_time() {
    let volts = u("V");
    let t = vec![int(0), Exact::ratio(1, 1000).unwrap()];
    let w = Waveform::new(t.clone(), ivs(&[(1, 1), (2, 3)]), volts.clone(), Hold::Zoh).unwrap();
    assert_eq!(w.t.len(), 2);
    assert_eq!(w.unit, volts);
    assert_eq!(w.hold, Hold::Zoh);
    assert_eq!(
        Waveform::new(
            vec![int(1), int(1)],
            ivs(&[(1, 1), (2, 2)]),
            volts.clone(),
            Hold::Foh
        )
        .unwrap_err(),
        WaveformError::NotIncreasing { index: 1 }
    );
    assert_eq!(
        Waveform::new(t, ivs(&[(1, 1)]), volts, Hold::None).unwrap_err(),
        WaveformError::LengthMismatch { t: 2, v: 1 }
    );
}

#[test]
fn a_reading_exposes_its_epoch() {
    let t = Instant::<Tim2>::new(7, EpochId(3));
    assert_eq!((t.ticks(), t.epoch()), (7, EpochId(3)));
}

#[test]
fn only_a_non_frequency_source_has_a_code() {
    let e = ClockTreeError::UnknownClock("x".to_owned());
    assert_eq!(ClockTreeError::code(&e), None);
}
