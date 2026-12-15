### R26327 widening_unretirable
Status: current

Rule: R26327 widening_unretirable. An authored `retire: closed(derived)` is written by the compiler, never by hand (4.6). Slice 3 wave W8.

Refusing source (`refuse/src/main.qz`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: closed(derived) }
```
Fix (`accept/`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: sim }
```
