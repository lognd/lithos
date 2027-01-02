# 18a. `require`: a sentence of your own

Status: current | checked

With `require` you write down what has to hold for your program: that a list is short enough, that a supply stays inside the limits of a part that the tools do not know. The tools judge the sentence at every build and print it as a row of the report (18.2). This page says what it may speak about and when it holds.

## 18a.1 What you write and what you read

```quartzite
const flashes: u8 = 3;

require countable: flashes <= 5;
require in_spec: board.v3v3 in 2.7V..=3.6V;
require cool: board.temp_amb > 50degC implies board.sysclk <= 100MHz;
```

The commonest mistake is a sentence that is true for the usual value and not for every one:

```text
Q26201 require_refuted: `exact_rail` does not hold for every value: `board.v3v3` is 3.0 V to 3.6 V, asked is 3.2 V to 3.4 V
  --> blink.qz:7:21
7 | require exact_rail: board.v3v3 in 3.2V..=3.4V;
  |                     ^^^^^^^^^^
```

## 18a.2 What it speaks about

- **At the top level of a program:** constants, and the numbers of the board that have a name in the program (cuprite 3.2): `board.temp_amb`, `board.sysclk` (with several power modes in each of them), a supply. `board.v3v3` is the voltage *while the supply is on*: one that is switched is at 0V in between, and the sentence does not speak of that. What only the running program knows is `Q26202 require_reads_running_value`: `require full: level > 3;` with a `shared level` belongs into a test (chapter 17).
- **In a function:** its `const` parameters and types. It is judged at each call, and the message names the call (chapter 21).
- **On a board:** one comparison, always or in one power mode, `require quiet: vbat.i_load <= 12uA over power_mode.sleep;`. A power mode is no case: the load is computed for it (cuprite 5.10), and whether a program gets there is not asked. `require bridge_off: off(bridge) within 8ms;` asks something of the program. A check answers it, or a test with `holds(board.bridge_off)`; until then its row is open.

## 18a.3 When it holds

**A sentence holds when it is true for every value that its numbers can have.** Each comparison is looked at alone, with the whole bands of its two sides (3.3). It is true for all values, for some, or for none:

| `v` goes from 2.9V to 3.6V | True for |
|---|---|
| `v <= 3.6V` | all |
| `v < 3.6V` | some: not for 3.6V |
| `v > 3.6V` | none |
| `not v < 3.0V` | some: not for 2.9V |
| `v == 3.3V`, `v != 3.3V` | some |
| `v != 5V` | all |

- `not` turns *all* and *none* around and leaves *some* as it is. `and` is as good as its worst part, `or` as its best.
- The sentence holds with *all*. With *some* and *none* it is `Q26201`: `require up: not board.v3v3 < 3.0V;` is refused on a board with 2.9V to 3.6V, `require up: not board.v3v3 < 2.9V;` accepted.
- A name that stands twice counts as two numbers. So `t < 20degC or t >= 20degC` does not hold.
- A range without a value, `50degC..=20degC` or `3..3`, is `Q25514 range_invalid`, in a sentence and for a number of the board.
- A number that nobody states leaves the row open, also where another part of the sentence would decide.
- The row is proved when all numbers of the sentence are sure, else assumed (18.4).

## 18a.4 A sentence with a case

In `require cool: board.temp_amb > 50degC implies board.sysclk <= 100MHz;` the case stands in front of `implies`.

- What stands behind it has to be true for every value too, not only for those of the case. The case says when the sentence matters.
- **A case that is true for no value makes the sentence say nothing.** On a board for -20degC to 60degC that is so with `> 85degC`. The row is open and no waiver covers it: the cause is mostly a wrong unit or a wrong name. A case that is true for one value counts.
- **In the case a name has one value,** however often it stands there. So `t > 60degC and t < 0degC implies ..`, typed with `and` for `or`, says nothing.
- **A sentence whose case the constants alone make false is not about this program.** With `const mode: u8 = 1;` that is so for `require order: mode == 2 implies lo < hi;`, whatever `lo` and `hi` are. So a library can ask a question that some calls do not touch. The row stops no release, and it is not proved either. The report has it under OFF with the constant, for that can have a wrong unit: `order is not about this program: mode is 1`.

## 18a.5 What this rests on

- `ref/require.py` is the reference: it takes the numbers with their bands and a sentence, and says whether it holds, is refuted, says nothing, is not about this program, or reads a number that is missing or a range without a value. `ref/require.txt` has 360 sentences.
- `ref/require_attack.py` has no rule for `not`, `and` and `or`: it puts every value into every place, or in a case one value for each name, and looks. On 150,000 random sentences no answer differed, and each of 34 wrong versions was seen. The first of them, "`not` means that the rest does not hold", calls a sentence proved that is false for some value.

Not claimed: that a sentence which holds says what you meant; that one which is refused is wrong, for a name that stands twice counts as two.
