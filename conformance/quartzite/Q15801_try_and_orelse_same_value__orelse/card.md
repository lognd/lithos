### Q15801 try_and_orelse_same_value
Status: current

Rule: `try` and a handler (`orelse` or `catch`) on one value (15.5). Variant: `orelse`; the slug names only this word and stays (decision N14-M266). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn slot(k: u8) -> ?u8;
fn get(raw: u8) -> u8 { let v = try slot(raw) orelse 0; v }
```
Expected: `Q15801 try_and_orelse_same_value` at `src/main.qz:2:33`.

Fix (`accept/`): drop the `try`; `orelse` handles the absence here.

Source authored for this case from its decision row; both sources parse, no check has run.
