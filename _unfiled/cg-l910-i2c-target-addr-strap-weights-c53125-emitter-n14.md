+++
id = "01MAHCXA8SZ9GQSYV952HAE5H0"
title = "CG-L910 i2c_target addr+strap weights, C53125 emitter (N14-L909, N14-L910)"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 2
reporter = "logandapp"
created = "2026-12-23T12:09:42Z"
updated = "2026-12-23T12:09:45Z"

[[acceptance]]
text = "i2c_target { addr, strap { pin: weight } } is read; string addr / list strap is R10201 syntax_unexpected; addr or reachable address above 0x7F or weight below 1 is C53125 facet_value_out_of_range; E10 C51001 bus_conflict uses weighted addresses; cases C51001__weighted_straps, __weighted_straps_accept, C53125__i2c_addr, R10201__i2c_addr_string pass"
bound = false
+++
