# 40.2 Typing rules

Status: current

- **M1 (`d_dt`).** Entry names and the order are kept; the unit of each entry is divided by `s`. An absolute-temperature row gives the delta unit (`degC` to `K/s`, 7.1); a log-view row gives the delta of its linear view. The element type must be float, exact or a quantity of one: `d_dt` of a `fixed<..>` element is `Q26311 model_deriv_element_not_real`.
- **M2 (model shape).** `std.control.plant_model(f:, h:, box:)` takes `f: pure fn(X, U) -> d_dt(X)` and `h: pure fn(X, U) -> Y`: a function not declared `pure fn` is `Q26314 model_function_not_pure`, and an effect inside a `pure fn` is refused by the pure check of 15.1 (no `mmio`, no `stateful`) before the model is built. A row of the body that does not type as the matching row of `d_dt(X)` is `R25301 kind_mismatch` naming the row ("row omega of pend_f has unit 1/s^2, expected rad/s^2"). `linearize` differentiates the **real-number semantics** of the body, not its `f32` rounding: `.ferr` (9.1) does not enter the model and is a separate bound on the implementation. Parameters are toleranced consts (11): their tolerances enter as `Affine` sources.
- **M3 (box).** `box:` names every state row and every input row once, each a closed interval in that row's unit; a repeated, missing or unit-wrong row or an open interval is `Q26301 model_box_malformed`.
- **M4 (point).** `at:` names every state and input row once and lies inside `box`, faces included; otherwise `Q26302 model_point_malformed`. `at_tol:` names only rows of `d_dt X`, each at most once, otherwise `Q26302 model_point_malformed` too.
- **M5 (result units, Hart).** `A[i, j]` has unit `units(d_dt X)[i] / units(X)[j]`, likewise `B`, `C`, `D`; this follows from M2 by construction (the tangent unit is static), so there is no separate unit check on the derivative pass. The report prints `A[omega, theta]`, never `A[1, 0]`.
- **M6 (equilibrium).** A row with `sup over the parameter box |f_i(at, p)| > at_tol_i` is `Q26303 model_not_equilibrium`, printing the row, the enclosure and the input that would balance it (40.3).
- **M7 (the residual is a bound).** `.residual` is `conservative` (11.1), never `Stat<Q>`: `.rss` and `.sens` in a bound position stay `R25407 rss_on_hard_limit`. A derived plant is a value of `ss<N, M, P>` with provenance `model_derived(model, at)`, accepted wherever 34's certificates take an `ss`.
- **M8 (hand plants).** 40.6.
- **Signature.** `linearize(m: model<X, U, Y>, at: point<X, U>, ..) -> ss<..>` has the empty error set (plain `-> U`, 15.5): every refusal is a diagnostic at const evaluation, so `try linearize(..)` is `Q25807 try_in_no_set_function`. Options: `residual: .bisect | .mean_value | .taylor2` (default `.bisect`; the other two are v1, 40.0), `split: n` (the largest number of sub-boxes, `n >= 1`, default `policy.control.residual_splits`, std 64; `split: 0` is `Q26313 model_option_out_of_range`), `at_tol:` (40.3; a negative entry is `Q26313 model_option_out_of_range`), `about: .equilibrium` (the only value; a trim solve is not specified). The residual-mode word is `.bisect` because `.check` is already the range word of `to(T, .check)` (2.4). The bisection spends const-evaluation fuel like any evaluation (`Q26205 const_eval_fuel_exceeded`); a regolith result whose workspace release tag differs from the build's, or whose per-subject artifact hash (27.6) differs from the pin, stops the build before stage 0 as a driver error, not a program diagnostic, so it has no Q-code (as a missing source file has none).

```quartzite
pure fn pend_f(x: PendX, u: PendU) -> d_dt(PendX) {          // Kt, J, b, m, g, lc: toleranced consts
    [theta: x.omega,
     omega: (Kt * u.v - std.mech.moment(lc, m * g) * sin(x.theta) - b * x.omega) / J ]
}
pure fn pend_h(x: PendX, u: PendU) -> vec<f32, 1, units: [theta: rad]> { [theta: x.theta] }

const pend  = std.control.plant_model(f: pend_f, h: pend_h,
                  box: { theta in -15deg..=15deg, omega in -4[rad/s]..=4[rad/s], v in -12V..=12V });
const plant = std.control.linearize(pend, at: { theta: 0rad, omega: 0[rad/s], v: 0V });
```

Accessors (views, 34.1): `.A .B .C .D`, `.valid` (the box), `.residual` (per row), `.exactness` (`exact`; `enclosed(width)` in v1), `.at`, `.provenance`. Example values (not part facts): `Kt = 0.05 N*m/(rad*V)`, `b = 0.01 N*m*s/rad^2`, `J = 0.02 kg*m^2/rad^2`, `m = 0.2 kg`, `lc = 0.3 m`, `g = 9.80665 m/s^2`, so `G := m g lc / J = 29.41995 1/s^2`. These are nominal values with zero tolerance, which is what every number of 40.3 and 40.9 assumes: with tolerances on `m`, `lc` or `J` the entries of `A` are intervals (printed as nominal plus tolerance), and the residual also carries the cross terms of products of `Affine` forms, which are bounded and not cancelled.

