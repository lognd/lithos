//! `regolith-time` (layer L1): `Instant`, `Ticks`, clock kinds, `ClockTree`, events, windows, waveform records.
//!
//! Specified by lithos 4.9 `time`, 4.10 and 14.4 (interface contract IC-TIME, task T31a); its
//! edges are the rows of lithos 14.2.2. Toolchain 0.1.
//!
//! A `range` argument is always the largest value of the counter (`2^N - 1` for an `N`-bit
//! counter, `ARR` for an auto-reload one), so the modulus is `range + 1` and a 64-bit counter is
//! expressible. Counts above `range` are reduced modulo it. Neither [`Instant`] nor [`Ticks`]
//! implements `PartialOrd`: serial order (RFC 1982) is not transitive across the wrap.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use regolith_num::{Exact, Interval, NumError};
use regolith_units::Unit;

/// Whether a clock only moves forward or tells civil time (quartzite 13.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClockKind {
    /// A tick counter.
    Monotonic,
    /// Wall-clock time (RTC, network); it may step.
    Wall,
}

/// A clock, as a type: instants and tick counts of two clocks never mix.
pub trait Clock: Copy + Eq + std::hash::Hash + fmt::Debug {
    /// Its kind.
    const KIND: ClockKind;
}

/// The life of a counter: two instants of different epochs have no relation (a reset).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EpochId(pub u64);

/// A time refusal; [`TimeError::code`] is the diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    /// Instants of two epochs combined, in argument order.
    EpochMismatch {
        /// The first argument's epoch.
        left: EpochId,
        /// The second argument's epoch.
        right: EpochId,
    },
}

impl TimeError {
    /// The diagnostic code and slug.
    pub fn code(&self) -> &'static str {
        match self {
            TimeError::EpochMismatch { .. } => "R25216 epoch_mismatch",
        }
    }

    /// The same refusal with the arguments exchanged.
    #[must_use]
    pub fn swapped(self) -> TimeError {
        match self {
            TimeError::EpochMismatch { left, right } => TimeError::EpochMismatch {
                left: right,
                right: left,
            },
        }
    }
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeError::EpochMismatch { left, right } => write!(
                f,
                "{}: instants of epoch {} and epoch {} combined",
                self.code(),
                left.0,
                right.0
            ),
        }
    }
}

impl std::error::Error for TimeError {}

fn modulus(range: u64) -> u128 {
    u128::from(range) + 1
}

fn reduce(x: u128, range: u64) -> u64 {
    // The remainder is at most `range`, so the conversion cannot fail.
    u64::try_from(x % modulus(range)).unwrap_or(range)
}

/// `to - from` modulo the counter.
fn wrapping_delta(from: u64, to: u64, range: u64) -> u64 {
    let m = modulus(range);
    reduce(u128::from(to) % m + m - u128::from(from) % m, range)
}

/// RFC 1982: `a` precedes `b` iff `b - a` is in `1..=range / 2`.
fn serial_before(a: u64, b: u64, range: u64) -> bool {
    let d = wrapping_delta(a, b, range);
    d != 0 && d <= range / 2
}

/// A duration or delta in ticks of clock `C`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticks<C: Clock>(u64, PhantomData<C>);

impl<C: Clock> Ticks<C> {
    /// `n` ticks.
    pub fn new(n: u64) -> Self {
        Ticks(n, PhantomData)
    }

    /// The count.
    pub fn get(self) -> u64 {
        self.0
    }

    /// Serial-number order; correct only within half the counter range.
    pub fn before(self, other: Self, range: u64) -> bool {
        serial_before(self.0, other.0, range)
    }

    /// `other.before(self)`.
    pub fn after(self, other: Self, range: u64) -> bool {
        serial_before(other.0, self.0, range)
    }
}

/// A reading of the counter of clock `C` in one epoch.
///
/// Not `PartialEq`: comparing two epochs is a refusal, never `false`.
#[derive(Clone, Copy, Debug)]
pub struct Instant<C: Clock> {
    ticks: u64,
    epoch: EpochId,
    clock: PhantomData<C>,
}

impl<C: Clock> Instant<C> {
    /// The reading `ticks` of `epoch`.
    pub fn new(ticks: u64, epoch: EpochId) -> Self {
        Instant {
            ticks,
            epoch,
            clock: PhantomData,
        }
    }

    /// The counter value.
    pub fn ticks(self) -> u64 {
        self.ticks
    }

    /// The epoch it was read in.
    pub fn epoch(self) -> EpochId {
        self.epoch
    }

    fn same_epoch(self, other: Self) -> Result<(), TimeError> {
        if self.epoch == other.epoch {
            Ok(())
        } else {
            Err(TimeError::EpochMismatch {
                left: self.epoch,
                right: other.epoch,
            })
        }
    }

    /// `self + d`, wrapping at `range`.
    #[must_use]
    pub fn wrapping_add(self, d: Ticks<C>, range: u64) -> Self {
        let sum = u128::from(self.ticks) + u128::from(d.0);
        Instant::new(reduce(sum, range), self.epoch)
    }

