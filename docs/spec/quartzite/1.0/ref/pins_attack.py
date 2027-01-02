#!/usr/bin/env python3
"""Makes random boards and programs and lets pins_attack.c, a machine of pins and nets, carry out the steps of pins.py.
What is refused is compared with a second reading of the rules, which puts all reasons into their order and takes the first.
usage: gcc -O2 -o pins_attack pins_attack.c
       python3 -I pins_attack.py <seed> <programs> [a wrong version of pins.py]"""
import importlib.util
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OPS = "gate level enable mode push_pull pull release latch output settle store swap".split()
CPUS, MODES = ["m4f", "m0", "avr"], ["analog", "pull_up", "pull_down", "drive_low"]
WORDS = {"output": 1, "input": 2, "analog": 3, "reset": 4, "up": 1, "down": 2, "none": 3, "off": 5, "low": 1, "high": 2}
TIMERS = {"m4f": ["tim1.ch1", "tim2.ch1", "tim3.ch2", "tim8.ch4", "tim17.ch1", "tim1.ch1n", "tim1.bkin", "lptim1.in1"], "m0": ["pwm4.b", "pwm0.a", "pwm7.a", "pwm2.b"], "avr": ["timer0.a", "timer1.b", "timer1.icp"]}
ENDS = {"out": "tx txd de sck mosi swo a ch1n ch2n ch3n".split(), "in": "rx rxd miso bkin etr icp in1 in2".split(), "both": "sda scl b ch1 ch2 ch3 ch4".split()}
PORTS = {"m4f": ["usart2.tx", "usart1.rx", "spi1.sck", "spi1.miso", "adc1.in5", "adc2.in17", "dac1.out1", "fdcan1.tx", "i2c1.sda"], "m0": ["uart0.tx", "spi0.rx", "adc.in2", "i2c1.sda"],
         "avr": ["usart0.txd", "adc.in3", "spi.sck", "twi.sda"]}


def way(use, cpu):
    """What a use can do at its pin: `out`, `in`, `both` or `analog`."""
    if use in ("in", "out"):
        return use
    if use[:3] in ("adc", "dac"):
        return "analog"
    end = use.split(".")[1]
    return "out" if cpu == "avr" and end == "b" else next(k for k, v in ENDS.items() if end in v)


