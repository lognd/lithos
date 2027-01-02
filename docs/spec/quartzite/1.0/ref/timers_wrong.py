#!/usr/bin/env python3
"""Runs wrong versions of timers.py: timers_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I timers_wrong.py <questions>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
STOP = "target = made + (n if what == \"stop_after\" or n < ROUND // 2 else 0)"
WRONG = [
    ("a pair starts with its low switch closed", 'not ("dead" in has or "break" in has)', '"break" not in has'),
    ("a single output waits for enable too", 'not ("dead" in has or "break" in has)', "False"),
    ("with `break` a single output is on from the start", 'not ("dead" in has or "break" in has)', '"dead" not in has'),
    ("a new duty begins with the next period, not the next update", "if t < start - start % (period * repeat)]", "if t < start]"),
    ("a duty written at the moment of an update is taken by it", "if t < start - start % (period * repeat)]", "if t <= start - start % (period * repeat)]"),
    ("`max` is rounded to nearest", 'floor(share(has.get("max", "100%")) * count)', 'floor(share(has.get("max", "100%")) * count + F(1, 2))'),
    ("a duty is rounded down", "floor(share(more[0]) * count + F(1, 2))", "floor(share(more[0]) * count)"),
    ("the counter may use all values of its register", ' - 1 - center ', ' '),
    ("up and down ends where up ends", ' - 1 - center ', ' - 1 '),
    ("up and down: the pulse lies at the beginning", "(start + count - steps, start + count + steps) if center", "(start, start + 2 * steps) if center"),
    ("the dead time is cut from the end of the pulse", "(max(a + dead, c, 0), min(b, d, until))", "(max(a, c, 0), min(b - dead, d, until))"),
    ("two pulses that touch are two", "if on and on[-1][1] == a:", "if False:"),
    ("`enable` works while the line is low", "works = not (active and has_break) and not dead", "works = not dead"),
    ("`enable` works behind a panic", "works = not (active and has_break) and not dead", "works = not (active and has_break)"),
    ("a line that is high again switches on by itself", "            if active and has_break:\n", "            if not active and has_break and tripped:\n                on, tripped = True, False\n            if active and has_break:\n"),
    ("`tripped` forgets when the line is high again", "            active = more[0] == \"low\"\n", "            active = more[0] == \"low\"\n            tripped = tripped and active\n"),
    ("`tripped` is told only when the outputs were on", "on, tripped = False, True", "on, tripped = False, tripped or on"),
    ("`disable` counts as a trip", 'on, dead = False, dead or what == "panic"', 'on, dead, tripped = False, dead or what == "panic", True'),
    ("`rate` starts a motor that rests", "            period = 10**6 // int(more[0])\n", "            period = 10**6 // int(more[0])\n            begins = max(t, free) if begins is None else begins\n"),
    ("a new rate cuts the running pulse", "            period = 10**6 // int(more[0])\n", "            period = 10**6 // int(more[0])\n            begins = begins and max(t, pulses[-1] + period) if pulses else begins\n"),
    ("the running pulse is one of the n", STOP, "target = made + (max(n - (t < free), 0) if what == \"stop_after\" else n if n < ROUND // 2 else 0)"),
    ("a place behind us is one ahead of a whole round", STOP, "target = made + n"),
    ("a count that was reached is spent", "            if made == target:\n                begins = None", "            if made == target:\n                begins = target = None"),
    ("`start` runs without an end when none was ever given", "made, target, begins, free, back, turns, pulses, said = 0, 0,", "made, target, begins, free, back, turns, pulses, said = 0, None,"),
    ("`start` against the running direction says yes", "works = not other if begins is not None else", "works = True if begins is not None else"),
    ("`start_endless` keeps the old end", "                target = None\n            if begins is not None or", "                pass\n            if begins is not None or"),
    ("`enable` works before the gates are empty", " and not dead and t >= free", " and not dead"),
    ("the wait does not know the dead time", 'int(has.get("fall", -dead)) + dead)', 'int(has.get("fall", 0)))'),
    ("behind a break there is no wait", "            unseen, free = False, t + wait\n", "            unseen = False\n"),
    ("behind `disable` there is no wait", "            free = t + wait if on else free\n", ""),
    ("a second `disable` begins the wait anew", "free = t + wait if on else free", "free = t + wait"),
    ("a pulse counts when it has ended", "            said.append((t, \"done %d\" % (made % ROUND)))", "            said.append((t, \"done %d\" % ((made - (t < free)) % ROUND)))"),
    ("`start` cuts the last pulse short", "begins = max(t, free)", "begins = t"),
    ("the direction changes without a pause", "begins += setup", "begins += 0"),
    ("without a rate the motor takes the highest one", 'has["rate"].split("..")[0]', 'has["rate"].split("..")[1]'),
    ("the handler does not remember the last level of A", "        if a != last:\n", "        if True:\n"),
    ("the handler counts down where it has to count up", "(1 if a != b else -1)", "(1 if a == b else -1)"),
    ("the handler looks at the lines when the edge comes", 'a, b = level("a", ends), level("b", ends)', 'a, b = level("a", ends), level("b", edges[k - 1])'),
    ("the deadline is the time between two edges of A", "return \"deadline %.6gus, edges of a %.6gus apart\" % (float(hold), float(2 * hold))", "return \"deadline %.6gus, edges of a %.6gus apart\" % (float(2 * hold), float(2 * hold))"),
]


def main(args):
    source, missed = open(os.path.join(HERE, "timers.py")).read(), 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "timers.txt"))
    for name, old, new in WRONG:
        assert source.count(old) == 1, (name, source.count(old))
        text = source.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        seen = 0
        for lines, want in vectors:
            try:
                seen += [wrong.answer(lines)] != want
            except Exception:
                seen += 1
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "timers_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-62s %4d vectors, %6s of %s questions" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0]), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
