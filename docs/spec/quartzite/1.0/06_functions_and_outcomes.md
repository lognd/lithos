# 6. Functions, bodies and outcomes

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A *body* is what stands between the braces of a function, a task or a handler. An *outcome* is a result that can be absent or can fail. This page says what a function takes and gives, what the lines of a body do, and how an outcome gets from the place where it arises to the place that answers it.

## 6.1 What you write and what you read

```quartzite
error StoreError = Crc | Version;

fn check(head: u8, sum: u8, want: u8) -> void!StoreError {
    if sum != want { return error.Crc; }
    if head > 3 { return error.Version; }
}

fn load(raw: &[4]u8) -> ?u8!StoreError {
    if raw[0] == 0xFF { return none; }
    try check(raw[0], raw[3], raw[1] ^ raw[2]);
    return raw[1];
}

fn limit_of(raw: &[4]u8) -> u8 {
    return match load(raw) { ok(v) => v, none | error.Version => 20, error.Crc => 0 };
}
```

`load` gives a byte, or `none` for an empty place, or an error. Who calls it says what happens in each case. The commonest mistake is to take the result for the value:

```text
Q25802 fallible_used_as_plain: `load(raw)` can also be `none`, `Crc` or `Version`; here a plain `u8` has to stand
  --> store.qz:15:12
15 |     return load(raw);
   |            ^^^^
  = note: say what happens then with `match`, or hand it on with `try`
```

## 6.2 Functions

| Parameter | In the body | In the call |
|---|---|---|
| `x: T` | a copy; a handle moves in | `f(a)` |
| `x: &T` | the place of the caller, to read | `f(&a)` |
| `x: &mut T` | the place of the caller, to read and to store into | `f(&mut a)` |
| `x: shared T`, `x: event` | the object itself (chapter 11) | `f(a)` |
| `const x: T` | a constant | `f(8)`, else `Q20330 argument_not_constant` |
| `T`, a type parameter alone | the type | `number(line, u16)` |

- A name that is a reference already is passed on as it is, `f(x)`. No function gives a reference back, and a function is no value: it is called, or an arrow starts it.
- Arguments are computed from left to right. They fit in number and type, else `Q20327 arguments_mismatch`; the last ones may be named, `f(a, hi: b)`. A place behind `&mut` has no second name in the call, and a part of it, `t[1]` or `p.x`, counts as the whole: `swap(&mut t[0], &mut t[1])` is `Q43006 static_lent_twice`, `swap(&mut a, &mut b)` accepted.
- **`return x;` gives the value, and nothing else does.** A block has no value. A way that reaches the last brace of a function with a result is `Q25833 missing_return`, at the brace. `fn f(a: u8) -> u8 { if a > 9 { return 9; } }` is refused, with `return a;` behind the `if` accepted. Without `->` a function gives nothing.
- A function keeps nothing from call to call. It reaches the `shared` and `static` objects of the program through its parameters only: `Q34018 context_resource_not_parameter`. So several tasks can be inside it at once.
- No function calls itself, directly or through others: `Q38001 recursion_in_firmware`.
- A function is built once for each handle that it is called with, for each value of a `const` parameter, and for each type: `fn upto<T>(x: T, hi: T) -> T`. A message about such a body names the call. `T` is the type of the arguments that have one, and constants beside them take it; if none has one it is that of the place. `upto(a, 9)` and `let d: u8 = upto(3, 9);` are accepted, `let d = upto(3, 9);` is `Q20332 type_argument_missing`. It is a plain type, else `Q25810 type_argument_is_outcome`.
- `require in_order: lo < hi;` in a function speaks of its constants and types. It is asked at each call, and in a `for` over constants in each round: `Q26201 require_refuted`. An `if` on a constant builds one branch only.
- `fn f(a: u8) -> u8;` is a promise: `lithos check` accepts calls of it, `lithos build` answers them with `Q25834 function_without_body`. If it waits, it says so: `fn get(k: u8) -> u8 waits;`, or `waits to its end;` where no limit stops it (11.7).
- A function waits when its body has a wait or calls a function that waits. The report says it, the header need not. Such a call is `Q34006 effect_waits_in_lock` in a lock and `Q34001 effect_waits_in_interrupt` in a handler, and the message names the way down to the wait.
- `fn on_btn(led: Output) inside interrupt` is a handler: only an arrow starts it, a call is `Q34030 context_class_not_admitted`.

