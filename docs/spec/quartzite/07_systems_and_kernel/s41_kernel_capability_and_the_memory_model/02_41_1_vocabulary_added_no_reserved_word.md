# 41.1 Vocabulary added (no reserved word)

Status: current

Following 2.4 (three tiers; position decides), **no reserved word is added**. The clause words (14): `extern export lockclass lockfree percpu rcu_read nmi deferred thread module class inside by effects`. `entry` is already a `.qzp` clause word; `inside entry` fn is read by position. The std names: the effects `acquires user_access preempt_off`, the type names `d_dt raw` (the latter in type position) and, the type constructors `list Link Rcu RcuList Dep Work Ref User Dma`, the ordering words `.once .acquire .release .full .read .write .before_rmw .after_rmw .after_lock .addr`, the intrinsics `fence compiler_barrier subscribe publish call_rcu synchronize`. Attributes `#[errno] #[errptr] #[errptr_or_null] #[layout] #[litmus] #[contract]`. The collision check found no identifier use of any of the 14 clause words in the spec's code blocks or in a corpus of 468 test cases; `user` (a task name in the corpus) and `raw` (a variable in the B4 cards) stay ordinary names, so the address space `user` and the type `raw<T>` are std names, not words.

