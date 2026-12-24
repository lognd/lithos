### Q25715 element_type_not_first
Status: current

Rule: in the type arguments of a vector, matrix or structure type the element type comes first, then the sizes, rows before columns (quartzite 14.1, release 2 row R2-08). `vec`, `mat`, `qr`, `banded`, `chol` and `spd` written with the sizes first (`vec<3, f32>`, `mat<3, 4, f32>`) are refused by one code. The message states both readings, the order of the rule (`3` is the element type and `f32` a size) and the order meant (`f32` the element type and `3` the size), and asks which was meant; it offers no rewrite. The arguments are read by resolution: the first must resolve to a type (a unit counts), a later size to an integer constant; `vec<N, 3>` and `vec<N, M>` are accepted when `N` resolves to a type and `M` to a constant (see the `__named_*` variants). A name that resolves to neither is read by the spelling of a size, as before. Layer: quartzite stage 2.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: vec<3, f32>) -> vec<3, f32> { a }
```
Expected: `Q25715 element_type_not_first` at `src/main.qz:1:12`, the first type written in the old order.

Accept (`accept/`): `vec<f32, 3>`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
