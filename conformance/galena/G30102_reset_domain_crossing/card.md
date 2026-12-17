# G30102 `reset_domain_crossing`, alternative: a reset applied in another domain

Status: stub

Case of `G30102 reset_domain_crossing` (the unqualified case after the split of decision GA-66, which moved the reset-entry count to `G30112 reset_entry_count`), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). The only trigger of the code: reset `<r>` of `<d1>` applied in `<d2>` without `reset_sync`; the fix crosses it with `reset_sync` (6.7). Primary span: the use of the reset in the second domain.

Refusing source (`refuse/src/main.gln`):
```galena
module t(a: bool, q: out bool) on cap {
    state r: bool = false reset_on sys_rst;
    r = a;
    q = r;
}
```

Expected: `G30102 reset_domain_crossing` at `src/main.gln:2:36` (`sys_rst` in a module of domain `cap`).

Accepted source (`accept/src/main.gln`):
```galena
module t(a: bool, q: out bool) on cap {
    let rs = reset_sync#(stages: 2)(sys_rst);
    state r: bool = false reset_on rs;
    r = a;
    q = r;
}
```

Fixture: the fabric fixture of A12 (domains `sys` and `cap`, resets `sys_rst`, `cap_rst`); the sketched `reset_on <reset>` form on a `state` is to be checked against 6.3 and 6.7 when the case is written.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the check writes the pair; `at` is the line and column of the token the sketch names. Nothing was run: no galena compiler exists yet.

Checked against 6.3 and 6.7 (ticket ~C0KT9TD): the sketch cannot be written as is. A `state` takes its reset from its domain (6.3, Reset style; asynchronous register reset is not authorable in v0), `reset_on` exists only on a regmap field and a `model` state (6.4, 6.8), and `clock<d>` and `reset<d>` are not values (6.2). The spec names no source spelling that applies the reset of one domain in another, so the first alternative of the template has no refusing source. The case stays a stub until a decision gives that spelling or drops the alternative.