def switches(use):
    """`on` means something at this pin: it is an input or an output, a channel of a timer, or its fault line."""
    return use in ("in", "out") or use.split(".")[1] in ("a", "b", "bkin", "ch1", "ch2", "ch3", "ch4", "ch1n", "ch2n", "ch3n")


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def spoil(r, lines):
    """One thing is changed in a program that is right."""
    def some(*starts):
        found = [k for k, x in enumerate(lines) if x.startswith(starts)]
        return r.choice(found) if found else None
    way, lines = r.randrange(12), lines[:]
    k = some(*[("net",), ("pin",), ("run", "claim"), ("run", "claim"), ("pin",), ("pin",), ("unused",), ("claim",), ("set", "read"), ("arrow",), ("run",), ("run",)][way])
    if k is None:
        return lines
    x = lines[k]
    if way == 0 or way == 6 and r.random() < .5:                           # no safe level, no line for the free pins
        del lines[k]
    elif way == 6:
        lines[k] = "unused " + r.choice(MODES)
    if way == 9 and lines[0] == "cpu m4f":                                 # a second arrow, at a pin with the same number
        pin = next(y.split()[1] for y in lines if y.startswith("pin") and " on %s " % x.split()[1] in y and " in" in y)
        lines.insert(some("pin") + 1, "pin pd%s on z in" % pin[2:])
        lines.insert(some("arrow"), "arrow z")
    if way == 10 and x.endswith(" out"):                                   # a second pin of the net drives as well
        first = next(y for y in lines if y.startswith("pin") and " on %s " % x.split()[1] in y and " out" in y)
        name = r.choice([{"cpu m4f": "tim20.ch3", "cpu m0": "pwm6.a", "cpu avr": "timer2.b"}[lines[0]], "uart5.tx", "uart5.rx"])     # or a port, that listens or sends
        lines.insert(lines.index(first) + 1, "pin %s on %s %s" % ({"cpu m4f": "pd9", "cpu m0": "p31", "cpu avr": "pe1"}[lines[0]], x.split()[1], name) + " active_low" * first.endswith("active_low"))
        lines.insert(some("run", "claim"), "claim %s %s %s" % (x.split()[1], name, "port" if "uart" in name else "drives"))
    if way == 11:                                                          # an edge of a pin that has two uses
        at = next(n for n, y in enumerate(lines) if y.startswith("pin") and " on %s " % x.split()[1] in y and " " + x.split()[2] in y)
        if " in" not in lines[at]:
            lines[at] = lines[at].replace(" out", " out or in", 1)
        lines.insert(some("run", "claim"), "arrow " + x.split()[1])
    if way == 1:
        lines[k] = x[:-11] if x.endswith(" active_low") else x + " active_low"
    if way == 2:
        lines[k] = re.sub(r" (in|out)$", lambda m: " out" if m.group(1) == "in" else " in", x)
    if way == 3:
        lines.insert(k, x)
    if way == 4 and not re.search(" (up|down)", x):
        lines[k] = x.replace(" active_low", "") + r.choice([" up", " down"]) + " active_low" * x.endswith("active_low")
    if way == 5:                                                           # the function of another pin
        other = lines[some("pin")].split()[4]
        lines[k] = " ".join(x.split()[:4] + [other] + x.split()[5:])
    if way == 7 and x.endswith(("drives", "reads")):                       # a timer that drives, and no safe level
        lines[k] = x.replace("reads", "drives")
        lines = [y for y in lines if not y.startswith("net %s " % x.split()[1])]
    if way == 8:
        lines[k] = x.replace("set ", "read ").replace("true", "high").replace("false", "low") if x.startswith("set") else x.replace("read ", "set ").replace("high", "true").replace("low", "false")
    return lines


