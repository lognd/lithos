Up: [galena index](README.md) | Prev: [6.1 Thesis](6_1_thesis.md) | Next: [6.3 Module, inst, state, protocols](6_3_module_inst_state_protocols.md)

# 6.2 The type spine as galena sees it

Status: current

Galena uses the shared spine of chapter 3, section 3.5. Representation and domain carry most of the weight; dimension appears in clock frequencies, delays and debounce times (`100MHz`, `20ms`, `16cycles`, all owned by `regolith::units`) and, optionally, on fixed-point values, written as every quantity is (`A<fixed<i15, frac: 12>>`).

## Types

| Type | Meaning | Operators |
|---|---|---|
| `bool` | one logical wire; `true` means asserted | `and or not` only; `==` and `!=` between a `bool` and a literal `true` or `false` are `G22107 bool_compared` (fix-it: write `a` or `not a`); `a != b` on two `bool` signals is exclusive-or and `a == b` its complement; a test expectation that compares a `bool` observable by value (chapter 11, 11.2) is outside this rule |
| `bits<w>` | signless bit pattern | `& \| ^ ~ << >>` (constant shift), `==`, `!=`, slices (bit slices: a range of a value, not an FPGA logic slice), `++` |
| `u<w>`, `i<w>` | unsigned and two's-complement integers (`u8` is `u<8>`) | arithmetic families, comparisons |
| `int<a..=b>` | integer range, `a <= b`, both ends const; width is `clog2(b - a + 1)` (a one-value range is zero-width); stored as the unsigned offset `value - a`, so a negative `a` needs no sign bit | as `u`/`i`, with interval facts (known lower and upper bounds on the integer); `+` and `-` of two ranges give the range of the result (`int<a..=b> + int<c..=d>` is `int<a+c..=b+d>`, `-` is `int<a-d..=b-c>`), and a range with a `u` or `i` operand is converted with `.to(u<w> \| i<w>, .exact)` first; `wrapping int<a..=b>` ([6.3](6_3_module_inst_state_protocols.md), the `state` row) and `+%` wrap inside `[a, b]`, that is modulo `b - a + 1` shifted by `a` (`int<0..=9>` counts 0 to 9 and back to 0) |
| `fixed<i<w>, frac: n>`, `fixed<u<w>, frac: n>` | fixed point: the first argument is the stored integer, signed or unsigned, `w` bits wide; `n` of its bits stand after the binary point; representation `bits<w>`; the value is the integer divided by `2^n`. `i15` is `i<15>`: `fixed<i15, frac: 12>` is 15 bits, range `-4..=4-2^-12`; `fixed<u16, frac: 16>` is 16 bits, range `0..=1-2^-16`. A computed width stands in the integer: `fixed<i<a + b>, frac: n>`. When a format is copied from a vendor note, a C header or a register description written in `Qm.n`, copy the storage width and `n`, never `m`: TI leaves the sign bit out of `m` (Q3.12 has 16 bits), Arm counts it in (1.15 has 16 bits). Every report, hover and `.view` cell that names a fixed-point type prints its width and range in that form (`fixed<i15, frac: 12> (15 bits, -4..=4-2^-12)`, [6.9](6_9_build_report_and_ledger.md); decisions GA-52 and N14-M240). `q<m, n>`, `sq<m, n>` and `uq<m, n>` are retired (lithos 3.A). Fabric has no container: a signal is exactly `w` wires. At a quartzite boundary (a register or shared-object port) the width is the register field width and the extension is sign for signed fixed, zero for unsigned fixed (quartzite 8, Fixed-point storage). With a `regolith::units` dimension it is the representation of a quantity: `A<fixed<i15, frac: 12>>` | `+`, `-`, `*` with the result types of No width inference below; narrowing only by `.to(fixed<i<w>, frac: n>, overflow, round)`; `.si()` on a per-unit value (below) |
| `turn<n>`, `dturn<n>` | binary angle of `n` bits (`turn`) and signed angle difference (`dturn`) | `+` and `-` on `turn<n>` wrap by definition (no `.wrap` is written); `a - b` on two `turn<n>` gives `dturn<n>`; `turn<n> + dturn<n>` and `turn<n> - dturn<n>` give `turn<n>`; a `dturn<n>` is a legal regmap field type (an offset register, 6.11.2); `turn * int` is defined (an electrical angle from pole pairs); conversion to fixed point is explicit, `.rad(fixed<.., frac: n>, round)`; a plain integer added to or subtracted from a `turn` is `G22302 turn_mixed_with_int` |
| `vec<T, n>`, `mat<T, r, c>` | static vectors and matrices whose elements are a signed fixed (v0.5) | `+`, `.scale`; a matrix-vector product is the std module `matvec` (below), not an operator |
| `gray<w>`, `onehot<n>`, `ecc<T>` | encodings (`onehot` and `ecc` are v0.5, [6.15](6_15_v0_cut_and_tiers.md)) | own methods only: `ecc<T>` takes `ecc.encode(x)` and `.decode()`; `gray<w>` takes `.next()`, `.prev()`, `gray.encode(x)` from a `u<w>` and `.decode()` to a `u<w>` (decision Q213); arithmetic on an encoded value is refused as for every encoding |
| `?T` | valid-qualified data (a T that may be absent) | `match`, `orelse`, `.valid` |
| `T!E` | data with ECC, parity or framing outcome (a T or an error) | `match`, `catch` |
| proto ports (`Stream<T>`, `Apb3`, user protos) | a chapter 3 `proto` instance with its galena cycle layer ([6.5](6_5_protocols_waves_properties.md)) | arrows, face fields, transaction methods (`.valid`, `.push`, `.pop`) |
| `event<d>` | a one-cycle strobe in domain `d` with a declared source (`carrier.valley`, `step.done`) | produced only by a module that declares it as an `out event<d>` port ([6.3](6_3_module_inst_state_protocols.md)); read as a `bool` in `d`; named by `commit at` and `reset_on` ([6.7](6_7_clocks_resets_crossings.md), [6.8](6_8_register_map.md)) |
| `clock<d>`, `reset<d>` | clock and reset of domain `d` | none: not values |
| `layout`, `enum`, `flags`, records | user types | field access, `match` |
| `[n]T` | fixed array of `n` elements of `T`, `n` a const | `x[i]` where the index type is `int<0..=n-1>` or `u<w>` with `2^w == n`; any other index type is `G22106 index_range_mismatch` (the select has no out-of-range result to define) |
| `list<T, n>` | bounded abstract sequence | model only ([6.4](6_4_model_and_impl.md)); in an `impl` it is `G20401 model_type_in_impl` |
| `void` | the unit type: zero width, one value, no literal (quartzite 3.0) | payload-free handshakes (`Stream<void>`; `y.push()` returns `?void`); lowers to nothing. `()` is never a type or a value (`R10208 unit_type_parens`): it is only an empty argument list |

