Status: current

Rule: Every functional mode keeps the supply above the UVLO fall threshold through every supply event, and above the rise threshold after it (decision N14-C93) (the drive nets below UVLO fall are `C53815 brownout_drive_not_off`).

Refused, `C53805 uvlo_window`: `port vin: Power.dc.in { supply_event from std.tables.auto12v@snoaa13 [pulse_4_crank] }` (src/board.cup)

Fix: `power_mode cranking;` (src/board.cup)
