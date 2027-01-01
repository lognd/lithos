# 30. Semantic model

Status: current

Up: [05 Build policy and semantics](README.md).

## 30.1 The machine

A Quartzite program runs on a system of **agents**: the core(s), each DMA channel, each peripheral state machine, each route, each stream, the watchdog, each external part and each bus. The system is a labelled transition system whose steps interleave the agents. Agents other than the core are specified by profiles: a peripheral is a process whose transition relation is its register state machine, with access kinds as the interface; a route is a stateless agent whose guarantee is "when the generator steps, the user steps within the route's latency, in the declared clock domain"; a stream's guarantee is "writes only inside the half it is lent, advances monotonically modulo `N`, raises `half`/`full`": the engine does not wait for the consumer, so a half the consumer holds is lent back to the engine one half period after its `half` event whether or not the consumer has finished (19), and `Overrun`, a lap seen at the take, is the one step the program could not exclude, so it is a value; the watchdog's guarantee is "resets if no kick within `d`", and section 21.4 proves the kick is a consequence of the listed tasks' progress; an external part's transition relation is its profile, and its entry state (rule 16) is the initial-state assumption the program must establish.

## 30.2 Rely-guarantee and ownership

Rely-guarantee (Jones 1983): every context has a *rely* (the steps other agents may take between any two of its steps) and a *guarantee*. Interrupts are transitions enabled at every unmasked instruction with ownership transfer at entry and exit (Feng, Shao et al. 2008). Ownership (concurrent separation logic: O'Hearn, Brookes; Iris) makes relies small: an owned resource has an empty rely. Linear handles, `lend`, `Transfer`, the active half of a `ring`, a route's generator, the runtime's tick are ownership transfers in this sense: during a transfer the core's rely on that memory or resource is "anything", which is why no read of it typechecks, and the agent's guarantee is the bound in the type.

## 30.3 What SRP buys

Baker's Stack Resource Policy makes preemption well-nested: between two of a context's steps, every segment that preempted it has reached a suspension or its end. (not "everything that preempted it has run to completion", which is false with self-suspension: a higher task that suspends mid-release lets a lower one run and then preempts it again. The consequences below hold per segment; the stack bound holds because tasks are stackless.) So a context's execution is its own sequential program with preemption gaps, and a gap may only change `shared` objects whose ceiling is above the current ceiling. Consequences: inside `lock x` the rely on `x` is the identity (rule 10); outside, an assertion is sound only if stable under the rely, and the compiler enforces the syntactic condition (copy to a `let`, `Q44101 shared_refinement_outside_lock`) instead of a stability proof; the preemption relation is a stack, so the stack bound is a sum over levels; `await c` is sound because the writer re-checks waiters at lock release inside the same discipline; blocking is at most one lower-priority `lock`, `atomic` or `hold` body per job start and per resumption from a suspension, a `hold` for its wall-clock bound because its ceiling stays raised across its waits (a FIFO mutex charged as suspension would be broken by a preempted holder), which is the `(n_i + 1) * B_i` term of section 21.3 and the reason Pathfinder cannot recur; multi-core breaks the single stack and MSRP restores it per core.

## 30.4 Rule 11 and ceilings

With resources as parameters, a context's rely on every object it does not name is irrelevant, and its rely on each `shared` parameter is the set of steps of the other contexts that name it. Ceilings are computable from the `run` statements and arrows alone, before any body is type-checked. The context graph is therefore a complete architecture model of the program (section 35), derived rather than declared.

## 30.5 Control flow and time

The control flow of a context never changes; the environment changes *values* at enabled points, which are typed (`shared` outside its lock, register reads by access kind). Reset is a transition to the initial state; only `noinit`/`retained` storage survives, which is why it must be plain-bit and why it is `Retained<T>` until validated. `every/within/after`, the watchdog and the dispatcher-per-level design are a timed automata network (Alur and Dill); budgets make each context's body a bounded straight-line region between waits, so the response-time analysis of section 21.3 is the schedulability theorem for this network, and the data-age bound of 21.5 is a path property of the same network. Synchronous languages (Esterel, Lustre; Ceu) are the reference formal reading of `every` and `event`; a `filter` store mode is a Lustre node.

## 30.6 Tooling

A TLA+ model of sections 20-22 and 30.3 is a v0 deliverable of the implementation, written before the stage-3 and stage-4 checks it justifies (29.1). It models lost-wake, hold-order, hold/await deadlock, ceiling-lowering, watchdog-defeat, trigger/software-start conflict, a torn multi-field commit (a group written outside `commit { .. } at <event>`, `Q33601 commit_group_split`) and `Overrun` as reachable states of the unrestricted system, and checks that each is unreachable once the corresponding type rule holds. It is a test artifact of the compiler project, kept in the compiler repository's test tree, and is not an input to any build.

---