## 6.3 Names and branches

- `let x = e;` names a value for good, `var x: T = e;` a place that `x = e;` fills again. A store into a `let`, a parameter or the name of a loop is `Q20326 store_into_let`. No name hides another: `R20203 duplicate_name`.
- **The value of a line goes somewhere**, else it is `Q20328 value_unused`: `on == not on;`, and `level();` too, if `level` gives a `u8`. `_ = level();` says that it is not needed.
- `if c { .. } else if d { .. } else { .. }`: a condition is a `bool`, else `Q25209 condition_not_bool`. The right side of `and` and `or` runs only when it is needed.
- An `if` or a `match` can be a value. Then each branch is one expression, or it leaves: `let s = if up { 1 } else { return; };`.
- **`match`** runs the first arm that fits: `match m { .idle => led.set(false), .run | .stop => led.set(true) }`. A pattern is a number, `1..=9`, `.name`, several with `|`, or `_` for the rest; 6.5 has those for outcomes. An arm has no condition of its own.
- Every value of the type has an arm, else `Q25831 match_case_missing`, which names up to three without one. So a number needs `_`, or ranges that fill its type. An arm that no value reaches is `Q25832 match_arm_never_reached`: the second one in `match a { 0..=9 => f(), 5 => g(), _ => h() }`.

## 6.4 Loops

| Loop | Runs |
|---|---|
| `for i in 0..8 { .. }`, `for x in table { .. }` | once for each number, 8 not among them, or each element |
| `while c bound 16 { .. } orelse { .. }` | while `c` is true, at most 16 times |
| `loop bound 16 { .. } orelse { .. }` | at most 16 times |

- `c` is asked in front of each round, and once more behind the last one. The part behind `orelse` runs when the count is used up; with `while`, when `c` is still true then. After a `break` it does not run.
- Without that part a loop with a bound is `Q34245 loop_bound_hit_unhandled`: it could end too early, and nobody would see it. `orelse { }` says that this is no harm.
- A loop without a bound is `Q34203 loop_without_bound`, but for one that stands directly in the body of a background task (11.8).
- `break` and `continue` belong to the innermost loop; in the part behind `orelse` that is the loop around, for the one above has ended. Outside a loop they are `Q34242 continue_outside_loop`.

## 6.5 Outcomes

`?T` is a value or `none`, `T!E` a value or an error of `E`, `?T!E` any of the three. `E` is a set, `error StoreError = Crc | Version;`, one error, or a list, `u8!(StoreError | Timeout)`. An error that stands in no set is `Q25813 error_set_undeclared`. An error is its name in the whole program (14.2).

`return v;`, `return none;` and `return error.Crc;` give one back. An error that the header lacks is `Q25805 try_member_not_in_set`, an absent value that it lacks `Q25806 try_none_not_in_set`. One of these takes an outcome:

| Written | A value | `none` | An error |
|---|---|---|---|
| `try e` | goes on | leaves the body | leaves the body |
| `e orelse h`, for a `?T` | goes on | `h` | |
| `e catch h`, for a `T!E` | goes on | | `h` |
| `match e { ok(v) => .., none => .., error.Crc => .., error(x) => .. }` | its arm | its arm | its arm |

