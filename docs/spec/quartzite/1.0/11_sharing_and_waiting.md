# 11. Sharing and waiting

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

How contexts share an object so that nobody sees half a change and no change is lost, what a wait is, and why none lasts longer than the program says.

## 11.1 What you write and what you read

```quartzite
shared presses: u16 = 0;
event pressed;

fn on_btn(n: shared u16, e: event) inside interrupt {
    lock n { n = n +| 1; }
    e.signal();
}

task show(n: shared u16, e: event, tx: Usart<Tx>) {
    await e;
    var new: u16 = 0;
    lock n { new = n; n = 0; }
    tx.print("{new} more\n");
}

board.btn.falling -> on_btn(presses, pressed) every >= 5ms budget 2us;
run show(presses, pressed, tx) background;
```

The handler counts, the task takes the count and sets it to 0. The commonest mistake takes two steps for that:

```text
Q34134 shared_rmw_split: `on_btn` can change `n` after line 11 has read it, and here that change would be lost
  --> presses.qz:12:5
12 |     n.set(0);
   |     ^^^^^^^^
   = note: read it and set it in one `lock n { .. }`, or make the new value from `n` itself
```

## 11.2 Shared objects

`shared x: T = v;` at the top level is an object for several contexts. A body gets it through a parameter, `n: shared u16`, else it is `Q34018 context_resource_not_parameter`.

| In a body | What it does |
|---|---|
| `x.get()` | gives a copy of the whole object; with an `age`: 13.7 |
| `x.set(v)` | stores a whole new value |
| `lock x { .. }` | inside, `x` is the object itself: `x = x + 1;`, `x.speed = 3;` |
| `lock (a, b) { .. }` | the same for several at once |

- Any other use is `Q34101 shared_access_outside_lock`: `x = 1;` is refused, `x.set(1);` accepted.
- Each of the four is *one step*: meanwhile no other context runs that has the object. So are a call of a queue, `signal`, `clear`, and the count of `on .error -> count(errs)` (14.4).
- Between two steps others run: a copy can be old as soon as it is there, and two copies come from two moments. Take what belongs together under one `lock (a, b)`.
- Who sees a signal or a value sees all that its context wrote before it.
- One object never has two names in a body: `f(n, n)`, also on a run line or an arrow, and `lock (n, n)` are `Q43006 static_lent_twice`.

## 11.3 No change is lost

If another context changes `x` too, a release may store it in three cases, else it is `Q34134 shared_rmw_split`.

1. **The new value is made from what `x` is now**, in the lock that stores it: `lock n { n = n + 1; }`. A copy may take part, `lock n { n = n - a; }`, for what came since stays in `n`.
2. **The release has not read `x`, or its last read stands in the same lock of `x`**: `n.set(0);` alone, `lock n { new = n; n = 0; }`.
3. **The new value came in behind a wait, and this wait stands behind the last read**: `tx.print("{want.get()}\n"); let v = read_speed(rx) catch return; want.set(v);`.

In 2 and 3 no copy of `x` from before that lock is in the new value: `let a = n.get(); lock n { if n > 0 { n = a - 1; } }` is refused, also when `a` goes through other names or a function.

A condition reads its objects: `await flag.get(); flag.set(false);` is refused, and such a flag is an event (11.6). All runs of a background body are one release here. Levels do not help: they can change.

## 11.4 Locks

- **A lock never waits.** The *ceiling* of an object is the highest level of a context that has it. While a lock is open no context up to that level starts or goes on; those above do. So there is no order of locks to keep, and no deadlock.
- No lock stands in a lock, also not through a function: `Q34135 lock_in_lock`. `lock a { lock b { a = b; } }` is refused, `lock (a, b) { a = b; }` accepted. A single step for another object is no lock: `lock a { a = b.get(); e.signal(); }` is accepted.
- Nothing waits in a lock (11.7), and every loop in it has a bound (6.4). How long it lasts is computed, or stated by `lock x budget 5us { .. }` (12.6).

