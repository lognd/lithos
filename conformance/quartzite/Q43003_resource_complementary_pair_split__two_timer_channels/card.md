### Q43003 resource_complementary_pair_split

Status: current

Rule: the high and low gate nets of one channel are taken on two timer channels (quartzite 5.1a rules 3 and 4; decision N14-C153). Layer: quartzite stage 4.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let a = tim1.ch(1).pwm(out: board.g_ah);
let b = tim1.ch(2).pwm(out: board.g_al);
```
Expected: `Q43003 resource_complementary_pair_split` at `src/main.qz:3:29`.

Fix (`accept/`): one channel claim with `out:`, `out_n:` and `dead_time:`.

The board is the `esc_a` fixture of the Q43015 case.

Test:
```toml
schema = 1
code = "Q43003"
slug = "resource_complementary_pair_split"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:3:29"
message_contains = ["g_ah", "g_al"]
witness = {}
[accept]
allow = []
```
