# 22. The command `lithos`

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

One command makes a project, checks it, builds and tests it, writes the board and shows what the board prints. This page says what a project is, what each verb reads, writes and prints, and how it ends. Page 22a has `flash` and `console`, page 22b installing, limits, and what later releases keep.

## 22.1 What you write and what you read

```text
$ lithos new blink --board nucleo_g474re
blink/ has lithos.toml, nucleo_g474re.cup, blink.qz, tests/blinks.qz and .gitignore
next: cd blink, lithos test, lithos flash
$ cd blink
$ lithos test
1 test: 1 passed
$ lithos flash
blink: 3976 B copied to /media/you/NOD_G474RE, no fault reported
```

The commonest mistake is a command in the wrong folder:

```text
$ lithos check
M00125 project_invalid: no lithos.toml here or in a folder above
  = fix: cd blink
check: refused, 1 message
```

## 22.2 A project

```text
blink/
  lithos.toml          what belongs to the project
  nucleo_g474re.cup    the board
  blink.qz             the program
  tests/blinks.qz      its tests
  bench/               records of real boards (17.6), yours to keep
  derived/             what the tools made, to be deleted at any time
```

```toml
edition = "1.0"
members = ["."]

[dependencies]
"acme.parts" = "../parts"
```

Each mistake in this section is `M00125 project_invalid`. The first one is told: first of the file, then of the members, of the packages, of the files in the order of their paths, and of the program.

- **The project** is the nearest folder with a `lithos.toml`, from the one in which you type upwards, or that of `--project <folder>`. The file is TOML with these three keys; any other key is refused.
- **`edition`** is the least release that the project needs, `"1.0"` (22b.3).
- **`members`** are the folders with your files: inside the project, written with `/`, none inside another. `"."` is the whole project and stands alone. Capitals count on every system: `["Board"]` is refused where the folder is `board`, `["board"]` accepted.
- **`[dependencies]`** has packages of your own (1.4): a name of two words, and the folder, which holds no member and not the tests. It may lie beside the project, so that two projects can share it. What comes with lithos needs no line. The names that begin with `lib` and `std` belong to lithos: `"lib.st"` takes the place of the package `lib.st`, as a whole, and the report says so; `"lib.ours"` is refused, and so is every name with `std`.
- **Sources** are all files in the members and in the folder `tests` at the top of the project that end in `.cup` or `.qz`, in deeper folders too. Not read are names that begin with a dot, `derived/`, the folders of packages, and a folder with a `lithos.toml` of its own. Their order is that of their paths, compared character by character, `/` included: `motor.qz`, then `motor/run.qz` (1.2).
- **What would be passed over in silence, or be another file on another system, is refused:** a `.qz` or `.cup` file of the project that lies in none of these folders, by its name; the ending `.QZ`; a link or a pipe; a member without a source; two names that differ in capitals only; a name with something else than letters, digits, blanks and `_ - . ( )`; the name of a device of Windows, `aux.qz`.
- **A project has one program:** all its `.qz` files but those in the folder `tests` at its top, in whatever member. A `firmware/tests` is a folder like any other. The one at the top belongs to the project, whether `members` names it or not. One of them has the line `runtime`, and the program has the name of this file: `esc.qz` makes `esc`. So it keeps its name when somebody renames the folder. No such line, or two, is refused, and so is a file `my-blinky.qz` that has it: the name of a program has small letters, digits and `_`. A project with a board alone can be checked.

## 22.3 The verbs

| Verb | Does | Writes |
|---|---|---|
| `new <name> --board <board>` | makes a project | the folder `<name>` |
| `check` | checks the board, then the program, and every file of the packages that the project names, used or not | |
| `build` | `check`, then the image and its report (chapter 18) | `derived/build/` |
| `test [<name> ..]` | `build`, then the tests on the simulated board (chapter 17) | `derived/test/` |
| `test --bench` | leads through the bring-up of a real board (17.6) | `bench/` |
| `flash` | `build`, then writes the board (22a) | the board |
| `console` | shows what the board prints (22a.6) | |
| `fmt` | lays out the sources | the sources |
| `explain <word>`, `show parts`, `show pins` | answer a question (22.7) | |
| `release <day>` | makes the folder that you hand over (18.10) | `derived/release/` |
| `lsp` | answers an editor | |
| `help [<verb>]` | lists the verbs, or the options of one | |

- Every verb does anew what it needs. None trusts what an earlier run has left, but for the records in `bench/` and the last `lithos test` of the same image, whose rows the report of `build` shows (18.4).
- `--project <folder>` goes with every verb that reads a project, `--json` with every one that answers. The value of an option is the next word.
- A verb, an option, a board or a code that does not exist is `M00104 word_unknown`, with the nearest one: `lithos biuld` names `build`.
- **`new`** wants the name of a program: `my-blinky` is refused with `my_blinky`. The folder has to be new or empty, else nothing is changed. Without a board, or with an unknown one, it lists the boards. The board file is a copy, yours to change. Part files are not copied: they come with lithos, so a corrected number reaches you with the next release. `new <name> --mcu <part>` begins a board of your own, with every supply, ground, reset and boot pin of the part on a net.

