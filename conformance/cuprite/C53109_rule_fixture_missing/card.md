Status: current

Rule: Rule-pack load (7.5): every rule of a rule pack carries both an `expect pass` and an `expect fail` fixture.

Refused, `C53109 rule_fixture_missing`: `rule cap_size_min per part(generic.capacitor) {` (src/org_rules.cup)

Fix: `expect pass { board p rev a { part c1: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 1206 } } }` (src/org_rules.cup)