A type or value name that does not resolve in the module, its imports or the std prelude is `R20201 name_unresolved` (the kernel code; galena has no code of its own for it); names are resolved before any kind or width is checked.

Width parameters have a kind with no default (omitting it is `G20102 missing_width_kind`): `pos` (at least 1) or `nat` (at least 0). `u<0>` and `bits<0>` exist, have one value and lower to nothing; `i<0>` is unrepresentable. `clog2(n: pos) -> nat`, with `clog2(1) == 0`, so an index into one lane is `u<0>` and needs no ternary.

**Parameter kinds.** An elaboration parameter is declared `name: kind [where P]` inside `#( )` of a `module` or `crossing module` header. `kind` is one of: `pos` or `nat` (an integer used in a width or a count; a finite `where` domain is required, `G20301 param_domain_unbounded`); `domain` (a clock domain; Generic domains, below); `type` (a type, written `T: type`); `bool`; or a value type: an `int<a..=b>`, an `enum`, a `layout`, a `regolith::units` dimension (`dead: s`, `f_sck: Hz`; the argument is a quantity or a band of it), a carry or facet kind (`facet: Adc`, `map: Memmap`), an `event<d>`, or an instance of a std module (`carrier: std.carrier`). A value-kind parameter is a compile-time constant in the body and makes no hardware; it takes `where` only when the body needs the bound. A `where` predicate may name its own parameter and any parameter written before it; the body is checked over the product of the domains. A parameter check the engine cannot finish within the build's solver budget (`policy { solver_steps: n }`, std 10_000_000, counted in solver steps and never in wall time, so two hosts give one verdict; CANON K80 clause 17) is the outcome `unproved: timeout` on `G22105 width_for_param`, not waivable, naming the parameter whose domain to narrow; the check never samples.

