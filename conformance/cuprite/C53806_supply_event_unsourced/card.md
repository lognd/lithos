Status: current

Rule: Every supply event row carries `source`.

Refused, `C53806 supply_event_unsourced`: `port vin: Power.dc.in { supply_event from tables.fx_events [load_dump_58v_unsourced] }` (src/board.cup)

Fix: `port vin: Power.dc.in { supply_event from tables.fx_events [load_dump_58v] }` (src/board.cup)
