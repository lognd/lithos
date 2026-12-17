### Q34134 shared_rmw_split
Status: current

Rule: a shared object read and then written from that value outside one `lock`, while another context writes it (21.1, decision N14-Q174). Layer: quartzite stage 3.

Refusing source (`refuse/src/main.qz`):
```quartzite
shared ntasks: u8 = 0;
task tally(n: shared u8) {
    let v = n.read();
    n.write((v + 1).to(u8, .sat));
}
task clear(n: shared u8) {
    n.write(0);
}
run tally(ntasks) every 10ms deadline 10ms budget 5us;
run clear(ntasks) every 100ms deadline 100ms budget 5us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf tally; leaf clear; }
```
Fix (`accept/`): one `lock n budget 5us { n +|= 1; }`.

Source authored for this case from the defining section (a `row` card, not a transcribed CARDS.md stanza); run by `crates/quartzite/qz/tests/pwm_cases.rs` (decision N14-L473).

Test:
```toml
schema = 1
code = "Q34134"
slug = "shared_rmw_split"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:5"
message_contains = ["ntasks"]
witness = {}
[accept]
allow = []
```
