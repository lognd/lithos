### Q45906 dispatch_loop_exit_undispatched

Status: current

Rule: an exit inside the iteration over a snapshot that leaves later members undispatched (B6.3) (quartzite 6.1, 6.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half() { }
fn full() { }
fn on_dma() {
    for x in dma.status() { match x { .ht => { half(); return; }, .tc => full() } }
}
```
Expected: `Q45906 dispatch_loop_exit_undispatched` at `src/main.qz:4:56`.

Fix (`accept/`): dispatch each member: `for x in dma.status() { match x { .ht => half(), .tc => full() } }`.

`dma` is the DMA1 channel 1 handle of the prelude (conformance/quartzite/DEFECTS.md item 1) with HT and TC enabled; its `status()` snapshot is a non-exclusive flag set (6.1).

Test:
```toml
schema = 1
code = "Q45906"
slug = "dispatch_loop_exit_undispatched"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:4:56"
message_contains = [".ht", ".tc", "return"]
witness = {}
[accept]
allow = []
```
