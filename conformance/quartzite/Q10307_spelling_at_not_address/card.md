### Q10307 spelling_at_not_address
Status: current

Rule: @ used for anything but an address (quartzite 2.6). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the one `@`-not-address spelling the spec prints is `vectors: flash @ board.image.app` in a `runtime` block; the refusing source must write its own `runtime { .. }` block, and the CARDS.md prelude always writes the G.1 `runtime` block with no rule to omit it (it has one for `policy` and `supervise`), so the case would refuse with a duplicate block instead (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
