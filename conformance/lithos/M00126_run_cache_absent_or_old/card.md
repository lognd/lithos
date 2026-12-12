M00126 run_cache_absent_or_old
10. Tools (a verb that reads the run cache, `<prod> build`, `lithos test`, `why`, `view`, `lock`, `identify`, `vary` or `diff --with`, finds no `.lithos/run/` or one whose recorded `sources` hash or committed-carry list differs from the tree; exit class 1); emitter `cli`; not waivable; template: "`<verb>` reads the carries of the last `lithos check`, and `<reason>`" (`<reason>`: none was run in this clone; the sources or a committed carry changed since it ran)
fix: "run `lithos check`, then `<verb>` again"
