# A109. `G70109 model_reads_impl`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A109. `G70109 model_reads_impl``.

- Rule: an action, a model guard or a regmap `commit at` reads no signal that depends on impl state (6.4). Refuse (line 1 `module dly(d: bool, q: out bool) on sys { state s: bool = false; s = d; q = s; }`, line 2): `module t(bus: Apb3, go: bool, y: out bool) on sys side controller { regmap regs on bus { k: rw u8; } model { state c: u8 = 0; action a when u.q { c = regs.k; } } impl refines model map { c = r } { state st: u2 wrap = 0; state r: u8 = 0; inst u = dly(d: st == 3); st +%= 1; if u.q { r = regs.k; } y = u.q; } }`. Accept: the same with `inst u = dly(d: go);` (a port input has a model source).