- `h` is a value, a way out (`return`, `break`, `continue`), `panic(..)`, or a block that ends in one of these; for `void` the block may simply end. `h` runs only when it is needed.
- `ok(v)` names the value; for `void` it is `ok`. `error(x)` takes every error without an arm above it, and `return x;` hands that error on.
- **An outcome is taken on every way that leaves its block**, else it is `Q45801 fallible_unconsumed` at the expression that gave it. 14.5 lists the ways. A loop may run no round, and what a condition says is not looked at. A `catch`, an `orelse` and an arm begin with the ways that they take (7.5). With `fn slot(k: u8) -> ?u8` the lines `let v = slot(1); if stop { return 0; } return v orelse 1;` are refused; with the `if` in front of the `let` they are accepted. `send(1);` alone and `_ = send(1);` are refused too. To store an outcome, return it or pass it on takes it, and one that comes as a parameter counts like any other.
- A limit can end a wait in the middle of an expression. In `add(slow(2), v) within 5ms catch 0` it can end `slow(2)`, and then nobody has taken `v`; with `catch (v orelse 0)` the line is accepted. It can stop a function at each wait in it that does not go on to its end (11.7), when a call of it, or of one above it, stands under one. A `pub` function always counts as one that can be stopped.
- An error is not dropped without a trace: `send(1) catch { };`, `_ = get(1) catch 0;`, `error.Crc => { }` and a `_ => { }` that takes an error are `Q34123 error_dropped`. `send(1) catch return;` and `send(1) catch { lost.set(true); };` are accepted.
- `e within 5ms` adds `Timeout` to the errors of `e`. It stands behind a whole chain and in front of `orelse` and `catch`: `get(k) !> load within 5ms catch 0`; for `match` it stands in brackets. For a block it is `within 5ms { .. } catch { .. }`; without the `catch` nobody takes the `Timeout`, `Q45801`.

| Refused | Code |
|---|---|
| `try` in a function whose result is plain | `Q25807 try_in_no_set_function` |
| `try`, `orelse`, `catch` or `ok(v)` on a plain value | `Q25815 outcome_op_on_non_outcome` |
| `orelse` on a `T!E`, `catch` on a `?T` | `Q20324 spelling_orelse_or_catch` |
| either of them on a `?T!E`: one answer to two facts | `Q25818 absent_and_failed_joined` |
| `try e catch 0`: two answers to one fact | `Q15801 try_and_orelse_same_value` |
| `e orelse return none`, or a `match` whose arms all hand on: write `try` | `Q25829 orelse_is_try` |

**`!auto`** in a header, `fn read_cfg(b: u8) -> u8!auto`, stands for the errors that leave the body. The compiler collects them, and the report prints them. It does not collect `none`: write `?u8!auto`. A `pub` function writes its set, else `Q25811 error_set_inferred_at_boundary`. The set of a task is always collected (14.3).

## 6.6 Chains

```quartzite
fn speed(buf: &[8]u8) -> ?u16!FrameError {
    return buf |> frame_of !> check($, 8) |> speed_of;
}
```

- `x |> f` is `f(x)`, `x |> f(a, $)` is `f(a, x)`. `x` is computed first, then the steps in their order.
- `!>` does the same with a value that is there. `none` and an error go past all steps to the end of the chain, not out of the body; there `try`, `orelse`, `catch` or `match` takes them, or a `return` as here. So `x !> f !> g(a, $)`, with an outcome `x`, gives what a function with the body `{ let s = try x; let t = try f(s); return g(a, t); }` gives.
- **The mark says whether the step can go wrong.** A step has `!>` when its function can be absent or fail; the first step also when the value in front of it can. Every other step has `|>`. A wrong mark is `Q25801 pipe_head_fallible` (`|>` behind such a value), `Q25803 chain_plain_mark_adds_member` (`|>` at such a function) or `Q25804 chain_error_mark_adds_nothing` (`!>` where nothing can go wrong).

## 6.7 What this rests on

- `ref/outcomes.py` is the reference for what 6.3 to 6.6 and 14.5 say about ways, branches, loops, outcomes and marks. It reads quartzite, prints each finding with its place, and for an accepted body every run: which operation answers what, in which order the cleanups come, what goes out. Where names or plain types do not fit it says that it cannot read on. `ref/outcomes.txt` has 518 programs; a chain and the function that it stands for give the same lines there.
- `ref/outcomes_steps.py` comes to the same answers without a tree: it writes steps with jumps, walks every way through them one by one, and a small machine carries them out. Both agree on 20,742 random bodies with 264,138 runs, and it sees each of 57 wrong versions.

Not claimed: that an answer to an error is the right one, or that an outcome which was stored or passed on is looked at later; that an operation from outside ends (chapter 11); how long a body takes (chapter 12).
