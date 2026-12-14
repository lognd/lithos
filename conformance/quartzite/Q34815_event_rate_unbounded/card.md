### Q34815 event_rate_unbounded
Rule: an external-edge or event-domain `source` (`domain angle(..)` or `domain speed(..)`) without `max_rate` (20.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source crank: event(board.tim2.capture) domain angle(marks: 60, gap: 2) on .storm -> escalate;
task injection(crank: event) { }
run injection(crank) at angle 10deg before tdc budget 40us;
```
Fix (`accept/`): write `rate ..=7000rpm` before `on .storm` on the `source` line (fixture board variant with `tim2`).

Test:
```toml
schema = 1
code = "Q34815"
slug = "event_rate_unbounded"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["crank", "max_rate"]
witness = {}
[accept]
allow = []
```
