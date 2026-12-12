//! IC-TIME: `ClockTree`, events, windows, masks and waveform records (lithos 4.9).

use regolith_num::{Exact, Interval};
use regolith_time::{
    Clock, ClockKind, ClockSource, ClockTree, ClockTreeError, DerivedClock, EpochId, Event,
    EventKey, Instant, Mask, Sample, Ticks, Waveform, WaveformError, Window,
};
use regolith_units::UnitTable;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Tim2;
impl Clock for Tim2 {
    const KIND: ClockKind = ClockKind::Monotonic;
}

fn int(v: i64) -> Exact {
    Exact::from_int(v)
}

fn source(name: &str, lo: i64, hi: i64) -> ClockSource {
    ClockSource {
        name: name.to_owned(),
        kind: ClockKind::Monotonic,
        hz: Interval::new(int(lo), int(hi)).unwrap(),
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
fn derived_rate_carries_source_tolerance_through_the_ratios() {
    // Listed child-first: order does not matter.
    let tree = ClockTree::new(
        vec![source("hse", 7_999_000, 8_001_000)],
        vec![derived("apb", "pll", 1, 4), derived("pll", "hse", 21, 1)],
    )
    .unwrap();
    let apb = tree.rate("apb").unwrap();
    assert_eq!(apb.lo(), &int(41_994_750));
    assert_eq!(apb.hi(), &int(42_005_250));
    assert_eq!(tree.kind("apb"), Some(ClockKind::Monotonic));
    assert_eq!(tree.rate("hse").unwrap().lo(), &int(7_999_000));
    assert!(tree.rate("nope").is_err());
    assert_eq!(tree.sources().len(), 1);
    assert_eq!(tree.derived().len(), 2);
}

#[test]
fn a_malformed_tree_is_refused() {
    let s = || vec![source("hse", 1, 2)];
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
    assert_eq!(
        ClockTree::new(vec![source("z", 0, 1)], vec![]).unwrap_err(),
        ClockTreeError::NonPositive("z".to_owned())
    );
}

fn at(t: u64) -> Instant<Tim2> {
    Instant::new(t, EpochId(0))
}

#[test]
fn a_window_is_half_open_across_the_wrap() {
    let w = Window::new(at(250), Ticks::new(10));
    for (t, inside) in [(249, false), (250, true), (0, true), (3, true), (4, false)] {
        assert_eq!(w.contains(at(t), 255).unwrap(), inside, "t={t}");
    }
    let other = Instant::<Tim2>::new(250, EpochId(1));
    assert!(w.contains(other, 255).is_err());
}

#[test]
fn a_mask_is_a_union_of_windows() {
    let m = Mask::new(vec![
        Window::new(at(0), Ticks::new(2)),
        Window::new(at(5), Ticks::new(1)),
    ]);
    let hits: Vec<bool> = (0..7).map(|t| m.masks(at(t), 255).unwrap()).collect();
    assert_eq!(hits, [true, true, false, false, false, true, false]);
}

#[test]
fn events_order_by_tick_then_sequence() {
    let mut ev = [(2, 0, "c"), (1, 1, "b"), (1, 0, "a")].map(|(tick, seq, p)| Event {
        key: EventKey { tick, seq },
        payload: p,
    });
    ev.sort_by_key(|e| e.key);
    assert_eq!(ev.map(|e| e.payload), ["a", "b", "c"]);
}

#[test]
fn a_waveform_record_has_strictly_increasing_ticks() {
    let volts = UnitTable::core().unwrap().parse_unit("V").unwrap();
    let s = |tick, v| Sample {
        tick,
        value: int(v),
    };
    let w = Waveform::new("vbus".to_owned(), volts.clone(), vec![s(0, 1), s(4, 2)]).unwrap();
    assert_eq!(w.signal(), "vbus");
    assert_eq!(w.unit(), &volts);
    assert_eq!(w.samples().len(), 2);
    assert_eq!(
        Waveform::new("v".to_owned(), volts, vec![s(4, 1), s(4, 2)]).unwrap_err(),
        WaveformError::NotIncreasing { index: 1 }
    );
}

#[test]
fn readings_and_windows_expose_their_parts() {
    let t = Instant::<Tim2>::new(7, EpochId(3));
    assert_eq!((t.ticks(), t.epoch()), (7, EpochId(3)));
    let w = Window::new(t, Ticks::new(4));
    assert_eq!(w.start().ticks(), 7);
    assert_eq!(w.len(), Ticks::new(4));
    assert!(!w.is_empty());
    assert!(Window::new(t, Ticks::new(0)).is_empty());
    assert_eq!(Mask::new(vec![w]).windows().len(), 1);
}
