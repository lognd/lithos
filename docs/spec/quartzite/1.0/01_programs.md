# 1. Programs, files and packages

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page says which files make a program, what a name in them means, and what a message tells you. What the formatter does is on page 1a. Two rules run through it: a name means one thing, and no later version takes one away from a program that has it. How a project lies on the disk is on page 22.

## 1.1 What you write and what you read

`lithos new blink --board nucleo_g474re` makes a project with the file of the board, one test and a program of six lines:

```quartzite
use cuprite:nucleo_g474re@c.board_netlist as board;
runtime { ..board.runtime }
let cause = board.reset_cause;
task blink(led: Output) { static on: bool = false; on = not on; led.set(on); }
run blink(board.led) every 500ms budget 20us;
watchdog board.iwdg every 250ms startup 1.5s { watch blink; }
```

The first line names the board, the second takes from its processor what the runtime needs (10.6), the third asks why the program was started (15.4). Then stand what is done, when, and who notices when it stops (chapter 13).

The commonest mistake is a name that nothing has:

```text
R20201 name_unresolved: nothing here is called `onn`; near: `on`
  --> blink.qz:4:73
4 | task blink(led: Output) { static on: bool = false; on = not on; led.set(onn); }
  |                                                                         ^^^
  = fix: led.set(on);
```

## 1.2 Files

- **A program is all `.qz` files in the folders that the project names, except those in the folder `tests` at its top, which always belongs to the project** (22.2). A `.qz` or `.cup` file that lies in the project and in none of these folders is refused by its name, `M00125`: otherwise its run line, or a board, would be missing without a word. The `.qz` files of the program share one set of names (1.3).
- In which file an item stands, and before or behind what, means nothing, with three exceptions. Of two contexts of one level the one whose line stands first goes first (10.4). The start sets up the claims one after the other (15.2). A converter that a trigger starts converts in the order of the `sense` lines (9a.3). For these three the files count in the order of their paths, compared character by character, `/` included: `motor.qz` stands in front of `motor/run.qz`.
- The files in `tests` hold tests (chapter 17). Each of them sees the names of the program. Its own names are known in no other file.
- **A run line, an arrow, a `mode`, a claim, `runtime`, `policy`, `budget`, `fuses` and `watchdog` belong to the program.** In `tests` or in a package they are `R10218 line_belongs_to_program`, for the image that is tested is the one that ships. Each of the last five stands once: a second `runtime` is `M00125`, a second one of the others `R20203`.
- `.cup` is a board, `.cupp` holds parts, `.qzp` and `.qzf` the facts of a processor (chapter 16).

## 1.3 One name, one thing

- **Where a name is known, nothing else may have it.** That holds for things of every kind: a task and a constant, a `use` line and a task in another file, a `let` in an inner block and one in the outer block. The second one is `R20203 duplicate_name`, and the message shows both. So a line means the same wherever you read it.

| A name of | is known |
|---|---|
| an item: a task, function, constant, mode, type | in all files and tests, also in front of its line |
| a `let`, `shared`, `event` or ring of the top level | the same |
| the board, `use cuprite:.. as board;` | the same. A project has one board: a second such line is `R20203` |
| a `use` line of a package | in its file |
| a parameter | in the body |
| a `let`, `var` or `static` of a body | from its line to the end of its block |
| a loop or an arm | in its block |

- **A parameter may have the name of a `let`, `shared`, `event` or ring of the top level:** `task cool(key: Input, fan: Pwm)` and `run cool(board.key, fan)`. A body reaches these through its parameters only (`Q34018`), so in this body the name is the parameter and never the one of the top level. When its handle is gone a `let` may fill it again, as in 7.4. Behind `commit at` stands a timer, which is no parameter: there the name is that of the top level.
- **Two files that bind one name bind one item,** else the second line is `R20203`. So a task can move to another file and calls what it has called.
- Two bodies, and two blocks side by side, may use the same names: `if a { let x = 1; } else { let x = 2; }` is accepted. With `let x = 0;` in front of the `if` it is refused.
- One name can be filled again: that of a handle which is gone (chapter 7). One that goes in a `defer` or `errdefer` is gone to the end of this cleanup, for the lines behind it run before.
- What stands behind a dot or in front of a value is no name of this kind: a field, an argument, a choice, a state, an operation. `x.on` and `f(on: 3)` do not meet a `static on`. The words behind `test`, `expect`, `require` and `step` are labels for the report. A label may be a name too; two tests of a program, two expectations of a test and two `require` of one body differ, else it is `R20203`.
- An error is its name: `Crc` in two sets is one error (14.2). It stands only where an error is meant, behind `!`, behind `error.` and in a set, so a layout may be called `Crc` as well. A set may not, that is `R20203`.
- Units, and types that stand nowhere but behind a `:` or in front of `<`, leave their words free for values: `let m = 3;` and `let event = 1;` are accepted. `u8`, `be16`, `bool` and the like can be arguments, `x.to(u8)`, and are taken: `let u8 = 3;` is `R20203`. The words that a setting takes, `idle: wfi` or `release.debug_port: open`, are looked up in the table of the setting and take no name.
- A name that nothing has is `R20201 name_unresolved`, a member that a value does not have `R20204 member_unknown`. Both name at most three that are near.

## 1.4 Packages and the board

