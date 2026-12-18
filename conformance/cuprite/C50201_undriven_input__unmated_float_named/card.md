Status: current; red until T6 (E2)

Rule: E2 (decisions N14-L597, Q559): a connector pin is the mated cable's driver; with the connector unmated and no pull, the net floats. At board scope this is not a refusal; the `not checked` line names it.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part l: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  unused { j3.1, j3.3 }: nc;
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net sig: push_pull { l.i, j3.2 }
}
```

Expected: compiles; `not checked` line contains `unmated_float:j3`; the note `unmated: j3 (sig): far-end levels not checked; floats when unmated: sig` is printed; `--deny-unchecked` refuses.
