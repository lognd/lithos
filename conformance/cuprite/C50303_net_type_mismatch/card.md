### C50303 net_type_mismatch

Status: current

Rule: a declared net type that no member's facet drive model can produce (E3; 7.19 first board, edit `net led_a: push_pull`) (cuprite 7.3, 7.5 E3). Layer: cuprite stage 5 (ERC and board publish).

Refusing source (`refuse/src/board.cup`):
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  power_mode run;
  part d: fx_od;
  part c: fx_in;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_p1.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: push_pull { d.o, c.i, r_p1.p2 }
}
```
Expected: `C50303 net_type_mismatch` at `src/board.cup:13:7`.

Fix (`accept/`): declare the net `open_drain`, the type of its only driver `d.o`.

The workspace is the accept workspace of `C50302_pull_path_count` (fixture facets `fx_od`, `fx_in` of `_fixtures/pkgs/lib.fx`).

Test:
```toml
schema = 1
code = "C50303"
slug = "net_type_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:7"
message_contains = ["n", "open_drain"]
witness = {}
[accept]
allow = []
```
