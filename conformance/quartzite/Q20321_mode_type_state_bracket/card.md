### Q20321 mode_type_state_bracket
Status: current

Rule: a mode type (`Usart` with Tx, Rx, Both; `Dma` with Coherent, Streaming) keeps its angle brackets: `Usart<Tx|Rx|Both>` is unchanged, and `Usart[Tx]` (a mode written as a state bracket) is refused. The message says a mode type is not a state type and offers no rewrite. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(u: Usart[Tx]) { }
```
Expected: `Q20321 mode_type_state_bracket` at `src/main.qz:1:12` and `src/main.qz:2:13` (`Dma[Coherent]`).

Accept (`accept/`): `fn pick(u: Usart<Tx>) { }`, `Dma<T, Coherent | Streaming>`, and the handle state `Dma[CpuOwned]`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
