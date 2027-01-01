Up: [4. regolith](README.md) | Prev: [4.2 Number model](4_2_number_model.md) | Next: [4.4 The affine engine and the two bounds](4_4_affine_engine_and_two_bounds.md)

# 4.3 Units, dimensions and the kind lattice

Status: current

`regolith::units` is the single unit table (CANON K22). Every front end, every importer and the carry reader tokenize unit literals with it; no product keeps a second table. The table is one data file, `crates/regolith/regolith-units/data/units.toml`, loaded once per kernel build; its header carries the provenance line `seeded_from: github.com/lognd/cadetta@<commit>` (the table was seeded from that unit kernel; lithos has no cadetta dependency). Products contribute kind and unit rows as fragments, `crates/regolith/regolith-units/data/fragments/<letter>.toml` (4.1); the merge refuses a duplicate symbol. A unit symbol not in the table is `R25313 unit_unknown`.

**Dimension** is a vector of rational exponents over the bases:

| Base group | Bases | Note |
|---|---|---|
| SI | m, kg, s, A, K, mol, cd | rational exponents, so `V/sqrt(Hz)` is a dimension |
| Angle | rad | a base like any other, never set to 1 (decision N14-L318); `Hz` has angle exponent 0, `rad/s` has +1, kind `torque` has -1; a mismatch is `R25314 angle_exponent_mismatch` |
| Count | `Sa`, `count`, `cycles`, `levels`, `bit` | `Sa` is the sample base; `fs` is the view `1/ts`; `levels` counts logic levels, a dimensionless measure of combinational depth |
| Extensible | registered per kernel version (`op`, `currency`) | a product may add a base through its table |

**Kind** (a quantity kind; not the type-theory kind, the type of a type) separates quantities of equal dimension that must never mix. The lattice (a partial order: some pairs rank, some do not) is extensible per kernel version: products register kinds such as `stress` or `Ticks<tim6>`, and the registry closes when the kernel is built. A kind's **name** (the string the K7 semantic hash and the carries write) is the kind column of `registry/units.tsv` up to its first parenthesis, its words joined by `_`: `temperature absolute` is `temperature_absolute`, `angular rate` is `angular_rate`; so `K` and `degC` in an absolute position are `temperature_absolute`, and a `K` literal in a difference position is `temperature_delta` (the kind comes from the position, lithos 3.4; decisions N14-L262, N14-L365, N14-L371). A unit literal whose unit expression is compound (it holds `*`, `/` or `^`: `W/(m*K)`, `V/s`) has the empty kind name, written `(kind "")` in the K7 hash; kind names come only from single `units.tsv` symbols and from registered kinds (decision N14-L318).

| Kind family | Members | Allowed cross-member operations |
|---|---|---|
| Work-like | `torque` (`N*m`), `energy` (`J`) | none; `.to(J)` only where one radian is meant. Kind `torque` has dimension `kg*m^2*s^-2*rad^-1` (energy per radian; `std.mech.moment` divides by `1rad`), so `torque * [rad/s]` is power and `torque * angle` is energy; in a position of kind `torque` the unit `N*m` reads as `N*m/rad` (decision N14-L318) |
| Temperature | absolute (`degC`, `K`), delta (written in `K`, the kind taken from the position, lithos 3.4; where no type fixes the kind a literal is absolute, 3.4 rule (5): `let t = 300K;`; the glued `ddegC` is retired, decision N14-L365; `ddegF` is retired with no replacement spelling, decisions N14-L365 and N14-H79: a Fahrenheit-size difference is written in `K`, or in `degR` (5/9 K exactly) once the unit table carries that row; there is no absolute Fahrenheit unit, decision N14-L262) | absolute - absolute = delta; absolute + delta = absolute |
| Pressure | absolute (`Pa`, `bar`, `psi`), delta (the same units in a difference position; `dPa`, `dbar`, `dpsi` retired, N14-L365), gauge (`Pag`, `barg`, `psig`) | absolute - absolute = delta; absolute + delta = absolute; gauge to absolute only through `boundary.p_ref` (decision N14-L319) |
| Frequency | `Hz` (exactly `1/s`: the `cycles` count base is not part of it), `rad/s` (angular) | `.to([rad/s])` multiplies by an exact `2*pi rad`; a rate written `[1/s]` (a back-calculation gain, 4.12) and `Hz` are one dimension, kind `frequency` (decision N14-L293) |
| Amplitude | `rms`, `peak`, `pk_pk` | `.to(rms, .sine)` and similar named waveform factors, the same `.to(kind, method)` form as voltage kinds |
| Voltage | `Vdc`, `Vrms`, `Vpk`, `Vln` (line to neutral), `Vll` (line to line) | `.to(kind, method)` only: `.to(Vln, .balanced(3))` divides by an exact `sqrt(3)` enclosure, `.to(Vpk, .sine)` multiplies by `sqrt(2)`; a mismatch is `R25311 voltage_kind_mismatch`; plain `V` is the kind-free form a facet row may carry |
| Impedance | `Band<Z>`: complex, affine in its sources, indexed by frequency over a declared support `f_lo..=f_hi` | `+`, `-`, `*`, `/` and series or parallel combination only where the frequency supports overlap; the result's support is the intersection; disjoint supports are `R25312 impedance_band_mismatch` |
| Ratio | linear, `dB` view, `dBV`, `dBm` | `.db(ref:)`, `.linear()`; at most one referenced term in a sum (`R25206 db_in_sum`) |
| Flow coefficient | `Cv`, `Kv` | `.to(Kv)` |
| Flow | volumetric, standard volumetric | the standard form is refused without declared reference conditions (`R25301 kind_mismatch`, note `reference_conditions`) |
| Standard volume | `Nm^3` (normal cubic metre, kind `standard_volume`, dimension `m^3`), so `Nm^3/h` is a standard volumetric flow | `Nm^3` is one whole unit symbol, looked up before the prefix split, so `Nm` alone is not a unit symbol (torque is written `[N*m]`) (grammar.ebnf.md `<UNIT>`); conversion to `m^3` or to mass needs declared reference conditions (`R25301 kind_mismatch`, note `reference_conditions`; in fluorite `F50201 flow_reference_missing`) |

