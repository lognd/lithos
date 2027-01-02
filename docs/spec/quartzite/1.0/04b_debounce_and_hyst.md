# 4b. Contacts that bounce, values near a limit

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A contact that closes opens and closes a few times more before it rests. A voltage near a limit crosses it again and again. Two store modes take care of that: a `static` with `debounce` takes a new value only when it has lasted, one with `hyst` only when a number is surely beyond a limit. This page says when each of them changes and what you can rely on.

## 4b.1 What you write and what you read

```quartzite
task counter(btn: Input, presses: shared u16) {
    static down: bool debounce(20ms) = false;
    let was = down;
    down = btn.pressed();
    if down and not was { lock presses { presses = presses +| 1; } }
}

run counter(board.btn, presses) every 5ms budget 10us;
```

Each press counts once, however the contact bounces. The commonest mistake is a time that the period of the task does not divide:

```text
Q27206 debounce_not_whole_stores: `counter` stores every 6ms, and 20ms are 3.33 stores
  = note: `debounce(24ms)`, or `debounce(20ms, .ceil)`, which is the same
```

## 4b.2 `debounce`

1. `static p: bool debounce(d) = false;` takes a new value when it has been stored `n` times in a row, with `n = d / T` and `T` the period of the task. One store of the old value starts the row again. Whoever reads `p` gets the value that it has taken.
2. `n` is a whole number and at least 2, else `Q27206`: with `every 20ms` the line above is refused. `debounce(d, .ceil)` and `debounce(d, .floor)` round it.
3. A task without a period cannot count in time: `Q25609 period_unknown`. The store stands in every way through the body, once; nothing finds a second one.
4. **What bounces for at most `d` counts once.** Each press gives one change, and each release one more. So a `d` below the `bounce` in the part file of the switch is `Q25608 debounce_below_bounce`. Where neither the part nor the policy, `input.bounce`, says how long the contact bounces, it is `Q07203 bounce_unknown`.
5. The change comes `d` after the contact has begun to rest, at the latest. A pulse shorter than `d - T` changes nothing. If a release can come `L` late, the first time is longer by `L` and the second one shorter; the report prints both.

Why each press counts once: a second change would need two full rows while the contact bounces, `2 * n` stores. The first and the last of them lie more than `2 * n - 2` periods apart, even if each store comes anywhere inside its period, and for `n` of 2 and more that is `d` or longer.

## 4b.3 `hyst`

```quartzite
task guard(cell: Sensor<auto>, lamp: Output) {
    static empty: bool hyst(on: hi < 1100mV, off: lo > 1200mV, trip_within: 100mV) = false;
    let v = try cell.read();
    empty.feed(v);
    lamp.set(empty);
}
```

1. `hyst(on: hi < a, off: lo > b)`, with `a` below `b`, becomes `true` when a number is surely below `a`, and `false` when one is surely above `b`. Between them it keeps its value. `hyst(on: lo > a, off: hi < b)`, with `a` above `b`, looks the other way, for something that gets too hot.
2. It is fed: `empty.feed(v);`. `empty = v;` is `Q25613 hyst_is_fed`, for a number is no truth value.
3. `hi < x` and `lo > x` are the only edges, because only these say *surely*: `on: hi > a` is `Q25612 hyst_edge_not_certain`, two edges to one side as well. Limits that are equal or in the wrong order are `Q25604 hyst_edges_crossed`, and a limit that no number of this type can pass is `Q25605 hyst_edge_unreachable`.
4. **It never changes for nothing.** While the true value is at `a` or above, `empty` does not become true. A value that wanders inside its bound changes it at most once.
5. **The price is that it changes late.** With a bound of 24mV and 1.3% `hi < 3100mV` is certain only below 2972mV. `trip_within: 300mV` says how far from its limit that point may lie. A number with a bound needs the word, else `Q27211 trip_within_missing`; a point further away is `Q25611 hyst_point_too_far`.

The report prints all four points:

```text
low     on: surely below 2972mV, never above 3100mV      off: surely above 3642mV, never below 3500mV
```

6. Each edge is one comparison of the count (4a.5). The point behind *surely* is `lo` of the first count that does not pass the edge, before `lo` is rounded: all smaller true values can only be read as counts that pass.

## 4b.4 Both

1. They remember something from release to release. So they want a `static` or a `retained` one; on a `var` it is `R25610 mode_needs_static`.
2. They keep a `bool`, else `R25301`.
3. A change of the mode of the program leaves them as they are. `= false on [mode.flight.entry] -> init;` starts them again (chapter 10b).
4. For a number that shall stay inside its type there is the store mode `sat` (3.4), for a filter `std.control` (chapter 21).

## 4b.5 What this rests on

- `ref/bounds_proof.md` proves the two claims in bold type of 4b.2 and 4b.3. `ref/stored_modes.py` gives for a declaration, a period or a bound, and a row of values: the number of stores, the comparisons, the points of 4b.3 and what is stored after each value, or the code of a mistake. A compiler gives the answers of `ref/stored_modes.txt`; there are 334.
- `ref/stored_modes_attack.py` has no counter and no formula for a point. It lets a contact bounce in continuous time while a task looks at it late, and asks for each number of a type which true values can stand behind it. In 105,000 runs with 209,000 presses and releases each counted once, and at 14,000 edges nothing was wrong.

Not claimed: that a bounce time in a part file is that of your switch; that a contact which bounces in the middle of its rest is noticed.
