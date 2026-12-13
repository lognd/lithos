## 21. Concurrency: locks, schedulability, data age, watchdog

**Split read-modify-write (decision N14-Q174).** `x.write(e)` with `e` data-dependent on `x.read()` in one release, outside one `lock x`, while another context writes `x`, is `Q34134 shared_rmw_split`; the accepted form is `lock x { x = f(x); }`.
