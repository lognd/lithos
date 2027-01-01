# 40.4 Cross-checks

Status: current

- **X1, AD against finite differences (every build).** For column `j`: `D_h = (f(z0 + h e_j) - f(z0 - h e_j)) / 2h` in `Outward`, `h_j` chosen per column to balance truncation against the enclosure width, starting from `2^-20 rad_j`. The tolerance needs no third derivative: `tau_j = 2 |D_h - D_2h| + w_j` (the two-scale estimate of the `h^2` term with margin 6x). It is not rigorous, so a miss reruns at `h/4` and, if it persists, is an **internal compiler error** ("AD/FD disagreement suspected", with a reproducer): never the user's error, never waivable, no `Q` code. The report prints `tau_j` as the smallest refutable AD error. X1 guards the compiler, not the model: AD and FD read the same `f` through the same evaluator.
- **X2, closed-loop simulation (host tier; v1).** The nonlinear `x' = f(x, -K x)` against `x' = (A - B K) x` from the corners of the box shrunk to 10% and from the boundary of the invariant set `E`, compared in the Lyapunov norm of 34.4 item 10; a gap over the bound is `Q26307 model_closed_loop_gap`, an error, never a report (one code, one failure path, 32). Registered in v0 (rule R), emitted from v1; the run is an L2 result of 28.1, carried as a `scenario_result` artifact (27.6) whose `fail` is the error.
- **X3, residual sampling (test suite only).** `|r(z, p)| <= .residual` at random points of `box x P`.

