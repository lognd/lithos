#!/usr/bin/env python3
"""Random transactions, each with what the driver finds on the way: spi.py and the second program, spi_attack.c, have to take the same steps.
usage: gcc -O2 -o spi_attack spi_attack.c
       python3 -I spi_attack.py <seed> <programs> [a wrong version of spi.py]"""
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def call(r, queue):
    """The lines of one call, and whether it ends. The looks are those that a block can show that has anything from no byte to all of them behind it."""
    byte = lambda: "%02x" % r.choice([0, 0xff, r.randrange(256)])
    sent, want = r.choice([(1, 0), (2, 0), (3, 0), (0, 1), (0, 3), (1, 1), (1, 2), (1, 6), (2, 1), (2, 7), (5, 0), (1, 12)])
    lines = ["call %s rest %s" % (r.choice(["imu", "flash", "dac"]), r.choice(["low", "high"]))]
    lines[0] += (" send " + " ".join(byte() for _ in range(sent)) if sent else "") + (" get %d" % want if want else "")
    given = got = 0
    ready = r.choice([.3, .6, .9])
    while r.random() > .004:
        flags = []
        here = given > got and r.random() < ready
        if r.random() < .8:
            flags.append("room")
        if here:
            flags.append("byte")
        if given > got + 1 or r.random() < .4:                               # also behind the last byte: its last edge is still to come
            flags.append("busy")
        lines.append(" ".join(flags or ["none"]) + (" " + byte() if here else ""))
        got += here
        given += "room" in flags and given < sent + want and given - got < queue
        if got == sent + want and "busy" not in flags:
            return lines, True
    return lines, False


def make(r):
    queue, lines = r.choice([1, 2, 4, 8]), []
    for _ in range(r.choice([1, 1, 2, 3])):
        more, whole = call(r, queue)
        lines += more
        if not whole:
            break
    return ["queue %d" % queue] + lines


def second(programs, program=os.path.join(HERE, "spi_attack")):
    """The results of the second program for a list of programs."""
    done = subprocess.run([program, "steps"], input="\n".join("\n".join(p) + "\n" for p in programs) + "\n", capture_output=True, text=True, check=True)
    return [[x[2:] for x in part.splitlines()] for part in done.stdout.split("\n\n")[:len(programs)]]


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "spi.py"))
    count, differ, longest = int(args[1]), 0, 0
    for k in range(0, count, 5000):
        programs = [make(r) for _ in range(min(5000, count - k))]
        for lines, want in zip(programs, second(programs)):
            try:
                got = first.steps(lines)
            except Exception as e:                                           # a wrong version may stumble
                got = [repr(e)]
            longest = max(longest, len(want))
            if got != want:
                differ += 1
                if differ <= 3 and len(args) < 3:
                    print("\n".join(lines), "\n  spi.py: %s\n  second: %s" % ("; ".join(got), "; ".join(want)))
    print("%d programs, up to %d lines of result: %d differ" % (count, longest, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
