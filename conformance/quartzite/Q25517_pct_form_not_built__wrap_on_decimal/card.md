### Q25517 pct_form_not_built
Status: current

Rule: `.wrap` on a decimal scale is not built (quartzite 8.1, N14-L584): a conversion `.to(T, .wrap)` whose source or target is a `pct` type is refused in the front, the message names the conversion as written. Refuse: `y = x.to(pct<u8>, .wrap)`, `Q25517 pct_form_not_built` at the conversion. Accept: `y = x.to(pct<u8>, .round, .sat)`, a clamp or a rounding word; `.wrap` between binary types is unchanged. Layer: quartzite stage 2.

Run by `crates/quartzite/quartzite-front/tests/wrap_decimal.rs` on the board of `examples/blinky`: each side is that firmware with its task replaced.
