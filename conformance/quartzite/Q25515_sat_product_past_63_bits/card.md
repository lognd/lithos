### Q25515 sat_product_past_63_bits
Status: current

Rule: `a *| b` and `x *|= e;` convert the exact product into the type of the left operand, and an exact product whose interval corners pass 63 bits is refused by name, never wrapped (quartzite 3.1 rule 8, card C3.10, N14-L499). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`): two `u32` states multiplied, `v = h *| h;` (4294967295 squared is past 63 bits).
Expected: `Q25515 sat_product_past_63_bits` at `src/main.qz:5:9`.

Fix (`accept/`): narrow an operand with `.to` and a mode, or give it an interval, so the product stays inside 63 bits.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
