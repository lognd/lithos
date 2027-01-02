#!/usr/bin/env python3
"""Runs wrong versions of panic_path.py: the machine of panic_path_attack.c has to come to harm with each, and at least five vectors have to see it.
usage: python3 -I panic_path_wrong.py <programs>"""
import importlib.util
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
TAIL = "    if record:\n        words"                    # what stands here in a wrong version puts the steps 1 to 3 into another order
REC = '["4 look", "4 unmark", "4 write " + words, "4 mark"]'
START = '"start mark crc count tell"'
WRONG = [
    ("no stack of its own", 'out = ["1 stack", "1 mask"]', 'out = ["1 mask"]'),
    ("the stack behind the bridges and the pins", TAIL, "    out = out[1:] + out[:1]\n" + TAIL),
    ("no mask", 'out = ["1 stack", "1 mask"]', 'out = ["1 stack"]'),
    ("the mask behind the pins", TAIL, "    out = out[:1] + out[2:] + out[1:2]\n" + TAIL),
    ("the bridges behind the pins", TAIL, '    out.sort(key=lambda x: "0132"[int(x[0])])\n' + TAIL),
    ("the first bridge only", "for t in bridges]", "for t in bridges[:1]]"),
    ("the bridges are left alone", 'out += ["2 break " + t for t in bridges]', "pass"),
    ("the pins of timers are left alone", "    record = not any", "    pins = [p for p in pins if not p[2]]\n    record = not any"),
    ("the pins of timers get their level and stay with the timer", TAIL, '    out = [x for x in out if "take" not in x]\n' + TAIL),
    ("the port takes the pin first, then comes the level", TAIL, '    out[1:] = sorted(out[1:], key=lambda x: (x[0], "level" in x))\n' + TAIL),
    ("the port may not drive the pin", '["3 drive " + names(timed)]', "[]"),
    ("the port may drive the pin after it took it", TAIL, '    out[1:] = sorted(out[1:], key=lambda x: (x[0], "drive" in x))\n' + TAIL),
    ("every pin goes low", '"%s=%s" % p[:2]', '"%s=low" % p[0]'),
    ("the first port only", "            by_store = groups(some, port)", "            by_store = groups(some, port)[:1]"),
    ("the first timer only", '"avr": lambda p: p[2]}[cpu])]', '"avr": lambda p: p[2]}[cpu])[:1]]'),
    ("the arm pins are forgotten", "for some in (arms, pins):", "for some in (pins,):"),
    ("the arm pins behind the others", "for some in (arms, pins):", "for some in (pins, arms):"),
    ("a waived pin goes low", '    arms = [', '    pins += [(x[1], "low", None) for x in w if x[0] == "waived"]\n    arms = ['),
    ("the record before the pins", '    if record:\n        out += ["start', '    out[2:] = sorted(out[2:], key=lambda x: "01243"[int(x[0])] if x[0] in "1234" else "9")\n    if record:\n        out += ["start'),
    ("the reset before the record", 'out += ["5 reset"]', 'out.insert(-3 if record else len(out), "5 reset")'),
    ("no reset", '    out += ["5 reset"]\n', ""),
    ("the mark before the words", REC, '["4 look", "4 unmark", "4 mark", "4 write " + words]'),
    ("the old mark stays while the words change", REC, '["4 look", "4 write " + words, "4 mark"]'),
    ("the mark is forgotten", REC, '["4 look", "4 unmark", "4 write " + words]'),
    ("the CRC is not written", REC, '["4 look", "4 unmark", "4 write " + words.replace(" crc", ""), "4 mark"]'),
    ("the CRC covers `starts` too", REC, '["4 look", "4 unmark", "4 write " + words.replace("crc starts", "starts crc"), "4 mark"]'),
    ("the path leaves `starts` as it is", REC, '["4 look", "4 unmark", "4 write " + words.replace(" starts", ""), "4 mark"]'),
    ("the path sets `starts` behind the mark", REC, '["4 look", "4 unmark", "4 write " + words.replace(" starts", ""), "4 mark", "4 write starts"]'),
    ("a panic writes over a record that nobody knows", REC, '["4 unmark", "4 write " + words, "4 mark"]'),
    ("the look comes behind the mark that is taken away", REC, '["4 unmark", "4 look", "4 write " + words, "4 mark"]'),
    ("a start does not look at the CRC", START, '"start mark count tell"'),
    ("a start does not ask for the mark", START, '"start crc count tell"'),
    ("a start does not count", START, '"start mark crc tell"'),
    ("a start takes the mark away", START, '"start mark crc count tell clear"'),
]


def load(path):
    spec = importlib.util.spec_from_file_location("wrong", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def main():
    source, missed = open(os.path.join(HERE, "panic_path.py")).read(), 0
    vectors = load(os.path.join(HERE, "panic_path.py")).read(os.path.join(HERE, "panic_path.txt"))
    for k, (name, old, new) in enumerate(WRONG):
        assert source.count(old) == 1, (name, source.count(old))
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "wrong.py")
            open(path, "w").write(source.replace(old, new))
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "panic_path_attack.py"), str(1000 + k), sys.argv[1], path], capture_output=True, text=True).stdout
            m = load(path)
        harm = re.search(r"programs with harm (\d+) \((.*)\)", got)
        kinds = ", ".join(x for x in harm.group(2).split(", ") if not x.endswith(" 0"))
        by = sum(m.path(lines) != want for lines, want in vectors)
        bad = harm.group(1) == "0" or by < 5
        missed += bad
        print("%-60s harm in %5s, %3d vectors%s  (%s)" % (name, harm.group(1), by, "  MISSED" if bad else "", kinds), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))


main()