def make(r, clean=0.85, most=9):
    """A board with a program; most of them are right by design."""
    cpu, good = r.choice(CPUS), r.random() < clean
    wild = lambda share=.3: not good and r.random() < share
    names = {"m4f": ["p%s%d" % (p, n) for p in "abcf" for n in range(16)], "m0": ["p%d" % n for n in range(30)], "avr": ["p%s%d" % (p, n) for p in "bcd" for n in range(8)]}[cpu]
    names = [p for p in names if p not in ("pa13", "pa14")]
    r.shuffle(names)
    functions = [(f, {"in": "reads", "out": "drives"}.get(way(f, cpu)) or r.choice(["drives", "drives", "reads"])) for f in TIMERS[cpu]] + [(f, "port") for f in PORTS[cpu]]
    r.shuffle(functions)
    lines, board, asks, later = ["cpu " + cpu], [], [], []
    for k in range(r.randint(1, most)):
        net, kind = "n%d" % k, r.choice(["out", "out", "in", "in", "block", "idle", "free", "two", "ring"])
        if kind == "free":
            board.append("free " + names.pop())
            continue
        function, how = functions.pop() if functions else ("tim9.ch1", "drives")
        if wild(.15) and asks:
            function = next((x.split()[2] for x in asks if x.startswith("claim")), function)
        uses = {"out": ["out"], "in": ["in"], "block": [function], "idle": [r.choice(["in", "out", function])], "two": ["in"], "ring": ["out"]}[kind]
        if r.random() < .3:
            uses.append(r.choice([u for u in ("in", "out") if u not in uses]))
        low = r.random() < .5
        safe = None if wild() or kind == "in" and r.random() < .8 else "high" if low and r.random() < .6 or wild(.2) else "low"
        words = uses[:]
        r.shuffle(words)
        can = any(way(u, cpu) in ("in", "both") or way(u, cpu) == "analog" and cpu != "m4f" for u in uses)
        pull = r.choice(["up", "down"]) if r.random() < .5 and (can or wild(.4)) else None
        pull = "up" if pull and cpu == "avr" and not wild(.4) else pull
        text = " on %s %s" + "".join([" " + pull if pull else "", " active_low" if low else ""])
        edge = [p for p in names if p in ("pd2", "pd3") and kind == "in" and cpu == "avr" and r.random() < .6]
        board.append("pin " + (edge or names[-1:])[0] + text % (net, " or ".join(words)))
        names.remove((edge or names[-1:])[0])
        if kind == "two" or wild(.1):                                      # a second pin on the net, with another use
            text = " on %s %s" + (" active_low" if low != wild(.2) else "")
            other = "in" if wild(.2) else function
            board.append("pin " + names.pop() + text % (net, other))
            asks.append("claim %s %s %s" % (net, function, how) if other == function else "arrow " + net)
            kind = "in"
            safe = safe or ("high" if low and r.random() < .5 else "low")
        if kind == "ring":                                                 # a second pin reads what this one drives
            board.append("pin %s on %s in" % (names.pop(), net) + " active_low" * low)
            if "in" in words:
                board[-2] = board[-2].replace(" or in", "").replace("in or ", "").replace(" up", "").replace(" down", "")
            if r.random() < .7:
                asks.append("run %s in" % net)
            kind, safe = "out", safe or "low"
        if safe:
            lines.append("net %s safe=%s" % (net, safe))
        if kind == "idle":
            continue
        use = uses[0] if not wild(.1) else r.choice(["in", "out"])
        alone = kind == "in" and (cpu == "m0" or board[-1].split()[1] in ("pd2", "pd3")) and r.random() < .2           # an edge, and nobody reads the pin
        asks.append("claim %s %s %s" % (net, function, how) if kind == "block" else "arrow " + net if alone else "run %s %s" % (net, use))
        if kind == "in" and cpu != "avr" and r.random() < .3 or kind == "in" and board[-1].split()[1] in ("pd2", "pd3") or wild(.1):
            number = lambda x: re.sub(r"\D", "", x)
            pins = {x.split()[3]: x.split()[1] for x in board if x.startswith("pin") and " in" in x}
            if not good or cpu != "m4f" or number(pins.get(net, "")) not in [number(pins.get(x.split()[1], "")) for x in asks if x.startswith("arrow")]:
                asks.append("arrow " + net)
        if wild(.12):
            asks.append(r.choice(["run %s %s" % (net, use), "claim %s %s drives" % (net, function)]))
        if kind in ("in", "out") and not alone:
            later += [("set %s " if (kind == "out") != wild(.1) else "read %s ") % net for _ in range(r.randint(0, 3))]
    if good or r.random() < .8:
        board.insert(r.randint(0, len(board)), "unused " + r.choice(MODES if cpu != "avr" or not good else ["pull_up", "drive_low"]))
    if cpu == "m4f" and r.random() < .5:
        board.append("boot pa13 pa14")
        if wild(.2):
            board.append("pin pa13 on x out")
    if cpu == "avr" and r.random() < .5 and not any(x.split()[1] == "pc6" for x in board):
        board.append("boot pc6")
    r.shuffle(asks)
    r.shuffle(later)
    lines += board + asks + [x + r.choice(["true", "false"] if x.startswith("set") else ["low", "high"]) for x in later]
    return spoil(r, lines) if good and r.random() < .25 else lines


