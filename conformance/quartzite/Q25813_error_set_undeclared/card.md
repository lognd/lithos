### Q25813 error_set_undeclared
Status: current

Rule: set expression names an undeclared set (23.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn read(raw: u8) -> u8!CfgErr { return raw; }
```
Expected: `Q25813 error_set_undeclared` at `src/main.qz:1:24`.

Fix (`accept/`): declare the set, `error CfgErr = Timeout;`, or write the members in parentheses, `u8!(Timeout)` (23.1).

Why this source: 23.1 (decision N14-Q169): a single bare name after `!` in a signature must resolve to a declared set or member, else `Q25813 error_set_undeclared`.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.

The body returns no error, so the only unresolved name is `CfgErr` (an `error.Timeout` in the body would be a second unknown name).
