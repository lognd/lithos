# Proof for chapter 12

Status: current | it belongs to the pages that name it

The letters are those of chapter 12, and `E_j = C_j + H_j`. Time is counted in whole units. A release is *open* from the moment it is ready to its end.

A task is *tied* to its starter `g`, one job with it (12.5), when `g` lies at or above it and `o_g = 0`. **A release of a tied task counts as ready from the moment at which the release of `g` that starts it is ready,** and if `g` is tied itself, from the moment at which that release counts as ready. Until its signal it cannot run. Every other release is ready when it can run for the first time. A release *presses* when it can run, runs, or waits in its own transaction: then no context below it starts or comes back, by (a).

## 1. Taken for granted

- **(a)** One processor. A context starts, or comes back from a wait outside a transaction, only when its level is above the system level: the highest of the levels of the contexts on the stack and of the ceilings of their open sections and transactions. A wait inside a transaction stays on the stack. Contexts of one level do not interrupt each other. Transactions do not nest.
- **(b)** At most `n_j` releases of `j` are due in any time `T_j`. A release is ready at most `J_j` after it is due; for rows with a starter section 3 shows it, for a distance that the tick keeps Lemma 3. A row with `n_j > 1` and the interrupt of a driver are handlers: they do not wait. The rows are those of all modes, so their set never changes, and a context that a mode starts again keeps its beat (10b.3).
- **(c)** The times and limits of the table hold, each at its greatest over all ways through a body. A wait is over at the signal of another context that ends it, or when an interrupt comes that does (the tick, for a limit); the handler of this interrupt is a row above the context.
- **(d)** Some processor time follows every wait, in a release and in a transaction.
- **(e)** `J_i + R_i <= D_i <= T_i` for every row that has a number.
- **(f)** The core sleeps only when no context can run, and it runs again at most `idle` after an event.
- **(g)** One release of `g` brings about at most `k_g` interrupts of a driver. They are due while it is open; at any instant at most `q` can still become due from releases that have ended.
- **(h)** One release of a starter `g` starts at most one release of `i`, by a signal that it gives while it runs. Starters form no ring: that of `i`, that of this one, and so on, end at a row of the hardware. The tick is one, and none of its interrupts is lost, since it is a row that ends before it is due again.

Nothing is assumed about what the contexts do below these bounds. What the hardware needs to enter and leave an interrupt is in `C`, on an AVR with the one instruction of the interrupted code that runs between two handlers: so (a) holds without a delay of its own.

## 2. Lemmas

**Lemma 0, one job.** *From the moment at which a release of a tied task `i` is ready to its end, but for its own waits outside transactions, there is always a release at or above the level of `i` that presses.*
The release of `g` presses from the moment it can run to its end, for it never waits outside a transaction; if `g` is tied itself, the lemma for `g` speaks for the time before. The signal comes while `g` runs. From then on `i` can run, and it presses to its end but for its waits outside.

**Lemma 1, hold-ups.** *While a release at or above the level of `i` presses, the contexts below `i` run in at most one outermost section or transaction, which was open before and has its ceiling at or above the level of `i`, or the core is waking up. It is over after at most `B_i`.*
A context below `i` runs then only under a ceiling at or above the level of `i`, and it can only have raised it before. Two contexts below `i` cannot both have such a ceiling raised: the second would have started under the ceiling of the first. If the core sleeps when the first of them can run, no context below runs. Either a transaction with a ceiling at or above the level of `i` is waiting, and `W` holds the times to wake behind its waits; or nothing holds it up but the time to wake (f), and nobody below starts before it. When the ceiling falls, `i` or a row at or above its level runs. By Lemma 0 a release of `i` has `o_i + 1` such pieces, parted by its waits outside transactions; the signal of its starter parts nothing. A section that holds up `g` and belongs to a row below `g`, but not below `i`, is none of them: it is work of that row, and the sum of `i` has it. The one behind a wait begins at the signal, or when the interrupt comes that ends the wait: its handler keeps the contexts below from starting as `i` does, and the time that it takes is that of a row above.

