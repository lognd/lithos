# A59. `G30109 inst_domain_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A59. `G30109 inst_domain_missing``.

- Bug class: A file-level instance in a two-domain fabric that does not say which domain it runs in.
- Evidence: (no mined commit; rule from 6.3, `inst` row)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
module blink(led: out bool) on sys {
    state t: u24 wrap = 0;
    t +%= 1;
    state led_r: bool = false; led_r = t.as_bits()[23:23].bool(); led = led_r;
}
inst b = blink(led: board.led);              // two domains in the fabric, no `on`
```
- Fixtures: the fabric fixture; `board_netlist` with an `led` field.
- Expected: `G30109 inst_domain_missing`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:7:1`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
module blink(led: out bool) on sys {
    state t: u24 wrap = 0;
    t +%= 1;
    state led_r: bool = false; led_r = t.as_bits()[23:23].bool(); led = led_r;
}
inst b = blink(led: board.led) on sys;
```
- Why better: The implicit `top` has no single domain once the fabric has two; stating `on sys` keeps the instance domain a written fact, never a pick.
