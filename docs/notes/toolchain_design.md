# Toolchain design r3: do we need our own build chain, and "our own LLVM"?
Status: current

Up: [docs index](../README.md). Owner direction, 2026-12-13: "I think we need our own tool chain from start to
finish, including linking". Sections 0 to 7 are applied to the spec by ticket PK3D574
([ROWS-T.md](../spec_review/PK3D574/ROWS-T.md); contracts in quartzite 29.5). Section 8 is NOT answered: its
questions are T1 to T7 of [open_questions.md](open_questions.md). The text below is the note as written, unedited.

Status: recommendation, 2026-12-13. Edits no spec text, no code, no git. No gate script was run.
Marks: `[R]` read in the repo today (file named). `[W]` checked on the web today (source named).
`[U]` from memory, NOT verified. `[P]` proposal of this note. Effort is lines of Rust, estimated,
not measured. Repo text read in worktree `.wt\X6J5VT2` where it differs from main.

Read: the repo instructions; quartzite s29 (all), s24.2-24.3, s39 (A3, A4, A6, A10), s41.10/41.10a, s31 (grep);
lithos 14.7 (worktree), 10.2 Toolchain, 10.1 (flash, CI), 14.1 and 14.5 (grep);
decisions_overnight.md and numerics_design.md (all); math_kernels.md (grep only). Not read: lithos
13 beyond grep, galena, the crates.

## 0. Short answer

- Not using the C runtime does not by itself force a toolchain: it removes only crt0, libc and
  libgcc, and N14-L395 already made those first-party. A compiler, assembler and linker are needed
  by any language; ELF and relocation are not "C linkage".
- Three owner constraints together do force most of one: (1) nothing with a notice or copyleft
  obligation may be bundled, so GCC and clang can never ship in a lithos archive; (2) users must
  not hunt for tools; (3) speed must be provable on the linked image, which means mapping loop
  bounds through somebody else's optimiser. Each is solved by owning the path from LIR to image.
- "Our own LLVM": no. What is needed is a narrow, closed-world backend the size of QBE (10^4
  lines), not a general compiler framework (10^6). Section 4.
- Recommendation: first-party from LIR down for firmware (code generator, encoder, linker,
  startup, helpers, image writers); emitted C demoted to a test oracle and an optional backend
  for architectures with no native backend; FPGA flow and debug probes stay reused.

## 1. Facts

### 1.1 Repo today
| # | Fact | Where |
|---|---|---|
| F1 | Stage 6 LIR is "SSA with block parameters (Cranelift's shape), fixed widths, explicit loads and stores", machine-independent. Stage 7 emits C99 for pinned `avr-gcc` / `arm-none-eabi-gcc`; "C is the only backend in v0 and v0.5"; LLVM backend is v1 (31.1.13), wanted "for the hardening lowering and exact control over spills in sequence windows" | s29.1, s29.2, s31 `[R]` |
| F2 | Stage 8 already generates link script, startup and vector table; stage 9 reads the linked image (frames, windows, constant time, stack bound, provenance; WCET from v0.5; AVR exact and straight-line bounds in v0 per ND5). So an ELF reader and a Thumb and AVR instruction decoder with cycle tables are required whatever the backend is | s29.1, s24.3 `[R]` |
| F3 | Instruction-shape promises (lowering contracts, `Q98002 lowering_shape_missed`) "hold at the pinned toolchain only" in v0 | s29.1 `[R]` |
| F4 | Nothing from emission on is cached; every build recompiles every unit, because cc keys cannot be trusted | s29.3 `[R]` |
| F5 | Image bytes are identical only per host platform and per `cc` pin; cross-host identity is not claimed; Windows has no identity gate | s29.3, 10.2, Z3 `[R]` |
| F6 | N14-L395: freestanding link, no libgcc, no compiler-rt, no libc; first-party MIT-0 helpers; stage 9 fails the build on any toolchain archive member | 14.7.1 item 4a `[R]` |
| F7 | N14-L385 and item 5: the C compiler is "installed by the user", "never bundled"; "lithos downloads nothing and has no installer verb"; "no verb reaches the network in v0" (U-D24); a wrong cc is `M00113 toolchain_mismatch` | 14.7.1, 10.2, 10.1 `[R]` |
| F8 | A3 trusts "compiler proper, assembler, linker" as installed; A4 is closed world | s39, 10.2 `[R]` |
| F9 | 41.10a foreign objects (v0 per N14-Q217) are ELF objects and archives with Arm EABI attributes; they may reference `memcpy`, `memset`, `memmove`, `memcmp` and the profile's `cc_support` list (`__aeabi_*`); the header check uses `offsetof` in an emitted C call unit | s41.10a `[R]` |
| F10 | `qz flash` drives SWD and JTAG only in v0; ISP and UPDI are refused (`M00127 flash_port_unsupported`), so the v0 AVR part cannot be flashed by lithos as specified | 10.1 `[R]` |
| F11 | The slice manifest pins `arm-none-eabi-gcc 13.2.1`; `quartzite-emit` holds stages 7-9 | 14.5, 14.1 `[R]` |
| F12 | v0 targets: an STM32G4 part (M4F), an STM32G0 part (ARMv6-M, soft float), ATmega328P; RP2040 first in v0.5 | S1 `[R]` |