**Lemma 1a, waits in transactions.** *From the beginning of a wait inside a transaction until its context goes on, all time that does not belong to rows above the ceiling, to their work and their own transactions, is at most the length of the wait and one `idle`.*
Until the wait ends this is the wait itself. From then on the context can go on unless a row above has the core or a transaction open. A core on which a context can run does not fall asleep (f), so it wakes at most once more for this context; when it wakes behind the wait of a transaction above, that belongs to that one. So `H` and `w_h` hold one `idle` for each such wait.

**Lemma 2, the carry.** *Let every release of `j` end at most `R_j` after it was ready, `R_j <= T_j - J_j`. In a window of length `t`, `j` runs or waits in transactions for at most `k * E_j`, with `k = ceil((t + J_j + R_j - E_j) / T_j)`.*
Let the oldest release with work in the window have been ready `y` before the window begins (`y` may be negative), and let `m` releases have work there. The last of them became ready at least `(m - 1) * T_j - J_j - y` after the beginning, and before the end, so `(m - 1) * T_j < t + J_j + y`.
If `y <= R_j - E_j`, then `m <= k`, and each has at most `E_j`.
Else `y = R_j - E_j + x` with `0 < x < E_j`. The oldest ends at most `E_j - x` after the beginning, so it has at most that in the window. If `m <= k`, the sum is below `k * E_j`. Else `m = k + 1`, because `(m - 1) * T_j < k * T_j + x` and `x < T_j`. The last one became ready `k * T_j - J_j - y` after the beginning or later, which leaves it at most `t + J_j + y - k * T_j <= x`. Together `(E_j - x) + (k - 1) * E_j + x = k * E_j`.

*If no release of `j` that was ready before the window is open when it begins, `n_j * ceil((t + J_j) / T_j)` releases are enough:* only those that become ready inside it have work there.
*A driver:* it does not wait, so only the interrupts count that become ready in the window. They are due in a stretch that is `t + J_j` long and ends with it. At most `q` come from releases that had ended before that stretch. The others come from releases of `g` that are open at some time in it, so these are ready in it or less than `R_g` before it: at most `n_g * ceil((t + J_j + J_g + R_g) / T_g)`, with `k_g` interrupts each. Where a cause has no `R_g`, only the spacing of the hardware is left.

**Lemma 3, a distance that the tick keeps.** Let `u` be the time between two ticks; tick `k` is due at `k * u`.
*A line that the tick opens has `T = d` and `J = 0`.* The entry of its handler at the instant `e` reads `k = now()`: tick `k + 1` is not due before `e`, so tick `k + 1 + ceil(d / u)`, which opens the line (10.5), is not due before `e + d`. The next interrupt comes after that and is ready at once, and the last one was ready at `e` or before. How late the tick is does not matter.
*A start that keeps a distance has `T = d`, and the tick is its starter.* It is due at its signal if the last one was due at least `d` before, and then it is ready at once. Else it is due at the first tick for which that holds, and the handler of this tick gives it. So two are always due at least `d` apart.

## 3. The theorem

*If the numbers of some rows and transactions solve the equations and need no number outside this set, every release of these rows ends at most `R_i` after it was ready, and every one of these transactions at most `W_h` after it began.*

Suppose not, and let `t*` be the first instant at which a bound has passed. The lemmas may then be used for every window that ends at or before `t*`.

**A row.** A release of `i` is ready at `r` and open at `t* = r + R_i`. Let `Q` be `i` and the rows at or above its level with `o = 0`. With a tied row its starter is in `Q`, for it lies at or above that row and has `o = 0`. Let `t0 <= r` be the last instant at which no release of `Q` that was ready before it is open. Let `V = [t0, t0 + R_i)`. At every instant of `V` a release of `Q` is open: before `r` by the choice of `t0`, from `r` on because of `i`'s release. So by Lemma 0 a row of `Q` presses, or `i` waits outside its transactions, and at each instant of `V` one of these holds:

