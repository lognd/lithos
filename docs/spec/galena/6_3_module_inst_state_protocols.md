Up: [galena index](README.md) | Prev: [6.2 The type spine as galena sees it](6_2_type_spine.md) | Next: [6.4 Model and impl](6_4_model_and_impl.md)

# 6.3 Module, inst, state, protocols

Status: current

```text
module name[#(param: kind [where P], ..)](port: [out] T [at d] [{ attr: value, .. }], ..) on d [latency n ii m] [depth <= <n>levels] [side controller | plant] { body }
inst u = name[#(param: value, ..)]([..x, ]port: expr, ..) [on d] [impl cell | impl vendor "<sv module>" [params(..)]] [assumed(slug, because: "..", expires: "..")];
```

Notation in the two form lines: `[x]` is optional, `a | b` are alternatives, `..` means more of the same; none of these is galena syntax there. The one real spread is `..x`, written first and once in an inst port list (the `inst` row).

An empty elaboration list is refused, and an empty port list is still written:

```galena
inst b = blink#()(btn: x, led: y);           //~ R10209 elab_list_empty
```

```galena
inst b = blink(btn: x, led: y);              // a module with no elaboration parameter writes no `#( )`
inst pwm = std.carrier#(mode: modes.drive)();   // a port list that binds nothing is written `()`
```

Three words. A register (`state`) holds a value and changes only on a tick of its clock. Combinational logic (`let`, `wire`, an assignment to an `out` port) holds nothing: its value follows its inputs within the same cycle, so it cannot count or remember. Elaboration is the compile-time step that fixes every `#( )` argument and every width.

| Where a domain is written | Spelling |
|---|---|
| a module or pipe header | `on d` |
| one port that differs from its module | `port: T at d`, or `port: T at async(port)` for a pin |
| an inst of a domain-generic module, or any inst at file level when the fabric has several domains | `on d` after the port list |
| the far side of a crossing | `dst: d` (and `src: d` on a `crossing module`) inside `#( )` |