### 1.2 Candidate backends (web, today)
| Tool | Licence | Thumb (M0+/M4F) | AVR | Verdict for lithos |
|---|---|---|---|---|
| LLVM / clang | Apache-2.0 WITH LLVM-exception; the exception waives 4(a)(b)(d) only for portions embedded in compiled output, so shipping clang or lld binaries still carries Apache notice terms `[W: llvm-project LICENSE.TXT]` | yes `[U]`, mature | in the default (non-experimental) target list `[W: llvm/CMakeLists.txt main]`; open AVR bugs filed Jan-Feb 2026 `[W: llvm-bugs]` | not linkable (N14-L396 reading of Apache-only); as an external process it equals GCC with a weaker AVR |
| GCC | GPL-3 `[U]`; libgcc under the Runtime Library Exception, which lets the result be conveyed on any terms and states no notice duty `[W: gnu.org gcc-exception-3.1]` | yes `[U]` | yes, the reference AVR compiler `[U]` | external process only; bundling brings GPL source-offer duties; best code quality |
| Cranelift | Apache-2.0 WITH LLVM-exception `[W: crate manifest]` | no: x86-64, aarch64, s390x, riscv64 only `[W: Wikipedia, crate features]`; "no 32-bit Arm" from an unofficial source only | no | out (licence and targets) |
| QBE | MIT `[W: packagers; c9x.me]` | no: amd64, arm64, riscv64 `[W: c9x.me]` | no | out as code (C, wrong targets); the size model to copy |
| TinyCC | LGPL `[W: TinyCC README]` | lists `arm`; Thumb-only M-profile support not stated `[U: believed absent]` | no | out |
| SDCC 4.6.0 (2026-06-22) | compiler GPL, runtime GPL+LE `[W: sdcc.sourceforge.net]` | no | no (8051, Z80 family, STM8, HC08, 6502, PDK) `[W]` | only as a later external cc for 8-bit parts outside AVR |
Also: Rust `compiler-builtins` is `MIT AND Apache-2.0 WITH LLVM-exception AND (MIT OR Apache-2.0)` `[W]`,
so it cannot be copied into images either. `wild` (Rust linker, MIT OR Apache-2.0) targets hosted
Linux only `[W: README]`. lld lists ARM; AVR is absent from its man page `[W]` (source has an AVR
arch file `[U]`). MIT-0 has no notice condition `[W: spdx.org]`; this closes the UNVERIFIED mark
of ND2 and of 14.7.2.

### 1.3 Other tools (web, today)
| Tool | Licence | Note |
|---|---|---|
| probe-rs | MIT OR Apache-2.0 `[W: docs.rs]` | CMSIS-DAP, ST-Link V2/V3, J-Link `[W: probe.rs]`; G4, G0, RP2040 target rows not confirmed `[U: believed present]`; AVR `[U: believed absent]`; licences of its USB dependencies not checked |
| avrdude | GPL-2.0 `[W: GitHub]` | external process only |
| OpenOCD | GPL-2 `[U]` | external process only |
| yosys | ISC, notice must stay in copies `[W: COPYING]` | external; ISC is not on the shipped list (open in 14.7.1) |
| nextpnr, icestorm | ISC `[W: Debian records]` | external |
| prjtrellis | MIT per a third-party table only `[U]` | external |
Not checked: where pinned GCC builds for all three hosts can be fetched (Arm GNU Toolchain, any
AVR build), Renode, Capstone, Berkeley TestFloat, the `object` and `gimli` crates, UF2.

## 2. What an external C compiler costs (analysis of the facts) [P]

