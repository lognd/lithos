Status: current

Rule: Reference check (7.7, v0.5): a `bond .. at x` whose hematite mounting datum is not conductive (`mech_intent.mounts.<x>.conductive` false) is refused.

Refused, `C53305 bond_on_insulated_finish`: `mech_intent = { writer = "hematite:mount", mounts = { mh1 = { conductive = false, finish = "anodized" } } }` (carries/carries.toml)

Fix: `mech_intent = { writer = "hematite:mount", mounts = { mh1 = { conductive = true, finish = "anodized, masked at the bond face" } } }` (carries/carries.toml)
