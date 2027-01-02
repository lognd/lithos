#!/usr/bin/env python3
"""Random ports: ports.py and the second program, ports_attack.c, have to give the same results.
usage: gcc -O2 -o ports_attack ports_attack.c
       python3 -I ports_attack.py <seed> <programs> [a wrong version of ports.py]"""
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


def port(r):
    """A port with a small queue: lines and pauses of every length around that of `buf`, errors, and looks between them."""
    queue, way = r.choice([1, 2, 3, 4, 8, 64]), r.choice(["read", "lines", "lines", "lines", "pauses"])
    buf = r.choice([x for x in (1, 2, 3, 4, 8, 32) if x < max(queue, 2)])
    lines, faults = ["port %d %s" % (queue, way) + (" %d" % buf if way != "read" else "")], r.choice([0, .03, .2])
    for _ in range(r.randrange(1, 12)):
        items = []
        for _ in range(r.randrange(1, 2 + min(queue, 12))):
            x = r.random()
            if x < faults:
                items.append(r.choice(["Frame", "Parity", "Lost"]))
            elif r.random() < .3:
                items += r.choice([["0a"], ["0d"], ["0d", "0a"], ["pause"]]) if way != "pauses" else ["pause"]
            else:
                items.append("%02x" % r.choice([0x30, 0x31, 0x32, 0xff, 0x0a]))
        lines.append("in " + " ".join(items))
        lines += ["look"] * r.choice([0, 1, 1, 2, 3, len(items) + 1])
    return lines + ["look"] * r.choice([1, 2, 5])


def make(r):
    x = r.random()
    if x < .55:
        return port(r)
    if x < .65:
        return ["size %dus %d %d %s%% %d" % (r.choice([0, 1, 1000, 5000, 10000, r.randrange(20000)]), r.choice([1200, 9600, 57600, 115200, 420000, 1000000]),
                                             r.choice([10, 11, 12]), r.choice(["0", "2", "2", "2.5", "3.7"]), r.choice([1, 8, 32, 82, 255]))]
    few = r.choice([1, 2, 3])                                                # how many ids
    return ["can %d" % r.choice([1, 2, 3, 3, 3, 4, 8])] + ["bus" if r.random() < .4 else "send %d" % (0x200 + r.randrange(few)) for _ in range(r.randrange(3, 22))]


def second(programs, program=os.path.join(HERE, "ports_attack")):
    """The results of the second program for a list of programs."""
    done = subprocess.run([program, "steps"], input="\n".join("\n".join(p) + "\n" for p in programs) + "\n", capture_output=True, text=True, check=True)
    return [[x[2:] for x in part.splitlines()] for part in done.stdout.split("\n\n")[:len(programs)]]


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "ports.py"))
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
                    print("\n".join(lines), "\n  ports.py: %s\n  second: %s" % ("; ".join(got), "; ".join(want)))
    print("%d programs, up to %d lines of result: %d differ" % (count, longest, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