| Cost | With pinned gcc or clang | With a first-party backend |
|---|---|---|
| Licence | cannot be bundled (GPL or Apache notices); must stay user-installed or user-fetched | nothing external in a firmware build |
| Ease | two toolchains (arm, avr) at an exact hash on three hosts; the AVR one has no single publisher `[U]`; `M00113 toolchain_mismatch` is the first thing a newcomer meets | install lithos, build |
| Helpers | the compiler decides which helper symbols it calls (division, 64-bit shifts, struct copies, soft float, AVR prologue and jump-table helpers `[U]`); the set moves with the version; every one must exist first-party under the compiler's names (F6) | the set is ours, closed, known at LIR |
| Timing proof | loop bounds and call targets proved at stage 4 must be mapped through `-O2` (unrolling, tail merging, switch tables); this is the known hard part of WCET tooling `[U]` | the backend emits the block map itself; bounds carry over by construction |
| Shapes | sequence windows, constant time, hardening and one-store promises are hoped for, then checked (F3) | emitted on purpose, then checked |
| Determinism | per host, per pin (F5); no cache (F4) | pure function of inputs on every host; object cache becomes safe |
| A3 | the whole of gcc, gas and ld is assumed | the assumption shrinks to our backend, cross-checked by stage 9 |
| Code quality | best available, free | ours to earn; the main risk (section 6) |
| Debug info | DWARF comes free from `#line` | we write the line table and static-object symbols |

## 3. Decision per component [P]

| Component | Decision | Effort | Risk | Notes |
|---|---|---|---|---|
| Driver and orchestration | build (already `qz build`) | 1k | low | no make, no cmake; one process; tool lookup only for reused tools |
| Code generator, Thumb (ARMv6-M, ARMv7E-M, FPv4-SP) | build, v0 slice | 6k-9k | medium: code quality | instruction selection on LIR, linear-scan allocation, frames, AAPCS only at exports and externs; Cortex-M handlers are plain functions `[U]`, which keeps it small |
| Code generator, AVR | build, after the Thumb slice | 6k-10k | medium-high | 8-bit legalisation of 16/32-bit values, three address spaces, ISR prologues; proved value ranges let us narrow widths where a C compiler cannot |
| Code generator, RV32IMAC | defer | 4k-6k | low | covers RP2350 RISC-V cores and ESP32-C class `[U]` |
| Emitted C + external cc | build small, test-only in v0; product backend only by a later decision | 2k-3k | low | differential oracle (LIR interpreter vs C on host vs native on an emulator); later the way to reach Xtensa, 8051, STM8 with a user-installed compiler, graded under A3 as today |
| Instruction tables (`mc`): decode, encode, cycles | build; decode is already required (F2) | 3k-4k both ISAs | medium: common-mode error with stage 9 | one table drives encoder, decoder and stage 9; checked against an independent disassembler in a test-only harness, exhaustively for all 2^16 16-bit encodings |
| Textual assembler | defer; profile `lower <arch> asm` bundles are written as instruction lists parsed by `mc` | 1k | low | no GNU `as` syntax; assembled foreign objects stay the user's (41.10a) |
| Linker and image layout | build | 3k-4k, +1k-2k foreign ELF import | medium on foreign import | static only: no dynamic linking, TLS, PLT, GOT, C++; layout comes straight from the 24.1a region tables, so the link script disappears as an artefact; writes ELF, Intel HEX, raw binary, UF2, map. Foreign `.o` and `.a` need an ELF and archive reader, EABI attribute check, a named relocation subset and Thumb range veneers; an unsupported relocation is a refusal by name |
| Startup and vectors | build (already generated, F2) | under 1k | low | written in LIR with three intrinsics (set stack pointer, mask, vector table data) |
| Runtime helpers | build first-party (decided, F6) | 1k integer and mem, 2k-3k soft float | medium: soft-float correctness | written as `std` laws so the proof, cost interval and stack machinery apply; also exported under the AEABI names for foreign objects (F9); tested against a test-only reference suite and host IEEE |
| Debug info | build minimal: DWARF line table + static objects; locals later | 1k-2k | low | keeps "a stock debugger steps `.qz` source" (s29.1) |
| Flash and debug probe | reuse probe-rs for SWD (linked under its MIT arm if its dependency licences pass, else as an external process); build first-party serial bootloader (ATmega328P boards), UF2 copy (RP2040), later ST ROM bootloader | 1k-2k | medium: USB dependency licences, Windows drivers | avrdude and OpenOCD only as user-installed fallbacks for ISP and unusual probes; closes F10 for the common AVR board |
| FPGA flow | reuse yosys, nextpnr, ecppack, icepack, vendor tools as external processes; never build | 0 | low technically; ease is the cost | own synthesis and place-and-route would each exceed everything above |

