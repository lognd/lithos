# Red cases of rulings D11..D15 with no diagnostic code (stubs only)
Status: current

Cases the patch of ~1R78AA0 lists that cannot be a diagnostic stub: "refused as not built" is an
exit class 3 refusal by name, not a registered code, and the vectors and emulator cases are not
`expect.toml` diagnostic cases. The wave that writes the code converts each row to a case, a
vector or a test, and removes the row. The four rows with a code are stubs beside the cases of
their code (`Q31105 routed_channel_read_without_stream`, `Q03301 route_none`, `Q33602 commit_after_event`, `R25301 kind_mismatch`).

| row | expect | ruling |
|---|---|---|
| an `eos` arrow with `deadline` above its period | refused as not built, naming the deadline | D11 |
| `Latest<T>` over an object wider than `atomic_width` | refused as not built, by name | D12 |
| `pid` interp vectors: each bool of the face set, both kinds (`clamp`, `back_calc`); no bool set equals the old law | interp and backend agree | D13 |
| a carry with no `map` on a chain a body reads | refused as not built, naming `sense_chain.<chain>.map` | D14 |
| a gain-keyed `map` with two reachable gains | refused as not built | D14 |
| emulator: the three compare registers change once per `update`, and `out` of each channel is inactive at `update` | pass | D15 |
