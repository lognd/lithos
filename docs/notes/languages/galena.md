# galena, in plain words
Status: current

For Logan. Read from the normative spec, docs/spec/galena/ (sections 6.1 to 6.16) plus the lithos
chapters it cites. Section numbers below are spec sections. Nothing here is normative; where this
note and the spec differ, the spec wins.

## 1. What it is for

galena is the lithos language for FPGA logic. An FPGA (field-programmable gate array) is a chip
whose logic is configured by a file, the bitstream, loaded at power-up. galena is an HDL (hardware
description language): you describe registers and the logic between them, and a toolchain turns
that into a bitstream (6.1).

Its bet: the bugs that SystemVerilog teams catch late, with lint, CDC tools, simulation and
bring-up, become type errors (6.1, 6.12). It does that by putting into every value's type:

- the clock domain (which clock the value belongs to; mixing two is a compile error, 6.2);
- the exact width and signedness (no width inference; truncation is always a written call);
- polarity, encoding and validity (no `_n` names; a maybe-absent value must be unpacked).

It also refuses to own facts that belong elsewhere. Pins, IO banks and the oscillator frequency come
from the board (cuprite); plant numbers come from regolith. galena reads them as hash-pinned
"carries" (a carry is a typed, versioned fact one product publishes and another reads; lithos 2).
In return galena publishes what it owns: the register map, the top-level IO list, bus protocols,
constraints and a device model the firmware (quartzite) is checked against (6.10).

## 2. A small complete example

A blinking LED that freezes while a button is held, on the ECP5 evaluation board package the v0
kit ships (6.15, Boards). Single clock, no PLL. Every form is cited; GUESS marks what the spec does
not print.

```galena
use cuprite:kit.lattice.ecp5_evn@1.board_netlist as board;   // 6.15 Boards
use cuprite:kit.lattice.ecp5_evn@1.pin_map as pins;          // GUESS: 6.15 names only board_netlist; form from lithos 14.5
policy { ..std.policy, transfer.on_full: explicit, waivers: 0, dep_waivers: 0 }   // lithos 3.7

carry interface: Interface role value {                      // 6.10, the interface carry literal
    osc: in bool io_standard lvcmos33 role clock source "board oscillator",   // GUESS: field names osc, btn0, led0
    btn0: in bool io_standard lvcmos33 source "push button",
    led0: out bool io_standard lvcmos33 drive 8mA source "user LED",
    source "blink r0",
}

fabric {
    clocks: { sys: board.osc buffer global },                // straight from the oscillator, no `at` (6.7, Q367)
    reset: { sys_rst: power_on release_sync sys stretch 16cycles },   // power-on reset (6.7, Q370)
    target: lattice.ecp5@0,
}
budget { lut: 200, ff: 100, bram: 0, dsp: 0, clock_buffer: 1, pll: 0 }   // 6.7

module blink(btn: bool, led: out bool) on sys {              // 6.3 module form
    state phase: u24 wrap = 0;                               // a register; 0 is its reset value
    if not btn { phase +%= 1; }                              // count only while the button is up
    state led_r: bool = false;
    led_r = phase.as_bits()[23:23].bool();                   // top bit; numbers are sliced as bits (6.2)
    led = led_r;                                             // a pin-bound output must come from a register (6.10)
}

let btn_sys = ff_sync#(stages: 2, dst: sys)(board.btn0, init: false, reset: none);   // the pin is async: synchronize it (6.7)
inst b = blink(btn: btn_sys, led: board.led0);               // one fabric domain, so no `on sys` (6.3)

test frozen for b runs [sim] {                               // 6.9 Tests; 6.12 for the `for <inst>` form
    drive btn: seq(true);
    expect dark: count(led.rose()) in 0..=0 within 100cycles;
}
```

What this shows: the board supplies the clock frequency and pin locations, so the file has no
pin number and no MHz figure; the button crosses into `sys` only through a written synchronizer;
the LED is driven from a register; button polarity is the board's, applied at the binding (6.2).
`gln build` would then emit SystemVerilog, run the open ECP5 flow and check timing against the
derived claim `timing.slack(sys) >= kit.timing_margin` (6.9). No model is needed: the design
exports no register map (6.4, When a model is required).

