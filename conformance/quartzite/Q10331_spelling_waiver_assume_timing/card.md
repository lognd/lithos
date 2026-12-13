### Q10331 spelling_waiver_assume_timing
Status: current

Rule: assume_timing (fix-it: delete it; timing is the A5 release term, 0.1) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task beat() {
    assume_timing(because: "conformance fixture", expires: "2099-12-31");
}
run beat() every 10ms deadline 10ms budget 5us;
```
Expected: `Q10331 spelling_waiver_assume_timing` at `src/main.qz:2:5`.

Fix (`accept/`): delete the call (the row's fix-it); the WCET premise is the A5 release term (0.1).

Why this source: The s32 stage 1 row: "any call or clause named `assume_timing`, with or without arguments (`assume_timing(because: \"..\");`)". `expires:` is written so that `Q10211 waiver_expires_missing` does not compete.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
