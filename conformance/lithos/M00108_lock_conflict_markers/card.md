M00108 lock_conflict_markers
`lithos.lock` holds a textual merge conflict (`<<<<<<<` .. `>>>>>>>`) over two ledger-index lines; plain `lithos check` refuses, class 5 (lithos 10.1).
fix: resolve the authoritative lines by hand, re-run `lithos init` if the clone skipped it, then `lithos sync`.
