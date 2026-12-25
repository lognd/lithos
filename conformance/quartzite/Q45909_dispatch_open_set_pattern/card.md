### Q45909 dispatch_open_set_pattern

Status: current

Rule: an open set pattern `{.m, ..}` on a non-exclusive snapshot (B6.3) (quartzite 6.1, 6.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half() { }
fn full() { }
fn on_dma() {
    let f = dma.status();
    match f { {.ht, ..} => half(), {.tc, ..} => full(), _ => {} }
}
```
Expected: `Q45909 dispatch_open_set_pattern` at `src/main.qz:5:15`.

Fix (`accept/`): dispatch each member: `for x in dma.status() { match x { .ht => half(), .tc => full() } }`.

`dma` is the DMA1 channel 1 handle of the prelude (conformance/quartzite/DEFECTS.md item 1) with HT and TC enabled; its `status()` snapshot is a non-exclusive flag set (6.1).

Test:
```toml
schema = 1
code = "Q45909"
slug = "dispatch_open_set_pattern"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:5:15"
message_contains = ["{.ht, ..}", "f"]
witness = {}
[accept]
allow = []
```