1. `i` waits outside its transactions, or runs, or waits in one while nothing above runs. The releases of `i` in `V` became ready in `V`: one for a row with one release in `T_i`, since `R_i <= T_i - J_i`, and at most `n_i` for a source with bursts. (So a run has ended when its starter is due again.) Together at most `n_i * C_i + S_i`.
2. A row `j != i` at or above the level of `i` runs or waits in a transaction: at most `count(j, R_i) * E_j`, the waits by Lemma 1a, for `j` in `Q` by the releases that become ready in `V`, for the others by Lemma 2.
3. A context below `i` is in a section or a transaction, or the core wakes: at most `(o_i + 1) * B_i`, by Lemma 1. The first piece begins at `t0`: from then on a row of `Q` presses, until `i` waits outside. The last piece goes on to the end of `V`.

If an instant fits two of them, the first counts. The amounts add up to `R_i`, the length of `V`. Suppose a release of `Q` that became ready in `V` is open at the end of `V`. By (d) it still needs some time, so some amount is not used up, and `V` has an instant that is none of the three. No such instant exists. So all of them have ended at `t0 + R_i`. If `r < t0 + R_i`, the release of `i` is one of them, and it ended by `t0 + R_i <= t*`. If not, `t0 + R_i` is a later choice for `t0`. Both are contradictions.

**A transaction** `h` of `l`, begun at `s`. At `s` the context `l` runs, so no row above the ceiling presses, and by Lemma 0 none with `o = 0` is open. Until the end nothing at or below the ceiling runs but `l`. Each instant of `[s, s + W_h)` belongs to the transaction itself with the times of Lemma 1a, or to a row above the ceiling. These add up to `W_h`; were `h` open at the end, some of it would be left.

**A row with a starter** `g` is due when `g` is due: a task with a period at its tick, the others by (h) or Lemma 3. If it is tied, it is ready together with `g`, at most `J_g` after it is due. Else it is ready at its signal, before `g` ends, at most `J_g + R_g` after it is due. By (h) this ends at the hardware.

*Why `J_g` is enough for the rows below, too.* If a tied row `i` has `o_i = 0`, it is in the `Q` of every row `k` below it. So at the `t0` of `k` none of its releases is open, not even one whose signal is still to come, and only those count whose starter became ready in the window. If `o_i > 0`, Lemma 2 counts it, with `R_i` from the moment at which `g` was ready. Two tasks with one starter are tied to it each by itself. A starter that signals only every third time gives fewer releases than (b) allows.

## 4. The least solution

The equations alone may have no solution: with rows above a transaction that take all the time, its `W` grows without end. So the numbers are cut: `R_i` is the smaller of its right side and `T_i`, `W_h` the smaller of its right side and `c_h + w_h` with the longest `T` of a row that it can hold up, and wherever a number of another row `g` enters, `J_g + R_g` is taken as at most `T_g`. Now all numbers lie in a finite range, and every right side grows with every number in it: sums, products, `ceil`, the larger and the smaller of two all do, and for a row that waits `J_j + carry_j` is `(J_j + R_j) - E_j`. So there is a least solution (Knaster, Tarski). Computing any number anew from 0 on, in any order, until none changes, ends there: no step passes it, and each step that changes something raises a whole number.

A row *misses* if `J_i` and its right side make more than `D_i`.

*If no row misses, nothing was cut, and section 3 holds.* `J_i` and the right side make at most `D_i <= T_i`, so neither `R_i` nor `J_i + R_i` was cut. A transaction stands in the right side of each row `i` that it can hold up, beside `C_i >= 1`; so its `W_h` is below every such `T_i` and was not cut.

*If a row misses, it misses in every solution of the equations without cuts.* Cut the numbers of such a solution at the same places. No right side is larger then than before, so each number is at least its right side with its cut. The least solution lies below all numbers with this property (Knaster, Tarski), so below this solution, and what misses in the least one misses there. No other way to compute would have accepted the program.

*What is printed for a row that misses* is `J_i` and its right side in the least solution. If that is at most `T_i` and no other row misses, section 3 holds with `D_i = T_i`: no release takes longer. Above `T_i` it is no bound: a release can meet the one before it, and the equation does not count that.

## 5. Not shown

That the numbers of the table are right: budgets, lengths of sections and transactions, levels and ceilings, the share that copy hardware takes from the core.
