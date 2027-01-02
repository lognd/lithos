Status: current

Rule: A board that declares a bridge authors CU-B2 row 1; every derived `dead_time` row copies its `proved_by`.

Refused, `C53813 bridge_off_time_missing`: `inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);` (src/board.cup)

Fix: `require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;` (src/board.cup)
