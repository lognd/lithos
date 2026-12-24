### Q25810 try_none_into_optional_ok
Status: current

Rule: a none case produced by a `try` or a type argument into an optional ok (15.3, 15.5; decision N14-M249). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`), the example of 15.5: `first<V>` returns `?V!auto`, and `V = ?u8` is written at the call, so the result has two none cases that nobody wrote:
```quartzite
fn first<V>(xs: [4]V) -> ?V!auto {
    return xs[0];
}
fn run(xs: [4]?u8) -> ?u8!auto {
    return first<?u8>(xs);
}
```
Expected: `Q25810 try_none_into_optional_ok` at `src/main.qz:5:12`. (By a name nothing is refused: `V!E` with `V = ?u8` is the flat `?u8!E`.)

Fix (`accept/`): instantiate with the plain type, `first<u8>(xs)`.

Source authored for this case from the example of 15.5 and decision N14-M249; nothing here has been run. The check needs a grammar (generic fn, type argument at a call, `!auto`) that quartzite-front does not read yet, so the code is not emitted by any crate today.