## 3. Main constructs and types

Words used below: a register (`state`) holds a value and changes only on a clock edge;
combinational logic (`let`, `wire`, an assignment to an `out` port) holds nothing and follows its
inputs within the cycle; elaboration is the compile step that fixes every parameter and width (6.3).

| Construct | What it is | Section |
|---|---|---|
| `module m#(params)(ports) on d { }` | a hardware unit; `#( )` compile-time parameters, `( )` ports, `on d` its clock domain | 6.3 |
| `inst u = m#(..)(port: expr, ..);` | the only way to create hardware; every input bound by name exactly once | 6.3 |
| `state x: T = init;` | register with synchronous active-high reset; `noreset init v` for a power-up value | 6.3 |
| `let`, `wire` | combinational values; a `wire` must be assigned on every path (no latches) | 6.3 |
| `enum` + `match` | the one state-machine form; `match` must be exhaustive and disjoint | 6.3 |
| `mem m: mem<T, n> ..` | memory; read-during-write behaviour has no default | 6.3 |
| `proto` with a `cycle { }` layer | a bus or handshake interface (faces, rules, transactions); `Stream<T>` is valid/ready | 6.3, 6.5 |
| `a -> q: fifo#(depth: n) on_full p -> b` | arrow wiring with an inserted buffer; the full policy must be named | 6.3 |
| `model { } impl refines model map { } { }` | intent (abstract actions) plus hardware checked against it | 6.4 |
| `fabric { clocks, reset, target }` | clocks (from a board oscillator, optionally via a PLL), resets, target kit | 6.7 |
| `ff_sync`, `reset_sync`, `pulse_sync`, `gray_sync`, `handshake`, `async_fifo` | the six crossing primitives; the only legal way between clock domains | 6.7 |
| `regmap`, `memmap` | software-visible registers (offsets, access, reset, `commit at <event>`) and their placement on a bus | 6.8 |
| `budget { }`, `require`, `relax`, `test` | resource limits, checked claims, a proved multicycle path, tests | 6.7, 6.9 |
| `pipe .. latency n ii m` | pipelined module with stage index `x @ k` (v0.5) | 6.6 |

Types (6.2): `bool`; `bits<w>` (raw pattern); `u<w>`, `i<w>`; `int<a..=b>` (ranged integer);
`q<m,n>`, `uq<m,n>` (fixed point; no floating point exists in fabric, nothing numeric above 64
bits); `turn<n>`, `dturn<n>` (binary angle and angle difference, wrap by definition); `gray<w>`
(and `onehot`, `ecc` at v0.5); `?T` (valid-qualified: may be absent); `T!E` (value or error);
`event<d>` (one-cycle strobe); `[n]T` arrays; `vec`/`mat` (v0.5); layouts, records, enums.
Arithmetic widens so nothing is lost (`u8 + u8` is `u<9>`); narrowing is `.to(T, overflow)` and
for fixed point `.to(q<..>, overflow, round)`, both modes required. A domain-mismatched operand
anywhere in an expression, index or `if` condition is `G30101 domain_crossing`.

PLL: a phase-locked loop, the on-chip block that multiplies or divides a clock. CDC: clock-domain
crossing. Metastability: a flop sampling a changing input can hang between 0 and 1; a synchronizer
(a short flop chain, `stages: 2` minimum) gives it time to settle (6.7).

## 4. Simulation and third-party engines

Run forms (6.9, Tests): `twin(model)` runs only the model actions on the host (fast; what firmware
tests use); `sim` runs the implementation; `twin(impl)` runs the emitted SystemVerilog with the
kit's vendor models. Every `sim` and `twin(impl)` run also steps the model beside the hardware and
reports a mismatch as `G70101 refines_counterexample`, so a test that never mentions the model
still checks it (6.4). Each model action is a coverage item; an action no test fires is
`G70102 action_uncovered`. Simulation is two-state (no X), observed only at clock edges, with
randomised initial values over at least 2 seeds for reset claims (6.9, Backend semantic profile).

Formal: BMC (bounded model checking, every behaviour up to depth k searched for a counterexample)
in v0; k-induction (a proof over all trace lengths) at v0.5. Formal runs one clock domain at a
time; crossings are cut by `given <inst>.rules` (6.9, Formal grades).

