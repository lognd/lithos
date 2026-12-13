Up: [3. One syntax](README.md) | Prev: [3.4 Quantities, units, intervals, tolerances, uncertainty](3_4_quantities.md) | Next: [3.6 Shared forms](3_6_shared_forms.md)

## 3.5 The type spine

Every value in every language has a type on one spine: **representation x dimension x kind x domain x frame x band**. No level converts implicitly; every conversion is a named call with its method written. A raw float or integer never enters physical code: a bare `3.3` in a quantity position is `R25201 dimensionless_literal` (the fix-it writes the unit, `3.3V`). The kernel side of the spine (the unit table, kinds, the affine `Band`) is [lithos 4](../04_regolith/README.md); the galena clock domain `T at d` fills the domain position (galena 6.2). Where a value is stored is not a spine level: a value has no location, a place has (a `static`, a borrow, a slice, a register, a handle), and quartzite types places in 24.1 and 24.1a (`&[]u8 at flash`, `#[place(..)]`). After a galena value type `at` names a clock domain; after a quartzite borrow, slice or `Retained` type it names an address space or region; `let x: T at <region>` is refused with the fix-it `#[place(..)]`. A peripheral's clock or rail being on is handle typestate (quartzite 19.1), and a rate is the `ts` of this row.

| Level | What it separates | Spelling | Conversion |
|---|---|---|---|
| Representation | `u16`, `i12`, `f32`, `fixed<i16, 4>`, exact const | `mV<u16>`, `degC<f32>` | `.to(T, .round \| .sat \| .wrap \| .check \| .exact)` (`.exact` is a conversion mode, not the band grade `exact` of CANON K9) |
| Dimension | SI exponents plus angle exponent plus count base `Sa` | by the unit literal | arithmetic composes; no cast |
| Kind | same dimension, different meaning: `torque` vs `energy` (`N*m` vs `J`), `absolute` vs `delta` vs `gauge` (`degC`/`ddegC`, `Pa`/`dPa`/`Pag`), `Hz` vs `rad/s` (angle exponent), ratio vs `dB` view, `Cv` vs `Kv` (flow coefficients from `regolith::units`), `rms` vs `peak` vs `pk_pk`, voltage kinds `Vll`/`Vln`/`Vrms`/`Vpk`/`Vdc`, complex frequency-indexed impedance `Band<Z>` | by unit symbol or kind word in the type: `torque<N*m>`, `V<f32, rms>`, `V<f32, Vln>`, `480Vll` | `.to(Kind)` where a one-to-one map exists (`.to(Kv)`, `.db()`, `.linear()`), `.tangential(r)`, `.delta_from(ref)`, `.gauge_from(p_ref)`; otherwise none |
| Domain | where a math object lives: `time`, `s` (Laplace), `z<ts>` (sample period), `freq` (Hz), `phasor<f0>`, `log` (dB per unit); galena's clock domain `T at d` | `signal<time, V>`, `tf<s>`, `tf<z, ts: 1ms>`, `spectrum<freq, V/sqrt(Hz)>`, `phasor<50Hz, V>`, `window<hann, 1024Sa>` | only by a named transform with its method: `x.fft(window: hann(1024Sa))`, `h.to(z, ts: 1ms, .tustin(prewarp: f))`, `h.laplace()`, `h.bode()`, `x.phasor(at: 50Hz)`, `x.db(ref: 1V)` |
| Frame | coordinate or reference frame of a vector, pose, load or geometry: `vec<3, N> in frame.base` | `in frame.name` on the type; `frame base;`, `frame tool from base by pose;` declarations | `v.to(frame.tool)` through a declared pose chain; two frames with no chain is an error |
| Band | `Band<Q>` with `.wc`/`.stat` (3.4) | implicit on every toleranced value | bound chosen at the claim or accessor |

Rules:

