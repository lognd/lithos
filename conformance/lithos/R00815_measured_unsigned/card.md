# `R00815 measured_unsigned`

Status: current; red until RF registers the code and regolith-carry emits it (stub: no fixture carries yet; the code is not yet a CODES.md row).

- Rule: A `measured` carry with no `signed_by` is unsigned. Outside release it grades `measured` and prints `unsigned` beside the grade, with the fixed `report` `R00815 measured_unsigned`; under `--release` it is the error `R00815 measured_unsigned`, not waivable, and the release is refused (4.8 Signing, decision N14-L695).
- Workspace sketch: a release of a workspace that reads one `measured` carry `carries/bench_i_a.lart` with no `signed_by` and no custody signature.
- Expected: refused `R00815 measured_unsigned`, error, naming the carry; the release record is not written.
- Fix: sign the carry by running the bench with an operator key (accept: the same carry signed), or `lithos adopt` / `seal` an imported one.
