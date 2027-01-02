# 18. What a build says: rows, waivers, the report, the release

Status: current | checked

A build ends with a list of *rows*. A row is one sentence about the program or its board, with the answer whether it holds and what this answer rests on. A release goes out only when no row is open and none has failed.

## 18.1 What you write and what you read

```quartzite
policy { ..std.policy, release.debug_port: open }
const flashes: u8 = 3;
require countable: flashes <= 5;      // nobody counts more
```

A `require` adds a row of your own. `lithos build` writes the image and `report.txt`; it runs no test. After `lithos test` the report says (without the places in the files):

```text
blink on blink_board: a release would be refused, 1 row is OPEN
0 failed, 1 open, 0 loosened, 0 off, 16 assumed, 2 tested, 12 proved.  Waivers: 0 of 0

OPEN      something is missing; one open row stops a release
  first_hour: no record of a blink_board with this image.  Next: lithos test --bench
ASSUMED   holds if the assumptions above it are true
  around the board it is 0 degC to 40 degC warm (written)
      8 rows
  j1 brings 3.0 V to 3.6 V and up to 100 mA (written)
      Supply v3v3 carries what hangs on it: 62 mA of 100 mA.
      5 more rows
  the time of blink is 2 us to 3 us (estimated)
      blink stays inside its budget of 20 us.
      blink ends at most 23 us after it is due, allowed are 500 ms.
TESTED    held in the runs that were made, no more
  blinks.period: the LED goes off 4 to 5 times in 5 s.  1 run on the simulated board
  1 more row
PROVED    holds in every run on every board that is built like this one
  countable: flashes is 3, allowed are at most 5.
  11 more rows
TRUSTED   what no build looks at
  u2: no capacitor is checked at its supply pins.
  8 more lines
SIZES AND TIMES
  flash 3976 of 524288 B, RAM 4180 of 131072 B, in it the stack: at most 312 of 4096 B
  blink: every 500 ms, budget 20 us, estimated 2 us to 3 us, longest in the tests 3 us
```

The commonest message is that of a release too early:

```text
R26343 release_refused: 1 row is open and 0 have failed
  open: first_hour: no record of a blink_board with this image
  = fix: lithos test --bench
```

## 18.2 Rows

- A row speaks about one thing under one rule: a net, a pin, a task, a `require`, a requirement of the board. The list has those of the board, of its parts and of the packages too.
- Each `test`, each `expect` in it and each `test bringup` is a row, whoever else names it, also one that has failed, was left out, or was never run.
- A program that breaks a rule of another chapter is refused, and there is no report.
- The tools judge most rules by themselves; this is the *check* of a rule. Others only a run can answer, such as "brought up on a board", which a program without a `test bringup` has as an open row.
- Every rule says how many things it looked at, and has a row for each. If it says nothing, or one thing has no row, every build stops with `defect of the tool` and the name of the rule.
- A row rests only on rows above it in the list. Under ASSUMED it stands below the last assumption that it needs.

## 18.3 How sure a number is

| Kind | What it is | Sure |
|---|---|---|
| exact | counted or chosen: a divider, a period, a size, a constant of the program | yes |
| limit | the least or greatest value that a data sheet promises under conditions | if the numbers of its conditions are |
| typical, measured, fitted | from a data sheet without a promise; from some boards; chosen so that a formula meets measurements | no |
| estimated | computed by the tools with something left out, such as the time of a body | no |
| written | what somebody says about the world outside: what a connector brings, how warm it gets | no |
| assumed | `assumed(..)` in place of kind and source, where nobody states the number (18.6) | no |

A computed number is as sure as the least sure number in it. Without a kind a number is *written*. A number that nobody states is *missing*, and so are two that are computed from each other.

How warm it gets somebody has written. So nearly every row that hangs on a data sheet is assumed.

## 18.4 The states

Something is *missing* for a row when it needs a number or a fact that nobody states, when it rests on a row that is open, failed, loosened or off, when nobody knows whether its case comes, or when only a run can answer it and none has. The first line that fits gives the state:

| State | When |
|---|---|
| FAILED | a run that counts has failed (18.5) |
| LOOSENED | an entry of the policy is not kept here, or nobody can tell, and it is loosened for this thing (18.8) |
| OFF | the constants say that it is not about this program (18a.4) |
| OPEN | its case never comes |
| PROVED | its check says yes, nothing is missing, its numbers are sure, the rows that it rests on are proved |
| ASSUMED | its check says yes and nothing is missing |
| TESTED | a run that counts has passed and nothing is missing |
| ASSUMED | waivers cover all that is missing (18.6) |
| OPEN | else; the row names what is missing |

- **A run stands for the run alone.** It answers what only a run can answer, and it shows that a case comes. A number that nobody states stays missing, for the simulated board was made without it. Write what you have measured: `i_q: 40uA..=60uA measured source "bench"`.
- Where the check says yes the runs are printed beside it; they never make it proved.
- What rests on a tested row is assumed.
- **A sentence with a case,** `a implies b` or an expectation `within 1s after launch`, counts only if its case can come. If it never comes on this board the sentence says nothing: the row is open and no waiver covers it. If nobody knows whether it comes, a run in which it came shows it.

## 18.5 Runs

