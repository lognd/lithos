Up: [chapter 10 index](README.md) | Prev: [10.3 lithos-sim](10_3_lithos_sim.md) | Next: [10.5 feldspar](10_5_feldspar.md)

# 10.4 Worst-case and RSS engine

Status: current

The interval and affine engine behind worst-case and RSS stacks lives in regolith (the crate `regolith-uncertain`, [lithos 4](../04_regolith/README.md)), not in a product and not in a tool. Languages call its total functions: exact and outward-rounded numbers, canonical forms, and `prove` by canonical comparison (rewriting both sides to one normal form and comparing them) or by interval refutation are kernel features. Worst case is the default evaluation; `at rss(3sigma)` and `at q(p)` are graded evaluations over sources with distributions ([lithos 4](../04_regolith/README.md)); a quantile of mixed families is a `feldspar-stats` carry (10.5).

Symbolic work splits on the total-and-terminating test (U-D9):

- **Inline, in regolith.** Equations of motion by Euler-Lagrange, Hamilton and Legendre, and linearisation with a residual bound, are total functions of `regolith-sym`, run under a fuel policy (`policy { sym.fuel }`); a derivation that exceeds its fuel is `R26340 sym_fuel_exceeded`, never a silent reclassification. Transforms, discretisation and `net.tf` are total functions of `regolith-lti` and `regolith-network`.
- **Out of process, in feldspar.** Heuristic symbolic search (root isolation beyond the kernel's, simplification search, closed-form integration, series, Lyapunov or Riccati derivation by search, code generation) is the `feldspar-sym` producer (v1, 10.5). Its results are derived carries, lockable with `lithos lock`, rechecked by a regolith checker where one exists (canonical comparison, interval refutation), otherwise graded no higher than `model_derived`; `generated_source` is re-type-checked and re-proved by the target compiler as ordinary source, must pass the double-run rule, and the pack emits no machine code. A heuristic result with no checker never reaches a const, carry or claim (`R26601 unchecked_in_const`).

There is no symbolic engine product, no REPL and no notebook surface (U-D2); a REPL is a later front end over `regolith-sym`, outside this specification.
