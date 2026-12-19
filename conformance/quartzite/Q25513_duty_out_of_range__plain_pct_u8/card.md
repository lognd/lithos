### Q25513 duty_out_of_range
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: a plain pct<u8> is not admitted as a Pwm duty (N14-L790 M9). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(d: pct<u8>) -> Pwm { Pwm.duty(d) }
```
Expected: `Q25513 duty_out_of_range` at `src/main.qz:1:27`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
