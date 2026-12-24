Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.3 Pulls, 7.5 E3): a pull path is a pull whose direction leads to the net's released level. Drivers that only pull low release the net high, so an internal pull-down is no pull path and the net is refused.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od;
  part u: fx_mcu_af;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d.gnd, u.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u.vdd, d.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d.o, u.pa0 as gpio.in pull(down) }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the cause naming released level `high` and `u.pa0`. Accept: `pull(up)`. Today's code passes the refuse side (red until the code lands).
