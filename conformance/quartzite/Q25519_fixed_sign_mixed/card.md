Q25519 fixed_sign_mixed
an sq with a uq in one operation, compare, min, max or store with no .to, or unary minus or abs of a uq
fix: write .to(T) to align the sign

Status: current. Stub: written before the check is built (the tools do not emit Q25519 yet; decision N14-L762); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Spelling: sources use the retired `fixed<iN, f>` (= `sq<N-f, f>`) and `fixed<uN, f>` (= `uq<N-f, f>`) until quartzite-front reads `sq`/`uq` (N14-L768).

Refuse: `a + b` with `a: fixed<i16, 12>` (sq<4, 12>) and `b: fixed<u16, 12>` (uq<4, 12>), `Q25519 fixed_sign_mixed`.
Accept: `b.to(fixed<i16, 12>) + a`.
Variants to add: compare, `min`, store of a uq into an sq with no `.to`, unary minus of a uq, `abs` of a uq (all refused); `.to` forms (accepted).