## 11.5 Queues

`shared q: queue<T, N>;` holds up to `N` values, the oldest first, and is empty at the start.

| Call | Gives |
|---|---|
| `q.push(v)` | `?void`: `none` when the queue is full; then it stays as it was |
| `q.push_overwrite(v)` | nothing; a full queue drops its oldest value first |
| `q.pop()` | `?T`: takes the oldest value out, or `none` |
| `q.len()`, `q.is_empty()`, `q.is_full()` | what is in it now |

Each call is a whole change in one step, so 11.3 asks for nothing more; calls that belong together stand in one `lock q { .. }`. A push answers `await not q.is_empty();`, a pop `await not q.is_full();`.

## 11.6 Events

`event e;` is one bit, clear at the start. `e.signal()` sets it; `await e` waits until it is set, and clears it.

- A signal before the wait counts: the wait ends at once. Two signals before it are one; where each matters, count them or use a queue.
- **An event has one use.** One context waits for it, or one arrow starts a task by it. Only that context may call `e.clear()`. A second use is `Q34215 event_used_twice`, a second arrow `Q33301 source_bound_twice`: it could take the signal of the first. For several, signal an event for each, or let them wait for a condition: it takes nothing, so any number may wait for one object.
- After a limit the signal can still come, and the next wait would take it for its own. So stop the source, call `e.clear();`, then send the next request: behind it the `clear` would throw a quick answer away.

## 11.7 Work, waits and limits

A call is *work* or a *wait*. Work is processor time and belongs to the budget, `C` in chapter 12. In a wait others run; how long it can last counts in `S`, inside a transaction of a memory also in `H`.

| Call | Is | A limit |
|---|---|---|
| a step (11.2), a pin, `rx.read()`, `can_tx.send(..)`, a conversion (9a.3), all that is not below | work | |
| `gyro.read()`, each transaction on SPI or I2C: the driver moves the bytes itself (9b.3) | work | does not cut it |
| `await`, `sleep(d)`, `poll_until(..)`, `tx.print(..)`, `t.wait()`, the pause in `air.read()` (9a.4) | wait | ends it |
| `log.write(..)` to a memory on a bus (9b.5) | wait, also in `H` | ends it |
| `f.erase(..)`, `f.write(..)`, `st.save(..)` | wait, also in `H` | does not end it |
| `s.fire(for: d)`, `t.cancel()`, the waits of a cleanup | wait | does not end it |

- Only what the first line names may stand in a handler or a lock, also through a function: else it is `Q34001 effect_waits_in_interrupt` or `Q34006 effect_waits_in_lock`.
- **`await c` looks at the condition `c` at once. From then on whoever changes an object of `c` looks at it, right behind the change, and wakes the task when it holds.** A look at all objects of `c`, with going to sleep or with the change, is one step. So a change costs one look for each condition that waits for its object: this is work of who makes the change, and for the ceilings it has all objects of `c`. Later `c` can be false again.
- An event stands alone: `await go or flag.get()` is `Q34250 await_event_not_alone`. Let who changes `flag` signal `go` too.
- `c` reads shared objects and values of the body, and changes nothing. It is asked often, also by the context that stores, so it gets handles behind `&` only, as in `poll_until`. Without a shared object it is `Q34214 await_cond_reads_no_shared`, with a `pop` or a `clear` in it `Q34249 await_cond_has_effect`. A pin, a register, `now()` or an object with an `age` in it is `Q34218 await_cond_source_not_shared`: nobody looks when these change. Use `poll_until(c, every: p)`, for a time `sleep` or `within`.
- **Outside the background every wait has a limit:** at the wait, `await e within 5ms`; around it, `within 5ms { .. } catch { .. }`, or around a call; or the chip ends it, and its page says when. Else it is `Q34207 condition_without_limit` for a condition, `Q34208 wait_without_limit` for the others.
- When a limit passes, the wait ends with `error.Timeout`, and the block that has the limit is left, with its cleanups (14.5). A signal that is there when the task runs again counts. A limit never lasts less than `d`, and up to `ceil(d * f_max) + 1` ticks (4.6). Chapter 12 counts these: at 1kHz `sleep(1ms)` can last 2ms.
- **When two limits pass at the same tick, the outer one answers**: its time is over for all that stands in it. So one that is not shorter than one around it never counts.
- No limit reaches into a cleanup from outside: under `within 5ms { .. }` a `defer { await off; }` is `Q34208`, and `defer { await off within 1ms catch { bad.set(true); }; }` accepted.
- **What a limit does not end goes on to its end.** If `d` is shorter than all these waits under it, it is `Q34248 limit_too_short`: for an erase of up to 25ms `within 20ms { try f.erase(3); } catch { .. }` is refused, `within 30ms` accepted. The `catch` stays (6.5): with `await e;` in front, the erase can begin just before the limit passes, and at 1kHz the block lasts up to 56ms.

