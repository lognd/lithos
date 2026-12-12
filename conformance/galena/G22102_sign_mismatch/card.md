# A45. `G22102 sign_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A45. `G22102 sign_mismatch``.

- Bug class: Multiplying an unsigned by a signed operand, where the result signedness is a guess.
- Evidence: (no mined commit; rule from 6.2, No width inference)
- Naive galena (`refuse/src/main.gln`):
```galena
module mul(a: u8, s: i8, p: out i<17>) on sys {
    p = a * s;                                // u8 * i8
}
```
- Expected: `G22102 sign_mismatch`, layer galena stage 2 (widths), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module mul(a: u8, s: i8, p: out i<17>) on sys {
    p = a.to_signed() * s;                    // i<9> * i<8> = i<17>
}
```
- Why better: Mixed signedness is the classic Verilog sign-extension bug; `.to_signed()` makes the conversion value-preserving and visible.