    /// `self - earlier`, wrapping: the ticks from `earlier` forward to `self`.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs.
    pub fn since(self, earlier: Self, range: u64) -> Result<Ticks<C>, TimeError> {
        self.same_epoch(earlier)?;
        Ok(Ticks::new(wrapping_delta(earlier.ticks, self.ticks, range)))
    }

    /// `|self - other|` the shorter way round (quartzite `a.dist(b)`).
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs.
    pub fn dist(self, other: Self, range: u64) -> Result<Ticks<C>, TimeError> {
        self.same_epoch(other)?;
        let fwd = wrapping_delta(self.ticks, other.ticks, range);
        let back = wrapping_delta(other.ticks, self.ticks, range);
        Ok(Ticks::new(fwd.min(back)))
    }
}

/// Whether `a` precedes `b` in serial-number order (RFC 1982).
///
/// Correct only while the two readings are less than half the counter range apart; false at
/// equality and at exactly half the modulus.
///
/// # Errors
/// [`TimeError::EpochMismatch`] across epochs.
pub fn before<C: Clock>(a: Instant<C>, b: Instant<C>, range: u64) -> Result<bool, TimeError> {
    a.same_epoch(b)?;
    Ok(serial_before(a.ticks, b.ticks, range))
}

/// `before(b, a, range)`.
///
/// # Errors
/// [`TimeError::EpochMismatch`] across epochs.
pub fn after<C: Clock>(a: Instant<C>, b: Instant<C>, range: u64) -> Result<bool, TimeError> {
    before(b, a, range)
}

/// The half-open span `[start, start + len)`.
#[derive(Clone, Copy, Debug)]
pub struct Window<C: Clock> {
    start: Instant<C>,
    len: Ticks<C>,
}

impl<C: Clock> Window<C> {
    /// `len` ticks from `start`.
    pub fn new(start: Instant<C>, len: Ticks<C>) -> Self {
        Window { start, len }
    }

    /// The first instant inside.
    pub fn start(&self) -> Instant<C> {
        self.start
    }

    /// The length.
    pub fn len(&self) -> Ticks<C> {
        self.len
    }

    /// Whether the window holds no tick.
    pub fn is_empty(&self) -> bool {
        self.len.0 == 0
    }

    /// Whether `t` is inside; total across the wrap (no half-range limit).
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs.
    pub fn contains(&self, t: Instant<C>, range: u64) -> Result<bool, TimeError> {
        Ok(t.since(self.start, range)?.0 < self.len.0)
    }
}

/// A set of masked windows.
#[derive(Clone, Debug)]
pub struct Mask<C: Clock> {
    windows: Vec<Window<C>>,
}

impl<C: Clock> Mask<C> {
    /// The union of `windows`.
    pub fn new(windows: Vec<Window<C>>) -> Self {
        Mask { windows }
    }

    /// The windows as given.
    pub fn windows(&self) -> &[Window<C>] {
        &self.windows
    }

    /// Whether any window contains `t`.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] if any window is of another epoch than `t`.
    pub fn masks(&self, t: Instant<C>, range: u64) -> Result<bool, TimeError> {
        self.windows
            .iter()
            .try_fold(false, |hit, w| Ok(w.contains(t, range)? || hit))
    }
}

/// The order of an event: the 64-bit master tick, then a sequence number (lithos 10.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventKey {
    /// Master tick; ordered, it does not wrap.
    pub tick: u64,
    /// Tie break within one tick.
    pub seq: u64,
}

/// Something that happens at a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event<T> {
    /// When.
    pub key: EventKey,
    /// What.
    pub payload: T,
}

/// A root clock and its frequency with tolerance.
#[derive(Clone, Debug)]
pub struct ClockSource {
    /// Unique name in the tree.
    pub name: String,
    /// Monotonic or wall.
    pub kind: ClockKind,
    /// Frequency in hertz.
    pub hz: Interval<Exact>,
}

/// A clock made from another by an exact ratio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedClock {
    /// Unique name in the tree.
    pub name: String,
    /// A source or another derived clock.
    pub parent: String,
    /// Output frequency over parent frequency.
    pub ratio: Exact,
}

/// Why a [`ClockTree`] is not one, or a rate is not available.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClockTreeError {
    /// Two clocks of one name.
    Duplicate(String),
    /// A parent that is not in the tree.
    UnknownParent(String),
    /// A derived clock that descends from itself.
    Cycle(String),
    /// A frequency or ratio that is not positive.
    NonPositive(String),
    /// A name that is not in the tree.
    UnknownClock(String),
    /// The exact product failed.
    Num(NumError),
}

impl fmt::Display for ClockTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClockTreeError::Duplicate(n) => write!(f, "clock `{n}` is declared twice"),
            ClockTreeError::UnknownParent(n) => write!(f, "parent clock `{n}` is not declared"),
            ClockTreeError::Cycle(n) => write!(f, "clock `{n}` descends from itself"),
            ClockTreeError::NonPositive(n) => write!(f, "clock `{n}` is not positive"),
            ClockTreeError::UnknownClock(n) => write!(f, "no clock `{n}`"),
            ClockTreeError::Num(e) => write!(f, "clock rate: {e:?}"),
        }
    }
}

