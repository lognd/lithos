# bldc_esc

A three-phase BLDC motor controller: the design of the first planned vertical slice
(`docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md`).

**The toolchain cannot check this project today.** It is here to read.

```
qz check
R26003 subject_unresolved: ..
  --> firmware/esc.qz:1:5
  = note: `use cuprite:esc_a@r1.board_netlist`: no carry at `derived/cuprite/esc_a@r1.board_netlist.lart`, ..
check: 1 error, 0 report; exit 1
```

`qz check` and `qz build` read the manifest and stop there, so no source below is checked by
running them on this project. The board netlist the firmware imports does not exist in the tree:
`cup check` forms netlists only for boards of facet parts and refuses this one as not built. The
fix line's `git checkout` has no file to restore.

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

- `pkgs/` holds only part of what the board imports. The facet files are the toolchain's test
  fixtures (illustrative values, not datasheet data). Not yet written in `lib.example`:
  `vin_hdr`, `enc_hdr`, `cap_470u_35v`, `gate_driver_hb_60v`, `reverse_block_40v`,
  `res_2r2_50w`, `r_100k_0603_0p1pct`, `r_10k_0603_0p1pct` and `r_10k_0402_1pct`.
- The board listing is partial: see the `not in this listing yet` comment in `esc_a.cup`.
- No `lithos.lock`, operator key, PCB layout, rotor model or bench data.
- The `<..>` hashes and key in `lithos.toml` are placeholders.
