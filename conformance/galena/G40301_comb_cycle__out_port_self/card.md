# G40301 `comb_cycle`, cause: an `out` port whose driven value depends on itself

Status: current

Second case of `G40301 comb_cycle` (lithos 11.11 directory rule 3, qualifier `out_port_self`), decision GA-59 (D30, ticket ~ZDBBA96): a read of an `out` port is not ordered, so `led = not led;` is a combinational cycle and never `G40302 comb_path_unassigned`; the refuse run must print no `G40302` (no `also_allow`). The primary span is the first item that defines a node of the cycle (GA-60), here the assignment to `led`. The refusing and accepting sources are `refuse/src/main.gln` and `accept/src/main.gln`; the fix is a `state`. Nothing was run: no galena compiler exists yet.
