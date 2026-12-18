# `R00815 measured_unsigned` -- not_waivable

Status: current; red until RF registers the code and regolith-carry emits it (stub: no fixture carries yet; the code is not yet a CODES.md row).

- Rule: A `measured` carry with no `signed_by` is unsigned. Outside release it grades `measured` and prints `unsigned` beside the grade, with the fixed `report` `R00815 measured_unsigned`; under `--release` it is the error `R00815 measured_unsigned`, not waivable, and the release is refused (4.8 Signing, decision N14-L695).
- Workspace sketch: the release workspace plus a waiver naming `R00815 measured_unsigned` on the carry.
- Expected: the waiver is refused and `R00815 measured_unsigned` stays an error at release.
- Fix: remove the waiver and sign the carry.
