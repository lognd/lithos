# 2.0 The grammar rules (rule 19)

Status: current

Since 1.0: [2. The grammar](../../1.0/02_grammar.md) goes before this text.

Every well-regarded grammar surveyed converged on the same moves, and every recorded regret came from skipping one (Appendix C: Rust struct-literal restriction and turbofish, Go composite-literal rule and FAQ, Swift SE-0056 and SE-0077, Zig's parser diagnostics, Ada 4.4, C++ N1757, Rust RFC 558). Quartzite adopts all of them as rules, so that no construct is "the exception you have to know".

1. **A `{` opens a block only after a keyword** (`if else match loop for while lock hold atomic with within after unsafe runtime budget policy variant layout register group enum flags part board sequence test bringup exit watchdog`), or as the body of a declaration whose header a keyword introduces (`fn`, `task`, `mode`, `calibrate` after a sensor claim (12.1), `fuses`, `image`, `expects`, `entry`, `calibration`, `unmodelled`, `suite`, `commit`, `envelope`, `extern` (41.10a), and in v0.5 `model`), after `orelse`, `catch`, `defer`, `errdefer`, `on_panic` and `await cond`, as a stream's completion block after `->` (22.2), and in profiles after `peripheral`, `bus`, `addrspace`, `region`, `program_stall`, `access`, `steps`, `lower` and `erratum`. Consequence: there is no struct-literal syntax; constructors are named-argument calls, `Ctrl(mode: .pwm, en: true)`. `if x.ready() { }` can never be read as a trailing-block call.
2. **The parser never needs name resolution.** `<..>` is type syntax and appears in expressions only where a type is expected (`.to(T, ..)`, `T.from_bits(..)`, `T.from_native(..)`); there is no generic-call syntax (`mat<f32,3,3>.identity()`, not `mat.identity<3>()`). `>>` is split by the parser inside a type. An address-space name in a slice type is introduced by a word, `[]u8 at flash`, not by position. The state of a handle is written in `[..]` directly after its type, never inside `<..>`: `Transfer<T>[Running]`. The bracket is told from an array (`[4]T`, written before the element type), a unit (`3[V]`, after a number) and an index (`x[i]`, after a value) by the tokens on its two sides: a type path on its left, a capitalized name on its right.
3. **Precedence is a DAG of named groups** (Swift SE-0077). A binary operator pair with no defined relation needs parentheses, including `and`/`or` (Ada). The groups, tightest first:

   | Group | Operators | Relation |
   | --- | --- | --- |
   | postfix | `.f` `()` `[]` `.to(..)` | |
   | unary | `-` `not` `~` `&` `&mut` | |
   | multiplicative | `*` `/` `/_` `/^` `/~` `/!` `%` `*|` `/|` `*!` `.*` `./` | above additive |
   | additive | `+` `-` `+|` `-|` `+%` `-%` `+!` `-!` | above concat |
   | concat | `++` | above range |
   | range | `..` `..=` | above band |
   | band | `+/-` | above relational |
   | bitwise | `&` `|` `^` `<<` `>>` | **unrelated** to multiplicative, additive and relational: parentheses required |
   | relational | `==` `!=` `<` `<=` `>` `>=` `in` `before` `after` | non-chainable (Rust RFC 558, Zig) |
   | boolean-and | `and` | unrelated to boolean-or: `a and b or c` is a parse error |
   | boolean-or | `or` | |
   | pipe | `|>` `!>` | below boolean |
   | deadline | `within d` | below pipe |
   | propagate | `try` (prefix) | below deadline: its operand is the whole pipe and deadline expression to its right, so `try x !> f` is `try (x !> f)` and `try f() within d` is `try (f() within d)`; so it begins only a whole expression (a statement, an initializer, an argument, an operand of `orelse` or `catch`, a parenthesized expression): on the right of a tighter operator (`a + try b`, `x |> try f`) it is `Q10209 try_on_right_of_operator`, naming `a + (try b)` |
   | handler | `orelse`, `catch` | loosest; one in an expression |

   A three-way compare is the method `x.cmp(band)` (10.1), so there is no `vs` and no special `match` header (`match x vs band { }`); `/` is the division of floats, quantities and const-exact operands (3.1, 9.1); `*| /| *!` are the saturating and exact forms of 9.1 (`*!` is exact, a compile error unless provably exact); `~` is unary only. The forms `a /% b` and `x ==! y` are retired for `a.divmod(b)` and `x.same_bits(y)`: they are `Q10317 spelling_divmod_operator` (`a /% b`) and `Q10328 spelling_same_bits_operator` (`x ==! y`), each with the fix-it.

4. **Whitespace around a binary operator is symmetric or the line does not parse** (Zig): `a -1`, `a +|x| x`, `5 %3` are errors with the two readings named. Prefix operators attach to their operand with no space.
5. **Comparisons do not chain**: `a < b < c` is a parse error.
6. **`_` is the discard and nothing else**: `_ = f()`, `_: u4` padding, `1_000` separator. An identifier may not start with `_` (`_x` is `R10106 name_case_invalid`). This is what makes `+_`, `/_` and `1_000` unambiguous.
7. **`++` is concatenation**: `x++` is a parse error naming `+= 1`; `--` is not a token.
8. **`.` after a digit is a method call** (`5.to(u8)`); `1..=3` is a range; `1.5` is a float.
9. **One sigil, one meaning.** `#[..]` is an attribute, and `#` appears nowhere else except in the read-site plant pin `#fit=<n>` (`plant drive = cuprite:esc_a.drive_a#fit=2;`, CANON K1), where it is part of a carry id; `#` is otherwise reserved as the compiler's namespace for future intrinsics. `@` in an expression is "at address" and nothing else; inside a subject id it is the revision pin (lithos 3.1) (image placement and sample rates no longer borrow it: `vectors: board.image.app`, `tf<z, ts>`). `$` is the pipeline/update placeholder and nothing else. `~` is unary complement; approximate equality is `x in y +/- auto`. `!` is never unary (`not` is the word), so `+!`, `/!`, `!>`, `T!E` are unambiguous.
10. **Logic and bits never meet.** `and or not` take only `bool`; `& | ^ ~` take `uN`, `flags` and `levels<N>` and never `bool`. There is no `&&` or `||` token. Each slip is `Q25207 logic_op_non_bool` and `Q25208 bitwise_op_on_bool` at the site (N15, B2.5).

