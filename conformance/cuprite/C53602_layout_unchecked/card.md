Status: current

Rule: Layout (7.14, v0.5): at `check --release` a `layout_check` row that is `unproved: layout_tool(<reason>)` or absent is an open obligation, never a pass.

Refused, `C53602 layout_unchecked`: `layout_check = { producer = "fx_layout@1", rows = { "length_group.g1" = "unproved: layout_tool(no_adapter)", "return_path.n" = "proved" } }` (carries/carries.toml)

Fix: `layout_check = { producer = "fx_layout@1", rows = { "length_group.g1" = "proved", "return_path.n" = "proved" } }` (carries/carries.toml)
