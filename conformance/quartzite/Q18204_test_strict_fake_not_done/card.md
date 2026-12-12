### Q18204 test_strict_fake_not_done
Status: current

Rule: strict fake dropped without done() (quartzite 28.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
test fake_done runs [sim] {
    let clock = fake.clock(start: 0s);
    var i2c = fake.i2c(strict, clock) { };
}
```
Expected: `Q18204 test_strict_fake_not_done` at `src/main.qz:3:5`.

Fix (`accept/`): call `i2c.done();` before the test ends.
