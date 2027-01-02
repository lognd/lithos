# Proof for chapter 11

Status: current | it belongs to the pages that name it

A *context* is a task or a handler, a *step* what 11.2 calls one. A *way* through a body follows its text. No condition is looked at and no time: both arms of an `if` are ways, and a wait that has a limit may end by it or be answered. The names `Q34...` stand for the rules of the page.

## 1. Taken for granted

- **(a)** A step is whole: while it lasts, no context runs that has one of its objects. The compiler sees to it by raising the level to the ceiling. The look of an `await` at all its objects and going to sleep are one step, and so are a change of an object, the looks behind it and waking who waits. For the ceilings, who changes an object has all objects of the conditions in which it stands.
- **(b)** The tick runs. It lies above all tasks, so a limit `d` ends its wait after at most `D = ceil(d * f) + 1` ticks: one is under way when the wait begins, and `ceil(d * f)` whole ones are not shorter than `d` at the highest frequency `f`. An operation that the chip ends takes at most the time that its page states.
- **(c)** Work between two waits ends: every loop has a bound but those that stand directly in a background task, no function calls itself (chapter 6), and a transaction whose bytes the driver moves ends by itself (9b.4). The processor has time left for the background, and background tasks take turns at their waits, also at one that ends at once.
- **(d)** The rules of 11.2 to 11.8 hold for the text.

## 2. Waits end

Outside the background each wait has a limit of its own, a limit around it that can stop it, or a time given by the chip (`Q34207`, `Q34208`). By (b) it ends. In a cleanup only the first and the last of these count, because no limit reaches in from outside.

*How long the waits under one limit `d` last together.* At most `min(sum, D + U)`: `sum` of their longest times, `U` the sum of the times that no limit stops, whole operations and cleanups, each sum the greatest on any way. If the limit does not pass, the first is the bound. When it has passed, a wait that it can stop takes no more time: it is stopped, or its answer is there. What is left are times that count in `U`. For a limit inside a limit take the inner bound for the waits inside.

*Which limits can count.* A limit begins and ends at a tick, and of those whose time is over at one tick the outermost counts. An inner one began no sooner than the one around it. If it does not last fewer ticks, it is over no sooner, and then the outer one counts: no way leads from it. If it lasts fewer, it can be over first. `ref/waits.py` follows just these ways.

## 3. Every wait can be answered

A wait of `k` is *answered* if one of its objects is in the set `G(j)` of another context `j`: the objects that `j` signals again and again. Let these be the least sets with this rule: `x` is in `G(k)` if

1. each wait of `k` for an event or a condition that has no limit is answered, and so is the event that starts `k`, if one does;
2. a way leads from the beginning of the body of `k` to a step that signals `x`, by the limit of a condition only if another context changes one of its objects again and again, and each wait for an event or a condition on it is answered, whether the way passes it by its answer or by a limit;
3. a way leads out of each loop without a bound in `k` that does not contain that step; each wait that it passes by an answer is answered, and a limit may lead it past any other wait for an event. For a wait whose condition no other context changes again and again a way leads out if it holds, and one if it does not.

`ref/waits.py` starts with empty sets and adds until nothing changes. More in the sets opens more ways and closes none, so the sets only grow, and this ends. In an accepted program every wait for an event or a condition, and every start by an event, is answered.

**Claim.** *Let `x` be in `G(k)`. From every state that an accepted program can reach, some order of steps leads to a signal of `x` by `k`.*

By induction over the round in which `x` came into the set. First, `k` can go on from wherever it stands: a wait with a limit ends by section 2; a wait without one is by rule 1 for something that came into the set of another context in an earlier round, so by induction its signal can still come; in the same way `k` can be started. By (c) `k` comes to the end of its body, which begins again, or to the beginning of a loop without a bound. If the step stands in that loop, the way of rule 2 passes this beginning, and `k` can follow it. If not, rule 3 leads `k` out, and so in the end to the beginning of the body or of the loop with the step. The waits on these ways are answered by the induction, or their limits lead past them. No condition is looked at, so `k` may take them.

*So every wait can be answered:* its context stands in the wait, some order of steps leads to the signal, and nobody takes the signal away, for an event has one use (`Q34215`) and a condition takes nothing. A wait with a limit in front of an endless loop can end before the order of steps gets there; that is the case that the page does not claim.

*Why rule 2 asks for an answer also where a limit leads past the wait.* It is the way in front of the signal. Without this `p` with `await a within 1s; b.signal();` and `q` with `await b; a.signal();` would be accepted, for each limit that passes starts them again. But then nothing except the limits keeps them going, and a way out behind the limit, `catch return`, stops both for ever. With the rule somebody has to signal who waits for neither. Rule 3 can be content with the limit of an event: there the signal has been sent, and the limit only brings `k` back to it, as in `req.signal(); await ans within 5ms;`. Not with that of a condition which nobody changes again: it can hold for ever, then its limit never passes, and `k` never leaves the loop.

**What comes once.** Let the body of `k` end in a loop that no way leaves. `F(k)` holds each `x` that is signalled on every way from the beginning to that loop, before any wait that is not answered, and on no way on which the body ends and begins again. Such a signal comes, for `k` goes on until that loop by the first part of the proof, and it comes once. It answers

- a wait for the event `x`, if on no way to this wait, and on no way from it back to the beginning of the body, the waiter has taken or cleared `x` before: only the waiter takes it, so it is still there or still to come;
- every wait for a shared object `x` that no other context changes, and `k` not again in its loop: when its last store has been made it stays as it is. If the condition does not hold then it is never true, and that is the case that the page names.

*The other direction,* that a refused program has a reason, is not needed for any promise. The walk asks for it all the same. In every refused program but for two of 33,144 one of the named waits hangs in some state, or it is answered only by a context that has gone past a wait by its limit while nobody could have answered it. Others can be named with it because they rest on it. In the two a context signals in front of a wait and again on each way behind it, and the rule looks for one way. And when all of them are repaired none hangs any more.

## 4. No signal is lost

`await e` looks at the bit and goes to sleep in one step (a). A signal comes before that step, and then the look finds the bit; or after it, and then it finds the context asleep and wakes it. There is one place for the name of the one context that waits, and `Q34215` allows no second one. For a condition whoever changes one of its objects looks at it behind the change, in the same step, for every context that sleeps in such a wait. So there is no moment at which the condition holds and its waiter has not been told. An object with an `age`, a pin or `now()` can change without a step of a context; `Q34218` keeps them out.

## 5. No change is lost

Let a release of `k` store `x`, and let another context change `x` as well. The store buries a change if the change is in `x` before, not in the new value, and `k` did not know of it. By `Q34134` one of these holds:

- `x` itself is in the new value, as it is in the open lock, or a copy that was read in this lock. From there to the store nobody else runs that has `x` (a), so every change is in it.
- No copy of `x` from before the lock is in the new value, and the last read of `x` stands in the same lock of `x`: `k` knows every change.
- No copy of `x` is in the new value, and `k` has not read `x` in this release, or the value came in behind a wait behind the last read. Then the page says that the last store counts.

So a copy from outside the open lock is never the only one in the new value. That is the case that loses a change although the last read stands in the lock: `let a = n.get(); lock n { if n > 0 { n = a - 1; } }`.

Nobody sees half a change, because a change is a step.

## 6. Locks

A lock opens only when its context runs, and then no context with the object is inside a step of its own: one above would still run, and one below that has the lock open keeps every context up to the ceiling from starting or going on. So a lock never waits. No lock stands in a lock, so the state in which an object is at the beginning of a lock is the one in which the last lock left it.