Sum for the Thumb slice: about 15k-22k lines; AVR adds 8k-12k. The C path would itself need an
emitter (3k-5k), the cc pin machinery, the gcc helper set and flow-fact recovery through `-O2`,
and would still leave rows 1, 2, 4 and 6 of section 2 open.

## 4. What "our own LLVM" would really require [P]

LLVM is seven things. What lithos needs of each:
| LLVM part | Needed by lithos | Why it is small here |
|---|---|---|
| A stable multi-language IR | LIR, one producer, versioned as a contract | closed world: no recursion, static call graph, bounded loops, no heap, no unwinding, no PIC |
| Dozens of optimisation passes | six to eight on LIR: inlining, constant and range propagation (ranges are already proved), dead code, CSE, strength reduction, loop-invariant motion, width narrowing, peephole | const evaluation already ran at THIR; laws are straight-line |
| About twenty targets | Thumb, AVR, later RV32 | three ISAs cover every MCU on the roadmap except Xtensa and legacy 8-bit |
| Assembler, disassembler, object writers | `mc` tables; one object format | decoder exists for stage 9 anyway |
| Linker | static image layout | section 3 |
| Debug info, sanitizers, LTO, JIT, C++ ABI | line table only | whole program is always visible |
| Runtime library | helpers as laws | decided |
A general framework (other front ends, a stable textual IR for third parties, plug-in passes,
hosted targets) is not recommended at any tier: it is decades of work and buys lithos nothing.
Each new ISA costs about 5k-10k lines plus a sourced cycle table; that is the true marginal price.

## 5. Staged path and the boundaries to fix now [P]

Three contracts, fixed before any backend code; everything below them is replaceable.
1. **`LIR@1`** (the boundary that matters). SSA with block parameters; integer and float values
   typed by width and class only; every operation total (wrap, saturate or trap is spelled, no
   undefined behaviour); float operations strict IEEE with no contraction; loads and stores carry
   address space and access class (plain, volatile, MMIO single-store); calls direct or over a
   closed target set; intrinsics for mask, wait, stack pointer and barrier. Side tables are part
   of the contract, not comments: loop trip bounds, value ranges, sequence-window and
   constant-time regions, context id, source span. It has a canonical text form, a verifier and a
   reference interpreter; the interpreter is the meaning, and every backend is tested against it.
2. **`Obj@1`**: sections with region class, symbols, relocations, the block map and the carried
   side tables. The native backend writes it; foreign ELF is imported into it.
3. **Image + annotation**: ELF plus the annotation record stage 9 reads. Stage 9 never learns
   which backend ran.
Backends implement one interface, `LIR@1 -> Obj@1`: `native(<arch>)` and `cc(<pin>)`.

| Step | Content | Gate to pass |
|---|---|---|
| T0 | spec rows; `LIR@1` text form, verifier, interpreter; corpus of LIR cases with interpreter results; encode and decode vectors; link cases (tests before code) | grimble models updated; corpus red |
| T1 (v0 slice) | `mc` Thumb; native Thumb for the G4 part; linker; startup; ELF and line table; SWD flash; test-only C emitter as oracle | slice image runs; native equals interpreter on the corpus; cycle ratio against the hand-C baseline (N2) inside the owner's number |
| T2 (v0) | ARMv6-M subset, integer and soft-float helpers (G0); serial-bootloader flash; `mc` AVR decode and cycle table (needed for ND5 anyway) | soft-float suite; provenance check passes with zero third-party objects |
| T3 (v0, after T2) | native AVR | AVR exact timing proved on our own code |
| T4 (v0.5) | foreign ELF import polish, UF2 and RP2040 boot stage (first-party, MIT-0), whole-context WCET, object cache | cross-host identical image bytes |
| Later | RV32; `cc` backend as a product for other architectures; locals in debug info | owner decision each |
Fallback: if T1 misses the cycle-ratio gate, the `cc` backend is promoted behind the same
`LIR@1 -> Obj@1` interface and only the code generator is external; linker, helpers, startup and
stage 9 stay first-party. Nothing built in T0-T2 is thrown away.

## 6. Risks [P]