## 22.4 What it prints

**When all is well,** one line for each thing that was asked for:

```text
$ lithos check
board esc_a@r1: good, open: 1
  v3v3 carries what hangs on it: nobody states the current of u4
program esc: good, open: 0
$ lithos build
esc: flash 18412 of 524288 B, RAM 9120 of 131072 B, open: 2; derived/build/esc.elf and report.txt
```

- An open row (18.4) is no mistake: `check` names it and ends well. With `--deny-open` it is `M00129 open_row_denied`; this is for a server that builds every change.
- The build knows more rows than the check, such as the one on the bench. The report has them all.
- There are no warnings. A thing is refused, or it is a row of the report, or nothing is said.
- A project without a test answers `no tests`.

**When something is wrong,** the messages come in the order of files and lines, and the last line says what became of the command: `check: refused, 2 messages`, or `check: not done` when something outside the project is to blame. A board that is refused ends the run, because half of what the program would be told comes from it.

- 1.7 says what a message is made of. Its place is written from the folder of the project, with `/` on every system, and columns count characters, from 1.
- With `--json` each message, each row and the end is one line of JSON, and nothing else is printed:

| `kind` | Fields beside `v`, which is 1 |
|---|---|
| `message` | `code`, `slug`, `text`, `file`, `line`, `column`, `end_line`, `end_column`, `note`, `fix`. A fix has `text`, and where one edit does it `replace` with `line`, `column`, `end_line`, `end_column` and the new `text` |
| `row` | `state`, `text`, `file`, `line`, `next` |
| `end` | `verb`, `exit`, `messages`, `open` |
| `package`, `pin`, `block`, `name` | what `show` prints and what an editor asks for |

## 22.5 How it ends

| Exit code | Means | For example |
|---|---|---|
| 0 | what was asked for is done | also with open rows |
| 1 | something in the project or in the words of the command is wrong, and a message names it | a refusal, a test that failed |
| 2 | something outside the project stopped it. The same command can go through when this is repaired | no board, a full disk, a port in use, a missing program |
| 3 | `defect of the tool`: the mistake is ours. Please report it | |

- Of the codes only `M00113`, `M00114` and `M00122` end with 2. A trouble with the system that has no code, such as a file that cannot be read, ends with 2 too and says in the last line what the system said.
- `lithos` starts two programs that lie beside it, `cup` for boards and `qz` for programs. When one is not there or is of another release it is `M00122 program_missing`.

## 22.6 What it touches

- **It writes only where 22.3 says,** and into `.lithos/`, where it keeps things for the next run. Whatever lies there never leads to a message: what is damaged or old is made anew. If `derived` or `.lithos` is a link, the project is refused.
- **An image in `derived/build/` is that of the last build that came to its end.** A build takes the old one away before it looks at a source. So nobody flashes yesterday's program after an error.
- Every file is written beside its place and then renamed. After a kill, or on a full disk, it is the old one or the new one, an image the new one or none, and the next run needs no cleaning.
- Commands in one project take turns where they write; the second one waits.
- **The same project and the same lithos give the same answer.** Nothing else plays a part: not the folder, the user, the clock, the language of the system or a variable of the environment. No command opens a connection to a network.

## 22.7 The small verbs

- **`fmt`** gives each source the one layout of 1a.2. If one of them has a mistake in its grammar, no file is changed. `fmt --check` changes nothing and ends with `M00124 not_formatted` and the first line that would change.
- **`explain`** takes a code or its slug and prints the rule with a wrong and a right program; a name of `std` or of a block, `explain usart`, and prints its header, keys and outcomes; or an address or the numbers of a record (14.7), and prints function, file and line. For a record it takes the image with its hash, from `derived/build/` or a folder of a release.
- **`show parts stm32`** lists the chips, parts and boards with this piece in their name; with a full name it prints the pins and the documents behind the numbers. `show parts lib.st --copy parts/st` writes the files of a package into a new folder and prints the line for `lithos.toml`: so whoever has found a wrong number can build with the right one today. **`show pins`** prints each pin of the processor with its net, its use, its level in reset and the task that has it.
- **`lsp`** gives an editor the messages of `check` for the text as it stands on the screen, also when it is not saved, and says where a name is declared and what type it has.
- `cup export kicad`, `cup export bom` and `cup import kicad` have no verb here; `lithos help` names them.

## 22.8 What this rests on

- `ref/command.py` is the reference for 22.2 and for the names that `new` takes. It reads a `lithos.toml` and a list of files and prints program, sources, tests, boards and packages, or the mistake. `ref/command.txt` has 507 lines with answers, those of page 22a among them. The three programs give the same ones.
- `ref/command_attack.py` never reads the file and compares no paths: it walks through a tree of folders, for a part of the cases one on the disk. It agrees on 120,000 random projects. `ref/command_wrong.py` has 59 versions with one mistake each; all are found.

Not claimed: that a program is right because the command ended with 0; what another program does with the files in `derived/`; anything about a disk that says `written` and has not.
