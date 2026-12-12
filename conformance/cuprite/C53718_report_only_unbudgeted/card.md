Status: current

Rule: A report-only fault moves protection to firmware and needs a budgeted `progress` row.

Refused, `C53718 report_only_unbudgeted`: `net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }` (src/board.cup)

Fix: `require progress ocp_fw: on fault within 2us when drv.fault proved_by quartzite:t.current;` (src/board.cup)
