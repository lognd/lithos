Q51005 reg_rc_second_read
second read of a read-to-clear register in one expression
fix: write the accepted form stated in quartzite 17.1

Status: current. Stub: the defining section states the rule but gives no source spelling of the queue `q` (B17.5 gives `q.push(uart.rxd.take()) orelse q.push_overwrite(uart.rxd.take())` with no declaration of `q`); a case would invent syntax.
