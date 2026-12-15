# bldc_esc

A three-phase BLDC motor controller: the design of the first planned vertical slice
(`docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md`).

**The toolchain cannot check this whole project today.** The board's netlist forms and the
firmware binds to it; the program itself is not checked yet.

```
cup check
cuprite:esc_a@r1: not checked: erc, mech, plant, require, testpoint
cuprite:esc_a@r1 -> .lithos/run/board/cuprite/esc_a@r1.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`cup check` reads the parts, ports, nets, rails, references, identity straps and power modes into
`board_netlist`, with each sense chain's stages and ADC pin and the list of rules not run on it
(`unchecked`). No rule, requirement or plant of the board is checked.

`qz check` without that file stops at `R26003 subject_unresolved`. With it, it finds the MCU
(the `boot mcu` line of the board) and its facts, and stops with exit 3:

```
check: 0 error, 0 report; exit 3
qz: not built: firmware/esc.qz:23:11: `board` is not built by this toolchain: the value `board.tim3.count(per_rev: 4096)`; this toolchain reads `board.reset_cause`, a PWM take, a converter take or a channel read here
  = note: a limit of this toolchain build; the workspace may be valid as written
```

```
lithos.toml                        the only workspace manifest, with the policy ceilings
board/esc_a.cup                    the board (cuprite), its requirements and its plant model
firmware/esc.qz                    the program: current loop, regen clamp, claims
firmware/prelude.qz                constants and helper functions
firmware/tests/current_step.qz     a simulation test: a 0 A to 5 A current step
pkgs/lib.{st,ti,example,generic}   part facets for the board, each a package with its own lithos.toml
pkgs/lib.{st,arm}                  chip facts for the firmware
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

- The facet and fact files under `pkgs/` are the toolchain's test fixtures: illustrative values,
  not datasheet data. Replace them before using a part.
- The board listing is partial: see the `not in this listing yet` comment in `esc_a.cup`.
- No `lithos.lock`, operator key, PCB layout, rotor model or bench data.
- The `<..>` hashes and key in `lithos.toml` are placeholders.