Engines (external processes, pinned by version and sha256 in `lithos.lock` `[engines]`; a missing
line is `M00120 engine_missing`, a missing binary `M00122 engine_absent`):

| Engine | Role | Tier |
|---|---|---|
| Verilator | the only executing simulator in v0 (`sim`, `twin(impl)`) | v0 |
| Yosys | synthesis; also the front end that must accept wrapped SV | v0 |
| nextpnr (ECP5 and iCE40 architectures) | place and route (placing logic on the chip and wiring it) | v0 |
| Project Trellis `ecppack`, `icepack` | bitstream packing | v0 |
| SymbiYosys or other SAT/SMT back ends | formal producers (BMC; named only as a class, Q10) | v0 |
| eqy | `emit_equiv`, IR versus emitted SV versus netlist | v0.5 |
| galena IR simulator (first-party) | executes the IR; Verilator becomes the cross-check | v0.5 |
| Vivado, Quartus | only through a user-registered evidence adapter, results `attested` | v0.5 |

The IR (intermediate representation) semantic is normative from v0, but in v0 nothing executes it:
Verilator over emitted SV is what runs (6.9, One semantic).

## 5. What the compiler checks and produces

Checks, by stage (6.13; 83 G codes plus kernel and cuprite codes galena emits):

1. Tier gate: a construct of a later tier is `G10001 construct_outside_tier`.
2. Names, widths, signs, encodings, parameter domains (every width parameter needs a finite
   `where` range and the body is checked for every value in it), inst binding.
3. Domains, resets, crossings: missing synchronizer, split protocol crossing, unregistered or
   reconverging synchronizer sources, short holds, unsafe pulse spacing, commit groups.
4. State machines and combinational structure: exhaustive `match`, combinational cycles,
   unassigned paths.
5. Structural timing and IO: pipe depth, `relax` proofs, registered pin outputs.
6. Requirements, tests, memories, ranges.
7. Refinement against the model, coverage, register-map rules, safe-off of power-stage outputs.
8. The place-and-route result: a total path check over per-endpoint timing (6.9, Path check).
9. Target kit and constraints: hand-written constraint files are refused (`G90103 raw_constraint`).

Every check ends `proved` (with a grade), `refuted(witness)` or `unproved: <what is missing>`.
A grade says how strong the evidence is; in v0 nearly everything galena proves is `estimated`
(simulation, BMC, timing). Three board proofs (`settle_window`, `dead_time`, `panic_path`) have
method grade `proved`, but their rows still grade `estimated` in v0 because they read std module
facts that are only bounded-checked (6.9, Method grades; CANON K5).

Produces (6.9, 6.10): emitted SystemVerilog with a source map (plain, never hand-edited, the
documented exit path); generated pin and clock constraints; the bitstream (a store blob, its sha256 recorded
as `H_bit` at release); the build report (claims, refinement, clocks, derived sizes, crossings,
timing, formal, state-machine tables, waivers, names, budget); and carries for other products:
`interface`, `regmap`, `memmap`, `device_model`, `irq_lines`, `fsm_table`, `bus_proto`,
`sim_model`, and for motor drives `Register@1` values and three proofs cuprite reads. Views: the
`.view` gutter (ff, lut, levels, slack per source line), `lithos why`, `lithos identify`.

## 6. Which release

galena v0 lands in toolchain 0.2 (lithos 14.6.2: `gln` v0 with Verilator `sim` and `twin(impl)`
and the Yosys / nextpnr / ecppack flow, tasks T26, T44), not in 0.1 (slice 1 is MCU-only, 14.5).
Two kits ship in v0: Lattice ECP5 and iCE40 UltraPlus (6.15, GA-37). The v0.5 rows (k-induction,
pipes, `onehot`/`ecc`, `vec`/`mat`, the IR simulator, eqy, closed-flow adapters, block export,
FPGA-HIL rigs) are toolchain 0.3. v1 rows (pin clocks, `inout`, `mtbf:`, plant-solver lowering,
Xilinx and Intel kits, multiclock formal) are "later". The 6.11 flagship design (`esc_f`) is
checked and built in 0.2 but refused at release until the v0.5 rig closes `phase_limit` (14.5,
GA-35).

