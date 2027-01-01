# 40.1 Grammar: three items

Status: current

```quartzite
type PendX = vec<f32, 2, units: [theta: rad, omega: rad/s]>;      // named entries: x.theta is x[0]
type PendU = vec<f32, 1, units: [v: V]>;
type PendDx = d_dt(PendX);   // vec<f32, 2, units: [theta: rad/s, omega: rad/s^2]>
let dx: PendDx = [theta: x.omega, omega: acc];                // named row literal, target-typed
```

- **Named entries (L1).** In a `vec` `units:` list every entry is named or none is (a mixed list is `Q10210 grammar_vec_units_mixed_names`); names are snake_case values, unique in the list (`Q25709 vec_entry_name_duplicate`) and not the name of a member of `vec`, a closed list: every member that 14.1 and 14.2 print for a `vec`, namely `len T to ferr dot cross outer norm norm_sq trace sym to_spd cholesky lu qr solve solve_mat` (`x.len` or `x.to` would mean two things, `Q25713 vec_entry_name_is_member`; a member added to `vec` later joins the list only at a minor release under the std pin of 29, so a pinned program keeps its meaning); one code per site, in this order: a name used twice is `Q25709 vec_entry_name_duplicate` before `Q25713 vec_entry_name_is_member`, and a negative `at_tol` entry for a row that does not exist is `Q26302 model_point_malformed` before `Q26313 model_option_out_of_range`, and `x.theta` is the same value as `x[0]`, resolved to the constant index at stage 2. It is a named view of the indices of 14.2 (a library form, lithos 3.7; both spellings are accepted), in 14.2's spelling `vec<T, N, units: [..]>`, the only spelling of a unit list (34.5 writes `vec<f32, 2, units: [rad, rad/s]>`); the positional `units: [m, m/s]` stays canonical for an unnamed vector.
- **`d_dt(T)` (L2).** A type operator: `d_dt(vec<E, N, units: [n_i: U_i]>)` is `vec<E, N, units: [n_i: U_i / s]>` (M1). It is a std type name, resolved in type position.
- **Named row literal (L3).** `[name: e, ..]` (the list-entry label of the shared grammar, lithos 3.3) builds a `vec` from its target type, which must be known (a return type or an annotation); it lists every name of the target exactly once, in the target's order (an unknown name `Q25710 vec_row_literal_name_unknown`, a missing row `Q25711 vec_row_literal_row_missing`, a wrong order `Q25712 vec_row_literal_order`: the order check is the point, since the literal is the place a row used to be misplaced; the checks run in that order and a literal reports the first that fails, so a misspelled name is `Q25710 vec_row_literal_name_unknown` only, never also `Q25711 vec_row_literal_row_missing` or `Q25712 vec_row_literal_order`). Each row's unit must equal the entry's unit (the existing unit-dimension code, `R25301 kind_mismatch`).

