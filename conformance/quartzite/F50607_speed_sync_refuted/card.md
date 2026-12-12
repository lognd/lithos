### F50607 speed_sync_refuted
Rule: the `speed_sync` row is refuted: a mode outside the row's `in_modes` list drives the pump speed inputs (N14-F21; the other leg is the one driving port dormant in a mode the row names) (6). Layer: quartzite proving step as the prover of the fluorite `speed_sync` row (fluorite-owned, CANON K65; stage digit fluorite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
mode pumping entry { on .defrost -> defrost; }
mode defrost { on .done -> pumping; }
let tim3 = board.tim3.take(at: 25kHz +/- 1%, count: .edge, break: .outputs_disabled);
let pumps = tim3.ch(1).pwm(out: board.pump_pwm);      // net pump_pwm feeds the speed inputs of p2 and p3
task pump_ctl(cmd: Latest<pct<u16>>) { let d = cmd.get() orelse return; pumps.duty(d) commit at tim3.update; }
run pump_ctl(pump_cmd) every 10ms deadline 10ms budget 50us;
```
Fix (`accept/`): write `dormant [pump_ctl];` in `defrost` (`mode defrost { dormant [pump_ctl]; on .done -> pumping; }`), so only `pumping` releases `pump_ctl` (its channel keeps its last duty in `defrost`, 20.6).

Test:
```toml
# board: chiller_a + fluorite:twin_pump.speed_sync.loop.p2 in_modes [pumping]
schema = 1
code = "F50607"
slug = "speed_sync_refuted"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:6"
message_contains = ["speed_sync", "defrost"]
witness = {}
[accept]
allow = []
```
