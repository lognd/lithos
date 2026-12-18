# bldc_esc

A three-phase BLDC motor controller: the design of the first planned vertical slice
([first vertical slice](../../docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md)).

`qz build` produces the firmware image; much of the design is carried but not checked or lowered.
No claim of correctness or safety follows from a green build. The commands below were run on a
copy of this directory. In the transcripts `N` stands for the count of `erc` rows and the `erc:E<n>` names listed may differ from yours: both change as electrical rules are built. In the transcripts `N` also stands for the number of checks not run (it grows as checks are added); yours may differ.

```
cup check
cuprite:esc_a@r1: not checked: erc:E10, erc:E11, erc:E12, erc:E13, erc:E14, erc:E15, erc:E16, erc:E19, erc:E2, erc:E20, erc:E25, erc:E26, erc:E5, erc:E6, erc:E8, mech, plant, pull_path, pull_rise_time, pull_sink_limit, pull_supply_budget, rail_source, require, testpoint
cuprite:esc_a@r1: unchecked claims: 10 require rows, 12 other rows, and N erc rows; none of them changes the exit code
cuprite:esc_a@r1 -> .lithos/run/board/cuprite/esc_a@r1.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`cup check` reads the parts, ports, nets, rails, references, identity straps and power modes into
`board_netlist`, with each sense chain's stages and ADC pin and the list of rules not run on it
(`unchecked`). No rule, requirement or plant of the board is checked.

`qz check` binds the program to that netlist, reports the facts it derived (PWM, ADC, sense chains,
encoder count, the three built `fn`s) and ends:

```
carried, not lowered: layout, plant
check: 0 error, 0 report; exit 0
```

`qz build` ends with exit 0 and writes `derived/quartzite/firmware/@default.elf` (18628 bytes):

```
build: 0 error, 0 report; exit 0
unchecked claims: 1 require, 1 progress, 1 variant claims are read, not proved; 4 observed names, 3 resolve to nothing in the program or the board (no Plant@1 carry is read, so none is refused): duty_abc, fault, i_dq; 1 evidence names are not checked; none of them changes the exit code
not a release input: N checks not run
```

`qz check` prints the same `unchecked claims` line on stderr; it does not change the exit code.

Not checked or not lowered:

- Some checks are not run (the count changes per build; among them `stack_bound`, `require`, `unmodelled`, `variant`, the
  `sense_chain.*` hazards, `lock`, `package_hash`), so the build is not a release input.
- The board layout and the plant model are carried, not lowered.
- The cycle rows for `smull` and `smlal` are not verified against the ARM technical reference
  manual text.
- No hardware run is recorded.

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
