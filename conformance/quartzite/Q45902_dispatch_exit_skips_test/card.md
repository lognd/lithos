### Q45902 dispatch_exit_skips_test

Status: current

Rule: an exit after one member test that skips the test of a later member (B6.3) (quartzite 6.1, 6.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half() { }
fn full() { }
fn on_dma() {
    let f = dma.status();
    if .ht in f { half(); return; } if .tc in f { full(); }
}
```
Expected: `Q45902 dispatch_exit_skips_test` at `src/main.qz:5:27`.

Fix (`accept/`): dispatch each member: `for x in dma.status() { match x { .ht => half(), .tc => full() } }`.

`dma` is the DMA1 channel 1 handle of the prelude (conformance/quartzite/DEFECTS.md item 1) with HT and TC enabled; its `status()` snapshot is a non-exclusive flag set (6.1).

Test:
```toml
schema = 1
code = "Q45902"
slug = "dispatch_exit_skips_test"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:5:27"
message_contains = [".tc", "return"]
witness = {}
[accept]
allow = []
```
