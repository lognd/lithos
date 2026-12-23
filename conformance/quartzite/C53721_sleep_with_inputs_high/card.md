Status: current

Rule: A sleep entry (an ENABLE low not shown to end within `t_rst.hi`) lowers ENABLE only once every high-side input is low; one is low from the commit event of a write, to the channel whose timer pin drives it, that holds it inactive for the whole period (`0%` where that pin is `out:`, `100%` where it is `out_n:`, at an end the timer profile holds), or, on the generated panic path, one made low by a `.outputs_disabled` break write of that timer that the path makes before ENABLE's safe state (the break latency and the input's fall on its pull are not counted).

Refused, `C53721 sleep_with_inputs_high`: `task brake_bridge(en: Pin[Output], pwm: Saturating<Pwm3>) { en.set(false); pwm.duty([0%, 0%, 0%]) commit at tim1.update; }` (src/t.qz); `run brake_bridge(en, pwm) every 10ms budget 20us;` (src/t.qz)

Fix: `task brake_bridge(pwm: Saturating<Pwm3>) { pwm.duty([0%, 0%, 0%]) commit at tim1.update; }` (src/t.qz); `run brake_bridge(pwm) every 10ms budget 20us;` (src/t.qz)
