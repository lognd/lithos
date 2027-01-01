# 40.5 What no certificate catches, and the named catch

Status: current

Derivation removes the copy step: entries and their placement, the residual and the equilibrium. It cannot check that `f` is the right physics.

| Error | Caught by | Strength |
| --- | --- | --- |
| dimensioned factor dropped or added (`/ J`, `lc`, `/1rad`) | M2 with the angle convention (40.8) | proof |
| rows swapped, `A` mis-ordered | names, M2 and M5 (unless the rows share a unit); `A` is never copied | proof or strong |
| deg/rad slip, rpm against rad/s | the angle exponent of 7.1 | proof |
| constant wrong inside its tolerance | carried through the `Affine` sources | proof |
| sign flip (`+ G sin`) | **no certificate** | named waiver |
| a dimensionless factor (`1/2`, `4/3`), point mass against rigid body | `conserves` with a hand `E` (a second belief), hardware | evidence |
| constant outside its tolerance, unmodelled dynamics | hardware `conform` | measured |

A sign flip stays: with `+ G sin(theta)` the derived `A` is open-loop unstable, LQR stabilizes it and every 34.4 certificate proves it, because every check compares the model with itself. So **any certificate that rests on a derived plant requires `assume(model_fidelity, because: "..", expires: "..")`** (a counted waiver, 27.4, one per certificate); a certificate that rests on a derived plant with none is `Q26312 model_fidelity_waiver_missing`. `conform` replays a logged input through `f` and is the only check that compares `f` with the world; it is v1 (40.0), and from v1 the waiver may carry `checked_by: std.control.conform(model, trace: "step_3V.csv", tol: ..)`. **In v0.5 `checked_by:` cannot be written** (`std.control.conform` is v1, `Q20001 tier_type_feature_not_in_tier`), and a waiver without it is **open**. An open waiver is listed at every rung of 28 beside each dependent certificate (`model fidelity: open x 2`), and from v1 the hardware rung does not accept an open waiver without a passing `conform` step-response check.

