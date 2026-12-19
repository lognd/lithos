Status: current; red until TF (A8) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3b `thermal`, decision N14-C188: `theta_jp` is the junction-to-pad thermal resistance in `[K/W]`, as the datasheet prints it; E7 adds `P.hi * theta_jp.hi` to the pad limit. A conductance spelling in `[W/K]` is the wrong dimension and is refused, not converted.

Refused, `C53122 facet_unit_missing`: `wrong_dimension` on `theta_jp`: `thermal: { t_j_max: 125degC, theta_jp: 0.05[W/K] }`

Fix: `thermal: { t_j_max: 125degC, theta_jp: 20[K/W] }`
