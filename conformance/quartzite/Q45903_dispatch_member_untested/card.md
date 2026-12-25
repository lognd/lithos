### Q45903 dispatch_member_untested

Status: current

Rule: an enabled member of a flag snapshot that no path tests (B6.3) (quartzite 6.1, 6.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half() { }
fn full() { }
fn on_dma() {
    let f = dma.status();
    if .ht in f { half(); }
}
```
Expected: `Q45903 dispatch_member_untested` at `src/main.qz:4:13`.

Fix (`accept/`): dispatch each member: `for x in dma.status() { match x { .ht => half(), .tc => full() } }`.

`dma` is the DMA1 channel 1 handle of the prelude (conformance/quartzite/DEFECTS.md item 1) with HT and TC enabled; its `status()` snapshot is a non-exclusive flag set (6.1).

Test:
```toml
schema = 1
code = "Q45903"
slug = "dispatch_member_untested"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:4:13"
message_contains = [".tc", "f"]
witness = {}
[accept]
allow = []
```
