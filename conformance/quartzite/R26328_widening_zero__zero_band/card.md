### R26328 widening_zero
Status: current

Rule: R26328 widening_zero. An authored band of zero width widens nothing (4.6). Slice 3 wave W8.

Refusing source (`refuse/src/main.qz`):
```quartzite
unmodelled eps { d: delay on v = band(+-0us) source("rig note") retire: sim }
```
Fix (`accept/`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: sim }
```
