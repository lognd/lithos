#!/usr/bin/env python3
"""Reference for page 14 of quartzite 1.0: the stores of the panic path, in their order, and what the starts behind it do with the record.
Python 3, standard library only.

usage: python3 -I panic_path.py <file>             prints every program of the file with its steps
       python3 -I panic_path.py --check <file>     compares every program with the steps that stand behind it (`= ..`)

A program is a list of lines; a blank line ends it, `#` starts a comment:
  cpu m4f | m0 | avr                Cortex-M4F, Cortex-M0+ (as on the RP2040), AVR
  bridge <timer>                    a timer that is claimed with `break:` (m4f only)
  arm <pin> low | high              the arm pin of a one-shot, with the safe level of its net; the second letter of a pin is its port
  output <pin> low | high           any other pin that the program sets
  timer <pin> <timer> low | high    a pin that a timer without `break:` drives
  waived <pin>                      a pin whose net has no safe level, by a waiver of the policy
  identity chip | board <read>      the panic is that of step 4 of the start: the chip or the board is another one, and this was read
  fuses <address> <read>            .. or the fuse byte at this address (avr). Without one of the two the cause is left open
  record no                         `runtime { panic: reset_system }`: no record
Each line of the result is one store, or one for each word of the record:
  1 stack                           from here on the path has a stack of its own
  1 mask                            no interrupt is taken any more
  2 break <timer>                   the timer switches its outputs off
  3 level <pin>=<level> ..          the level goes into the latch of the port; a pin that a timer drives does not see it yet
  3 drive <pin> ..                  the port may drive these pins of a timer (m0: a register of its own)
  3 take <pin> ..                   the port takes these pins from their timer
  4 look                            a whole record stands there that no program has been told (15.3): it stays, and the next three lines are left out
  4 unmark                          whatever stands there is no record now
  4 write <word> ..                 the words of the record, their CRC-32, and behind it `starts`, which is 0 and which the CRC does not cover;
                                    `<word>=<value>` where the program says the cause (14.2)
  4 mark                            the record is whole
  5 reset                           the reset request, on an AVR the watchdog at its shortest time
  start ..                          at every later start: without the mark or with a wrong CRC there is no record; else `starts` gets one more, at 255 it stays,
                                    and the program is told. The mark stays until the path takes it away
"""
import sys

WORDS = {"m4f": "kind number open address caller status image crc starts", "m0": "kind number open address caller status image crc starts", "avr": "kind number open status image crc starts"}


def read(path):
    """The programs of a file: (their lines, the lines of their result)."""
    out, cur = [], ([], [])
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            cur[line.startswith("= ")].append(line[2:] if line.startswith("= ") else line)
        elif cur[0]:
            out.append(cur)
            cur = ([], [])
    return out


def groups(pins, key):
    """The pins with one key together, in the order of the first of each."""
    out = {}
    for p in pins:
        out.setdefault(key(p), []).append(p)
    return list(out.values())


def path(lines):
    """The steps of one program."""
    w = [x.split() for x in lines]
    cpu = next(x[1] for x in w if x[0] == "cpu")
    bridges = [x[1] for x in w if x[0] == "bridge"]
    pins = [(x[1], x[-1], x[2] if x[0] == "timer" else None) for x in w if x[0] in ("output", "timer")]
    arms = [(x[1], x[-1]) for x in w if x[0] == "arm"]
    port = lambda p: p[0][1]
    record = not any(x == ["record", "no"] for x in w)
    names = lambda some: " ".join(p[0] for p in some)
    out = ["1 stack", "1 mask"]
    if cpu == "avr":                                                   # there a handler that gets in between would start tasks on this stack (10.8)
        out.reverse()
    out += ["2 break " + t for t in bridges]
    for some in (arms, pins):                                          # the arm pins first: with one store no channel can fire any more
        if cpu == "m0":                                                # one register sets the latches, one clears them, for all pins
            by_store = groups(sorted(some, key=lambda p: p[1]), lambda p: p[1])
        else:                                                          # one store for each port
            by_store = groups(some, port)
        out += ["3 level " + " ".join("%s=%s" % p[:2] for p in one) for one in by_store]
    timed = [p for p in pins if p[2]]                                  # the other pins have their port already, or are as the reset left them
    if cpu == "m0" and timed:
        out += ["3 drive " + names(timed)]
    out += ["3 take " + names(some) for some in groups(timed, {"m4f": port, "m0": lambda p: p[0], "avr": lambda p: p[2]}[cpu])]
    if record:
        words = WORDS[cpu]
        for x in w:                                                    # at the start no task has a release, and the core is as it should be
            if x[0] in ("identity", "fuses"):
                told = {"kind": "." + x[0], "number": {"chip": "0", "board": "1"}.get(x[1], x[1]), "open": "0", "status": x[2]}
                words = " ".join(k + "=" + told[k] if k in told else k for k in words.split())
        out += ["4 look", "4 unmark", "4 write " + words, "4 mark"]
    out += ["5 reset"]
    if record:
        out += ["start mark crc count tell"]
    return out


def main():
    bad = n = 0
    for lines, want in read(sys.argv[-1]):
        out = path(lines)
        n += 1
        if "--check" not in sys.argv:
            print("\n".join(lines + ["= " + x for x in out]) + "\n")
        elif want != out:
            bad += 1
            print("program %d differs: %s" % (n, out))
    if "--check" in sys.argv:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