def first_reason(lines):
    """Every reason to refuse this program, each with its place in the order; the first one."""
    out, w = [], [x.split() for x in lines]
    cpu, mode = w[0][1], [x[1] for x in w if x[0] == "unused"]
    say = lambda rank, place, code, what: out.append((rank, place, "%s %s" % (code, what)))
    safe = {x[1]: x[2] for x in w if x[0] == "net"}
    boot = [p for x in w if x[0] == "boot" for p in x[1:]]
    pins = []
    for k, x in enumerate(w):
        if x[0] != "pin":
            continue
        rest = " ".join(x[4:])
        low, pull = "active_low" in rest, re.search(r" (up|down)( |$)", rest)
        uses = re.sub(r" (up|down|active_low)\b", "", rest).split(" or ")
        if pull and cpu == "avr" and pull.group(1) == "down":
            say(1, k, "Q03501", x[1])
        if pull and {way(u, cpu) for u in uses} <= {"out"} | ({"analog"} if cpu == "m4f" else set()):
            say(2, k, "C52201", x[1])
        if x[1] in boot or len(set(uses)) < len(uses) or any(u in q[2] and (u not in ("in", "out") or q[0] == x[3]) for q in pins for u in uses):
            say(3, k, "C52202", x[1])
        if any(map(switches, uses)) and (safe.get(x[3]) == "safe=high" and not low or any(q[0] == x[3] and q[3] != low and any(map(switches, q[2])) for q in pins)):
            say(4, k, "Q07126", x[1])
        pins.append((x[3], x[1], uses, low))
    free = any(x[0] == "free" for x in w)
    if free and not mode:
        say(5, 0, "Q07104", "board")
    if free and cpu == "avr" and mode and mode[0] in ("analog", "pull_down"):
        say(6, 0, "Q03501", "board")
    had, lines_taken, given, before = {}, {}, set(), []
    for k, x in enumerate(w):
        if x[0] not in ("run", "claim", "arrow"):
            continue
        use = "in" if x[0] == "arrow" else x[2]
        mine = [q[1] for q in pins if q[0] == x[1] and use in q[2]][:1]
        if not mine:
            say(7, k, "Q07101", x[1])
        elif x[0] != "arrow":
            if mine[0] in had:
                say(8 if x[0] == had[mine[0]] == "run" else 9, k, "Q43005" if x[0] == had[mine[0]] == "run" else "Q43001", x[1])
            had.setdefault(mine[0], x[0])
        if mine:
            arrow = x[0] == "arrow"
            drives = use == "out" or x[-1] == "drives" or x[-1] == "port" and (way(use, cpu) in ("out", "both") or use[:3] == "dac")
            if any(p == mine[0] and arrow != a and {u, use} != {"in"} or n == x[1] and p != mine[0] and drives and d for p, n, u, a, d in before):
                say(9, k, "Q43001", x[1])
            before.append((mine[0], x[1], use, arrow, drives))
        if x[1] not in safe and (x[0] == "run" and use == "out" or x[-1] == "drives"):
            say(10, k, "Q07103", x[1] + " " + ("high" if any(q[1] in mine and q[3] for q in pins) else "low"))
        if x[0] == "arrow" and mine and cpu == "avr" and mine[0] not in ("pd2", "pd3"):
            say(11, k, "Q03501", x[1])
        if x[0] == "arrow" and mine and cpu == "m4f":
            if lines_taken.setdefault(int(mine[0][2:]), mine[0]) != mine[0]:
                say(12, k, "Q03302", x[1])
        if x[0] == "run":
            given.add((x[1], use))
    for k, x in enumerate(w):
        if x[0] in ("set", "read") and (x[1], "out" if x[0] == "set" else "in") not in given:
            say(13, k, "R20204", x[1])
    return min(out)[2] if out else None


def shown(lines):
    """The nets that the report names: `active_low` and safe at low, or an input whose own pull turns it on."""
    out, w = [], [x.split() for x in lines]
    for x in (x for x in w if x[0] == "pin"):
        rest, low = x[4:], x[-1] == "active_low"
        uses = [u for u in rest if u not in ("or", "up", "down", "active_low")]
        resting = {"up": not low, "down": low}
        if low and ["net", x[3], "safe=low"] in w and any(map(switches, uses)) or "in" in uses and any(resting[p] for p in rest if p in resting):
            out += [x[3]] * (x[3] not in out)
    return ["on " + " ".join(out)] if out else []


def meant(lines):
    """What the `set` and `pressed` of the program mean on the pins, in their order."""
    out, w = [], [x.split() for x in lines]
    for verb, net, v in (x for x in w if x[0] in ("set", "read")):
        x = next(x for x in w if x[0] == "pin" and x[3] == net and {"set": "out", "read": "in"}[verb] in x[4:])
        on = "low" if x[-1] == "active_low" else "high"
        off = {"low": "high", "high": "low"}[on]
        out.append("store %s=%s" % (x[1], on if v == "true" else off) if verb == "set" else "true" if v == on else "false")
    return out


