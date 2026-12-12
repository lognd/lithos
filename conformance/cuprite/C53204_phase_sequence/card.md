Status: current

Rule: Mate check (7.2, 7.9): three-phase sequences agree at every mate; `seq: .acb` meets `seq: .abc`.

Refused, `C53204 phase_sequence`: `port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .acb,` (src/system.cup)

Fix: `port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,` (src/system.cup)