impl std::error::Error for ClockTreeError {}

/// Sources with tolerance and the clocks derived from them; every chain ends at a source.
#[derive(Clone, Debug)]
pub struct ClockTree {
    sources: Vec<ClockSource>,
    derived: Vec<DerivedClock>,
}

impl ClockTree {
    /// A checked tree; the clocks may be listed in any order.
    ///
    /// # Errors
    /// A duplicate name, an unknown parent, a cycle, or a non-positive frequency or ratio.
    pub fn new(
        sources: Vec<ClockSource>,
        derived: Vec<DerivedClock>,
    ) -> Result<ClockTree, ClockTreeError> {
        let mut names = BTreeSet::new();
        let all = sources.iter().map(|s| &s.name);
        for name in all.chain(derived.iter().map(|d| &d.name)) {
            if !names.insert(name.as_str()) {
                return Err(ClockTreeError::Duplicate(name.clone()));
            }
        }
        if let Some(s) = sources.iter().find(|s| s.hz.lo().signum() <= 0) {
            return Err(ClockTreeError::NonPositive(s.name.clone()));
        }
        for d in &derived {
            if d.ratio.signum() <= 0 {
                return Err(ClockTreeError::NonPositive(d.name.clone()));
            }
            if !names.contains(d.parent.as_str()) {
                return Err(ClockTreeError::UnknownParent(d.parent.clone()));
            }
        }
        let parents: BTreeMap<&str, &str> = derived
            .iter()
            .map(|d| (d.name.as_str(), d.parent.as_str()))
            .collect();
        for d in &derived {
            let mut at = d.name.as_str();
            // An acyclic chain has at most `derived.len()` derived links.
            for _ in 0..derived.len() {
                match parents.get(at) {
                    Some(p) => at = p,
                    None => break,
                }
            }
            if parents.contains_key(at) {
                return Err(ClockTreeError::Cycle(at.to_owned()));
            }
        }
        Ok(ClockTree { sources, derived })
    }

    /// The root clocks.
    pub fn sources(&self) -> &[ClockSource] {
        &self.sources
    }

    /// The derived clocks.
    pub fn derived(&self) -> &[DerivedClock] {
        &self.derived
    }

    /// The source `name` descends from, and the product of the ratios on the way.
    fn chain(&self, name: &str) -> Result<(&ClockSource, Exact), ClockTreeError> {
        let mut at = name;
        let mut ratio = Exact::one();
        while let Some(d) = self.derived.iter().find(|d| d.name == at) {
            ratio = ratio.checked_mul(&d.ratio).map_err(ClockTreeError::Num)?;
            at = &d.parent;
        }
        let source = self.sources.iter().find(|s| s.name == at);
        let source = source.ok_or_else(|| ClockTreeError::UnknownClock(name.to_owned()))?;
        Ok((source, ratio))
    }

    /// The frequency of `name` in hertz, source tolerance carried through the ratios.
    ///
    /// # Errors
    /// [`ClockTreeError::UnknownClock`], or [`ClockTreeError::Num`] from the exact product.
    pub fn rate(&self, name: &str) -> Result<Interval<Exact>, ClockTreeError> {
        let (source, ratio) = self.chain(name)?;
        let mul = |x: &Exact| x.checked_mul(&ratio).map_err(ClockTreeError::Num);
        Interval::new(mul(source.hz.lo())?, mul(source.hz.hi())?).map_err(ClockTreeError::Num)
    }

    /// The kind of `name`, that of its source.
    pub fn kind(&self, name: &str) -> Option<ClockKind> {
        self.chain(name).ok().map(|(s, _)| s.kind)
    }
}

/// One point of a waveform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    /// Master tick.
    pub tick: u64,
    /// Magnitude in the record's unit.
    pub value: Exact,
}

/// Why samples are not a [`Waveform`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveformError {
    /// The tick at `index` is not after the one before it.
    NotIncreasing {
        /// The offending sample.
        index: usize,
    },
}

impl fmt::Display for WaveformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaveformError::NotIncreasing { index } => {
                write!(f, "sample {index} is not after its predecessor")
            }
        }
    }
}

impl std::error::Error for WaveformError {}

/// A recorded signal: one unit, strictly increasing ticks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waveform {
    signal: String,
    unit: Unit,
    samples: Vec<Sample>,
}

impl Waveform {
    /// A checked record.
    ///
    /// # Errors
    /// [`WaveformError::NotIncreasing`] on a repeated or earlier tick.
    pub fn new(
        signal: String,
        unit: Unit,
        samples: Vec<Sample>,
    ) -> Result<Waveform, WaveformError> {
        if let Some(i) = samples.windows(2).position(|w| w[1].tick <= w[0].tick) {
            return Err(WaveformError::NotIncreasing { index: i + 1 });
        }
        Ok(Waveform {
            signal,
            unit,
            samples,
        })
    }

    /// The signal name.
    pub fn signal(&self) -> &str {
        &self.signal
    }

    /// The unit of every value.
    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    /// The samples in tick order.
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }
}