No floating-point type exists in fabric (CANON K27): numeric values are integers or fixed point, and no numeric value (`u`, `i`, `int`, `fixed`, `turn`, `dturn`) is wider than 64 bits; `bits<w>`, layouts, records and arrays have no width cap. A range the interval engine cannot fit is `G60401 range_unprovable`, which names the sufficient width when one exists and otherwise prints `unprovable at any width <= 64`; the widening routes are per-family per-unit scaling (below) and `num: auto(max_bits: n)` on a plant-solver lowering (v1, [6.4](6_4_model_and_impl.md)). Fixed point makes non-finite values impossible by type, so galena has no NaN obligation.

Per-unit values. A family of signals that share a base (phase currents, bus voltage) declares one `pu` record `{ base: Quantity, ty: fixed<i<w>, frac: n> }`; a value of the family is stored as `ty` and converted to SI only by the written call `.si()`, never implicitly.

Trigonometry and matrices are std modules, not functions or operators. Sine and cosine are the std module `std.sincos` (v0, a table lookup, [6.11](6_11_complete_program.md), 6.11.1.11), whose `model` states its error bound as the published constant `err`; a CORDIC impl of the same model is v0.5. `matvec` is a std module with `schedule: parallel | serial(macs: k)` and a declared `latency` and `ii` (pipes, v0.5, [6.6](6_6_pipes.md)); its schedule is checked against the step of the block that consumes it (Plant-solver lowering, [6.4](6_4_model_and_impl.md)).

## Parameter domains

Every elaboration parameter used in a width or a count carries a finite domain, `where n in 1..=64`, and the module body is checked for every value in it: totally, by enumeration or by the interval engine, at definition time rather than at the instance that happens to hit the corner. A width-bearing parameter without a finite domain is `G20301 param_domain_unbounded`. A width expression that is not representable for some value in the domain is `G22105 width_for_param`, reported with that value. The zero-width corpus is a domain fact: `w: nat where w in 0..=64` includes 0, so the empty case is checked because the domain says it exists, and reductions over it name the empty result. `policy { elab_steps: n }` (std 1_000_000) bounds, per module, the number of bodies elaborated: the product of the sizes of its width-bearing parameter domains. A module whose product exceeds it is not enumerated; the interval engine checks its body once over the whole domain, and a body check that pass does not prove is `G20302 param_domain_unchecked`, naming the check's site and the widest parameter (the first written on a tie). The engine consumes no elaborations; one that runs out of the solver budget is still `unproved: timeout` (Parameter kinds).

The block below is reference, not a first example (start at the blink of 6.0, then 6.3): `#(..)` lists a module's elaboration parameters, each with its domain after `where`; `pos` and `nat` are the width kinds above; `bits<w>` is a signless pattern of `w` bits; `on sys` names the clock domain of every port (Domains are types, below, the Domain binding row); `[n]u8` is an array of `n` bytes; and the `G22105 width_for_param` in a comment is the code the paragraph above defines.

```galena
module lane_select#(n: pos where n in 1..=64)(sel: int<0..=n - 1>, lanes: [n]u8, q: out u8) on sys {
    q = lanes[sel];                       // n == 1: sel is a one-value range, zero-width, no ternary; sel cannot exceed n - 1
}
module any_set#(w: nat where w in 0..=64)(x: bits<w>, q: out bool) on sys {
    q = x.any(empty: false);              // required because the domain contains 0
}
module low_half#(w: pos where w in 1..=32)(x: i<w>, q: out i<w - 1>) on sys {
    // G22105 width_for_param: i<w - 1> is i<0> at w == 1, which is unrepresentable (stage 2 stops the build before the unassigned q is reported)
}
```

## Domains are types

Every expression node has type `T at d`. The domain `d` is the join of the domains of all operands, all index and select expressions, and the path condition of the enclosing block. Domains form a flat lattice:

```
join(const, d) = d
join(d, d)     = d
join(d1, d2)   = G30101 domain_crossing at this node, d1 != d2
```

No node kind is exempt: casts, slices, concatenation, calls, literals, record fields, array elements, proto face fields and the left-hand index of an assignment all join. The three dependence kinds are named in the rule (data, address, control), which closes the family of holes that domain analyses over expression shapes keep reopening one form at a time.

