//! `regolith-time` (layer L3): `Instant`, `Ticks`, clock kinds, `ClockTree`, events, windows,
//! masks, holds and waveform records.
//!
//! Specified by lithos 4.9 `time`, 4.10 and 14.4 (interface contract IC-TIME, task T31a; shapes
//! of N14-L262); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//!
//! A `width` argument is the bit width of the clock's counter (quartzite 13.1), `1..=64`; the
//! counter wraps at `2^width` and serial order is RFC 1982 over it. Counts at or above `2^width`
//! are reduced modulo it. Neither [`Instant`] nor [`Ticks`] implements `PartialOrd`: serial
//! order is not transitive across the wrap. Clock frequencies are [`Band<Hz>`]: a crystal's
//! tolerance stays a named source through every derived clock.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use regolith_num::{Exact, Interval};
use regolith_uncertain::Band;
use regolith_units::{Base, Dim, Unit};

/// The quantity marker of a cyclic frequency (`Hz`, dimension `1/s`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hz {}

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

/// A time refusal; [`TimeError::code`] is the diagnostic where the registry has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    /// Instants of two epochs combined, in argument order.
    EpochMismatch {
        /// The first argument's epoch.
        left: EpochId,
        /// The second argument's epoch.
        right: EpochId,
    },
    /// A counter width outside `1..=64`.
    WidthOutOfRange {
        /// The width given.
        width: u8,
    },
    /// A mask window that does not open at or after the previous one closes.
    MaskUnordered {
        /// The offending window.
        index: usize,
    },
}

impl TimeError {
    /// The diagnostic code and slug.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            TimeError::EpochMismatch { .. } => Some("R25216 epoch_mismatch"),
            TimeError::WidthOutOfRange { .. } | TimeError::MaskUnordered { .. } => None,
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
            other => other,
        }
    }
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeError::EpochMismatch { left, right } => write!(
                f,
                "R25216 epoch_mismatch: instants of epoch {} and epoch {} combined",
                left.0, right.0
            ),
            TimeError::WidthOutOfRange { width } => {
                write!(f, "counter width {width} is outside 1..=64")
            }
            TimeError::MaskUnordered { index } => write!(
                f,
                "mask window {index} opens before the previous window closes"
            ),
        }
    }
}

impl std::error::Error for TimeError {}

/// `2^width - 1`.
fn counter_max(width: u8) -> Result<u64, TimeError> {
    match width {
        64 => Ok(u64::MAX),
        1..=63 => Ok((1u64 << width) - 1),
        _ => Err(TimeError::WidthOutOfRange { width }),
    }
}

/// `to - from` modulo `2^width`.
fn wrapping_delta(from: u64, to: u64, width: u8) -> Result<u64, TimeError> {
    Ok(to.wrapping_sub(from) & counter_max(width)?)
}

