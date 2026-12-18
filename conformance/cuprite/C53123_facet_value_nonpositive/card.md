Status: current; red until TF (A8) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3b `thermal`, decision N14-L645: a `theta_jp` end that is zero or negative is `C53123 facet_value_nonpositive`; `C53122 facet_unit_missing` keeps only the missing unit. `g_jp = 1/theta_jp` is defined only for `theta_jp.lo > 0`.

Facet row (illustrative sketch; the owning ticket writes the case against the real facet form):

```
thermal: { t_j_max: 125degC, theta_jp: 0[K/W]..=50[K/W] } source datasheet(..)   // lower end 0
```

Expected: refused `C53123 facet_value_nonpositive`: `theta_jp` end `0[K/W]` is not above 0. Fix: `theta_jp: 40[K/W]..=50[K/W]`.

Fix: `theta_jp: 40[K/W]..=50[K/W]`