| Rule | Statement |
|---|---|
| Domain key | `(clock, reset_group)`; same clock with unrelated resets is `G30102 reset_domain_crossing` unless both resets sit in one `reset_group` |
| Domain binding | a fabric `clocks:` name declares a domain; its reset is the one `reset:` entry with `sync: <that clock>` (none, or two, is `G30112 reset_entry_count`); `on sys` names the domain, so a state takes both its clock and its reset from it |
| Reset group | `reset_group g { a, b }` declares resets of different clocks that share one root source: they assert together, each releases synchronously to its own clock, and no release order is promised between clocks; a request that a crossing primitive's source side issues while its destination side is still in reset is held by the primitive until the destination leaves reset ([6.7](6_7_clocks_resets_crossings.md); decision Q745); members with different root sources are `G30107 reset_group_root_mismatch` |
| Ports | every port states its domain, by `on d` for the module or `at d` per port; domains are inferred inside a body, never at a boundary |
| State | written only under its own clock; read elsewhere it is an operand of the wrong domain |
| Functions | `fn` is combinational and generic over exactly one domain; only crossing primitives have two-domain signatures |
| Protos | a proto port has one domain; it crosses only as a unit ([6.5](6_5_protocols_waves_properties.md)) |
| Async sources | each pin or foreign output is its own `async(src)`, written in a port as `fault: bool at async(fault)`; a buffer or `not` keeps it; combining two is `G30106 async_sources_combined`; a signal of any domain may be bound to an `async(..)` port and is treated as async there (the rig emulators of 6.11.2); synchronize each pin first, then combine the synchronized values (`let enc = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst) != ff_sync#(stages: 2, dst: sys)(b, init: false, reset: dst);`), which is the quadrature-encoder idiom; serial lines (`rx`, `sck`, `miso`) stay separate async ports because each is its own source, and a group of them is never typed as one async bundle in v0 |
| Clocks and resets | `clock<d>` and `reset<d>` take no operator; gating a clock is a primitive of the target kit ([6.7](6_7_clocks_resets_crossings.md)), and a kit without one makes the design `G90101 target_cannot_honor` |
| Frequency | every domain `d` exposes the compile-time parameters `d.freq: Band<Hz>` and `d.period: Band<s>` (a band, not a scalar: `100MHz +/- 50ppm`), derived from the fabric entry and the band its clock source's owner carries ([6.7](6_7_clocks_resets_crossings.md)); reading them in a value expression produces a parameter, never a signal, and makes no hardware |
| Generic domains | a domain-generic module declares `#(d: domain)` and writes `on d` in its header (`module m#(d: domain)(a: bool, y: out bool) on d { }`); that one parameter is never written in `#( )` at an inst: it is bound by the inst's `on x` clause or, with none, by the enclosing module's domain (`G30109 inst_domain_missing` at file level with more than one fabric domain). Every other `domain` parameter (`src`, `dst` of a crossing) is passed by name in `#( )` |

```galena
const table: [4]u8 = [1, 2, 4, 8];
module ctl(go: bool at a, sel: u2 at b, q: out u8) on b {
    state r: u8 = 0;
    if go { r = 1; }        // G30101 domain_crossing: path condition `go` is at a, block is on b
    q = table[sel];         // ok: table is const, sel is at b and indexes the full [4]u8
}
```

The error names the node and offers two fix-its: move the logic into domain `a`, or cross `go` with `ff_sync` or `pulse_sync` ([6.7](6_7_clocks_resets_crossings.md)).

## No width inference

Operators widen so they never lose information; narrowing is a named call with its method.

