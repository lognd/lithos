### R26324 eps_unaccounted
Status: current

Rule: R26324 eps_unaccounted. A `variant` names a set no `unmodelled` item declares (4.6). Slice 3 wave W8.

Refusing source (`refuse/src/main.qz`):
```quartzite
variant slow within(slow_eps);
```
Fix (`accept/`):
```quartzite
unmodelled eps { d: delay on v = band(1us..=2us) source("rig note") retire: sim }
variant slow within(eps);
```
