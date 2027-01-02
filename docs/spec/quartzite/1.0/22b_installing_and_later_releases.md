# 22b. Installing, editions and limits

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page says how lithos comes to a computer and leaves it again, what the line `edition` of a project does, what every later release 1.x keeps and what it may change, and how large a project may be.

## 22b.1 What you write and what you read

One line from the page of the release installs lithos, for Linux and macOS in a shell, for Windows in PowerShell. Then:

```text
$ lithos --version
lithos 1.0.0, commit 3f9ac1d2, in /home/you/.lithos/bin
```

The commonest trouble comes with the project of somebody who has a newer lithos:

```text
$ lithos check
M00113 newer_release_needed: this project asks for 1.2, here runs 1.0
  --> lithos.toml:1:11
1 | edition = "1.2"
  |           ^^^^^
  = fix: update lithos with the line that installed it
check: not done
```

## 22b.2 Installing

- The line fetches the archive for this system, compares its checksum, puts the programs into `~/.lithos/bin`, on Windows into `%LOCALAPPDATA%\lithos\bin`, and enters this folder into the path of the user. It needs no administrator and changes nothing else. A wrong checksum changes nothing at all. A new terminal then knows `lithos`.
- The same line once more brings the newest release. With `--uninstall` behind it nothing of lithos is left. Projects are never touched.
- **The archive alone does as well.** Unpack it anywhere and type the path of `lithos`. It holds the three programs `lithos`, `cup` and `qz`, the pages of this release, the licences, and the extension for VS Code. All packages lie inside the programs, so there is nothing else to find. The three belong together: one of another release is `M00122 program_missing`.

| System | Runs on |
|---|---|
| Linux, x86_64 | every distribution; the programs ask for no library of the system |
| Windows 10 and 11, x86_64 | also Windows for ARM, which runs such programs |
| macOS, ARM | the releases that the page of the release names; a Mac with an Intel processor has no archive in 1.0 |

- Two systems can stand in the way. A Windows 11 with Smart App Control starts no program without a signature that it does not know, and has no exception for a single one. On macOS a file that a browser has fetched carries a mark that keeps it from starting; the line in the shell sets no such mark.

## 22b.3 The edition

`edition = "1.2"` says that release 1.2 is the least one that the project needs.

- **Every 1.x from 1.2 on takes it,** and it means the same there. An older one refuses it with `M00113 newer_release_needed`, before it says a word about anything else in the project.
- **The number stays true:** a form, a function or a block that came after 1.2 is refused in this project, with the line `edition = "1.3"` as the fix. So a colleague with 1.2 can build what you have built with 1.3.
- Nothing new comes into a project by itself. 1.6 says what a later release may add, and that no name of yours and no value that you did not write changes with it.
- **Corrected numbers reach everybody.** The limit of a chip or the time of an instruction does not depend on the edition.
- A release such as 1.2.4 corrects mistakes and brings nothing new, so an edition has two numbers. `lithos new` writes `"1.0"`: more is not needed by the first six lines.

## 22b.4 What every 1.x keeps

A project that 1.0 accepts is accepted by every 1.x and means the same there. Page 0 has this promise and its three exceptions. Kept is also what other programs and people hold on to:

| Kept | Page |
|---|---|
| each code with its slug | |
| the forms of programs, boards, part files and fact files, and the keys of `lithos.toml` | 2, 22 |
| the verbs, their options, the exit codes, the kinds and fields of the JSON lines | 22 |
| the names of the files in `derived/build/` and in the folder of a release, and the fields of `report.json` | 18, 24 |
| the form of a record in `bench/`: an old one is read | 17 |
| the headers of `std` and its results, bit for bit | 21 |
| the limits of 22b.5: they may rise, they never fall | |
| the names that need no path, and each value that holds when nothing is written | 1 |

New ones may come: a verb, an option, a code, a field. So a program that reads the JSON passes over a field that it does not know.

**Not kept,** so do not build on it: the sentence of a message; the order of messages in one place; the bytes of an image, its size and its times, as long as it fits; the files that `cup` and `qz` give each other, and all of `.lithos/`; the low-level form of page 23.

## 22b.5 Limits

| What | At most |
|---|---|
| one source | 1 MiB |
| a file from KiCad | 64 MiB |
| sources of a project | 10,000 |
| brackets and blocks inside each other | 64 |
| a name, or a number as it is written | 100 characters |
| the digits above and below the line of an exact constant | 1,000 |
| steps to compute all constants | 10,000,000 |
| tasks and handlers of a program | 64 |
| copies of one function for its types, constants and handles | 1,000 |
| parts on a board | 2,000 |

- One more is `R10217 limit_exceeded`, with the limit and the number: `64 brackets inside each other are allowed, this is the 65th`.
- **Every text gets an answer.** However long, deep or broken a source, a project file, a netlist or the answer of a boot loader is: the command ends with one of the codes of 22.5, never with a crash.
- What a chip can hold is no limit of this kind; 15.5 and 18.9 have it.

## 22b.6 What this rests on

- `ref/command.py` compares the edition with the release (`ref/command.txt`: 1.10 is newer than 1.9).
- The limits are ten times what 2,400 programs, boards and part files of the repository need: the largest source has 64 KB, the deepest one 6 brackets, the longest name 29 letters, the largest board 43 parts. For each limit a text that keeps it and one that breaks it by one are cases of the tools, and random texts are thrown at every reader each night.
- To check in the documents of the makers: the oldest macOS on which the programs run; whether the mark of a browser stops a program that came in an archive.

Not claimed: that a project of edition 1.2 can go back to 1.0; that a program which reads the sentences of messages lives on; anything about a release 2.
