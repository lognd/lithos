# 6.0 A first design: blink on the kit board
Status: current

Up: [galena, chapter 6](README.md) | Prev: none | Next: [6.1 Thesis](6_1_thesis.md)

Decision GA-51. One file, one LED, no authored board. Every form used here is defined later in the chapter; the right-hand column of the table says where. What exists today is stated at the end: read it before buying a board.

```galena
use cuprite:kit.lattice.ecp5_evn@1.board_netlist as board;     // the kit's board package (6.15, Boards): the FPGA part, the oscillator band, the nets
use cuprite:kit.lattice.ecp5_evn@1.pin_map as pins;            // read by the generated pin file; the design names no pin

carry interface: Interface role value {                        // the pins this design asks for; names are the package's net names
    osc:     in bool  { io_standard: .lvcmos33, role: .clock },
    btn_rst: in bool  { io_standard: .lvcmos33, role: .reset },
    led0:    out bool { io_standard: .lvcmos33, drive: 8mA },
} source "Lattice ECP5 evaluation board user guide";

fabric { clocks: { sys: { from: board.osc, buffer: .global } },                                  // one clock domain, straight from the board oscillator
         reset:  { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
         target: lattice.ecp5@0 }

const half = (500ms).cycles_in(sys, .up);                      // clock cycles in half a second, from the oscillator band the board carries

module blink(led: out bool) on sys {
    state n: wrapping int<0..=half - 1> = 0;                   // a register that counts 0 .. half - 1 and wraps
    state lit: bool = false;
    n += 1;
    if n == half - 1 { lit = not lit; }                        // toggle twice a second: a 1 Hz blink
    led = lit;                                                 // a pin-bound output is driven by a register (6.10)
}
inst b = blink(led: board.led0);                               // file level: this instance is part of `top`
```

| Line | What it is | Section |
|---|---|---|
| `use cuprite:..board_netlist as board` | galena authors no pin, bank or oscillator number; they arrive as carries from a cuprite board. `board.<name>` reads a net of that board | [6.10](6_10_imports_and_exports.md) |
| `carry interface` | the design's pin demands, one record per field. On a kit board a field binds to the net of the same name (`osc`, `btn_rst`, `led0` .. , `btn0` .. , `uart_tx`, `uart_rx`, `j<n>_<position>`; cuprite 7.3b) | [6.10](6_10_imports_and_exports.md), Kit board packages bind by name |
| `fabric` | clocks, resets and the target kit; `sys` is the clock domain every `on sys` names | [6.7](6_7_clocks_resets_crossings.md) |
| `(500ms).cycles_in(sys, .up)` | a compile-time count from the domain's frequency band, so the source holds no clock frequency and a board change re-derives it | [6.7](6_7_clocks_resets_crossings.md), Domain frequency |
| `module`, `state`, `inst` | a hardware unit, a register, an instance | [6.3](6_3_module_inst_state_protocols.md) |

**What `top` is.** `top` is not a module anyone writes. Every file-level `inst`, `let` and arrow is a member of an implicit module whose name is the workspace `top` key (default `top`); the design's subject is `galena:<design>`, `<design>` being the manifest's `[galena] design` name (`top` in lithos 1.3). So `galena:top.interface` is this file's `carry interface`, and `inst b` above is `top.b` ([6.3](6_3_module_inst_state_protocols.md), file-level items).

**The IO standard is checked.** Each `io_standard` must be legal at the supply rail of the bank its pin sits in (`vccio<bank>` in the board package). `.lvcmos33` above stands for the value the package's rails admit; the package is not written yet (cuprite 7.3b), so this text does not know it. A wrong value does not build: `G90105 constraint_unsupported`, note `bank_vccio`, prints the bank, its rail and the standards legal there ([6.15](6_15_v0_cut_and_tiers.md), Bank IO standard).

**Build.** In the workspace root (a `lithos.toml` with one galena member; lithos 1.3 shows the manifest, `[galena] design = "top"`):

```
lithos check        # every check that needs no place-and-route run; writes the interface carry the board reads
gln build           # emits SystemVerilog, runs the kit's flow, writes impl_result and the bitstream
```

`gln build` runs three engines as processes: Yosys (synthesis), nextpnr (place and route) and `ecppack` (bitstream packing) ([6.9](6_9_build_report_and_ledger.md), The implementation flow). Lithos does not ship or install them (lithos 10.2: engines are never vendored). Each is an executable on `PATH` under its pinned id (`yosys`, `nextpnr-ecp5`, `ecppack`), and `lithos update engine:<id>` writes its version and sha256 into the `[engines]` section of `lithos.lock`. A lock with no line for an engine is `M00120 engine_missing`; a line whose executable is not installed is `M00122 program_missing`. Tests (`gln test`) need no external engine: the simulator is the toolchain's own IR evaluator ([6.9](6_9_build_report_and_ledger.md), decision GA-55). The three flow engines carry their own licences, which lithos neither bundles nor redistributes; an engine whose licence fails the family rule is never a default (lithos 14.7; licences UNVERIFIED in r3, decision GA-56).

**Programming the board.** v0 has no verb that loads a bitstream on a part; a `gln` configure verb is v1 ([6.15](6_15_v0_cut_and_tiers.md), Release; decision Q29). The bitstream is a store blob named by its hash in the `impl_result` carry ([6.9](6_9_build_report_and_ledger.md)). Loading it is a bench step outside the lithos flow, done with the board vendor's programmer or any loader the board's user guide names; lithos pins, runs and checks none of them, and no ledger row says the image is on the part.

**What exists today.** Kits: Lattice ECP5 and iCE40 UltraPlus only, on the open flow ([6.15](6_15_v0_cut_and_tiers.md)); no Xilinx, Intel or Gowin kit. Lattice only through 0.x. No soft CPU before v1: quartzite has no profile whose program sits on a fabric bus (`Q07009 hardware_absent`, quartzite s17). No bidirectional or open-drain pin, so no I2C, SD or SDRAM from fabric in v0 (v0.5, 6.15). The two kit board packages are named with their net names in cuprite 7.3b and are not written yet; any other board needs a cuprite stub board with an FPGA part facet (cuprite 7.2).

**iCE40 UltraPlus breakout board.** The same file with `kit.lattice.ice40up_brk@1` in the two `use` lines, `target: lattice.ice40up@0` and no `drive:` key (the kit refuses every `drive` demand, 6.15). A board with no reset button takes the kit's power-on reset, `sys_rst: { from: power_on, sync: sys, stretch: 16cycles }` ([6.7](6_7_clocks_resets_crossings.md), Reset sources), and drops the `btn_rst` field. With no board oscillator, the clock is the kit's on-die oscillator, `sys: { from: kit.hfosc(div: 4), buffer: .global }`, and the `osc` field is dropped ([6.7](6_7_clocks_resets_crossings.md), Clock sources).

Next: the `uart_tx` state machine in [6.3](6_3_module_inst_state_protocols.md), then the crossing table in [6.7](6_7_clocks_resets_crossings.md).
