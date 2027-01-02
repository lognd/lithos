# 22a. Flash and console

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

`lithos flash` builds the program and writes it to the board on the desk. `lithos console` shows what the program prints. This page says which board gets the image and which never does, in which order the pages are written, what is left alone, and what you read when it does not work.

## 22a.1 What you write and what you read

```text
$ lithos flash
esc: 18412 B written to the stm32g474 at probe 066AFF5, read back, started
$ lithos console
/dev/ttyACM0 at 115200, Ctrl-C ends
    0.214  batt 3812 +/- 74 mV
    1.214  batt 3811 +/- 74 mV
```

The commonest trouble is a cable that only charges:

```text
$ lithos flash
M00114 board_not_written: no NUCLEO-G474RE is plugged in
  = note: seen: nothing. A cable without data lines looks like no board at all
flash: the board is as it was
```

The last line of a `flash` that failed always says what the board has now: `the board is as it was`, or `the board has no program, flash it again`.

## 22a.2 The ways to a board

A board has one way. The line `boot` of its board file names it:

| Board | Way | In the line `boot` | How it says who it is |
|---|---|---|---|
| NUCLEO-G474RE | its drive | `loader: usb_drive("NOD_G474RE")` | a file on the drive |
| Raspberry Pi Pico | its drive; hold BOOTSEL while you plug it in, each time | `loader: usb_drive("RPI-RP2")` | a file on the drive |
| Arduino Uno R3 | its boot loader, over the serial port | `loader: stk500(usb: ["2341:0043"], size: 512B)` | the numbers of its USB chip |
| a board with an ATmega32U4 | its boot loader; press reset when you are asked | `loader: avr109(usb: ["2341:0036"], size: 4KiB)` | the numbers of the port that appears |
| a board of your own with a debug header | a debug probe | `debug: swd`, and no `loader` | not before the chip is asked |

- `--probe <number>` takes a probe for each board that has a debug header, also for a Nucleo or a Pico. The probe is driven by the program `probe-rs`, which is not part of lithos. Without it the answer is `M00122 program_missing` with the line that installs it.
- A board without any of these ways, or an option for a way that the board does not have, is `M00127 no_way_to_write`. The message has the path of the image for another tool.

## 22a.3 Which board gets the image

- **The one thing that says that it is the board of the project gets the image.** If there is none, or two, nothing is touched. The message lists what is plugged in, and the option that picks one: `--drive e:`, `--port com4`, `--probe 066AFF5`. One Nucleo beside another kind of Nucleo is no question; two of one kind are.
- **What says that it is another board is not touched,** also when an option names it.
- **What cannot say what it is has to be named by you.** Many copies of the Uno have a USB chip that printers and machines have too. A greeting for a boot loader could start one of them. So such a port is listed, and `flash` and `console` send it no byte until `--port` names it.
- **Before the first page the chip is asked.** Another chip, a smaller flash, a chip that is locked or none at all: nothing is written.

All this is `M00114 board_not_written`.

## 22a.4 The order of the pages

Where lithos writes the pages itself, by a probe or a boot loader:

1. The chip goes through a reset and is held before its first instruction. A running program is never stopped in the middle, with a bridge closed: after a reset every pin rests, and the pulls of the board hold the outputs (chapter 8).
2. The first page is taken away. A probe erases it; for a boot loader it is written with a program that does nothing.
3. The other pages of the image are written one after the other. Each is read back and compared.
4. The first page is written last, read back and compared. Then the program starts.

- **Whatever cuts this off, the chip then starts the old program, the new one, or none. It never starts a mixture.** For the first page is the one with which a program begins.
- A page that reads back wrong ends the run. If it was the first page, it is taken away again.
- A drive writes in an order of its own. There lithos copies the image and waits for the answer of the drive. If it reports a failure, you read its words.

## 22a.5 What it leaves alone

- **`flash` writes the pages of the program and nothing else.** The stored record stays (15.7). No fuse, no option byte and no lock is written, and no boot loader: a program that would reach into it is too large, `Q88101 size_budget_exceeded`.
- What the drive of a Nucleo does with pages that are not in the image is to check on the bench. Until then a record that has to stay asks for `--probe`.
- Some settings in the chip decide whether a program starts at all. A probe reads those that say from which memory the chip starts and how its flash is divided, and compares them with the line `boot`. If they differ, nothing is written, and the message has the command that sets them. A locked chip opens only by losing all it holds; so that is left to you too, with its command.

## 22a.6 The console

- It opens the port by the rules of 22a.3, at the speed that the program states where it claims the port: `board.usart2.claim(baud: 115_200)`. For a port that the board file does not know, such as an adapter, there are `--port` and `--baud`.
- **Every line has the time of its first byte** in front, in seconds since the console was opened, with three digits behind the point. A line is shown as it comes, so a question without an end of line is seen.
- Only printable characters and tabs reach your terminal. Another byte is shown by its number, `<f8>`, and a carriage return is left out. A wrong speed looks like this: `<f8><00>x<fe>`.
- What you type goes out when you press Enter, with one `\n` behind it.
- `--log <file>` writes the same lines into a new file.
- A reset of the chip does not end it. Ctrl-C ends it with exit code 0, a board that is unplugged with 2.
- It holds the port alone. Whoever wants it meanwhile, `lithos flash` too, is told that it is in use.
- Opening the port of an Uno resets the board, because it is wired so. The first lines are then those of a start.

## 22a.7 When it does not work

Each cause has a sentence and the line that helps on this system. All of them end with exit code 2.

| Cause | What helps |
|---|---|
| nothing is seen | another cable, another socket |
| the drive is not mounted, on a Linux without a desktop | `udisksctl mount -b /dev/sdb` |
| no right to the serial port, on Linux | `sudo usermod -a -G dialout $USER`, then a new login; the group is `uucp` on Arch |
| no right to the probe, on Linux | one line that gives it to the user who is logged in, never to run lithos as root |
| the port is in use | close the other program; the message names it where the system tells which one it is |
| the port of a copy of the Uno goes away again, on Ubuntu | a program for Braille displays takes it. Where nobody needs one: `sudo apt remove brltty` |
| the boot loader says nothing for 3s | press reset; else it is another board, or its loader is gone |
| a board that lithos knows and cannot serve, such as a Pico 2 or an Uno R4 | it is named, with its processor |

## 22a.8 What this rests on

- `ref/command.py` is the reference for 22a.3, 22a.4 and the lines of 22a.6; `ref/command.txt` has its answers.
- `ref/command_attack.py` looks at every world of up to three things out of 19, on each of the six kinds of boards and with each option, and at 24,000 larger ones. It asks which answer keeps the four promises of 22a.3; there is one each time, and it is the one of the reference. For 22a.4 it cuts the supply after every step, for programs of up to six pages over old ones of up to six.
- To check in the documents of the makers and on the bench: how the drive of a Nucleo names its board and reports a failure (UM2448); the files on the drive of the RP2040 and the order in which it writes (data sheet, 2.8); the loaders of the Uno and of the ATmega32U4, their speed, size and USB numbers; what a G474 does when its first page is empty; whether a probe reaches a chip that sleeps; the flags of the boot memory in a new G474 (RM0440, FLASH_OPTR).

Not claimed: what the first page holds when the supply goes in the milliseconds in which it is erased or written itself; the order in which a drive writes, so a copy that is cut off can leave half a program there; that a board which says its name tells the truth.