## 7. What is still undefined, contradictory or hard to use

Undefined:

1. No galena design is standalone, and the starter board is not printed. Galena authors no
   oscillator (Q726), so every design needs a cuprite board carry. The lithos 3.7 example imports
   `cuprite:dev_board@b`, whose source exists nowhere, and lacks its `carry interface` literal
   (README admits this; review proposal P13 is still with Logan). The ECP5 and iCE40 board
   packages (6.15) are named but their field names (`osc`, `btn0`, `led0`) are not printed.
2. How a shipped board package binds a user's interface fields. Pins are bound by the cuprite
   board to each `interface` field (Q118, 6.10), but a kit board package is written before any
   design exists, so it cannot know the design's field names. No rule says how the user's
   `interface` meets `kit.lattice.ecp5_evn@1`. The example above depends on this.
3. Which formal engine runs BMC in v0 is never named (6.9 says "an engine", Q10 a class), yet it is
   a pinned external engine like Verilator.
4. iCE40 tool facts are unread: the PCF clock-line form, IO with no `set_io`, and the flop-init
   inversion pass are "shown by a conformance design before `@0` ships" (6.7, 6.15), not stated.
5. Two codes have no conformance card or case: `G70110 device_model_guard_overlap` and
   `G70111 regfield_range_multiword` (6.13 card column cites decisions; no
   `conformance/galena/G7011*` directory exists).
6. Known gaps carried from r51 (docs/notes/KNOWN_GAPS_r51.md): the trip-reset duty cone stops at
   every `inst`; a module wrapped without a model is checked by neither cone code; a `pulse_sync`
   pulse held while the bridge is off is delivered after re-enable; the `min_gap` export's
   `proved_by` is unspelled; `loop_latency` is read by no product in v0.

Contradictory or stale:

7. `Interface@1` fields: 6.10 and CANON K8 list `{name, dir, width, role, io_standard, drive}`;
   6.11.1.4 lists them without `width`.
8. `G22301 fixed_point_rounding_missing` fix-it says "write `.trunc` or `.round_half_even`", but
   6.2 also admits `.floor` (N14-M227); quartzite spells ties-to-even `.round_even`, galena
   `.round_half_even`, for the same idea.
9. The IR is "normative from v0" but not executed until v0.5 (6.9): in toolchain 0.2 the stated
   semantic has no engine of its own, so a Verilator or emit bug is the semantic in practice.
10. `emit_equiv` is described in 6.9 without a tier, while 6.14 R8 and 6.15 put it at v0.5.

Hard to use (decided, but costly):

11. Licence: Verilator (LGPL) is the only `sim` engine until 0.3; open question O2
    (docs/notes/open_questions.md) is still undecided.
12. Timing evidence tops out at `estimated`; a release policy demanding more cannot release any
    FPGA build with a timing claim (6.9). Hold timing is report-only on both v0 kits
    (`hold_reported: unsupported`), so v0 has no hold sign-off.
13. On both v0 kits no false-path, max-delay or multicycle line reaches the router
    (`constraint_not_emitted`, Q201); `async_fifo` pointer skew is only checked after the fact, and
    the remedy for those rows is "try another seed" (6.9).
14. Out of v0: clocks from pins (SPI slave, JTAG, RGMII), bidirectional pins (I2C, SDRAM), DDR,
    IP-generated clocks, vendor IP that needs timing exceptions, VHDL (convert by hand), async
    register reset, closed vendor flows, any galena block under a Vivado or Quartus top (6.15).
15. Two outputs of one PLL still pay asynchronous-crossing latency (6.7, related clocks).
16. Every multi-bit crossing needs `gray_sync`, `handshake` or `async_fifo`; every pin is its own
    async source; every proto port crossing goes whole. Correct, but verbose for small designs.
17. Multiclock designs get no formal proof in v0 (`P00101 producer_input_unsupported`); crossing
    properties of the std primitives grade `estimated` from their own test suite (6.7).
18. Uncommitted multi-word registers tear on read (firmware reads high, low, high; 6.8, Q87).
19. The spec is dense: 6.7 and 6.9 carry nextpnr source-file citations and multi-paragraph table
    cells; a newcomer has no path from "blink an LED" to a passing `gln build` without reading
    cuprite as well.