- A run counts only for the image, the netlist and the test that it was made with; a constant in a test counts with its value. When all three are as they were it counts again. So the report beside an image has the runs of the last `lithos test` with this image, else those rows are open.
- One failed run decides, however many have passed, before or after it. It stops a release and no build. If the board itself ends a test as failed (17.5), every `expect` of it has failed.
- A run in which the case of the row did not come says nothing.
- On a real board a step can fail for another cause. Then the record says `discarded "the probe slipped"`: the run says nothing any more, it counts as one waiver, and the step has to pass in another run. No probe slips on a simulated board: there a failure cannot be discarded.
- **No failure goes away in silence.** The report names one that was discarded, with the reason, and each older failure of this image on this board that no longer counts, because the test, or its name, was changed since.

## 18.6 Waivers

With a *waiver* somebody takes responsibility for what is missing: `assumed("why", expires: 2027-06)`. It holds to the end of that month, or of a day such as `2027-06-15`; a month or a day that does not exist is refused (2.3). Without a reason it is `Q10207 waiver_reason_missing`, without an end `Q10211 waiver_expires_missing`. It stands where the missing thing would stand:

| What is missing | The waiver |
|---|---|
| a number or another fact: a current in a part file, the `within` of a watched task, the times of a C function | `i: 0mA..=12mA assumed("measured on two", expires: 2027-06)` |
| a run of a test | `test idle skip assumed("no source yet", expires: 2027-06) { .. }` |
| what an entry of the policy asks for | `actuator.safe_state: optional(board.led) assumed(..)`, `release.bench: optional assumed(..)` |

- **A missing number is answered with a number,** never with a waiver of the row. Every row that reads it is computed with it.
- **A waiver covers what it names and nothing else.** A second thing that is missing there stays open. A heater that comes after `optional(board.led)` is refused. A test that is left out stands for its run, not for a number.
- Nothing covers a limit that is broken, a run that has failed or a case that never comes.
- The report prints each waiver with its reason and its end. Under LOOSENED it says what is the case, `led has no safe level: "only an LED"`. A row that rests on it is open.
- Every `assumed(..)` counts one, those of the board and of packages too, needed or not, and so does `#[allow(<rule>, "why", expires: ..)]` in front of a line. `waivers: n` in the policy says how many there may be, else 0. One more is `R26344 too_many_waivers`: refused, by `check` and `build` as well.
- One that nothing needs is a line of the report, `R25905 waiver_unused`. One that names a thing that does not exist is refused: `R20201 name_unresolved`.
- A release has a day. After its end a waiver is none: `R25904 waiver_expired`, and what it covered is missing again. Any other build knows no day; its first line says for which it speaks: `a release from 2027-01-10 up to 2027-06 would go out`, from the newest record to the first end of a needed waiver.

## 18.7 `require`

A sentence of your own about constants and numbers of the board: chapter 18a. One that does not hold is `Q26201 require_refuted`.

## 18.8 The policy

The policy is the list of rules that leave a choice. Without a `policy` block it is that of `std`, the strict one; a block begins with `..std.policy`.

| Entry | `std` asks for |
|---|---|
| `supervision.watchdog` | a watchdog over every task with a stated rate (chapter 13) |
| `startup.reset_cause` | a program that reads why it started |
| `actuator.safe_state` | a safe level for every output (14.6) |
| `input.bounce` | the time for which each switch bounces |
| `release.bench` | a release brought up on a board |

Each can be `optional`, with `assumed(..)`: else `Q17203 policy_loosened_without_waiver`. An entry about single things names them. A program that breaks an entry and does not loosen it is refused by the rule of its chapter. The other entries are values: `waivers`, `startup.identity`, `release.debug_port`. The last one, `open` or `locked`, has no value in `std`: until the program writes one its row is open, `Q08102 release_debug_policy_missing`.

## 18.9 The budget block

```quartzite
budget { flash: 28KiB, ram: 2KiB, stack: 1KiB }
```

The stack counts in the RAM. What is over this budget is `Q88101 size_budget_exceeded`, a stack that is too deep `Q98001 stack_bound_exceeded`. An image or an object that does not fit into the memory of the part is `Q88003 region_capacity_exceeded`, with a budget or without (15.5, 24). Any other key is refused.

## 18.10 The release

`lithos release 2027-01-05` checks the board, builds, runs every test on the simulated board and reads the records in `bench/`. Then it makes the folder `derived/release/blink/`, or it is `R26343 release_refused` with every open or failed row and what closes it.

- The day is an argument, because no tool reads the clock: the same command gives the same answer tomorrow. It stands in the first line of the report. A day before that of a record that counts is refused.
- The image is that of a normal build, byte for byte. So a record of the bench holds for it.
- The folder of the last release is taken away first, and the new one is there whole or not at all: the image as `.elf`, `.bin` and `.hex`, for an RP2040 as `.uf2` too, its `.map` (chapter 24), `report.txt` and `report.json` with the same rows, the records of the bench, name and hash of every source, part file and tool, and `SHA256SUMS`. The same sources give the same bytes.

## 18.11 What this rests on

- `ref/evidence.py` is the reference: it reads rows, numbers, runs, waivers and a day and prints states, counts and why a release is refused. A compiler gives the same answers for the 456 builds of `ref/evidence.txt`.
- `ref/evidence_worlds.py` has no table of states. It looks at every world that the evidence leaves possible: a row is proved if it is good in all of them, assumed if it is good in all in which the assumptions are true (`ref/evidence_proof.md`). On 200,000 random builds the two print the same, and each of 117 wrong versions was seen.
- Taken for granted: that a check which says yes is right when its numbers are; that the kinds of the numbers are right.

Not claimed: that a record of the bench is honest; that a tested row holds in a run that nobody made.
