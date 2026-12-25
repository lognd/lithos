### Q45904 dispatch_second_read

Status: current

Rule: a second read of the same status register in one dispatch (B6.3) (quartzite 6.1, 6.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half() { }
fn full() { }
fn on_dma() {
    if .ht in dma.status() { half(); } else if .tc in dma.status() { full(); }
}
```
Expected: `Q45904 dispatch_second_read` at `src/main.qz:4:55`.

Fix (`accept/`): dispatch each member: `for x in dma.status() { match x { .ht => half(), .tc => full() } }`.

`dma` is the DMA1 channel 1 handle of the prelude (conformance/quartzite/DEFECTS.md item 1) with HT and TC enabled; its `status()` snapshot is a non-exclusive flag set (6.1).

Test:
```toml
schema = 1
code = "Q45904"
slug = "dispatch_second_read"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:4:55"
message_contains = ["status", "bind"]
witness = {}
[accept]
allow = []
```
