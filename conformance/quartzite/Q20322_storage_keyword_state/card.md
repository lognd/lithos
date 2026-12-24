### Q20322 storage_keyword_state
Status: current

Rule (Q20322 storage_keyword_state): the storage keyword `static` replaces `state` in a task or handle body (release 1 row B4, N14-M252). The old form `state on: bool = false;` is refused at stage 2 with a repair edit that says to write `static`. Only the storage keyword changes: the galena register word `state`, the state-bracket forms (`Valve[Open]`) and prose words are untouched. Layer: quartzite stage 2 (release 1).

Refusing source (`refuse/src/main.qz`):
```quartzite
task t() { state on: bool = false; }
```
Expected: `Q20322 storage_keyword_state` at `src/main.qz:1:12`. The message ends "to repair: replace `state` with `static`".

Accept (`accept/`): `task t() { static on: bool = false; }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
