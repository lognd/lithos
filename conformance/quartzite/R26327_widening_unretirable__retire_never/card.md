### R26327 widening_unretirable
Status: current

Rule: R26327 widening_unretirable. A term written `retire: never` is never closed (4.6). Slice 3 wave W8.

Refusing source (`refuse/src/main.qz`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: never }
```
Fix (`accept/`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: sim }
```
