#!/usr/bin/env python3
"""Makes random run lines and lets run_line_attack.c, a clock with a tick handler and a watchdog, judge the answers of run_line.py.
usage: gcc -O2 -o run_line_attack run_line_attack.c
       python3 -I run_line_attack.py <seed> <programs> [a wrong version of run_line.py]"""
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CODE = {"good": 0, "error": 1, "late": 2, "left_out": 3, "open": 4, "panic": 5, "-": 6, "waits": 7}
CAUSE = {"late": "1", "errors_in_a_row": "2"}


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def make(r):
    return large(r) if r.random() < .01 else small(r)


def large(r):
    """Times of hours in units of a microsecond, and numbers of errors that need many bits."""
    tick = r.choice([1000, 10000])
    period = tick * r.choice([1, 10, 100])
    deadline = r.choice([period, r.randrange(1, period + 1)])
    limit, most = r.choice([0, 250, 300, 40000, 70000]), r.choice([255, 65535, 1 << 31])
    head = "run tick=%d event least=%d deadline=%d count%s most=%d" % (tick, period, deadline, " %d" % limit if limit else "", most)
    lines, nums, t = [head], [], r.choice([0, r.randrange(1 << 31, 1 << 33)])
    for k in range(r.randrange(2, 5)):
        n = r.choice([deadline, deadline + 1, period * r.choice([240, 260, 299, 300, 301, 39999, 65540, 70000]) + r.choice([0, deadline, r.randrange(tick)]), -1 if limit else 5])
        how = r.random() < .4
        lines.append("at %d " % t + ("forever" if n < 0 else "%d %s" % (n, "error" if how else "ok")))
        nums.append((t, n, int(how)))
        t += max(n, period) + r.choice([0, 1, period])
    return lines, nums, (tick, 0, 1, period, deadline, 3, limit, 0, most)


def small(r):
    """One program: its lines, and the numbers that the C program needs."""
    tick = r.choice([1, 1, 2, 3, 5, 10])
    event = r.random() < .4
    period = r.randrange(1, 5 * tick + 6) if event else tick * r.choice([1, 2, 3, 4, 6, 10])
    deadline = r.choice([period, r.randrange(1, period + 1), r.randrange(1, period + 1)])
    least = period if event and r.random() < .7 else 0
    answer = r.choice(["none", "panic", "ignore"] + 6 * ["count"])
    limit = r.choice([0, 1, 2, 3, 3, 4, 5, 8, 20]) if answer in ("ignore", "count") else 0
    most = r.choice([1, 2, 3, 5]) if answer == "count" and r.random() < .2 else 0
    ring = r.random() < .15
    least = period if event and ring else least
    kind = 1 + (deadline + len(answer) + limit) % 3 if ring else 0       # a ring, a group of a trigger, duties
    head = "run tick=%d %s deadline=%d %s%s%s%s" % (tick, ("event" + (" least=%d" % least if least else "")) if event else "every=%d" % period, deadline, answer,
                                                   " %d" % limit if limit else "", ["", " ring", " group", " duties"][kind], " most=%d" % most if most else "")
    lines, nums, t = [head], [], r.randrange(0, 2 * tick) if event else 0
    calm = r.choice([.3, .5, .7, .8, .9])
    for k in range(r.randrange(3, 22)):
        if r.random() < calm:
            n = r.randrange(1, deadline + 1)
        elif r.random() < .06:
            n = -1
        else:
            n = max(1, r.choice([deadline, period, 2 * period, 3 * period, deadline + period, deadline + 2 * period]) + r.choice([-1, 0, 0, 1, 1, 2, tick]))
        how = answer != "none" and r.random() < .3
        due = t if event else k * period
        lines.append(("at %d " % due if event else "") + ("forever" if n < 0 else "%d %s" % (n, "error" if how else "ok")))
        nums.append((due, n, int(how)))
        t += (least or r.randrange(1, period + 1)) + r.choice([0, 0, 1, 2, period, 3 * period])
    return lines, nums, (tick, 0 if event else period, int(event), least, deadline, ["none", "panic", "ignore", "count"].index(answer), limit, kind, most or 65535)


def numeric(ident, nums, d, out, counter):
    rows = ["%d %d %d %d %d %d %d %d %d %d %d %s %d" % ((ident,) + d + (len(nums), out[0] or 0, counter))]
    for (due, n, how), res in zip(nums, out[1:]):
        w = res.split()
        rows.append("%d %d %d %d %s %s" % (due, n, how, CODE[w[0]], w[1] if len(w) > 1 else 0, CAUSE.get(w[2], w[2]) if len(w) > 2 else 0))
    return "\n".join(rows) + "\n"


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m = load(os.path.join(HERE, sys.argv[3] if len(sys.argv) > 3 else "run_line.py"))
    r = random.Random(seed)
    p = subprocess.Popen([os.path.join(HERE, "run_line_attack")], stdin=subprocess.PIPE, text=True)
    for k in range(count):
        lines, nums, d = make(r)
        out, counter = m.judge(lines)
        p.stdin.write(numeric(k, nums, d, out, counter))
    p.stdin.close()
    sys.exit(p.wait())


if __name__ == "__main__":
    main()
