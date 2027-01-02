#!/usr/bin/env python3
"""Random transactions, each with what the driver finds on the way: i2c.py and the second program, i2c_attack.c, have to take the same steps.
usage: gcc -O2 -o i2c_attack i2c_attack.c
       python3 -I i2c_attack.py <seed> <programs> [a wrong version of i2c.py]"""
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


def call(r):
    """The lines of one call. The flags come as the block sets them, now and then two at once, and something goes wrong at any place."""
    byte = lambda: "%02x" % r.choice([0, 0xff, r.randrange(256)])
    if r.random() < .04:
        return long_call(r, byte)
    sent, want = r.choice([(1, 0), (2, 0), (3, 0), (0, 1), (0, 2), (1, 1), (1, 2), (1, 6), (2, 1), (2, 3), (1, 12), (9, 0)])
    lines = ["call" + (" send " + " ".join(byte() for _ in range(sent)) if sent else "") + (" get %d" % want if want else "")]
    lines.append("lines " + r.choice(["free"] * 7 + ["sda %d" % r.randrange(10), "sda stuck", "scl stuck"]))
    runs = [["TXIS"]] * sent + ([["TC"]] if sent and want else []) + [["RXNE"]] * want
    runs = runs + [["STOPF"]] if r.random() < .5 else runs[:-1] + [runs[-1] + ["STOPF"]] if want else runs + [["STOPF"]]
    if r.random() < .5:
        at, what = r.randrange(len(runs)), r.choice([["NACKF"], ["ARLO"], ["BERR"], ["limit"], ["limit"], ["ARLO", "BERR"], ["ARLO", "NACKF"], ["BERR", "STOPF"], ["NACKF", "TXIS"],
                                                       ["NACKF", "STOPF"], ["NACKF", "STOPF"], ["STOPF"], ["NACKF", "RXNE"], ["BERR", "RXNE", "STOPF"]])
        runs = runs[:at] + [what]
    for k in range(r.choice([0, 0, 0, 1, 2])):
        runs.insert(r.randrange(len(runs)), ["none"])                        # a look that shows nothing
    return lines + [" ".join(x + ([byte()] if "RXNE" in x else [])) for x in runs]


def long_call(r, byte):
    """Around what the block can count: 250 to 800 bytes in one direction, with the end of each piece in a look of its own or with the last byte."""
    sent, want = r.choice([(0, 1), (1, 1), (1, 0), (1, 0)])
    many = r.choice([250, 254, 255, 256, 257, 300, 509, 510, 511, 512, 765, 766, 800, r.randrange(250, 800)])
    lines, flag = ["call" + (" send " + (byte() + " " if r.random() < .5 or want else "")) * sent], "RXNE" if want else "TXIS"
    if want:
        lines = [lines[0].strip() + " get %d" % many, "lines free"] + ["TXIS", "TC"] * sent
    else:
        then = r.choice([0, 0, 1, 2])                                        # bytes that come in behind the pieces that go out
        lines = [lines[0].strip() + " %s*%d" % (byte(), many) + (" get %d" % then if then else ""), "lines free"]
        many += len(lines[0].split()) - 3 - 2 * (then > 0)
    while many:
        n = min(many, 255)
        many -= n
        end, tail = "TCR" if many else "STOPF", " " + byte() if want else ""
        lines.append("%s%s *%d" % (flag, tail, n - 1))
        lines += ["%s %s%s" % (flag, end, tail)] if want and r.random() < .5 else [flag + tail, end]
        if r.random() < .15:
            return lines[:-1] + [r.choice(["STOPF", "STOPF", "NACKF STOPF", "ARLO", "limit"])]
    if not want and then:
        lines = lines[:-1] + ["TC"] + ["RXNE " + byte() for _ in range(then)] + ["STOPF"]
    return lines


def make(r):
    return [x for _ in range(r.choice([1, 1, 2, 3])) for x in call(r)]


def second(programs, program=os.path.join(HERE, "i2c_attack")):
    """The results of the second program for a list of programs."""
    done = subprocess.run([program, "steps"], input="\n".join("\n".join(p) + "\n" for p in programs) + "\n", capture_output=True, text=True, check=True)
    return [[x[2:] for x in part.splitlines()] for part in done.stdout.split("\n\n")[:len(programs)]]


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "i2c.py"))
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
                    print("\n".join(lines), "\n  i2c.py: %s\n  second: %s" % ("; ".join(got), "; ".join(want)))
    print("%d programs, up to %d lines of result: %d differ" % (count, longest, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
