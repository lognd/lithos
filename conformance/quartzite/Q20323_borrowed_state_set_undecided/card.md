### Q20323 borrowed_state_set_undecided
Status: current

Rule: a borrowed handle (`&` or `&mut`) with a set of states and no arrow (`&mut Valve[Open | Closed]`) is refused at the stage that checks headers: what the header promises on the way out is not decided. The message is "what this header promises on the way out is not decided; write one state, or wait". The set and the entry state are not assumed. `[A | B -> C]` is a different row (it parses, with no stage-4 meaning). Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: &mut Valve[Open | Closed]) { }
```
Expected: `Q20323 borrowed_state_set_undecided` at `src/main.qz:1:12`.

Accept (`accept/`): `fn pick(a: &mut Valve[Open]) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