- A *package* is a folder with `.qz`, `.cupp` or fact files, and its name has two words: `std.control`, `lib.st`. Those of `std` and `lib` come with lithos. One of your own begins with another word and stands in `lithos.toml` (22.2). A package that is neither is `M00117 package_unknown`; a path whose first word nothing has is `R20201`. The first word of a package of your own, `acme`, is taken like any other name. `std` itself has a few items too, `std.pwm3` (9.4) and `std.policy` (18.8).
- **An item of a package is written with its path, `std.control.pid(..)`, or a `use` line binds it**, `use std.control.{pid};`, and then `pid(..)`. There is no line that binds all. The errors of a set are known where the set is.
- Each package has names of its own: what is called `scale` inside one does not meet a `scale` of yours. From outside only what it marks `pub` can be named, else it is `Q26702 private_item_used`. The header of a `pub fn` shows no type that is not `pub`; that is `Q26702` too. In a program `pub` changes nothing.
- A package may use others, but no two use each other, directly or through a third: `Q26701 package_cycle`.
- **Behind `board.` stand the things on your board:** nets, parts, ports, sense chains. Behind them come the blocks of its processor, `board.tim2`, `board.iwdg`. **If a net and a block have one name, `board.tim1` is the net, and the block is reached through its processor, `board.u2.tim1`, with `u2` as its name on the board.** So a later block takes no name from your board.

## 1.5 Names that need no path

| | |
|---|---|
| Numbers and bytes | `u8` and the other `uN` and `iN`, `f32`, `bool`, `int<..>`, `fixed<..>`, `pct<..>`, `rot2<..>`, `Duty`, `Range<..>`, `be16` to `le64`, `be<..>`, `le<..>` |
| Time and waiting | `duration`, `Instant`, `event`, `queue<..>`, `ring<..>`, `now`, `sleep`, `poll_until` |
| Functions | `abs`, `min`, `max`, `clamp`, `sqrt`, `sin`, `cos`, `panic` |
| Handles and records | `Pin`, `Input`, `Output`, `Pwm`, `Pwm3`, `Duty3`, `Steps`, `Sensor<..>`, `Chain`, `Usart<..>`, `Can<..>`, `Rx`, `Tx`, `SerialFlash`, `Flash`, `DmaChannel`, `Transfer`, `OneShot`, `Block<..>`, `Store<..>`, `ResetCause`, `BlackBox` |
| Errors | sets: `FlashError`, `DmaError`, `MemoryError`; single ones such as `Timeout`, `Nack`, `RangeError`: a set of yours may not have such a name, a layout may |
| Units | those of chapter 4 |
| Packages | `std`, `lib` |

`ref/names_1_0.tsv` has them all, with the words of the settings, and says which are taken. The words of the others may be names of values (1.3).

**This set is frozen with 1.0. No 1.x adds a name to it.**

## 1.6 What a later version may add

A program that 1.0 accepts is accepted by every 1.x and means the same there (22b.4). So 1.x adds things only where they meet no name of yours:

- a function, a type, a constant or a unit in `std` or in a package of `std` or `lib`, behind a path or a `use` line;
- a package whose name begins with `std` or `lib`;
- a block behind `board.`, where your board goes first;
- an operation of a type, a key of a claim or of a block with a value that holds when it is not written;
- a form that begins where 1.0 reads nothing (2.2).

It never adds a name that stands alone, an error that is known without a path, a choice to an enum, or an error to an operation or a set (a `match` that names all would miss one; a set of yours could have the name), a field to a layout of `std`, or an entry to the policy that a program of 1.0 does not meet. It never changes a value that holds when nothing is written, those of `std.policy` among them, and never adds a row that is open for a program of 1.0. No item of `std` gets the name of a package of `std`, nor the other way round: `std.control.pid` stays what it is. A package of lithos takes from another one only what 1.0 has in it, so your own copy of `lib.st` (22.7) goes on working.

Page 0.1 names the three reasons for which a later version may still refuse a program.

## 1.7 What a message says

- **The first line is one sentence about this program**, with the code in front. Then come the place, the source line and a mark under the words that are meant. At most one fix follows and at most one note. `lithos explain R20201` prints the rule behind it, with a wrong and a right program.
- A fix is text that can stand there as it is. With it this message is gone, no new one has come, and a number keeps its value: `4k7` is answered with `4.7kohm`.
- **For a line of C a fix is offered only if it gives the value that C gives,** for numbers with and without a sign (1.8). Else there is an example in its place: `n++;` has the fix `n +%= 1;`, `n /= 2;` has none, for C cuts towards zero, and `t - last > 100` with an unsigned time has `now() - last > 100ms`.
- **One mistake gives one message, and mistakes that have nothing to do with each other are all shown in one run**, in the order of files and lines.
- Every text is accepted or refused with a code. A sentence that begins with `defect of the tool` is no judgement about your program: the tool has failed.

## 1.8 What this rests on

- `ref/names.py` is the reference for 1.2 to 1.6: it reads files, packages, boards and bodies and says what each name means. `ref/names.txt` has 573 projects, 258 of them judged by hand. A second judge, which walks through each file with a stack, agreed on 80,000 random ones. Each of 64 wrong versions was found, such as one that lets an inner name hide an outer one. Neither looks at members of values (`R20204`) or at the words of units.
- `ref/names_attack.py` also looks into the future: it adds functions, packages, sets of errors and blocks as 1.6 allows, with names that the projects have too. Of 46,000 accepted projects none was refused then or read otherwise.
- `ref/names_pages.py` compares the table of 1.5 with the code on all pages, both ways.
- `ref/spellings.tsv` has 152 forms of other languages, 70 with a fix. `ref/spellings_c.py` ran 10,000 random lines of C, with `int`, `uint32_t` near its end and `uint8_t`, and, for the 1,879 that have a fix with a value, the fix too: none gave another value.

Not claimed: that a fix is right for an `int` of 16 bits or for `float`; that fixes for Rust and Python, which are looked at by hand, are as well tried as those for C; that a later version gives the same bytes or needs the same time.