Rules:

- **Absolutes do not scale, except on the ratio scale.** `2 * 80degC` and `80degC + 60degC` are errors (`R25303 absolute_in_delta_position`). Only differences of absolutes are deltas. An absolute temperature may stand in a multiplicative position (`*`, `/`, a power, the argument of an elementary function once dimensionless) only in `K`, whose offset is 0: `p * v / (n * r * t)` with `t` in `K`, `sigma * pow(t, 4)`; `degC` there is `R25303 absolute_in_delta_position` with fix-it `.to(K)`; the result has dimension `K` and no temperature kind. A sum of two absolutes is refused in every unit. Absolute pressure (offset 0) multiplies freely; a gauge pressure never multiplies (`R25302 gauge_absolute_mixed`) (decision N14-L319).
- **Equal dimension and kind compare.** Units whose dimension and kind match compare and add after exact scaling: `V/ohm` against `mA`, `V*A` against `W`. Unequal dimensions in a sum or comparison are `R25301 kind_mismatch`, printed with both exponent vectors (every kind fixes its dimension; decision Q286).
- **No bare kind-ambiguous types.** `Hz` alone as a type is `R20102 kind_ambiguous_type`; write `[Hz]<u32>` or `[rad/s]<f32>` with the kind explicit. An angle without a unit is `R20103 angle_untyped`; a rotation without a representation is `R20104 rotation_representation_missing`.
- **Angle never mixes with a dimensionless value (owner decision N14-L318).** `rad` is a base, so `1rad + 0.5`, a comparison of an angle with a ratio, and an angle passed where a dimensionless value is expected (an emissivity, a gain) are `R25301 kind_mismatch`. `sin`, `cos` and `tan` take an angle; `exp` and `ln` take a dimensionless value; `atan2` returns an angle. `.value_in(rad)` is the explicit exit.
- **Inverse functions and powers (decision N14-L386, the power spelling amended by N14-L400: a power is the call `pow(x, e)`, and `^` is bitwise xor, 3.2; values in 4.7).**

  | Function | Argument | Result |
  |---|---|---|
  | `tan(a)` | angle (dimension `rad^1`) | dimensionless |
  | `atan(x)`, `asin(x)`, `acos(x)` | dimensionless (`asin`, `acos`: in `-1..=1`) | angle |
  | `atan2(y, x)` | two values of one dimension and one kind (`atan2(3V, 4V)`, `atan2(i_q, i_d)`), not both 0 | angle |
  | `pow(x, p/q)`, `p/q` an exact rational constant known at type check (a literal or const) | any dimension; the kind is dropped, as for a compound; the absolute-temperature and gauge rules above apply | dimension `dim(x) * p/q` (exponents are rational, so it is static) |
  | `pow(x, g)`, `g` a band, an interval, a run-time value, or carrying a pi power | dimensionless only | dimensionless |
  | `root(x, n)`, `n` an odd positive integer literal | any dimension | dimension `dim(x) / n` |

  An exact angle result is `r * pi rad`, so `.to(deg)` and `.to(rev)` stay exact. `atan(3V)`, `tan(0.5)` and a mismatched `atan2` pair are `R25301 kind_mismatch` (fix-its `atan2(y, x)`, `0.5rad`); a dimensioned base under a non-constant exponent is `R25301 kind_mismatch` with the fix-it `pow(x / 1V, g)` or `pow(x.value_in(V), g)`, so the product of `S_max` to the power `1 - g` and `S_a` to the power `g` is written `S_max * pow(S_a / S_max, g)`. A non-integer exponent needs `x >= 0` proved (`x > 0` for a negative exponent), else `R25414 operand_outside_domain`; `sqrt(x)` is `pow(x, 1/2)`.
