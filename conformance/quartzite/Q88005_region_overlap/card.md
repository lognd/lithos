### Q88005 region_overlap
Rule: an `extern region` that overlaps the memory map or a generated section (25.2). Layer: quartzite stage 8 (link: placement). The region is declared in a package fact file (25.2), so the case's refusing file is `refuse/src/boot.qzp` and its `main.qz` is empty.

Refusing source (`refuse/src/boot.qzp`):
```qzp
extern region boot_cfg: flash[0x0800_0000..0x0800_0800] owner external("bootloader") { read }
```
Fix (`accept/`): place it on the fixture's free page: `flash[0x0807_F800..0x0808_0000]`.

Test:
```toml
schema = 1
code = "Q88005"
slug = "region_overlap"
emitter = "quartzite"
stage = 8
[[refuse]]
at = "src/boot.qzp:1:1"
message_contains = ["boot_cfg", "overlap"]
witness = {}
[accept]
allow = []
```
