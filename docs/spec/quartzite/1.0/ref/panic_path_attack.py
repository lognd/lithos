#!/usr/bin/env python3
"""Makes random sets of pins and lets panic_path_attack.c, a machine of pins and bridges, carry out the steps of panic_path.py.
usage: gcc -O2 -o panic_path_attack panic_path_attack.c
       python3 -I panic_path_attack.py <seed> <programs> [a wrong version of panic_path.py]"""
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OPS = "stack mask break level drive take look unmark write crc starts mark reset".split()


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def make(r):
    cpu = r.choice(["m4f", "m4f", "m0", "avr"])
    lines = ["cpu " + cpu]
    if cpu == "m4f":
        lines += ["bridge tim%d" % t for t in r.sample([1, 8, 20], r.choice([0, 0, 1, 1, 2]))]
    ports = {"m4f": "abc", "m0": "a", "avr": "bcd"}[cpu]
    pins = r.sample(["p%s%d" % (p, n) for p in ports for n in range(8)], r.choice([0, 1, 1, 2, 2, 3, 3, 4, 5]))
    for p in pins:
        level = r.choice(["low", "low", "high"])
        k = r.random()
        lines.append("output %s %s" % (p, level) if k < .45 else "timer %s tim%d %s" % (p, r.choice([0, 2, 3]), level) if k < .8 else "arm %s %s" % (p, level) if k < .93 else "waived " + p)
    if r.random() < .15:
        lines.append("record no")
    return lines


def numeric(ident, lines, steps):
    pins = [x.split() for x in lines if x.split()[0] in ("output", "timer", "arm", "waived")]
    at = {p[1]: k for k, p in enumerate(pins)}
    bridges = {x.split()[1]: k for k, x in enumerate(y for y in lines if y.startswith("bridge"))}
    ops, words = [], 0
    for s in steps:
        w = s.split()[1:]
        if s.startswith("start"):
            ops += [(13 + "mark crc count tell clear".split().index(x), 0, 0) for x in w]
        elif w[0] == "level":
            pairs = [x.split("=") for x in w[1:]]
            ops.append((3, sum(1 << at[p] for p, v in pairs if v == "high"), sum(1 << at[p] for p, v in pairs if v == "low")))
        elif w[0] == "break":
            ops.append((2, bridges[w[1]], 0))
        elif w[0] == "write":
            names = [x for x in w[1:] if x not in ("crc", "starts")]
            words = max(words, len(names))
            ops += [(OPS.index(x), 0, 0) if x in ("crc", "starts") else (8, names.index(x), 0) for x in w[1:]]
        else:
            ops.append((OPS.index(w[0]), sum(1 << at[p] for p in w[1:]), 0))
    cpu = ["m4f", "m0", "avr"].index(lines[0].split()[1])
    out = ["%d %d %d %d %d %d %d" % (ident, cpu, len(pins), len(bridges), len(ops), "record no" not in lines, max(words, 1))]
    out += ["%d %d" % (("output", "timer", "arm", "waived").index(p[0]), p[-1] == "high") for p in pins] + ["%d %d %d" % x for x in ops]
    return "\n".join(out) + "\n"


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m = load(os.path.join(HERE, sys.argv[3] if len(sys.argv) > 3 else "panic_path.py"))
    r = random.Random(seed)
    p = subprocess.Popen([os.path.join(HERE, "panic_path_attack")], stdin=subprocess.PIPE, text=True)
    for k in range(count):
        lines = make(r)
        p.stdin.write(numeric(k, lines, m.path(lines)))
    p.stdin.close()
    sys.exit(p.wait())


if __name__ == "__main__":
    main()
