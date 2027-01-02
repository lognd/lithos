# 22. Hardware-wired flow: one arrow

Status: current

Since 1.0: [10. Tasks, handlers and the runtime](../../1.0/10_tasks_and_handlers.md) goes before this text.

## 22.1 Why

Peripherals talk to each other without the core: a timer update triggers an ADC conversion, the ADC end-of-conversion raises a DMA request, the DMA half-complete raises an event, an event wakes a task. C configures this with register writes across three peripherals; the bugs are the wrong mux value, a channel used by two generators, an edge expected as a level, an event that stops in sleep, software starts racing hardware triggers. There is one spelling for "when X happens, Y happens": the arrow.

## 22.2 The arrow

`A -> B [clauses];` is a typed flow statement. The **kind** is decided by the operand types; the **lowering** by the profile; the report prints what was allocated.

| Left | Right | Kind | Lowering |
| --- | --- | --- | --- |
| hardware generator (`tim2.update`, `btn.falling`, `ac0.out`) | hardware user (`adc1.start`, `tcb0.capture`, `evout.pa2`) | **route** | EVSYS channel, `TRGO`, `DMAMUX`, `EXTI` line |
| data register (`adc1.data`, `usart1.rxd`) or memory | buffer (`ring`, `[]T`) or data register | **stream** | DMA request, stream, mux; circular for `ring` |
| hardware generator | `inside interrupt` fn instance | **vector** | vector table slot, generated demux for shared vectors |
| completion (`buf.half`, `transfer.done`), generator, or `event` | `event` | **signal** | handler epilogue or hardware event flag |
| `event` or completion | `run t(..)` | **trigger** | the triggered (`on e`) schedule of that task instance; `e -> run t(..) clauses;` is the one spelling, and `run t(..) on e` is refused (`Q10310 spelling_run_on_event`, fix-it the arrow), since only the arrow can also express a level trigger |
| a level source, `x.level(.asserted)` | `run t(..)` | **level trigger** | mask the line, signal the task; the task clears the source, then the line is unmasked and its level re-checked (22.3) |

Clauses: on a trigger or level trigger (`-> run t(..)`), the run-line clauses of 20.1 after the schedule, in the `run_line` order of 20.1 (`every >= d [assumed(..)]` (inter-arrival, 20.1, 22.3), `deadline`, `budget`, `frame`, the reactions `on .fault -> ..`, `on .error -> ..`, `remask ..` (level triggers, 22.3), `above` / `below` / `alongside`, `core <name>` (20.4)); otherwise, in this order, `every >= d [assumed(..)]` (vectors and signals from an external-edge or event source, inter-arrival override, 20.1, 22.3), `deadline d` (vectors; may only tighten the derived one, 20.1), `budget d` (vectors, mandatory), `in sleep(mode)` (routes), `paced_by gen` (streams whose sink raises no request), `align(k)` (streams into a `ring`), `{ half -> x; full -> y; idle -> z; error -> h; }` (completion arrows nested on a stream), `as name` (names the arrow for claims and the report, section 35), `core <name>` (multi-core images, 20.4). Every arrow also carries the derived rate contract `rate(step:, hold:, edge_res:)` of its run (13), and a vector or trigger from an external-edge source inherits that source's `rate` and `on .storm` clause (21.3).

An arrow has no leading kind word. An optional `route`, `stream` or `vector` word is refused (`Q10311 spelling_arrow_kind_word`, fix-it: delete the word), since the report prints every arrow's kind and `as name` names an arrow.

Chains read top to bottom and are the natural spelling of a pipeline:

```quartzite
board.tim3.update(1kHz)
    -> board.adc1.scan([ch(0), ch(1), ch(2), ch(3)])          // route
    -> pack_buf: ring<vec<Counts<adc1>, 4>, 64> align(4)       // stream
           { half -> pack_half; error -> adc_fault; };         // signals: completion arrows nested on the stream (a clause, 22.2)

event pack_half; event adc_fault; event btn_event;
pack_half -> run dsp(pack_buf, pack_out) budget 400us;
board.usart1.rxne -> on_rx(rx, rx_q) budget 2us;               // vector
board.btn.falling -> btn_event every >= 10ms;                  // signal; a pin edge is rate-bounded (22.3)
```

## 22.3 Rules

Pages in this section:

- [22. Hardware-wired flow: one arrow (continued)](01_generators_and_users_are_profile_names_with_an_e.md)
- [22.4-22.5 The ADC pipeline and its cards](02_22_4_the_adc_pipeline_end_to_end.md)