- A binary operator requires equal dimension, kind, domain and frame on both sides (multiplication and division compose dimensions and require equal domain and frame). The exceptions are the cross-member operations of [lithos 4.3](../04_regolith/4_3_units_dimensions_and_kinds.md): a delta added to an absolute of the same kind family (`80degC + 5ddegC`, `100kPa + 5kdPa`), and the difference of two absolute temperatures, which is a delta (`85degC - 60degC` is `25ddegC`, so `let dt = 85degC - 60degC;` binds a delta); a temperature rise computed through a compound unit (`p / g` with `g` in `[W/K]`) is a delta and adds to an absolute by this rule (3.2, Temperature).
- Domain-tagged objects compose only inside their domain: `tf<s> * tf<s>` is a `tf<s>`; `tf<s> * tf<z, ts>` is an error; `tf<z, ts: 1ms> * tf<z, ts: 2ms>` is an error; `spectrum * signal` is an error.
- Sample rate is part of the type: `signal<time, V> every 1ms` is `sampled<ts: 1ms, V>`; a `filter(H)` on it requires `H: tf<z, ts: 1ms>`; `every 1ms` and `at 1kHz` are both the same `ts`; `every` is written on a `run` or a sampled signal and `at` on a clock or timer, and the other word in either position is `R10201 syntax_unexpected`.
- Windows and transforms are typed values: `window<hann, 1024Sa>`, `fft<1024Sa>`; a window applied to a signal of another length is an error.
- Frames: every vector, pose, moment and load carries a frame; `std.mech.moment(arm, force)` requires both in one frame; `boundary` load cases write `in frame.x`.
- Logs: `dB` is a view, not a dimension: `20dB` alone is dimensionless; `x.db(ref: 1V)` makes `dBV`; adding `dB` to a linear ratio is an error.
- No `as`, no `from_native` in physical code; `T.from_bits(raw)` exists only for plain-bit register and wire types.

Refusals (each a registered code with a fix-it):

| Code | Program | Message |
|---|---|---|
| `R25301 kind_mismatch` | `let w = 2.5[N*m] + 1.2J;` | `kind mismatch: torque + energy; same dimension, different kind. Write 2.5[N*m].to(J) only if the arm rotates through 1rad` |
| `R25302 gauge_absolute_mixed` | `p_tank + p_atm` with `p_tank: kPag`, `p_atm: kPa` | `gauge + absolute: write p_tank.absolute_from(boundary.p_ref) + p_atm or p_atm.gauge_from(boundary.p_ref)` |
| `R25303 absolute_in_delta_position` | `let dt = 85degC - 60degC; hyst(trip_within: 25degC)` | `25degC is absolute in a delta position; write 25ddegC` |
| `R25304 angle_exponent_lost` | `omega * r` with `omega: rpm`, `r: m` | `angle exponent +1 lost: rpm * m is not a speed. Write omega.tangential(r)` |
| `R25305 tf_domain_mismatch` | `const g = 1 / (1 + s*tau); let y = filter(g)(x);` with `x: sampled<ts: 1ms, V>` | `tf<s> applied to a sampled signal; write g.to(z, ts: 1ms, .tustin(prewarp: none))` |
| `R25306 signal_domain_mismatch` | `let p = x.fft(window: hann(1024Sa)) * x;` | `spectrum<freq> * signal<time>: domains differ; write x.fft(..).magnitude() or x * x` |
| `R25307 sample_period_mismatch` | `h1.to(z, ts: 1ms) * h2.to(z, ts: 2ms)` | `tf<z, ts: 1ms> * tf<z, ts: 2ms>: sample periods differ; resample one with .to(z, ts: 1ms, .zoh) after .to(s)` |
| `R25308 frame_mismatch` | `let m = std.mech.moment(arm, f);` with `arm in frame.base`, `f in frame.tool` | `frames differ: base vs tool; write f.to(frame.base)` |
| `R25309 db_ratio_mixed` | `let gain = 20dB + 2.5;` | `dB view + dimensionless ratio; write 20dB + 2.5.db() or 20dB.linear() * 2.5` |
| `R25310 rms_peak_mismatch` | `let v: V<f32, rms> = 3.3V;` | `kind-free literal where an rms value is expected; write 3.3V.to(rms, .sine) or declare the literal rms: 3.3Vrms` |
| `R25311 voltage_kind_mismatch` | `let v: V<f32, Vln> = mains.v_ll;` with `mains.v_ll: 480Vll` | `voltage kind mismatch: line-to-line where a line-to-neutral value is expected; write mains.v_ll.to(Vln, .balanced(3))` |
| `R25312 impedance_band_mismatch` | `require z_match: port.z_src.wc.hi <= cable.z0.wc.lo;` with `z_src: Band<Z> @ 60Hz`, `z0: Band<Z> @ 1MHz..=100MHz` | `impedance band mismatch: frequency supports do not overlap; compare over a shared support or write .at(f)` |

Up: [3. One syntax](README.md) | Prev: [3.4 Quantities, units, intervals, tolerances, uncertainty](3_4_quantities.md) | Next: [3.6 Shared forms](3_6_shared_forms.md)
