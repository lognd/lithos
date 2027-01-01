# 40.9 The kernel dependency, guarantees, report, diagnostics

Status: current

- **regolith is a hard dependency.** `quartzite -> regolith`, never the reverse (regolith knows no Quartzite syntax, THIR or Q-code); one monorepo with lithos (36.1): Quartzite depends on the workspace regolith crates at the workspace version, and the workspace release tag identifies them. There is no fallback differentiator in Quartzite. The result is **deterministic and bit-identical across hosts**; the report records the workspace release tag, the crate versions and the `rg-expr/1` version, and the per-subject artifacts of 27.6 hash every result.
- **Trust.** Everything regolith derives is an **untrusted result**: the residual and the equilibrium are re-checked by the compiler before use (the trusted check of 40.3), and the derivative `A` is not re-checked but rests on the non-rigorous cross-check X1 (item 4 below). The trusted base is complete and small: (1) regolith `num` (crate `regolith-num`: exact rationals; outward rounding by ULP bracketing, no libm in any enclosure); (2) `dim` and `unit` with the angle base and kinds (crate `regolith-units`); (3) `ieval` value enclosures of the 7.x primitives over `Exact`, `Outward`, `Affine`; (4) the one `ieval` derivative rule set (point AD is interval AD on a degenerate box, so there is no second copy; its trust is checked only by X1, which is non-rigorous; because the residual is measured against whatever `A` it returns, a wrong derivative can only inflate the residual, so it costs tightness and not the soundness of the bound); (5) the THIR abstract-domain evaluator that lifts `f` (X1 shares it); (6) the trusted residual check (items 1 to 3 and 5 only). Untrusted and re-checked: the `.mean_value` and `.taylor2` bounds (accepted only if the trusted check proves them on every sub-box), every symbolic result (re-typed by M2 and M5 and evaluated against AD at k box points; for rational entries a Schwartz-Zippel test of the cleared numerator with its error bound printed), and hand `ss` entries. Certificates use `A` exactly on the exact path; a closed form is never used by a certificate.
- **Guarantee and assumption** (39.2 G14, 39.1 A8). **Zero-waiver for a derived plant** means zero counted waivers beyond the `model_fidelity` waivers (40.5), one per certificate that rests on the plant, which stay open in v0.5 (`conform` is v1). Proved: the unit and placement of every entry of `A, B, C, D`; the equilibrium within `at_tol`; and that the residual bound holds over the whole box and parameter box **measured against those matrices** (they are the Jacobian the bound is measured against; that this is the derivative of `f` rests on X1, A8, and a wrong one only widens the bound). Not proved: that `f` is the physics (40.5), that the matrices are the exact derivatives beyond X1's evidence, and nothing a producer other than the trusted check says (it is re-checked or unused).
- **Report** (section names `plants:`, `model fidelity:`, `regolith:`): `plant = linearize(pend, at: ..) exact`; per entry `A[omega, theta] -29.41995 +/- 0 1/s^2` (nominal plus tolerance, zero here); `equilibrium: sup|f(at)| = [0, 0] exact (identically 0 over P)`; `residual (bisect, 2 sub-boxes, rad = [15deg, 4[rad/s], 12V]): [theta: 0, omega: 0.08769 rad/s^2]` (every bound prints rounded outward); `fd check: max |AD - FD| below tau = [1.9e-12, 8.9e-16, 4.4e-15]`; `model fidelity: open x 1`; `regolith: <workspace release tag> num <version> ad <version>, rg-expr/1 not used`.

| Code | Slug | Path |
| --- | --- | --- |
| `Q10210` | grammar_vec_units_mixed_names | named and positional entries in one `units:` list |
| `Q25709` | vec_entry_name_duplicate | a name twice in one `units:` list |
| `Q25710` | vec_row_literal_name_unknown | a row literal names an entry the target lacks |
| `Q25711` | vec_row_literal_row_missing | a row literal omits an entry |
| `Q25712` | vec_row_literal_order | a row literal's names are out of the target's order |
| `Q25713` | vec_entry_name_is_member | a `units:` entry named like a `vec` member |
| `Q26301` | model_box_malformed | M3 |
| `Q26302` | model_point_malformed | M4 |
| `Q26303` | model_not_equilibrium | M6 |
| `Q26304` | model_not_differentiable_at_point | a kink or switching point at `at` |
| `Q26305` | model_residual_unboundable | the trusted check cannot bound the residual |
| `Q26306` | model_discontinuity_unwaived | a discontinuous primitive in the box, no waiver |
| `Q26307` | model_closed_loop_gap | X2 over its bound (v1) |
| `Q26308` | model_hand_residual_below_bound | a hand residual under the proved bound |
| `Q26309` | model_hand_plant_unlinked | a hand `ss` feeding a certificate, no link or waiver |
| `Q26310` | model_algebraic_loop | a closed chain or DAE |
| `Q26311` | model_deriv_element_not_real | `d_dt` of a `fixed` or non-numeric element |
| `Q26312` | model_fidelity_waiver_missing | a certificate on a derived plant, no `model_fidelity` |
| `Q26313` | model_option_out_of_range | `split` below 1 or a negative `at_tol` |
| `Q26314` | model_function_not_pure | `f` or `h` of a model not declared `pure fn` |

The definitions are in section 32; this table is the index of the section. Reused unchanged: `R25301 kind_mismatch`, `R25301 kind_mismatch`, `R25407 rss_on_hard_limit`, `Q25807 try_in_no_set_function`, `Q26205 const_eval_fuel_exceeded` (fuel), `Q45301 divisor_may_be_zero`, and the tier gates of 0.5.

