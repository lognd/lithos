R26337 computed_from_missing
a value carry with no `computed_from` envelope field (4.8; CANON K36)
fix: the writer must emit `computed_from` (empty for an authored literal); report against the toolchain if a compiler wrote the carry