/// RFC 1982: `a` precedes `b` iff `(b - a) mod 2^width` is in `1..=2^(width-1) - 1`.
fn serial_before(a: u64, b: u64, width: u8) -> Result<bool, TimeError> {
    let d = wrapping_delta(a, b, width)?;
    Ok(d != 0 && d < 1u64 << (width - 1))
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

    /// Serial-number order over a `width`-bit counter; correct only within half its range.
    ///
    /// # Errors
    /// [`TimeError::WidthOutOfRange`].
    pub fn before(self, other: Self, width: u8) -> Result<bool, TimeError> {
        serial_before(self.0, other.0, width)
    }

    /// `other.before(self, width)`.
    ///
    /// # Errors
    /// [`TimeError::WidthOutOfRange`].
    pub fn after(self, other: Self, width: u8) -> Result<bool, TimeError> {
        serial_before(other.0, self.0, width)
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

    /// `self + d`, wrapping at `2^width`.
    ///
    /// # Errors
    /// [`TimeError::WidthOutOfRange`].
    pub fn wrapping_add(self, d: Ticks<C>, width: u8) -> Result<Self, TimeError> {
        let max = counter_max(width)?;
        Ok(Instant::new(self.ticks.wrapping_add(d.0) & max, self.epoch))
    }

    /// `self - earlier`, wrapping: the ticks from `earlier` forward to `self`.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs; [`TimeError::WidthOutOfRange`].
    pub fn since(self, earlier: Self, width: u8) -> Result<Ticks<C>, TimeError> {
        self.same_epoch(earlier)?;
        Ok(Ticks::new(wrapping_delta(
            earlier.ticks,
            self.ticks,
            width,
        )?))
    }

    /// `|self - other|` the shorter way round (quartzite `a.dist(b)`).
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs; [`TimeError::WidthOutOfRange`].
    pub fn dist(self, other: Self, width: u8) -> Result<Ticks<C>, TimeError> {
        self.same_epoch(other)?;
        let fwd = wrapping_delta(self.ticks, other.ticks, width)?;
        let back = wrapping_delta(other.ticks, self.ticks, width)?;
        Ok(Ticks::new(fwd.min(back)))
    }
}

/// Whether `a` precedes `b` in serial-number order (RFC 1982) over a `width`-bit counter:
/// `(b - a) mod 2^width` in `1..=2^(width-1) - 1`.
///
/// Correct only while the two readings are less than half the counter range apart; false at
/// equality and at exactly half the modulus.
///
/// # Errors
/// [`TimeError::EpochMismatch`] across epochs; [`TimeError::WidthOutOfRange`].
pub fn before<C: Clock>(a: Instant<C>, b: Instant<C>, width: u8) -> Result<bool, TimeError> {
    a.same_epoch(b)?;
    serial_before(a.ticks, b.ticks, width)
}

/// `before(b, a, width)`.
///
/// # Errors
/// As [`before`].
pub fn after<C: Clock>(a: Instant<C>, b: Instant<C>, width: u8) -> Result<bool, TimeError> {
    before(b, a, width)
}

/// Something that happens at an instant, and the source it came from (quartzite 21.3).
#[derive(Clone, Debug)]
pub struct Event<C: Clock> {
    /// When.
    pub at: Instant<C>,
    /// The emitting source. A `String` until `regolith-diag` defines `Symbol`.
    pub source: String,
}

/// The half-open span `[open, close)` of one epoch; `open == close` is empty, and a window may
/// cross the counter wrap.
#[derive(Clone, Copy, Debug)]
pub struct Window<C: Clock> {
    /// The first instant inside.
    pub open: Instant<C>,
    /// The first instant after.
    pub close: Instant<C>,
}

impl<C: Clock> Window<C> {
    /// `[open, close)`.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] when the two ends are of different epochs.
    pub fn new(open: Instant<C>, close: Instant<C>) -> Result<Self, TimeError> {
        open.same_epoch(close)?;
        Ok(Window { open, close })
    }

    /// The ticks from `open` to `close`.
    ///
    /// # Errors
    /// As [`Instant::since`].
    pub fn len(&self, width: u8) -> Result<Ticks<C>, TimeError> {
        self.close.since(self.open, width)
    }

    /// Whether the window holds no tick.
    pub fn is_empty(&self) -> bool {
        self.open.ticks == self.close.ticks
    }

    /// Whether `t` is inside; total across the wrap (no half-range limit).
    ///
    /// # Errors
    /// As [`Instant::since`].
    pub fn contains(&self, t: Instant<C>, width: u8) -> Result<bool, TimeError> {
        Ok(t.since(self.open, width)?.0 < self.len(width)?.0)
    }
}

/// The instants at which a source's events are masked (quartzite 21.3 storm mask): windows of
/// one epoch, ascending and disjoint.
#[derive(Clone, Debug)]
pub struct Mask<C: Clock> {
    /// The windows, ascending, disjoint.
    pub windows: Vec<Window<C>>,
}

impl<C: Clock> Mask<C> {
    /// A checked mask: each window opens at or after the previous one closes, measured
    /// forward from the first window's open.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] across epochs; [`TimeError::MaskUnordered`];
    /// [`TimeError::WidthOutOfRange`].
    pub fn new(windows: Vec<Window<C>>, width: u8) -> Result<Self, TimeError> {
        if let Some(first) = windows.first() {
            let origin = first.open;
            let modulus = u128::from(counter_max(width)?) + 1;
            let mut prev_close = 0u128;
            for (i, w) in windows.iter().enumerate() {
                let open = u128::from(w.open.since(origin, width)?.0);
                prev_close = if i > 0 && open < prev_close {
                    return Err(TimeError::MaskUnordered { index: i });
                } else {
                    open + u128::from(w.len(width)?.0)
                };
                // the last window must close before the counter comes round to the first
                if prev_close > modulus {
                    return Err(TimeError::MaskUnordered { index: i });
                }
            }
        }
        Ok(Mask { windows })
    }

    /// Whether any window contains `t`.
    ///
    /// # Errors
    /// [`TimeError::EpochMismatch`] if a window is of another epoch than `t`.
    pub fn masks(&self, t: Instant<C>, width: u8) -> Result<bool, TimeError> {
        self.windows
            .iter()
            .try_fold(false, |hit, w| Ok(w.contains(t, width)? || hit))
    }
}

/// A root clock and its frequency, a band whose tolerance sources are the crystal's.
#[derive(Clone, Debug)]
pub struct ClockSource {
    /// Unique name in the tree.
    pub name: String,
    /// Monotonic or wall.
    pub kind: ClockKind,
    /// The frequency.
    pub hz: Band<Hz>,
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
    /// A frequency band or ratio that is not strictly positive.
    NonPositive(String),
    /// A source band whose dimension is not `1/s`.
    NotFrequency {
        /// The source.
        clock: String,
        /// The dimension it has.
        dim: Box<Dim>,
    },
    /// A name that is not in the tree.
    UnknownClock(String),
}

fn hertz_dim() -> Dim {
    Dim::base(Base::S).pow(-1, 1).expect("small exponent")
}

impl ClockTreeError {
    /// The diagnostic code and slug, where the registry has one: a source that is not a
    /// frequency is `R25314 angle_exponent_mismatch` when it differs from `Hz` only in the
    /// angle exponent (`rad/s`), else `R25301 kind_mismatch`.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            ClockTreeError::NotFrequency { dim, .. } => {
                let angle_only = dim.div(&hertz_dim()).is_some_and(|q| {
                    let (n, d) = q.exponent(Base::Rad);
                    n != 0 && Dim::base(Base::Rad).pow(n, d) == Some(q)
                });
                Some(if angle_only {
                    "R25314 angle_exponent_mismatch"
                } else {
                    "R25301 kind_mismatch"
                })
            }
            _ => None,
        }
    }
}

