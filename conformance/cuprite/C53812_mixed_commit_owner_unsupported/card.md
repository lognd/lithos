Status: current

Rule: v0: every bridge of a board has one K6a commit owner, and CU-B2 rows are not bridge-qualified.

Refused, `C53812 mixed_commit_owner_unsupported`: `require hard_fault(br): bridge_off within 8ms source "SOA" proved_by quartzite:t.current;` (src/board.cup)

Fix: `require hard_fault: bridge_off within 8ms source "SOA" proved_by quartzite:t.current;` (src/board.cup)
