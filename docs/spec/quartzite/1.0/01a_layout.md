# 1a. The layout of a file

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A program has one layout, and a command writes it. So nobody has to decide where a blank goes, and two versions of a file differ only where somebody has changed something.

## 1a.1 What you write and what you read

```quartzite
let tim2=board.tim2.claim( at:20000Hz );
let fan = tim2.ch(1) .pwm( out : board.fan, );
task cool( key:Pin[Input],fan:Pwm ) {
  if (key.pressed()) { fan.duty( (50%) ) commit at tim2.update; }   // half
}
```

`lithos fmt` makes this of it:

```quartzite
let tim2 = board.tim2.claim(at: 20_000Hz);
let fan = tim2.ch(1).pwm(out: board.fan);
task cool(key: Input, fan: Pwm) {
    if key.pressed() { fan.duty(50%) commit at tim2.update; }   // half
}
```

`lithos fmt --check` changes nothing and names the first line that it would change:

```text
M00124 not_formatted: `fan.qz` is not in the layout of `lithos fmt`; the first difference is in line 1
  --> fan.qz:1:1
  = fix: lithos fmt
```

## 1a.2 The rules

- **Blanks** stand round operators between two values, behind `,` and `:` and round what stands in `{ }`, and none round `.`, `..` and inside `( )` and `[ ]`: `std.control.{pid}`, `0..8`, `cuprite:board@a`. Inside a unit nothing changes. A tab becomes a blank and the line end of Windows a plain one.
- **An indent** is four blanks for each line on which a bracket is open, and four more where a line goes on with the one in front. Several empty lines become one; none is put in.
- **Numbers** of five and more digits stand in groups of three, `115_200`, shorter ones in one piece. Hexadecimal digits are capitals and keep their groups. `3V` stands for `3[V]`, and `Output` for `Pin[Output]`.
- **A comma** stands behind the last entry of a list whose closing bracket begins a line, and else none.
- **Brackets that change nothing go:** `if on {` for `if (on) {`, `a * b + c` for `(a * b) + c`. They stay round a number behind a sign, `-(5degC)`, and where the operations would stand in another order, `a + (b - c)`, even if the result is the same, and where they go over several lines.

- **A range stands on one line,** `0..8`. That is the one place where two lines become one; with a note in the middle it stays on two, with a blank on each side of `..`.

It changes no word, no value, no group and no order, breaks no line, joins no others, and keeps every note. A file that the grammar refuses stays as it is. A second run changes nothing. A later 1.x may change the layout, never the meaning.

## 1a.3 What this rests on

- `ref/fmt.py` is the reference for 1a.2, `ref/fmt.txt` has 40 texts. It was tried on 5,500 texts, from the pages and random ones: twice is once, the words and notes are the same, other blanks give the same layout, and a reader written by hand finds the same groups.
- `ref/fmt_wrong.py` has 23 wrong versions, one mistake each; a text finds each of them.

Not claimed: that a layout is good to read, for lines stay as long as you write them; that the blanks in front of a note are right.
