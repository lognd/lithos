# 3a. What a test proves

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A name has the range of its type. A test narrows it: behind `if n != 0` a division by `n` is taken, behind `if i < 8` the element `t[i]`. This page says which tests do that, for which names, and how long it holds. The compiler knows nothing beyond these rules, so you can say by hand whether a line is taken.

## 3a.1 What you write and what you read

```quartzite
fn mean(sum: u32, n: u8) -> u32 {
    if n == 0 { return 0; }
    return (sum / n).to(u32, .round);      // here `n` goes from 1 to 255
}
```

Without its first line the function is refused:

```text
Q45301 divisor_may_be_zero: `n` can be 0: it goes from 0 to 255
  = note: test it before, as `if n == 0 { return 0; }`
```

A test only helps: with a narrower range no line is refused that is taken without it (3.3).

## 3a.2 Which names

1. A test narrows a parameter, a `let`, a `var` and a `static` of the body, the length `s.len` of a slice (5.5), and inside `lock x { .. }` the shared object `x`.
2. It does not narrow `x.get()`, which another context can change right after the test, nor a field or an element. Give the value a name, then test the name.
3. Before a test a name with a type has the whole range of that type, whatever was stored: after `var n: u8 = 0;` it goes from 0 to 255. A `let` without a type has the range of its value.

```quartzite
fn show(level: shared u8, table: &[8]u8, out: shared u8) {
    if level.get() < 8 { out.set(table[level.get()]); }   // refused, Q45302: the second value may be another one
    let v = level.get();
    if v < 8 { out.set(table[v]); }                       // taken
    lock level { if level < 100 { level = level + 1; } }  // taken: nobody else writes `level` in here
}
```

## 3a.3 Which tests

1. **A comparison with a constant.** The name may have constant terms and factors around it: behind `2 * i + 1 < 16` the name `i` is at most 7.
2. **A comparison with another number** counts with the end of that number's range. Behind `i < n`, with an `n` from 0 to 8, `i` is at most 7 and `n` at least 1. Nothing else is remembered about two names: behind `a < b` the difference `b - a` can still be negative; write `b -| a`.
3. A sum or a product of two names is no name. Behind `a + b < 8` nothing is known of either. Write `let s = a + b;` and test `s`.
4. `x == e` gives both ends of `e`, `x in 3..=9` gives 3 and 9. `x != c` takes the constant `c` off an end of the range. Inside the range only zero is remembered, as *not zero*: `y != 0` with `y: i8` makes `9 / y` possible. It holds for `-y`, for `abs(y)`, for products of such numbers and for `let k = y;` too.
5. Where a test does not hold, its opposite does: in the `else` branch, and behind `not`.
6. Behind `a and b` both hold. Behind `a or b` a name has the range that covers both ways. Where `a or b` does not hold, neither does; where `a and b` does not hold, the range covers both ways again.
7. The right side of `and` knows that the left one holds, that of `or` that it does not: `if i < 8 and t[i] > 3` is taken, `if t[i] > 3 and i < 8` is `Q45302`.
8. The branches of a value know the test too: `if n > 3 { n - 3 } else { 0 }` goes from 0 to 252 for an `n: u8`.
9. The arms of a `match` are tests from top to bottom, each behind those above it. After `0 => return,` the arm `_` knows that the name is not zero.
10. A truth value that was stored proves nothing: with `let ok = n != 0;` the line behind `if ok` still sees an `n` that can be 0.

## 3a.4 How long it holds

1. To the end of the branch. Behind it a name has the range that covers all ways which go on. A way that ends in `return`, `break`, `continue` or `panic(..)` does not: behind `if n == 0 { return; }` the name `n` is not zero.
2. Until the name is assigned, or lent: behind `&mut` in a call, or as a `&mut` parameter that is passed on. From there on it has the range of its type.
3. **A wait changes nothing.** No other context writes a name of the body, also not a `static`. What a test in a lock proved about the shared object ends with the lock.
4. A part that runs later than it stands begins with less. In a `defer` a name that is assigned behind it in the block has the range of its type; so has, in the `catch` part of `within 5ms { .. } catch { .. }`, a name that is assigned in the block. Behind a block whose `defer` assigns a name, that name has the range of its type.

```quartzite
fn step(n: u8) -> u8 {
    var k: u8 = n;
    if k > 9 { return 0; }
    k += 1;                 // taken: at most 10. From here `k` goes from 0 to 255
    k += 1;                 // refused, R25001: 255 + 1
    return k;
}
```

## 3a.5 Loops

1. At the head of a loop a name that the loop assigns or lends has the range of its type, in the first round too. Behind the head the test of a `while` holds.
2. In `for i in a..b` the name `i` goes from the least value of `a` to one below the greatest of `b`: in `for i in 0..8` from 0 to 7. In `for x in table` the name `x` has the range of the elements.
3. In the part behind `orelse` the test of the `while` still holds. A `break` there leaves the loop around.
4. Behind the loop a name has the range that covers these ways: the test of the `while` no longer holds; each `break`; the end of the part behind `orelse`. If that part ends in `return`, it adds nothing.

```quartzite
fn first_digit(n: u32) -> u8 {
    var left: u32 = n;
    while left >= 10 bound 9 {
        left = left /_ 10;      // on the right side `left` is at least 10
    } orelse { return '?'; }
    return '0' + left;          // taken: `left` goes from 0 to 9
}
```

So nothing is known of a sum in a loop: with `for x in table { sum += x; }` the line is refused whatever the type of `sum`. Write `sum +|= x`, or declare the place `sat`.

## 3a.6 Where nothing gets to

1. A test of constants alone is decided when the program is built: `if gain != 0`, with `const gain = 0;`. Nothing gets to the side that does not hold, and an `if` as a value is the branch that it takes.
2. Where two tests contradict each other nothing gets to either: inside `if x < 3` the branch of `if x > 5`.
3. There names, types and kinds are checked as everywhere. No line is refused for a number: not with `R25001`, `Q25102`, `R25009`, `R25101`, `R25414`, `Q25409`, `Q29901`, `Q45301` or `Q45302`. For what stands behind it, such a branch does not exist.

```quartzite
const gain = 0;

fn scaled(x: u8) -> u8 {
    if gain == 0 { return x; }
    return (x / gain).to(u8, .round, .sat);    // taken: nothing gets here
}
```

## 3a.7 What this rests on

- `ref/facts_proof.md` proves that no value leaves its range, and that a test never makes a line refused.
- `ref/facts.py` follows the statements of a body and answers what is known at a place, or with which code a line is refused. A compiler gives the answers of `ref/facts.txt`; there are 697.
- `ref/facts_attack.c` knows no range. It runs a body on every input, draws what the body does not decide (what a call leaves in a name, what others write into a shared object, at which wait a limit passes), and notes the values of each name at each place. It ran all 539,467 bodies of up to three statements over numbers of three bits, and 203,512 random ones of up to ten statements. No value left the range that the reference gives, no place where nothing gets to was reached, and no test made a line refused.
- Of the ranges in the random bodies one in nine was wider than the values that came, so a right line can be refused. 51 wrong versions of the reference, one mistake each, are all found.
- That a wait changes nothing rests on chapters 6 and 11: a function reaches the objects of the program through its parameters only, and a place that is lent with `&mut` stands nowhere else in the same call.

Not claimed: that everything is found which a reader sees. A relation between two names, a sum in a loop, `abs(x) < 5` and a truth value kept in a name need a test of the name itself, a type with a range or a `+|`.
