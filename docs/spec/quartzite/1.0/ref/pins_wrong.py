#!/usr/bin/env python3
"""Runs wrong versions of pins.py: pins_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I pins_wrong.py <programs>"""
import importlib.util
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
LEVEL = '        out += pairs("level", level)\n'
ENABLE = '            out += ["enable " + (" ".join(level) or "none")]\n'
MODE = '        out += pairs("mode", mode)\n'
PUSH = '        out += ["push_pull " + " ".join(ports)] if g.cpu == "m4f" else []\n'
PULL = '        out += pairs("pull", pull)\n'
RELEASE = '        out += ["release " + " ".join(ports)]\n'
LATCH = '        out += pairs("latch", {p: level.get(p) or ("high" if pull[p] == "up" else "low") for p in g.order})\n'
OUTPUT = '        out += ["output " + (" ".join(level) or "none")]\n'
GATE = '"gate " + " ".join(ports), '
STOP = '"release " + " ".join(ports)]\n        out += ["push_pull "'
SETTLE = '    out += ["settle"] if in_pins else []\n'
OUTS = 'out_pins = {g.at(net, "out").pin: g.safe[net] for net, use, how, _ in g.asks if (use, how) == ("out", "run")}'
DRIVES = 'return use == "out" if how == "run" else what == "drives"'
TWICE = "if key in seen or p.pin in self.boot:"
HIGH = 'g.safe.get(p.net) == "high" and not p.low'
C52201 = 'not any(does(u, g.cpu)[1] for u in p.uses)'
WRONG = [
    ("a pin drives before it has its level", LEVEL, "", MODE, MODE + LEVEL),
    ("AVR: a pin drives before it has its level", LATCH + OUTPUT, OUTPUT + LATCH),
    ("AVR: a pin gets its pull before it stops driving", RELEASE + LATCH, LATCH + RELEASE),
    ("AVR: no pin stops driving", RELEASE, ""),
    ("an output gets its level before the other pins of its net have stopped", GATE + STOP, GATE + 'pairs("level", level)[0] if level else "release " + " ".join(ports), "release " + " ".join(ports)]\n        out += ["push_pull "', LEVEL, ""),
    ("no pin stops driving first", GATE + STOP, '"gate " + " ".join(ports)]\n        out += ["push_pull "'),
    ("RP2040: the pins that may drive are not named", ENABLE, '            out += ["enable none"]\n'),
    ("RP2040: no pin may drive", ENABLE, "", '            pull.update', '            out += ["enable none"]\n            pull.update'),
    ("STM32: an open output is made to push while it still drives", GATE + STOP, GATE + '"push_pull " + " ".join(ports), "release " + " ".join(ports)]\n        out += ["push_pull "'),
    ("STM32: a pin that a loader left open stays so", PUSH, ""),
    ("every output starts low", OUTS, OUTS.replace("g.safe[net] for", '"low" for')),
    ("an output starts at off instead of the safe level", OUTS, OUTS.replace("g.safe[net] for", '("high" if g.at(net, "out").low else "low") for')),
    ("no clock for the ports", GATE, ""),
    ("the clock of the first port only", GATE, GATE.replace("(ports)", "(ports[:1])")),
    ("the clock comes after the levels", GATE, "", LEVEL, LEVEL + '        out += ["gate " + " ".join(ports)]\n'),
    ("no pull", PULL, ""),
    ("a pull that a loader left stays", PULL, PULL.replace("pull)", '{p: x for p, x in pull.items() if x not in ("none", "reset")})')),
    ("an output keeps the pull of its input use", 'mode[p], pull[p] = "output", "none"', 'mode[p], pull[p] = "output", next(q.pull or "none" for q in g.pins if q.pin == p)'),
    ("AVR: the start puts no pull on an input", '"high" if pull[p] == "up" else "low"', '"low"'),
    ("the pins of nets that nobody uses stay as a loader left them", 'mode[p], pull[p] = "reset", "reset"\n', 'mode[p], pull[p] = "reset", "reset"\n        if g.cpu != "avr" and p not in g.boot + g.free and p not in in_pins and p not in out_pins:\n            del mode[p], pull[p]\n            continue\n'),
    ("the pins of nets that nobody uses are treated as free", "        if p in g.free:\n", "        if g.mode in MODES[g.cpu].split() and p not in g.boot and not any(p == q.pin for q in g.pins for a in g.asks if q.net == a[0]) or p in g.free:\n"),
    ("the debug port is treated as free", "        if p in g.free:\n", "        if g.mode and p in g.free + g.boot:\n"),
    ("the pins of timers are outputs from the start", OUTS, OUTS.replace('if (use, how) == ("out", "run")}', 'if (use, how) == ("out", "run")}\n    out_pins.update({g.at(net, use).pin: g.safe[net] for net, use, how, what in g.asks if what == "drives"})')),
    ("free pins are left alone", 'for p in x[1:2])]' if False else "    ports = list(dict.fromkeys(p[1] for p in g.order))\n",
     "    mode, pull = [{p: x for p, x in some.items() if p not in g.free} for some in (mode, pull)]\n    ports = list(dict.fromkeys(p[1] for p in g.order))\n"),
    ("the pin of an arrow is not read", 'for net, use, _, _ in g.asks if use == "in"}', 'for net, use, how, _ in g.asks if (use, how) == ("in", "run")}'),
    ("no time for the pulls", SETTLE, ""),
    ("the time comes before the pulls", SETTLE, "    out.insert(1, \"settle\") if in_pins else None\n"),
    ("only the first eight pins are set up", "    for p in g.order: ", "    for p in g.order[:8]: "),
    ("`set` loads and stores the whole port", 'out += ["store %s', 'out += ["swap %s'),
    ("`set` does not know what on means", '(value == "true") != pin.low', '(value == "true")'),
    ("`pressed` does not know what on means", '(value == "high") != pin.low', '(value == "high")'),
    ("a missing safe level passes", "and net not in g.safe]", "and False]"),
    ("the letters `tim` say which pin drives", DRIVES, 'return use == "out" if how == "run" else use.startswith("tim")'),
    ("only timer 2 needs a safe level", DRIVES, 'return use == "out" if how == "run" else what == "drives" and use.startswith("tim2")'),
    ("ports and buses need a safe level", DRIVES, 'return use == "out" if how == "run" else how == "claim" and what != "reads"'),
    ("one pin can have two owners", "            if pin in taken:", "            if False:"),
    ("two run lines and two claims are the same to it", 'yield net, how == taken[pin][0] == "run"', "yield net, False"),
    ("the net has one owner, not the pin", "            if not pin:\n", "            pin = pin and net\n            if not pin:\n"),
    ("an arrow stands beside every other use of its pin", 'if taken.get(pin, ("run", "in"))[1] != "in":', "if False:", 'elif pin in edge and use != "in":', "elif False:"),
    ("an arrow may come before another use, not behind it", 'elif pin in edge and use != "in":', "elif False:"),
    ("two pins of a net may drive", "if driver.setdefault(net, pin) != pin:", "if False:"),
    ("a port does not count among the pins that drive", ' or what == "port" and does(use, self.cpu)[0]:', ":"),
    ("a port that only reads counts among them", 'what == "port" and does(use, self.cpu)[0]', 'what == "port"'),
    ("an arrow takes the pin away", '                    yield net, False\n                edge.add(pin)\n                continue\n', "                    yield net, False\n"),
    ("a use that the board does not give passes", '("Q07101", lambda g: [net for net, use, _, _ in g.asks if not g.at(net, use)])', '("Q07101", lambda g: [])'),
    ("only the first use counts", 'self.uses = [rest[0]] + [b for a, b in zip(rest, rest[1:]) if a == "or"]', "self.uses = [rest[0]]"),
    ("AVR: a pull to ground", '"avr": "up"}', '"avr": "up down"}'),
    ("AVR: free pins can be analog", '"avr": "pull_up drive_low"}', '"avr": "analog pull_up pull_down drive_low"}'),
    ("a board may say nothing about its free pins", 'if g.free and g.mode is None else []', 'if False else []', "g.free and g.mode not in MODES[g.cpu].split()", 'g.free and (g.mode or "drive_low") not in MODES[g.cpu].split()',
     '[g.mode]', '[g.mode or "drive_low"]'),
    ("a pull on an output passes", C52201, "False"),
    ("a pull is refused when one of the uses drives", C52201, 'any(u == "out" for u in p.uses)'),
    ("a pull is refused at `gpio.out` alone, not at `tx` or `sck`", C52201, 'all(u == "out" or g.cpu == "m4f" and u[:3] in ("adc", "dac") for u in p.uses)'),
    ("a pull is refused at every channel of a timer", "tx|txd|de|sck|mosi|swo|ch[0-9]n|a", "tx|txd|de|sck|mosi|swo|ch[0-9]n?|a|b"),
    ("a pull at the second output of an ATmega timer passes", ' or cpu == "avr" and end == "b"', ""),
    ("a pull on an analog pin of a G474 passes", ' and not (cpu == "m4f" and use[:3] in ("adc", "dac"))', ""),
    ("a pull on an analog pin is refused everywhere", 'not (cpu == "m4f" and use[:3]', 'not (use[:3]'),
    ("one function can stand at two pins", TWICE, "if (key in seen and isinstance(key, tuple)) or p.pin in self.boot:"),
    ("two inputs can stand on one net", TWICE, "if (key in seen and not isinstance(key, tuple)) or p.pin in self.boot:"),
    ("a debug pin can have another use", TWICE, "if key in seen:"),
    ("a high safe level passes without `active_low`", HIGH, "False"),
    ("`active_low` asks for a high safe level", HIGH, 'g.safe.get(p.net, "high" if p.low else "low") != ("high" if p.low else "low")'),
    ("two pins of a net may differ in what on means", "or p.low != next(q for q in g.pins if q.net == p.net and g.switched(q)).low)]", ")]"),
    ("`active_low` is asked of ports and converters too", 'return any(u in ("in", "out") or re.fullmatch(CHANNEL + "|bkin", u.split(".")[1]) for u in p.uses)', "return True"),
    ("the fault line of a timer is no pin that is on or off", 'CHANNEL + "|bkin"', "CHANNEL"),
    ("the channel of a timer is no pin that is on or off", 'CHANNEL + "|bkin"', '"bkin"'),
    ("the fix of a missing safe level always says low", 'return "high" if self.at(net, use).low else "low"', 'return "low"'),
    ("the report leaves out the nets that are on at their safe level", 'self.safe.get(p.net) == "low"', "False"),
    ("the report leaves out an input that its own pull turns on", '(p.pull == "up") != p.low)', "False)"),
    ("the report names every input with a pull", '(p.pull == "up") != p.low)', "True)"),
    ("two arrows can share an edge line", 'list(g.edges()) if g.cpu == "m4f" else []', "[]"),
    ("the edge lines of an RP2040 are shared as well", 'list(g.edges()) if g.cpu == "m4f" else []', 'list(g.edges()) if g.cpu != "avr" else []'),
    ("the last digit names the edge line", "lines.setdefault(pin[2:], pin)", "lines.setdefault(pin[-1:], pin)"),
    ("AVR: every pin has an edge line", 'g.at(net, "in").pin not in EDGES', "False"),
    ("an input can be set", 'for a in g.asks)]),\n]', 'for a in g.asks) and x[0] == "read"]),\n]'),
]