| Form | Meaning |
|---|---|
| `module` | a hardware unit; `#( )` holds elaboration arguments, `( )` holds ports (the one place ports are declared: a port without `out` is an input, a proto port is typed by its proto name, `bus: Apb3`, and there is no body-level port list); a port may end with an attribute record, the record rule of lithos chapter 3 (decisions GA-40, N14-L350): `{ role: .heartbeat }` on an input (the module's beat input, [6.10](6_10_imports_and_exports.md), [6.11](6_11_complete_program.md)), `{ consumes: .periodic }` on an input ([6.8](6_8_register_map.md), Commit holds) and `{ irq: .level | .pulse, clear: <field> }` on an `out bool` ([6.8](6_8_register_map.md)); these four keys are the whole set, another key is `R20201 name_unresolved`, and the clause spellings `role heartbeat`, `consumes periodic` and `irq level clear <field>` are retired (lithos 3.A); `on d` sets the domain of every port without its own `at`; the body of a module without a model is its hardware items (`state`, `let`, `wire`, `inst`, `mem`, assignments, `match`, `if`, `for`); the body of a module with a model is its `regmap` declarations, one `model` and one `impl refines model .. { }` that holds every hardware item ([6.4](6_4_model_and_impl.md)). Lists: `#( )` is written only when it holds at least one entry (`#()` is `R10209 elab_list_empty`, fix-it: delete it); the port list is always written on a header and on an `inst`, `()` when it binds nothing (`inst pwm = std.carrier#(mode: m)();`); an arrow node and `lower .. as` take no port list, because the arrow or the lowering binds the ports. A trailing comma is accepted in both lists. `( )` holds ports; on the six crossing primitives it also holds the per-use options `init:`, `reset:`, `min_gap:`, `min_hold:` and `max_input_delay:` ([6.7](6_7_clocks_resets_crossings.md)), and one of those written in `#( )` is `R20201 name_unresolved` with the fix-it to move it. `latency n ii m` and `depth <= <n>levels` after `on d` make the module a pipe (v0.5, [6.6](6_6_pipes.md); decision GA-45); `side controller` or `side plant` ends the header (the shared `side_clause`, CANON K34; `controller`: the module is the control law and its impl `refines` its model; `plant`: the module stands for the controlled thing, a solver that `encloses` its dynamics) and is required on every module with a model that is run at more than one test level (the fidelity ladder `sim`, `twin`, `bench` of [6.9](6_9_build_report_and_ledger.md); [6.4](6_4_model_and_impl.md), rule R6) |
| `inst` | the only way to create hardware from a module; every input port is bound by name in `( )`, exactly once: an input left unbound is `G20501 port_unbound` (never tied off), a port bound twice is `G20504 binding_duplicate`, and a positional binding is `G20503 binding_positional` (only the first data argument of a crossing primitive is positional, 6.7). An `out` port is either bound by name to a sink (a board pin, `led: board.led0`, or an `out` port of the enclosing module) or left out of the list and read as `u.<port>`; an output neither bound nor read is listed in the build report, not refused. A name that is not a port or parameter of the module is `R20201 name_unresolved`; an elaboration parameter with no argument and no inference rule (a width or type parameter that appears in the type of a bound port is inferred from the bound expression; 6.7 defaults `dst`; a count derived from a facet, such as `N` of `std.spi_adc`, is read from the facet) is `G20502 elab_arg_missing`. `..x`, written first and once, binds every port `p` not named after it to `x.p`, where `x` is a record, an inst or a `regs` port group; a port with no `x.p` stays unbound; a proto port is passed whole by name (`bus: bus`), never spread. Clauses follow the port list in this order: `on d`, `impl <cell>` or `impl vendor "<sv module>" [params(..)]` (selects a vendor impl, [6.4](6_4_model_and_impl.md)), `assumed(..)` (the waiver); an inst takes no `side` clause (the side is its module's). `inst u = name#(elab: v)(port: e, ..) impl vendor_cell assumed(vendor_impl, because: "..", expires: "..");` is the full form. Inside a module, an `inst` of a module declared `on d` runs in `d`. At file level an `inst` takes its domain from the fabric's single domain; when the fabric declares more than one, every file-level `inst` states `on d` (`inst u = name(..) on sys;`), a module declared `on d` included, else `G30109 inst_domain_missing`; an `on x` that names another domain than the module's declared `d` is `G30101 domain_crossing`. A domain-generic module (`#(d: domain)`, such as `std.uart`) receives its domain the same way, never as a clock or reset port. Clocks and resets are not ports of a module and never appear in a port list. A crossing primitive or crossing-module call `let y = prim#(..)(x, ..)` is the expression-position form of an `inst` of it (both forms are core; neither is sugar, lithos 3.7) with its single output bound to `y` ([6.7](6_7_clocks_resets_crossings.md)); nothing else is instantiated by `let`: a module with more than one output, or one that is not a crossing, is an `inst` |
| event ports | `e: out event<d>` declares an event the module produces: a one-cycle strobe in `d` with a declared source (`std.carrier` publishes `valley` and `peak`, a step block publishes `step_done`). Only a module that declares an event as an `out event<d>` port produces it. An event derived from equality between a running count and a register that software can write without a commit (`cnt == limit_reg`, `limit_reg` a regmap field with no `commit at`, [6.8](6_8_register_map.md)) is `G30302 event_from_uncommitted`; the fix commits the field at the event ([A] stnolting/neorv32@51ad829: a compare `cnt = top` against a runtime-writable `top` set below the running count never fired and the counter ran a full wrap) |
| file-level items | a design is a set of source files; every file-level item except a declaration (`module`, `crossing module`, `layout`, `enum`, `regmap`, `memmap`, `proto`, `const`, `carry`, `fabric`, `budget`, `policy`, `reset_group`, `fn` in all forms, `unmodelled`, `use`) is a member of the implicit module `top`: `let`, `inst`, `shared`, `require`, `test` and arrow wiring (`a -> b -> c;`), so a file-level arrow is legal and wires `top`. Its module name is the workspace `top` key (default `top`), but the subject comes from the design manifest name, never from the module name: the subject is `galena:<design>` (no revision segment: only cuprite boards carry `@<rev>`, lithos 2.4; firmware pins the hardware it was written for through the hash of each carry it `use`s, CANON K36, which is the freshness check), so two designs in one workspace never collide. In this chapter `<top>` in a subject means that design name, and `<block>` is the instance path (`top.uart0`), because two instances of one module have distinct base addresses. There is one top per design, and one design per programmable device (decision GA-42): a design has one `fabric` with one `target:`, one `interface` carry and one bitstream, and it is one workspace member (lithos 10.2). A board with two programmable parts (an FPGA and a CPLD) is two designs, `galena:<a>` and `galena:<b>`; cuprite binds each design's `interface` to one part ([6.10](6_10_imports_and_exports.md), Binding per part), and a wire between the two devices is a cuprite net that binds one field of each, an `out` field of one and a `data` input (`at async(<field>)`) of the other. There is no partition form and no cross-design signal in galena source. `top` has no single domain: every file-level primitive call states `dst:` ([6.7](6_7_clocks_resets_crossings.md)) |
| `state x: T [mode] = init [noreset];` | a register in the module domain; `init` is its reset value; `mode` is a store mode (GLOSSARY): `sat` makes the compound assignments `+=` and `-=` stop at the ends of the type's range (the explicit operator `+|=` does the same without a mode and is legal on any state), and `debounce(t)` (`debounce(20ms)`) changes the stored value only after the written input has held the new value for `t.cycles_in(dom, .up)` consecutive cycles of the state's domain `dom` ([6.2](6_2_type_spine.md), Frequency; [6.7](6_7_clocks_resets_crossings.md)), so the press-to-output latency lies in `[t, (t.cycles_in(dom, .up) + 1) * dom.period.hi]` (the `+ 1` is the sampling edge); `.rose()` and `.fell()` on such a state fire on the cycle the stored value changes; the build report prints each store mode's lowering, counter width and latency (decision Q513); `t` must be a positive time: `debounce(0ms)` or a negative `t` is `G22305 debounce_time_nonpositive`. The latency band is an enclosure, not a tight interval: its lower end `t` holds at every frequency of the domain band because `.up` takes the band's high frequency ([6.7](6_7_clocks_resets_crossings.md), decision N14-L673). A counter whose range has one value is zero-width ([6.2](6_2_type_spine.md)): it reads its one value, `tick == div - 1` is true every cycle, `+ 1` wraps to the same value, and the report prints `width 0` (decision N14-L701). Wrapping is a type, not a store mode (decision GA-48; lithos 3.5, N14-L352; quartzite 4.1): on `state phase: wrapping u27 = 0;` the operators `+`, `-`, `+=` and `-=` wrap (modulo `2^w`; a `wrapping int<a..=b>` wraps inside `[a, b]`, [6.2](6_2_type_spine.md)); `wrapping T` is defined for `u<w>`, `i<w>` and `int<a..=b>`, has the representation of `T`, compares by `==` and `!=` only (an order comparison is `R25214 angle_goes_round`) and gives its `T` by `.to_int()`. A counter that is also compared by `<` stays a plain `T` stepped by `+%=`, which is legal on any state. The store-mode spelling `state x: T wrap = init;` is retired (lithos 3.A). `noreset` after the init value (`state x: T = v noreset;`, decision GA-46) makes a register with no reset whose `init` is its power-up value; it is `G90104 powerup_init_unsupported` on a target kit without power-up init; the spelling `state x: T noreset init v;` is retired (lithos 3.A) |
| `let`, `wire` | combinational values (they hold nothing between cycles); `wire` may be assigned on several paths and must be assigned on every path; a `wire` read on a path before its assignment, or left unassigned on a path, is `G40302 comb_path_unassigned` (there is no latch) |
| `p = expr;` (`p` an `out` port) | drives the port combinationally from `expr`; assigned on every path, as a `wire` (`G40302 comb_path_unassigned` otherwise); the port may be read in its own module and reads the driven value, wherever the read stands: a read of an `out` port is not ordered, so a port has no read-before-assignment case, and a port whose driven value depends on itself is `G40301 comb_cycle` (decision GA-59). A registered output is a `state` assigned to the port: `state r: bool = false; r = expr; p = r;`. A pin-bound output must be registered (`G50401 output_unregistered`, [6.10](6_10_imports_and_exports.md)) |
| `for i in a..b { .. }`, `if <const> { .. }` | elaboration forms: `a`, `b` and the condition are compile-time constants (parameters included), the body is unrolled or kept per parameter value and checked for every value of the parameter domain; `i` is a constant of type `int<a..=b-1>` in each copy; when `b <= a` (a zero-trip loop, `for i in 0..w` at `w == 0`) the body is not elaborated and `i` has no type; an `inst` inside takes the indexed name `u[i]`; an `if` over a signal is ordinary logic |
| `shared x: T [mode] = init;` | a register with one writer, written by `drop(count: ..)` in an arrow `on_full` clause or an `orelse` statement; a second writer is `G30111 shared_second_writer`. Its domain is its writer's; a read from another domain is `G30101 domain_crossing`. In galena `shared` means single-writer register; the quartzite `shared` is a cross-task variable, a different thing sharing the keyword |
| `mem m: mem<T, n> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old [, be: k] [, init: [v0, .., v(n-1)] \| "<path>"] };` | memory with its kind, latency, ports and read-during-write behaviour (`read_during_write`, the result when one cycle reads and writes the same address) written as one record (decision GA-40; the clause-chain spelling `mem .. kind .block read_latency .. ports [..] read_during_write ..` is retired, lithos 3.A); the four keys `kind`, `read_latency`, `ports` and `read_during_write` have no default; a `ports` entry is `rw`, `r` or `w`, with `at d` when the port is not in the module's domain; the target kit maps it. The optional key `init:` gives the power-up contents: a list of `n` constants of `T`, or a package-relative file of `n` lines, one `T` literal per line, with exactly `n` entries and every entry inside the range of `T` (an `init` of any other length is `G60303 mem_init_length_mismatch`, an entry outside the range of `T` or not a literal of `T` is `G60304 mem_init_value_out_of_range`; nothing is padded, truncated or wrapped, decision N14-L702), whose path and sha256 the build report names (Memories, below) |
| `proto Apb3 { cycle { .. } }` | a named interface; galena authors its `cycle` layer ([6.5](6_5_protocols_waves_properties.md)); it replaces the retired `bundle`. A proto's type-level arguments (`Stream<T>`) take `<>`; module parameters take `#( )` |
| `a -> b: fifo#(depth: N) on_full policy -> c;` | wiring over any proto with a transfer; valid/ready, skid buffers (a small extra register stage that holds data while ready is low) and flags come from the arrow kind; across two domains the node is `-> q: async_fifo#(depth: n, stages: m, dst: d)(reset: write_side) on_full policy ->` ([6.7](6_7_clocks_resets_crossings.md)) |

One rule replaces blocking versus nonblocking assignment: a read of `state` sees the committed value from the last clock edge; within one cycle the last assignment on a path wins. There is no `always` block, no sensitivity list and no `posedge`; a module's clock comes from `on d`.

Order and cycles. Items of a module body are declarations of concurrent hardware: a name is visible in the whole body (and, for a module with a model, in its `model`, `impl` and `regmap`), and item order carries no meaning, except for assignments: on one path the last assignment to a `state` or `out` port wins, and a `wire` is read in order: a read sees the latest assignment above it on its path, and a read with none above it is `G40302 comb_path_unassigned`. A `let`, `wire` or `out` port whose value depends on itself through combinational logic only (no `state` on the cycle, across `inst` boundaries too) is `G40301 comb_cycle`, not waivable; the fix-it names the node to hold in a `state`. So `let a = not b; let b = a;` is refused, and the software reflex `wire x: bool; x = not x;` is `G40302 comb_path_unassigned` (the read comes before any assignment on its path): a value that must remember is a `state`. An `out` port is not read in order: `led = not led;` on an `out` port is `G40301 comb_cycle` and never `G40302 comb_path_unassigned`, which on an `out` port means only a path with no assignment (decision GA-59). Spans (decision GA-60): `G40301 comb_cycle` lists its nodes in source order of the items that define them (a `let` item, or the assignment to the `wire` or `out` port that lies on the cycle) and its primary span is the first of those items; `G40302 comb_path_unassigned` is printed once per name, at the first read in source order that has no assignment above it on some path, and, when no read is such, at the name in its declaration (the `wire` item, or the port in the module header).

Reset style: galena emits a synchronous, active-high reset on every register, so a `state` returns to its `init` on the first clock edge at which the domain's reset is asserted. Registers sample reset on a clock edge: a domain's reset is its fabric `reset:` entry, which lowers to a `reset_sync` ([6.7](6_7_clocks_resets_crossings.md)) whose output asserts asynchronously and deasserts synchronously, but a register returns to its `init` only at the next edge of its domain clock, so while that clock is stopped (a PLL out of lock, an oscillator not yet running) no register resets. Asynchronous register reset is not an authorable option in v0; its one use is a kit cell inside `std.half_bridge` (below). A ported `always @(posedge clk or negedge rst_n)` register becomes a `state` with an init, reset by its domain's `reset:` entry; a wrapped SystemVerilog module that keeps an asynchronous or active-low reset is wrapped behind a hand-written SV shim that presents galena's synchronous active-high reset ([6.4](6_4_model_and_impl.md), Vendor IP). A pull on the board protects only an undriven pin (an unconfigured FPGA, a pin in configuration); it does not override a driven output. For a driven power-stage output, `std.half_bridge` builds its two output registers from the kit's asynchronous-clear flop (kit fact `async_clear`, [6.7](6_7_clocks_resets_crossings.md)), cleared by the asynchronous-assert output of the domain's `reset_sync`, so the outputs go to `off_level` when the reset asserts even with no clock edge; a domain whose `clocks:` entry has a `pll:` key holds that reset while the PLL lock is low. A clock that stops while the reset is released (a dead oscillator with lock still reported) is outside galena: every proof that reads the off state lists the premise `clock_present(<clock net>)` in its `premises` (CANON K8; [6.11](6_11_complete_program.md), 6.11.1.3). cuprite discharges it inline from its netlist: a part whose `supervisor` facet section watches that clock net and drives the bridge driver's enable to its off level within the row-1 bound, with no FPGA clock (cuprite 7.3, CU-B2; CANON K4, K37). A FIFO arrow (`-> q: fifo#(depth: n) ->`) is reset by its domain's reset (a same-domain arrow) or by the named side of `reset:` (a crossing, [6.7](6_7_clocks_resets_crossings.md)): reset empties the buffer, drops any entry in flight, clears the `on_full` drop counter to its `init`, and leaves `ready` deasserted until the reset has released.

Verilog and SystemVerilog constructs and their galena form (decision Q769; every entry is a form this chapter defines):

| Verilog / SystemVerilog | galena |
|---|---|
| `always_ff @(posedge clk)` register with a synchronous reset | `state x: T = init;` in a module `on d` |
| `always @(posedge clk or negedge rst_n)` register | `state x: T = init;` reset by the domain's `reset:` entry (above); no asynchronous register reset in v0 |
| `initial` power-up value on a register | `state x: T = v noreset;` |
| `always_comb`, `assign` | `let`, or `wire` assigned on every path |
| blocking and nonblocking assignment | the one rule above (reads see the last edge, last assignment on a path wins) |
| `case`, `unique case` | `match`, exhaustive and disjoint (`G40102 match_not_exhaustive`, `G40101 match_overlap`) |
| state machine coded with `localparam` states and `case` | `enum` held in a `state`, advanced by `match` (below) |
| `parameter` | elaboration parameter with a finite domain, `#(n: pos where n in 1..=64)` ([6.2](6_2_type_spine.md)) |
| `localparam` | `const` |
| `$clog2` | `clog2` |
| `generate if` over a parameter | an ordinary body checked for every value of the parameter domain ([6.2](6_2_type_spine.md)) |
| inferred RAM (`reg [7:0] m [0:511]`) and `$readmemh` | `mem m: mem<u8, 512> { kind: .., read_latency: .., ports: [..], read_during_write: .. };` with `init: [..]` or an init file the build report names (Memories, below) |
| module instance with positional or `.*` ports | `inst u = name#(..)(port: e, ..);`, every input port bound by name |
| `interface` with `modport` | `proto` with `faces`; a port `y: out P` takes the faces as written, `x: P` takes them flipped (below) |
| `_n` active-low names | polarity declared once by the owner ([6.2](6_2_type_spine.md)) |
| hand-written two-flop synchronizer | `ff_sync#(stages: n, dst: d)(..)` ([6.7](6_7_clocks_resets_crossings.md)) |
| `set_max_delay`, `set_false_path`, `set_multicycle_path` in an SDC or XDC file | derived by the crossing primitives, `pin_map`, `fabric` and `require multicycle(..)` ([6.7](6_7_clocks_resets_crossings.md)); a pasted line is `G90103 raw_constraint` |

## Memories

`read_during_write` (read during write to the same address) has no default: `.old` returns the previous contents, `.new` forwards the write, `.refused` makes a same-address read and write in one cycle a simulation fault. A `mem` without it is `G60302 read_during_write_missing`. A memory with ports in two domains takes only `read_during_write: .refused`, because no target defines old or new across unrelated clocks; any other value is `G60301 read_during_write_across_domains`. A collision on a single-domain `.refused` memory is a fault in every simulation run, reported with the cycle, the two ports and the address. Across two domains a collision is a read whose address equals a write address within one read-clock period: the read data is then `dont_care` (formal: a free value), the collision is counted in the run's `read_during_write_collisions` event (printed per memory), and it is a fault only under `policy { mem.collision: fault }` (the std policy value is `count`).

Layout and contents. Contents on reset: a `mem` is not cleared by reset; its power-up contents are the `init` list when one is written (`init: [..]` or a file the build report names) and otherwise undefined, and reading an address no write or `init` has reached is `unproved: uninitialized_read` in formal and the simulation fault `uninitialized_read` (raised by a generated per-address written-bit shadow that exists in simulation only; the executing engine has two states, 6.9), never a silent zero. A memory with byte enables (`be: 4`, the lane count of every write port) writes only the enabled byte lanes; a `mem<T, n>` whose `T` is wider than the target's native word is split into word-wide slices by the target kit, and the split is listed in the build report. A `u16` element in a 32-bit bus stride occupies the low half of its word with the upper half reading zero and ignoring writes. In a regmap ([6.8](6_8_register_map.md)) the same rules hold: PSTRB or byte-enable lanes mask a write per lane, and a field wider than the bus word is a multi-word field accessed least-significant word first; an uncommitted multi-word field has no atomicity across its words (firmware reads high, low, high and retries on change), and fields in one `commit at .. group` load together on one event ([6.8](6_8_register_map.md)).

```galena
mem tbl: mem<u32, 1024> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old };
mem xbuf: mem<u8, 512> { kind: .block, read_latency: 1cycles, ports: [w at a, r at b], read_during_write: .refused };
```

## Protocol ports and transfers

`stream<T>` and `bundle` are retired: a port group is a chapter 3 `proto` (chapter 3, 3.6, Protocols), and the valid/ready channel is `proto Stream<T>` from `std.ports`. Galena authors the `cycle` layer; the shipped `Stream<T>` is:

```galena
proto Stream<T> {
    cycle {
        faces { fwd: out { valid: bool, data: T }, back: in { ready: bool } }
        rules { always past(fwd.valid and not back.ready, 1) implies stable(fwd); }
        transactions { transfer(x: T) when fwd.valid and back.ready }
    }
}
```

Faces are written from the initiating side. A port `y: out P` takes the faces as written; a port `x: P` takes them flipped, so a consumer reads `fwd` and drives `back`. A transaction with a `when` condition names the cycle on which it completes; a proto whose cycle layer declares a `transfer` is what the arrow and the transfer methods work on: `x.valid` is the offered half of the condition, `x.pop()` completes it and returns `?T`, which the solver lets be read as `T` under a path condition that implies `x.valid` (as in `if byte.valid { byte.pop() }` below) and otherwise needs `match` or `orelse`, `y.push(v)` offers `v` and returns `?void` (empty when the condition fails this cycle). A proto without a `transfer` takes no arrow.

Transfers make the full flag impossible to ignore. `policy { ..std.policy, transfer.on_full: explicit }` requires every bounded buffer to name one of three policies, `drop(count: x)`, `block` or `overwrite_oldest` (`explicit` means no default: a buffer that names none is `G60202 on_full_policy_missing`, not a silent pick), and a direct push writes `q.push(x) orelse drop(count: dropped);`. In that position `drop(count: x)` is a std statement-expression of type `void` that increments `x` with its store mode (`sat`); as an `on_full` word in an arrow it names the same effect.

```galena
shared dropped: u16 sat = 0;
// uart: the std.uart instance of 6.11; its byte-stream port `link` carries received bytes on face `recv`
// and bytes to send on face `send`
uart.link.recv -> echo_q: fifo#(depth: 64) on_full drop(count: dropped) -> uart.link.send;
```

The arrow picks the buffer from its operand types: a `fifo#(depth: 64)` carrying `u8` (the element type is inferred from the upstream proto) on one domain is a synchronous FIFO whose pointer type (`u<7>` at depth 64: six address bits and the wrap bit that tells full from empty; a depth that is not a power of 2, which a same-domain `fifo` admits, counts its pointers modulo the depth and keeps a separate occupancy count, printed with its width; only `async_fifo` needs a power of 2, 6.7) and memory kind (distributed or block, with the reason) appear in the build report; an arrow between two domains is `G30101 domain_crossing` at the arrow unless the buffer is an `async_fifo`, spelled as an elaborated-instance node in the arrow with its crossing arguments (chapter 3, dataflow row): `a.out -> q: async_fifo#(depth: 16, stages: 2, dst: b)(reset: write_side) on_full block -> b_in;`, where `T` is inferred from the upstream proto ([6.7](6_7_clocks_resets_crossings.md)).

## State machines: `enum` plus `match`, one form

Galena has one way to write a state machine: an `enum` held in a `state`, advanced by `match`. There is no `fsm` block and no `seq { }` block; `model` actions ([6.4](6_4_model_and_impl.md)) are intent, not a second state-machine syntax.

- `seq { }` would be a second state-machine syntax with an implicit state register whose encoding, reset state and stall behaviour are hidden; it also collides with `seq(..)`, the sequence value tests use (`drive w: seq(1, 2, 3);`).
- `enum` plus `match` already gives exhaustiveness and disjointness from the solver, reset from `init`, and the domain rule for free; a missed transition is a non-exhaustive `match` (`G40102 match_not_exhaustive`), not a latent latch.
- The compiler extracts the machine and prints its table in the build report: states, encoding (binary unless the enum declares `onehot` or `gray`, written `enum Tx onehot { .idle, .start, .data, .stop }`; `onehot` is v0.5, [6.15](6_15_v0_cut_and_tiers.md), so in v0 write `enum Tx` or `enum Tx gray`), reset state, every transition with its guard, `others` (where a code that names no state goes, below), unreachable states and states with no exit. An unreachable state is `G40201 unreachable_state`, level `report` under `std.policy` (listed in the report, not a failure; a release policy may raise it): it is an error only when no parameter value makes the state reachable, because a state that is dead for one value of a module parameter (`div == 1` removes `.start`) is legitimate; `#[allow(unreachable_state, because: "..", expires: "..", when: div == 1)]` on the enum waives it for that value only, as one counted Waiver record (chapter 3, 3.2.2). The same table leaves as the `fsm_table` carry ([6.10](6_10_imports_and_exports.md)).

```galena
enum Tx { .idle, .start, .data, .stop }

module uart_tx#(div: pos where div in 1..=65_535)(byte: Stream<u8>, line: out bool) on sys {
    state st: Tx = .idle;
    state tick: wrapping int<0..=div - 1> = 0;  // div cycles per bit; compared by == only
    state bit: wrapping u3 = 0;
    state shift: bits<8> = 0x00;
    tick +%= 1;
    let edge = tick == div - 1;
    match st {
        .idle => { if byte.valid { shift = byte.pop().as_bits(); tick = 0; st = .start; } },   // `tick = 0` after `tick +%= 1`: the last assignment on the path wins
        .start => { if edge { st = .data; } },
        .data => { if edge { shift = shift.shr_logic(1); bit +%= 1; if bit == 7 { st = .stop; } } },   // `bit` reads as it was before this edge: 8 data bits
        .stop => { if edge { st = .idle; } },
    }
    state line_r: bool = true;                   // idle level; registered, so `line` may be bound to a pin (6.10)
    line_r = match st { .idle => true, .start => false, .data => shift[0:0].bool(), .stop => true };
    line = line_r;
}
```

At `div == 1` `tick` is zero-width and `edge` is true every cycle (decision N14-L701).

Build-report excerpt for this module:

```
fsm uart_tx.st: Tx, 4 states, encoding binary u2, reset .idle
  .idle  -> .start  when byte.valid
  .start -> .data   when edge
  .data  -> .data   when edge and bit != 7
  .data  -> .stop   when edge and bit == 7
  .stop  -> .idle   when edge
  unreachable: none; no-exit: none; others: none
```

Holds (no arm, that is no branch of the `match`, fires, so the state stays) are implicit and not listed; an arm is listed when it moves, or when it names its own state because its actions differ from a plain hold (`.data -> .data` shifts and counts a bit). The table is the `FsmTable` role record carried as `fsm_table`: `{ states: [name], encoding: binary | onehot | gray, reset: name, transitions: [{ from, to, guard }], unreachable: [name], no_exit: [name], others: reset | none }`.

**Unused encodings and the time base of a bus protocol (decisions N14-M224, N14-M226).** A code of the state register that names no state of the `enum` lowers to the reset state under every encoding: the unused codes of a `binary` or `gray` enum whose state count is not a power of two, and (v0.5) every pattern of a `onehot` enum that is not exactly one set bit (all zero, or two or more set). The FSM table of the build report prints the row `others -> <reset state>` whenever such a code exists and `others: none` when none does, and the report prints the width of the added comparison. There is no opt-out in v0 or v0.5 (decisions N14-M224, N14-M226, N14-L700). An exported `bus_proto` is marked `.pin_level` (asynchronous: transaction order and guards only) or `.on_chip` (cycle rules); `speaks` checks cycle rules only on `.on_chip`.

---
Up: [galena index](README.md) | Prev: [6.2 The type spine as galena sees it](6_2_type_spine.md) | Next: [6.4 Model and impl](6_4_model_and_impl.md)