impl fmt::Display for ClockTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClockTreeError::Duplicate(n) => write!(f, "clock `{n}` is declared twice"),
            ClockTreeError::UnknownParent(n) => write!(f, "parent clock `{n}` is not declared"),
            ClockTreeError::Cycle(n) => write!(f, "clock `{n}` descends from itself"),
            ClockTreeError::NonPositive(n) => write!(f, "clock `{n}` is not positive"),
            ClockTreeError::NotFrequency { clock, dim } => write!(
                f,
                "{}: clock `{clock}` has dimension {dim:?}, not 1/s",
                self.code().unwrap_or_default()
            ),
            ClockTreeError::UnknownClock(n) => write!(f, "no clock `{n}`"),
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
    /// A duplicate name, an unknown parent, a cycle, a source band that is not a frequency or
    /// whose `.wc` reaches zero, or a non-positive ratio.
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
        for s in &sources {
            if s.hz.dim() != hertz_dim() {
                return Err(ClockTreeError::NotFrequency {
                    clock: s.name.clone(),
                    dim: Box::new(s.hz.dim()),
                });
            }
            if s.hz.wc().lo().signum() <= 0 {
                return Err(ClockTreeError::NonPositive(s.name.clone()));
            }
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
            ratio = ratio
                .checked_mul(&d.ratio)
                .expect("an exact product of rationals");
            at = &d.parent;
        }
        let source = self.sources.iter().find(|s| s.name == at);
        let source = source.ok_or_else(|| ClockTreeError::UnknownClock(name.to_owned()))?;
        Ok((source, ratio))
    }

    /// The frequency of `name`: its source's band times the exact ratio product, so the
    /// source's tolerance terms are kept (two clocks of one crystal cancel).
    ///
    /// # Errors
    /// [`ClockTreeError::UnknownClock`].
    pub fn rate(&self, name: &str) -> Result<Band<Hz>, ClockTreeError> {
        let (source, ratio) = self.chain(name)?;
        Ok(source.hz.scale(&ratio))
    }

    /// The kind of `name`, that of its source.
    pub fn kind(&self, name: &str) -> Option<ClockKind> {
        self.chain(name).ok().map(|(s, _)| s.kind)
    }
}

/// How a sampled value holds between samples: the rate contract `hold:` (quartzite 20.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    /// Zero-order hold.
    Zoh,
    /// First-order hold.
    Foh,
    /// No hold: defined at the sample times only.
    None,
}

/// Why vectors are not a [`Waveform`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveformError {
    /// The time at `index` is not after the one before it.
    NotIncreasing {
        /// The offending sample.
        index: usize,
    },
    /// `t` and `v` differ in length.
    LengthMismatch {
        /// `t.len()`.
        t: usize,
        /// `v.len()`.
        v: usize,
    },
}

impl fmt::Display for WaveformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaveformError::NotIncreasing { index } => {
                write!(f, "sample {index} is not after its predecessor")
            }
            WaveformError::LengthMismatch { t, v } => {
                write!(f, "{t} times and {v} values")
            }
        }
    }
}

impl std::error::Error for WaveformError {}

/// A recorded signal: times in seconds, strictly ascending; one enclosing interval per time in
/// `unit`; the hold between samples.
#[derive(Clone, Debug)]
pub struct Waveform {
    /// Sample times in seconds, strictly ascending.
    pub t: Vec<Exact>,
    /// One value per time.
    pub v: Vec<Interval<Exact>>,
    /// The unit of every value.
    pub unit: Unit,
    /// The hold between samples.
    pub hold: Hold,
}

impl Waveform {
    /// A checked record.
    ///
    /// # Errors
    /// [`WaveformError::LengthMismatch`]; [`WaveformError::NotIncreasing`] on a repeated or
    /// earlier time.
    pub fn new(
        t: Vec<Exact>,
        v: Vec<Interval<Exact>>,
        unit: Unit,
        hold: Hold,
    ) -> Result<Waveform, WaveformError> {
        if t.len() != v.len() {
            return Err(WaveformError::LengthMismatch {
                t: t.len(),
                v: v.len(),
            });
        }
        if let Some(i) = t.windows(2).position(|w| w[1] <= w[0]) {
            return Err(WaveformError::NotIncreasing { index: i + 1 });
        }
        Ok(Waveform { t, v, unit, hold })
    }
}
