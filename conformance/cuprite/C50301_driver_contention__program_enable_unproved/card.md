Status: current; the board is accepted and `cup check` prints the row unchecked

Rule: E3 (7.5, decision N14-L904): enables a program drives that no `axis` gangs are read at both levels; a possible overlap is `erc:E3: unproved: program_select(oe_a)`, not a refusal. A `.program` axis or `arbitrated_by` that names the party prints `join:E3_program_select` in its place.

Board (src/board.cup):

```
part b1: fx_buf;  part b2: fx_buf;  part c: fx_in;
part pa: fx_out;  part pb: fx_out_hi;
net oe_a: push_pull { pa.o, b1.oe }
net oe_b: push_pull { pb.o, b2.oe }
net n: push_pull { b1.y, b2.y, c.i }
```

Covered by `program_enables_that_rest_disjoint_are_unproved_program_select` (cuprite-board tests/contention.rs) and `program_axis_prints_join_name` (cup tests/cli.rs).