- **Angle exponents are checked.** An angular rate passed where a cyclic frequency is expected (or the reverse) is `R25314 angle_exponent_mismatch`; an operation that drops the exponent (`rpm * m` against `m/s`) is `R25304 angle_exponent_lost`, whose fix-it is `.tangential(r)`, the regolith call that consumes one radian explicitly (CANON K22).
- **One Fourier convention.** The continuous-time transform is defined in `Hz` (`exp(-j*2*pi*f*t)`). No product defines another (4.9 `lti`, Transforms).
- **Prefixes and the symbol list.** The symbols the front ends resolve are listed in `registry/units.tsv` (symbol, kind, prefix family); units.toml contains at least them. SI prefixes `y z a f p n u m k M G T P` apply to a symbol of family `si`, binary prefixes `Ki Mi Gi Ti` to `bit` and `B`; there is no `c`, `d`, `da` or `h` prefix (`cm` is a whole symbol; `d` is the day and the delta marker). A whole symbol shadows its prefix split (`min`, `cd`, `dB`, `mil`), so no symbol has two readings.
- **Prefixes are case-sensitive; time units are fixed.** `mohm` is milliohm and `Mohm` megaohm, `mV` millivolt and `MV` megavolt; the case decides and a wrong case is a unit error (`R25313 unit_unknown`, or `R25301 kind_mismatch` at the use), never a coercion. The time units are `ns us ms s min h d` with `d` exactly 86400 s; `m` is never a minute.
- **No unit token marks a difference (decision N14-L365).** The glued forms `dbar` and `kdPa` are retired: `kdPa` read as kilo-deci-pascal and `dbar` is also the decibar. A pressure difference is `kPa` or `bar` in a difference position; the old `kdPa` was kilo-delta-pascal, never a deci-prefixed unit.
- **Log units are views.** `dB` is dimensionless; `x.db(ref: 1V)` is a `dBV` view over a `V` quantity. A `dB` view added to a linear ratio is `R25309 db_ratio_mixed`.
- **Voltage kinds are facility facts.** A three-phase source states `v_ll` or `v_ln` and a waveform states `rms` or `pk`; a 480Vll bus read where `Vln` is expected is the facility analogue of a unit error and is refused, never coerced. The family is shared: cuprite registers the port fields that carry it, and hematite and fluorite read it for motor and heater loads.
- **Complex bands are shared.** `Band<Z>` serves cuprite (PDN, filters, cable impedance), hematite (mechanical impedance, `Band<N*s/m>` over frequency) and fluorite (acoustic and hydraulic impedance); no product defines its own complex band.
- **Leaving and entering the unit system.** `x.value_in(u)` is the number of `u` in `x`, in `x`'s representation; `x.value_in(u, <rounding>)` where the scale is not exact or the result is not representable in the integer or fixed-point value it lands in (`x`'s representation, or a galena `params` integer, galena 6.4) (the rounding words of the reading language: quartzite 8.1, galena 6.2); `u.of(r)` is `r` units of `u`. These are the explicit exits and entries; formatting and literal compares stay in units.

```fluorite
boundary { p_ref: 101.3kPa source "site survey", }
const p_tank = 250kPag;                         // gauge kind
const p_abs = p_tank.absolute_from(boundary.p_ref);
const dt = 85degC - 60degC;                     // 25K (delta)
require margin: t_max + 5K <= 90degC;           // delta + absolute is the one mixed form; 5K is a difference by the other operand
```

Expected diagnostics: none. Writing `p_tank + 101.3kPa` would be `R25302 gauge_absolute_mixed`; writing `85degC + 60degC` would be `R25303 absolute_in_delta_position`.
