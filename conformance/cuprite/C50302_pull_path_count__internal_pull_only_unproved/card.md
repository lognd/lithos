Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L595): a net whose every pull is internal (`gpio.in_pu`) is `unproved: pull_case_axis`; it is the board of `C50302_pull_path_count__program_pull`, whose accept side is unchanged.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_pu;
  part sw1: fx_sw2;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net btn: open_drain { u2.pa0 as gpio.in_pu, sw1.p1 }
}
```

Expected: compiles; `cup check` prints `erc:E3 unproved` naming `pull_case_axis`, and the `not checked` line contains `pull_case_axis` once; `--deny-unchecked` refuses.
