+++
id = "01M9PB87P5NB2BY9W6DEG8JNAW"
title = "regolith-sym: canonical Expr, d, subst, cancel, ad_forward, Euler-Lagrange, Hamilton, Legendre, first-order, linearize, fuel (T12, IC-SYM)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-13T00:01:13Z"
updated = "2026-12-13T00:40:30Z"
scope = ["crates/regolith/regolith-sym/**"]

[[acceptance]]
text = "cargo test -p regolith-sym passes: derivative rules, canonical form, R26339 dynamics_algebraic_loop, R26340 sym_fuel_exceeded unit exits, residual containment property on pendulum and cart-pole"
bound = true
+++
