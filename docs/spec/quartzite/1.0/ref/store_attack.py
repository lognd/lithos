#!/usr/bin/env python3
"""Random starts with their saves, also such as no history can reach: store.py and the second program, store_attack.c, have to give the same steps.
usage: gcc -O2 -o store_attack store_attack.c
       python3 -I store_attack.py <seed> <programs> [a wrong version of store.py]"""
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


def page(r, number, marks):
    """What a start can read from a page. The marks that are set are a row without a gap: a mark is begun when the one before it holds."""
    if r.random() < .22:
        return r.choice(["damaged", "damaged", "damaged " + r.choice(["slow", "fast", "cold", "new"])])
    n = min(r.choice([0, 1, 1, 1, 2, 3, marks]), marks)
    return "%s %d %s %s" % (r.choice(["slow", "fast", "cold"]), number, r.choice("00-"), "0" * n + "-" * (marks - n))


def make_head(r):
    """The bytes of a record, the text of a layout and a number."""
    names = r.sample(["target", "gain", "kp", "ki", "offset", "hours", "mode", "serial"], r.randint(1, 5))
    types = ["u8", "u16", "i32", "bool", "mV<i16>", "int<0..=99>", "[4]u8", "?u16", "Mode{off=0,slow=1,fast=2}", "Dq<mA<i16>>{d:mA<i16>,q:mA<i16>}"]
    text = "%s{%s}" % (r.choice(["Setup", "Trim", "Odo"]), ",".join("%s:%s" % (n, r.choice(types)) for n in names))
    number = r.choice([r.randint(1, 300), r.randint(1, 2 ** 32 - 1), r.choice([255, 256, 65535, 65536, 2 ** 31, 2 ** 32 - 1])])
    return ["head %s of %s number %d" % (" ".join("%02x" % r.choice([0, 255, r.randrange(256)]) for _ in range(r.choice([1, 2, 2, 3, 8, 12, 40]))), text, number)]


def make_time(r):
    """A memory with its times, and the length of a record."""
    erase = r.choice([1800, 1800, 20000, 24470])
    if r.random() < .5:
        return ["time flash %d record %d erase %d word %d" % (r.choice([1, 2, 3, 4, 12]), r.randint(1, 40), erase, r.choice([83, 85, 100]))]
    return ["time eeprom %d record %d erase 1800 write %d both %d" % (r.choice([1, 2, 3, 4, 8]), r.randint(1, 40), r.choice([1800, 2000]), r.choice([3400, 3600]))]


def make(r):
    if r.random() < .06:
        return make_head(r) if r.random() < .8 else make_time(r)
    marks = r.choice([1, 2, 3, 4, 4, 6])
    base = r.choice([0, 0, 0, 0, 248, 65529, 2 ** 31 - 7, 2 ** 32 - 200])     # the number has 32 bits and no sign
    low, high = (base + r.randint(1, 12) for _ in "ab")
    pages = [page(r, low, marks), page(r, high + (low + high + 1) % 2, marks)]          # the two numbers are never both even or both odd
    if r.random() < .5:
        pages.reverse()
    lines = ["memory %s %d" % (r.choice(["flash", "eeprom"]), marks), "page a " + pages[0], "page b " + pages[1]]
    for _ in range(r.choice([1, 1, 2, 3])):
        lines.append("save " + r.choice(["slow", "fast", "cold", "new", "newer"]) + (" fails %d" % r.randint(1, 14) if r.random() < .35 else ""))
    return lines


def second(programs, program=os.path.join(HERE, "store_attack")):
    """The results of the second program for a list of programs."""
    done = subprocess.run([program, "steps"], input="\n".join("\n".join(p) + "\n" for p in programs) + "\n", capture_output=True, text=True, check=True)
    return [[x[2:] for x in part.splitlines()] for part in done.stdout.split("\n\n")[:len(programs)]]


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "store.py"))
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
                    print("\n".join(lines), "\n  store.py: %s\n  second:   %s" % ("; ".join(got), "; ".join(want)))
    print("%d programs, up to %d lines of result: %d differ" % (count, longest, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