## 11.8 Somebody has to answer

- **Every wait for an event or a condition, with a limit or without, needs another context that signals it again and again**, and so does every task that an event starts. Else it is `Q34220 wait_no_wake_action`. A step that changes an object of the condition is such a signal, and so is an arrow, `board.btn.falling -> pressed;`.
- A signal counts only if it can come whatever has happened before. In front of a loop without a bound it does not, unless the task can leave that loop, whether the conditions in it hold or not; nor behind a wait that nobody answers, nor from a context that can stand in such a wait for ever or that nobody starts.
- **So where two wait for each other, a third one begins.** `p` with `await a; b.signal();` and `q` with `await b; a.signal();` are refused, also with limits, for only these would keep them going. With a third context that signals `a` they are accepted. So is `req.signal(); await ans within 5ms;` where `req` starts a task that signals `ans`: the signal stands in front of the wait, and the limit lets the body begin again.
- **A signal that comes once answers a wait that comes once.** `setup` says `ready.signal();` in front of a loop that it never leaves, and no `if` can skip it. Then `show` may say `await ready;` in front of its own loop. If `ready` is an object that nobody changes any more, it answers every wait for it.
- **A background task may wait without a limit.** A loop that stands directly in it needs no bound. Background tasks take turns at their waits, also at one that ends at once, so every way through the body and through such a loop has one: `Q34240 background_never_suspends`. `for i in 0..8 { show(i); sleep(100ms); }` is enough; `while` may have no round, `gyro.read()` is no wait.

## 11.9 What is promised

In every accepted program, whoever interrupts whom:

1. **Waits end.** Outside the background nobody waits longer than the limits and what goes on to its end.
2. **Every wait can be answered:** while no mode stops a sender, a way leads to its signal from every state that the program reaches. An `if` that is never true, a limit that always or never passes, or a silent source can keep it waiting; the watchdog can find that (13.3).
3. **No signal is lost** between the look at an object and the wait for it.
4. **No change is lost** but one that a last store is meant to replace (11.3), and nobody sees half of one.

## 11.10 What this rests on

- `ref/waits.py` is the reference for 11.3 to 11.8, `ref/waits_proof.md` the proof of 11.9. `ref/waits.txt` has 610 programs in its small language.
- Two programs in C go through all orders of the steps, one for the waits, one for the values, and know no rule of this page. `ref/waits_walk.py` draws their graphs, finds what the text alone decides, and runs a clock through each release. They agree with the reference on 103,089 random programs, but for two that it refuses though they never hang, on 118,362 of the 365,085 whose two bodies signal and await two events in up to three steps, and on all 17,472 with up to three steps on one object. They find all 97 wrong versions.

Not claimed: that a signal comes in time; anything about a value that goes through a `static`, a queue or another shared object and is stored later; that tasks with deadlines leave time for the background; that a wait with a limit in front of a loop without a bound is answered before its limit.