def load(path):
    spec = importlib.util.spec_from_file_location("wrong", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def main():
    source, missed = open(os.path.join(HERE, "pins.py")).read(), 0
    vectors = load(os.path.join(HERE, "pins.py")).read(os.path.join(HERE, "pins.txt"))
    for k, (name, *change) in enumerate(WRONG):
        text = source
        for old, new in zip(change[::2], change[1::2]):
            assert text.count(old) == 1, (name, text.count(old), old)
            text = text.replace(old, new)
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "wrong.py")
            open(path, "w").write(text)
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "pins_attack.py"), str(100 + k), sys.argv[1], path], capture_output=True, text=True)
            m = load(path)
        found = re.search(r"with harm (\d+).*wrong verdicts (\d+), on and off turned round (\d+)", got.stdout, re.S)
        n = [int(x) for x in found.groups()] if found else [0, 0, 0]
        by = 0
        for lines, want in vectors:
            try:
                by += m.steps(lines) != want
            except Exception:
                by += 1
        ok = (sum(n) > 0 or found is None) and by >= 5
        missed += not ok
        says = "harm %5d, wrong verdict %4d, turned round %4d" % tuple(n) if found else "stumbles: " + got.stderr.strip().splitlines()[-1][:60]
        print("%-66s %s; %3d vectors%s" % (name, says, by, "" if ok else "   MISSED"), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
