Status: current

Rule: The H14 `progress` claim must carry the row's `within` and `when` (K7 semantic hash); a mismatch is `refuted(bound_mismatch)`.

Refused, `C53702 regen_latency`: `progress vbus_clamp: on v_bus within 1ms when v_bus > 30V;` (src/t.qz)

Fix: `progress vbus_clamp: on v_bus within 50us when v_bus > 30V;` (src/t.qz)
