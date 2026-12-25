### Q43003 resource_complementary_pair_split

Status: current

Rule: the two pins of a complementary pair taken by different handles (5.1a rule 3) (quartzite 5.1, 5.1a). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah);
let lo = board.g_al.output(initial: false);
```
Expected: `Q43003 resource_complementary_pair_split` at `src/main.qz:3:10`.

Fix (`accept/`): claim both pins with one channel claim: `tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: ..)`.

The board is the `esc_a` fixture of the existing Q43015 case (DEFECTS.md item 2). The accept dead time is the one of `Q43015_dead_time_missing`; a bridge row that needs more is `C53703 dead_time_short`, not this code.

Test:
```toml
schema = 1
code = "Q43003"
slug = "resource_complementary_pair_split"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:3:10"
message_contains = ["g_ah", "g_al", "tim1.ch(1)"]
witness = {}
[accept]
allow = []
```