def numeric(ident, lines, steps, r):
    w = [x.split() for x in lines]
    cpu = w[0][1]
    mode = next((x[1] for x in w if x[0] == "unused"), "analog")
    safe = {x[1]: x[2] == "safe=high" for x in w if x[0] == "net"}
    runs = {(x[1], x[2] if x[0] == "run" else "in"): 1 for x in w if x[0] in ("run", "arrow")}
    claims = {(x[1], x[2]) for x in w if x[0] == "claim"}
    pins = [(p, x) for x in w if x[0] in ("pin", "free", "boot") for p in (x[1:] if x[0] == "boot" else x[1:2])]
    at, letters, rows = {p: k for k, (p, _) in enumerate(pins)}, sorted({p[1] for p, _ in pins}), []
    nets, held = {}, {}
    for p, x in pins:
        uses = x[4:] if x[0] == "pin" else []
        role = {"free": 4, "boot": 5}.get(x[0], 3)
        role = 2 if any((x[3], u) in claims for u in uses) else role
        role = 0 if x[0] == "pin" and "out" in uses and (x[3], "out") in runs else 1 if x[0] == "pin" and "in" in uses and (x[3], "in") in runs else role
        level = safe.get(x[3]) if x[0] == "pin" else None
        name = x[3] if x[0] == "pin" else p
        if name not in held:                                               # a resistor holds the net of an output at its safe level, anything another one
            driven = any(x[0] in ("run", "claim") and x[1] == name and x[-1] in ("out", "drives") for x in w)
            held[name] = 0 if role > 3 else (2 if level else 1) if driven else r.choice([0, 1, 2, 3, 4])
        hold = held[name]
        rows.append("%d %d %d %d %d %d" % (role, nets.setdefault(name, len(nets)), hold, bool(level), 2 if "up" in uses else 1 if "down" in uses else 0, letters.index(p[1]) if cpu != "m0" else 0))
    ops = []
    for s in steps:
        k = s.split()
        if k[0] in ("true", "false", "on"):
            continue
        row = [0] * len(pins)
        for q in k[1:]:
            name, _, v = q.partition("=")
            if k[0] in ("gate", "push_pull", "release"):
                row = [x or int(name == "bank" or name == p[1]) for x, (p, _) in zip(row, pins)]
            elif name != "none":
                row[at[name]] = WORDS[v] if v else 1
        ops.append("%d %s" % (OPS.index(k[0]), " ".join(map(str, row))))
    return "\n".join(["%d %d %d %d %d" % (ident, CPUS.index(cpu), len(pins), len(ops), MODES.index(mode))] + rows + ops) + "\n"


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m = load(os.path.join(HERE, sys.argv[3] if len(sys.argv) > 3 else "pins.py"))
    r = random.Random(seed)
    p = subprocess.Popen([os.path.join(HERE, "pins_attack")], stdin=subprocess.PIPE, text=True)
    refused = bad = other = 0
    for k in range(count):
        lines = make(r)
        steps, reason = m.steps(lines), first_reason(lines)
        said = steps[0][8:] if steps and steps[0].startswith("refused") else None
        refused += said is not None
        if said != reason:
            bad += 1
            if bad == 1:
                print("refused %s, wrong is %s, in:\n  %s" % (said, reason, "\n  ".join(lines)), flush=True)
        elif said is None:
            p.stdin.write(numeric(k, lines, steps, r))
            means, told = shown(lines) + meant(lines), [s.replace("swap", "store") for s in steps if s.split()[0] in ("on", "store", "swap", "true", "false")]
            other += means != told
    p.stdin.close()
    p.wait()
    print("refused %d, wrong verdicts %d, on and off turned round %d" % (refused, bad, other))


if __name__ == "__main__":
    main()