| Spelling | Result |
|---|---|
| `a + b`, `a - b` on `u<wa>`, `u<wb>` | `u<max+1>`; `u - u` is `i<max+1>`; `i<wa> + i<wb>` and `i - i` are `i<max+1>` |
| `a * b` | `u<wa+wb>` for `u * u`, `i<wa+wb>` for `i * i`; operands of mixed signedness are `G22102 sign_mismatch` (write `u.to_signed()` first); the same holds for `+` and `-` |
| `a +% b`, `a -% b` | identical operand types, same result type, modular (mod `2^w`; for `int<a..=b>` mod `b - a + 1`) |
| `a +\| b`, `a -\| b` | identical types, saturating |
| `a + b`, `a - b` on two binary fixed of widths `wa`, `wb` with `na`, `nb` fraction bits | with `n = max(na, nb)` and `w = max(wa - na, wb - nb) + 1 + n`: of two signed `fixed<i<w>, frac: n>`; the sum of two unsigned `fixed<u<w>, frac: n>`; the difference of two unsigned `fixed<i<w>, frac: n>` (it can be negative); a signed operand with an unsigned one is `G22102 sign_mismatch`, as for integers (quartzite refuses unequal `n` with `Q25505 fixed_scales_mixed` and aligns only with `.to`; a quartzite difference of two unsigned fixed is likewise a signed interval) |
| `a * b` on two signed or two unsigned fixed | `fixed<i<wa + wb>, frac: na + nb>`, or the same with `u` |
| `x.to(fixed<i<w>, frac: n>, overflow, round)` | the written type; `overflow` is `.wrap \| .sat \| .check \| .exact` and `round` is `.trunc \| .floor \| .round_half_even` (`.floor` toward minus infinity, free on two's complement, decision N14-M227; `.trunc` toward zero, as quartzite 8.1, which spells ties-to-even `.round_even`; `.round_half_even` is quartzite `.round_even`, and lithos 4.12 says "nearest, ties to even"); both are required and neither has a default, and a missing rounding mode is `G22301 fixed_point_rounding_missing`; `.exact` is accepted only when the regolith interval fact of the operand fits the target range; `.check` gives `?T` of the written type `T`, empty on overflow; the `.sat` lowering is defined for every width and printed in the build report |
| `b << k`, `b >> k` on `bits<w>`, `k` const | `bits<w + k>` and `bits<w>` (zero fill); numerics shift by named methods below, never by `<<` or `>>` |
| `x.shl(k)`, `x.shr(k)` on `u`/`i`, `k` const | `shl`: `u<w+k>` on `u<w>`, `i<w+k>` on `i<w>`; `shr` is floor division by `2^k`, result `u<max(w-k, 0)>` on `u<w>` (shifting every bit out gives `u<0>`, the constant 0), `i<max(w-k, 1)>` on `i<w>` |
| `x.widen(w2)` | zero- or sign-extension fixed by the declared type |
| `u.to_signed()` | `i<w+1>`, value-preserving |
| `x.to(T, .wrap \| .sat \| .check \| .exact)` | `T` (an integer type); `.check` gives `?T`; `.exact` costs no hardware and is refused unless the regolith integer interval facts prove the fit (core in v0) |
| `x[hi:lo]`, `x.chunk(n)[i]` | `bits<..>`; `x` is a `bits<w>` (a `u` or `i` value is sliced after `.as_bits()`); `hi` and `lo` are const, a variable single-bit index `x[i]` gives `bits<1>` (index type `int<0..=width-1>` or `u<w>` with `2^w == width`, else `G22106 index_range_mismatch`, the array rule), and `bits<1>` converts to `bool` with `.bool()` and a `bool` to `bits<1>` with `b.as_bits()` |
| `a ++ b` | `bits<wa+wb>` |
| comparisons | value semantics across widths; a `u` against an `i` is `G22102 sign_mismatch` (write `.to_signed()`); `bits` compares only `==`/`!=` at equal width |
| comparisons on binary fixed | value semantics across formats (`fixed<i15, frac: 12> < fixed<i32, frac: 24>` compares the values; porting note: quartzite compares only at equal `n`, unequal `n` is `Q25505 fixed_scales_mixed`); a signed fixed against an unsigned fixed is `G22102 sign_mismatch` |
| `-a` on `i<w>`, `fixed<i<w>, frac: n>` | `i<w+1>`, `fixed<i<w+1>, frac: n>` (the most negative value has a negation); `-a` on `u` or an unsigned fixed is `G22102 sign_mismatch` (write `.to_signed()` first) |
| `a.abs()` on `i<w>`, `fixed<i<w>, frac: n>` | `u<w>`, `fixed<u<w>, frac: n>` (sound: the largest result `2^(w-n-1)` fits) |
| `a.min(b)`, `a.max(b)` | identical operand types, same type |
| a binary fixed times an integer | the integer is read as `fixed<i<w>, frac: 0>` or `fixed<u<w>, frac: 0>`, then the product rule above (porting note: quartzite allows `*` only by a compile-time constant integer, exact at the same scale; a run-time integer is `Q25523 fixed_form_not_built`) |
| `/`, `%` | constants only (compile-time); division of a signal is a std module, never an operator |

The `.sat` lowering is stated for every width because a saturating narrowing of operands wider than 31 bits crashed the GHDL 5.0.1 Yosys plugin in a public FOC controller ([A] CGainsWorks/fpga-pmsm-foc-controller@c953bc8, low-weight: one small repository's history, not a rate).

```galena
// a, b: u8; s: i8; uv: u8; x: int<0..=200>
let s2: u8 = (a + b).shr(1);                  // u<9>.shr(1) is u<8>: no narrowing call
let h: u8 = x.to(u8, .exact);                 // proved: 0..=200 fits u8
let lt = s.widen(9) < uv.to_signed();         // i<9> < i<9>
let sum: u8 = a + b;                          // G22101 width_overflow: u<9> into u8; fix-it .to(u8, .wrap | .sat | .check)

// c: fixed<i15, frac: 12>; th: turn<16>; th_ref: turn<16>
let acc = c * c;                              // fixed<i30, frac: 24>
let y: fixed<i10, frac: 8> = acc.to(fixed<i10, frac: 8>, .sat, .round_half_even);
let y2: fixed<i10, frac: 8> = acc.to(fixed<i10, frac: 8>, .sat);        // G22301 fixed_point_rounding_missing: the rounding mode is required
let err = th - th_ref;                        // dturn<16>, wraps by definition
let el = th * 4;                              // turn<16>: four pole pairs
let bad = th - 3;                             // G22302 turn_mixed_with_int: 3 would mean 3 LSB of a turn
```

Decimal literals are exact constants checked for fit at the typed boundary. A decimal literal with a fraction that enters a binary fixed type is rounded toward zero to the type's LSB, and the build report prints the stored value (`0.88` as `fixed<u16, frac: 16>` is stored as 57671 / 65536 = 0.879990); a literal outside the type's range is `G22101 width_overflow`. Hex and binary literals carry width (`0x0F` is 8 bits) and inhabit only that width; they are never padded. A seven-segment pattern copied as `0x3F` from a datasheet table is therefore 8 bits, so a `bits<7>` table entry is written as a seven-digit binary literal. Bitwise and shift operators take `bits<w>` only, so masking or shifting a `u<w>` writes `.as_bits()` or a named method. The method set galena uses:

| Method | Receiver | Result |
|---|---|---|
| `.as_bits()` | `bool`, `u<w>`, `i<w>`, `gray<w>`, `fixed<i<w>, frac: n>`, `fixed<u<w>, frac: n>` | `bits<w>` (`bits<1>` for `bool`); on `gray<w>` the raw code, not the count |
| `.any(empty: v)`, `.all(empty: v)` | `bits<w>` | `bool`; `empty:` is the result when `w == 0` and is required when the domain contains 0 |
| `.shl_wrap(s)`, `.shr_logic(s)` | `bits<w>`, `s` a constant or a variable `u` | `bits<w>`; bits shifted out are lost, zero fill |
| `.shl(k)`, `.shr(k)` | `u<w>`, `i<w>` | as the table above |
| `.to_signed()` | `u<w>` | `i<w+1>` |
| `.decode()` | `gray<w>` | `u<w>`, the count the code represents |
| `.rad(fixed<.., frac: n>, round)` | `turn<n>`, `dturn<n>` | the angle in radians as the named fixed-point type, rounding mode required |
| `.si()` | a per-unit value | the value in SI units of the family's base |
| `.asserted()` | a foreign pin level | `bool` read at the owner's declared polarity |
| `.rose()`, `.fell()` | `bool` | `bool`, true for one cycle on the edge (the only spelling, in logic and in properties; there is no free function `rose(a)`). The hidden previous-value register resets to the level at which the edge cannot be seen (`true` for `.rose()`, `false` for `.fell()`), so neither fires in the first cycle after reset |

## Polarity, encoding, validity

- Inside logic every signal is `bool` and `true` means asserted. Polarity is declared once, by its owner: the board (via `board_netlist`), the part fact layer (quartzite s17, the register access words; quartzite s16, profiles), or the module author on an exported port. Binding a board pin directly to a module port applies the owner's declared polarity implicitly (`tx: board.tx`, `out_a: board.pwm_a`, `ff_sync#(...)(board.fault, ...)`); `.asserted()` is needed only when an input pin is read inside an expression (`board.fault.asserted() and armed`), and takes no polarity argument because the owner is the only place it is declared. Assigning or binding to a foreign output pin always applies the owner's polarity, so there is no write-side method. The emitted SV name (`cs` versus `cs_n`) is derived and listed in the build report.
- Encoded types have no literal constructor. `state syn: ecc<u32> = 0;` is `G22103 literal_into_encoding`; the value is `ecc.encode(0)`, a declared constant or `.reset_value()`. `gray<w>` admits only `.next()`, `.prev()`, its reset value and `gray.encode(x)`, so a register that only steps changes one bit per cycle by construction. A binary count enters `gray<w>` with `gray.encode(x)` and leaves it as a `u<w>` with `.decode()` (which a `gray_sync` reader needs, [6.7](6_7_clocks_resets_crossings.md)); `.as_bits()` gives the raw code as `bits<w>`, not the count.
- `match` is exhaustive and its arms disjoint (`G40102 match_not_exhaustive`, `G40101 match_overlap`), checked by the solver (a solver that exceeds `policy { solver_steps: n }` is `unproved: timeout`, which only a counted waiver accepts); `dont_care` is a value whose choice the compiler may pick (not an SV `x`: the choice is checked); simulation runs each test at `policy { x_seeds }` independent seeded choices (default 2, 6.9) and compares the observables of those runs, and formal treats a `dont_care` as a free nondeterministic value, so a property that holds is true for every choice.
- A `?T` from `.to(T, .check)`, a FIFO pop or a framing decoder cannot be read as `T` without `match` or `orelse` (or, for a pop, under a path condition that implies `valid`, [6.3](6_3_module_inst_state_protocols.md)).

## Pins and constraints

Galena has no syntax for a pin number, a bank or an IO standard on a port. It declares demands in its `Interface` carry (`Interface@1`, CANON K8), cuprite assigns pins and runs bank rules, and galena reads `pin_map` to emit constraints ([6.10](6_10_imports_and_exports.md)). Placement hints are relational, never physical: `buffer: .regional(near: board.osc)` ([6.7](6_7_clocks_resets_crossings.md)) names a signal and cuprite resolves the bank. An `Interface` field `x` is visible to the design as `<alias>.x`, `<alias>` being the name the design gives its `board_netlist` import (`board` in this chapter); a field's role (`clock`, `reset`, `data` or `heartbeat`, [6.10](6_10_imports_and_exports.md)) decides how galena may use it. The form that binds an `interface` field to a ball of the FPGA part belongs to cuprite (cuprite 7.6, 7.17). An `io_standard` demand that is illegal at its bank's VCCIO (LVCMOS33 on a 1.8 V bank) is refused in v0, twice over: by cuprite ERC row E11 as `C51102 io_standard_illegal` (the IO-standard half of E11 is v0 by decision N14-C104), and by the target kit before the flow runs as `G90105 constraint_unsupported` with note `bank_vccio` ([6.15](6_15_v0_cut_and_tiers.md), Bank IO standard; decision GA-38). The kit check does not depend on the cuprite row having run, and a bank whose VCCIO or legal-standard table it cannot read is refused, never passed. A bank whose VCCIO rail is fed through a mating port (a module whose carrier sets the bank voltage) is checked over the whole supply range that port declares ([6.15](6_15_v0_cut_and_tiers.md), Bank supplied by a carrier; decision GA-53). The other half of E11 (`C51101 bank_rule`: pins of one bank on differing VCCIO rails, and the gate-pin placement group) stays v0.5 (cuprite 7.21); a bank with VCCIO pins on more than one rail has no single VCCIO and is refused by the same kit check. How the open ECP5 flow treats the pin file it is given is the [6.15](6_15_v0_cut_and_tiers.md) paragraph Tool behaviour of the open ECP5 flow.

---
Up: [galena index](README.md) | Prev: [6.1 Thesis](6_1_thesis.md) | Next: [6.3 Module, inst, state, protocols](6_3_module_inst_state_protocols.md)
