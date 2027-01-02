# 21. Concurrency: locks, schedulability, data age, watchdog

Status: current

**Split read-modify-write (decision N14-Q174).** `x.write(e)`, whatever `e` is, after an `x.read()` in one release, outside one `lock x`, while another context writes `x`, is `Q34134 shared_rmw_split`; the accepted form is `lock x { x = f(x); }`.

Pages in this section:

- [21.2 What is proven](02_21_2_what_is_proven.md)
- [21.5 Data age](05_21_5_data_age.md)
