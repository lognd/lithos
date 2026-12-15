# bldc_esc

A three-phase BLDC motor controller: the design of the first planned vertical slice
(`docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md`).

**The toolchain cannot check this whole project today.** The board's netlist forms; the firmware
is not checked yet.

```
cup check
cuprite:esc_a@r1: not checked: erc, mech, plant, require, sense_chain, testpoint
cuprite:esc_a@r1 -> .lithos/run/board/cuprite/esc_a@r1.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`cup check` reads the parts, ports, nets, rails, references, identity straps and power modes into
`board_netlist`. No rule, requirement, sense chain or plant of the board is checked.

`qz check` without that file stops at `R26003 subject_unresolved`. With it, it stops at two
`Q07009 hardware_absent`: `[dependencies]` has no architecture package for the MCU, and the board
listing has no `boot mcu` line, so the netlist names no MCU for the program.

```
lithos.toml                        the only workspace manifest, with the policy ceilings
board/esc_a.cup                    the board (cuprite), its requirements and its plant model
firmware/esc.qz                    the program: current loop, regen clamp, claims
firmware/prelude.qz                constants and helper functions
firmware/tests/current_step.qz     a simulation test: a 0 A to 5 A current step
pkgs/lib.{st,ti,example,generic}   part facts, each a package with its own lithos.toml
```

## How the design is refined

The sources record what is known and how it is meant to be tightened:

- `require .. at assumed source ".."` in the board: a limit that rests on a stated source and
  waits for a proof, a test or a measurement;
- `proved_by quartzite:esc.current`: the firmware unit that has to discharge a board requirement;
- `unmodelled rel_eps { .. retire: twin | bench(..) | proof }` in the program: each error the
  model leaves out, its band and the step that is to replace it;
- `variant release within(rel_eps)`: the release is stated relative to those bands.

## What is missing

- The facet files under `pkgs/` are the toolchain's test fixtures: illustrative values, not
  datasheet data. Replace them before using a part.
- No architecture package in `[dependencies]`.
- The board listing is partial: see the `not in this listing yet` comment in `esc_a.cup`.
- No `lithos.lock`, operator key, PCB layout, rotor model or bench data.
- The `<..>` hashes and key in `lithos.toml` are placeholders.