| Risk | Size | Answer |
|---|---|---|
| Native code slower than gcc `-O2` | the main one; first versions of small backends are typically well behind `[U]` | measure from T1 on the N2 baseline; ranges and closed world recover part; fallback above |
| Backend bug ships wrong code | every compiler has them | interpreter as oracle, LIR fuzzing, emulator and on-target back-to-back runs, stage 9 |
| Encoder and stage-9 decoder share one wrong table row | common-mode, invisible to both | independent disassembler and emulators in test-only workspaces (their licences stay out of the product) |
| Soft-float errors | medium | exhaustive 16-bit and sampled 32-bit runs against host IEEE; laws carry proofs |
| Scope creep toward a general compiler | medium | section 4 rule; no IR stability promise to third parties |
| probe dependency licences fail the shipped list | unknown `[U]` | external-process fallback; first-party CMSIS-DAP later |

## 7. Spec changes (for a later numbered decision row; none made here) [P]

- s29.1 stage 7 becomes "select and encode (native), or emit C (cc backend)"; stage 8 "link" is
  first-party and reads region tables, not a generated script; "Stage 7 by tier" and s31.1.13
  (LLVM backend, v1) are replaced by the native backend tiers; the debug-mapping rule names our
  line table; lowering contracts hold by construction on native targets in v0.
- s29.2 adds the `LIR@1` contract (totality, side tables, interpreter as meaning); the "C" bullet
  becomes the `cc` backend bullet. s29.3: `cc(tu)` and `link` rows change; an object cache may
  be admitted earlier since keys are ours; the determinism paragraph may claim cross-host bytes.
- s24.2, s24.3: startup in LIR; frame sizes come from the backend and are re-read by stage 9.
- s39: A3 splits into "lithos backend, cross-checked by stage 9" and "pinned cc" (cc backend only).
- s41.10a: the `offsetof` header check needs a C compiler. Without a `cc` pin it has to read the
  object's DWARF, or the layout grades `assumed`. Name the relocation subset the linker accepts
  and a refusal code for the rest (number from the registry wave).
- lithos 10.2 and 14.5: `[toolchain].cc` becomes optional (cc backend and foreign header check
  only); the slice manifest drops it. 10.1: `qz flash` gains the serial-bootloader and UF2 ports.
- 14.7.1: item 5 no longer calls the C compiler the tool "no firmware build exists without";
  check 6 (provenance) holds by construction on native builds. 14.1: `quartzite-emit` splits into
  `quartzite-mc`, `quartzite-native`, `quartzite-link`, `quartzite-rt` (MIT-0), `quartzite-flash`,
  with `LIR@1` exported from `quartzite-mid`; new IC blocks for `LIR@1` and `Obj@1`.
- Decisions L3 and Z3 of decisions_overnight.md are superseded in part; L4, ND5, ND12 and ND13
  get easier and do not change.

## 8. Questions only the owner can answer

1. Performance gate: what cycle ratio against gcc `-O2` hand C is acceptable for v0 (this note
   suggests 1.5, then 1.2 at v0.5), and does a miss promote the cc backend or delay the release?
2. May one explicit verb fetch pinned external tools from their publishers (FPGA flow, optional
   cc, probe tool)? That reverses "lithos downloads nothing" (U-D24) for that verb only. Without
   it the FPGA flow stays a manual install whatever is decided here.
3. Flash: may `qz` link probe-rs under its MIT arm if its dependencies include ISC, Zlib, BSD or
   Unicode licences (the open list question of 14.7.1), or must it stay an external process?
4. May ATmega328P arrive after the Thumb slice (T3), or is AVR needed in the first slice, which
   would mean the cc backend with a user-installed avr-gcc for a while?
5. Is emitted C a product feature (other architectures, users who want to read C) or a test oracle
   only?
6. Should cross-host identical image bytes become a stated guarantee once the chain is ours?
7. Host simulation without a host C compiler means the LIR interpreter is the default `sim`
   engine (slower). Acceptable, with a host cc as an optional accelerator?

## 9. Not verified

- Every `[U]` above. In particular: Thumb-only support in TinyCC, lld AVR, probe-rs target rows
  and dependency licences, GCC and OpenOCD licence texts, prjtrellis, where pinned GCC builds can
  be fetched, the helper symbols gcc emits on AVR, Cortex-M handler convention, and all effort
  figures (estimates from the size of comparable small backends, nothing measured).
- Cranelift's lack of 32-bit Arm rests on its feature list plus one unofficial statement.
- No code was written or run. The crates were not inspected. Gate scripts (`_work/`) were not run.
