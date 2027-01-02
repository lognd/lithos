#!/usr/bin/env python3
"""Reference for page 8 of quartzite 1.0: what the start does with the pins of a processor, what `set` and `pressed` do, and what is refused.
Python 3, standard library only.

usage: python3 -I pins.py <file>             prints every program of the file with its steps
       python3 -I pins.py --check <file>     compares every program with the steps that stand behind it (`= ..`)

A program is a list of lines; a blank line ends it, `#` starts a comment. First the board:
  cpu m4f | m0 | avr                STM32G474, RP2040, ATmega328P. The second letter of a pin of the first and the last one is its port
  net <net> safe=low | safe=high    `safe(off: ..)` behind the braces of a net, or the level that the board check derives
  pin <pin> on <net> <use> [or <use>] [up | down] [active_low]
                                    a pin in a net; a use is in, out or a function such as tim2.ch1, usart2.tx, adc1.in5; up, down: its pull
  free <pin>                        a pin in no net
  unused <mode>                     the line `unused u2: <mode>;`: analog, pull_up, pull_down or drive_low
  boot <pin> ..                     the pins that the line `boot` names: those of the debug port, the reset pin of an ATmega
Then the program:
  run <net> in | out                a run line or an arrow gives the net to a parameter of the type `Input` or `Output`
  arrow <net>                       an edge of the net starts something: board.btn.falling -> ..; it takes the use `in` and shares it with a run line
  claim <net> <function> drives | reads | port
                                    a claim of a block: a timer that drives the pin, a timer that reads it, a port, a bus or a converter
  set <net> true | false            led.set(..)
  read <net> low | high             btn.pressed(), while this level is on the pin
What is wrong is said alone, `refused <code> <pin, net or board>`; the first line of `REASONS` that finds something counts, and in it the first of the text.
Behind Q07103 stands the off level, for its fix. Else the result begins with what the report says of the board:
  on <net> ..                       these nets are on at their safe level, or an input is on by its own pull while nobody touches it
Then each line of the result is one store for every port, of its whole register, but for `level` and `store`, which touch the named pins alone:
  gate <port> ..                    m4f, m0: the clock of these ports, and a read back
  release <port> ..                 no pin of these ports drives any more: m4f the modes of a reset, m0 no output enabled, avr no output
  push_pull <port> ..               m4f: a pin that drives does so both ways
  level <pin>=<level> ..            m4f, m0: into the latch
  enable <pin> .. | none            m0: these pins may drive, and no other
  mode <pin>=<mode> ..              m4f, m0: output, input, analog, or reset: as behind a reset
  pull <pin>=<pull> ..              m4f, m0: up, down, none, or reset; on an m0 `off` is no pull and no input stage, in one store
  latch <pin>=<level> ..            avr: the level of an output, the pull of an input: high is on
  output <pin> .. | none            avr: these pins drive, and no other
  settle                            the time that the part file gives for a pull to move a pin
  store <pin>=<level>               `set`: one store that names this pin alone
  true | false                      `pressed`
"""
import re
import sys

MODES = {"m4f": "analog pull_up pull_down drive_low", "m0": "analog pull_up pull_down drive_low", "avr": "pull_up drive_low"}
PULLS = {"m4f": "up down", "m0": "up down", "avr": "up"}                 # on an AVR the latch of a pin that is read is its pull
EDGES = ("pd2", "pd3")                                                   # avr: the pins that have an edge line of their own


def read(path):
    """The programs of a file: (their lines, the lines of their result)."""
    out, cur = [], ([], [])
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            cur[line.startswith("= ")].append(line[2:] if line.startswith("= ") else line)
        elif cur[0]:
            out.append(cur)
            cur = ([], [])
    return out


class Pin:
    def __init__(self, words):
        self.pin, self.net, rest = words[1], words[3], words[4:]
        self.uses = [rest[0]] + [b for a, b in zip(rest, rest[1:]) if a == "or"]
        self.pull = next((x for x in rest if x in ("up", "down")), None)
        self.low = "active_low" in rest


class Program:
    def __init__(self, lines):
        w = [x.split() for x in lines]
        self.cpu = next(x[1] for x in w if x[0] == "cpu")
        self.safe = {x[1]: x[2][5:] for x in w if x[0] == "net"}
        self.pins = [Pin(x) for x in w if x[0] == "pin"]
        self.free = [x[1] for x in w if x[0] == "free"]
        self.mode = next((x[1] for x in w if x[0] == "unused"), None)
        self.boot = [p for x in w if x[0] == "boot" for p in x[1:]]
        self.order = [p for x in w if x[0] in ("pin", "free", "boot") for p in (x[1:] if x[0] == "boot" else x[1:2])]
        self.asks = [(x[1], "in" if x[0] == "arrow" else x[2], x[0], x[-1]) for x in w if x[0] in ("run", "arrow", "claim")]
        self.calls = [x for x in w if x[0] in ("set", "read")]

    def at(self, net, use):
        """The pin of the net that has this use."""
        return next((p for p in self.pins if p.net == net and use in p.uses), None)

    def twice(self):
        """A function stands at one pin of the board, `in` and `out` once on a net, and a pin of the line `boot` has no other use."""
        seen = set()
        for p in self.pins:
            for use in p.uses:
                key = (p.net, use) if use in ("in", "out") else use
                if key in seen or p.pin in self.boot:
                    yield p.pin
                seen.add(key)

    def owners(self):
        """The nets that are asked for once too often: (net, whether two run lines have the pin). An arrow and a run line may both read a pin; and only one
        pin of a net may drive."""
        taken, edge, driver = {}, set(), {}
        for net, use, how, what in self.asks:
            pin = self.at(net, use)
            if not pin:
                continue
            if how == "arrow":
                if taken.get(pin, ("run", "in"))[1] != "in":
                    yield net, False
                edge.add(pin)
                continue
            if pin in taken:
                yield net, how == taken[pin][0] == "run"
            elif pin in edge and use != "in":
                yield net, False
            taken.setdefault(pin, (how, use))
            if use == "out" or what == "drives" or what == "port" and does(use, self.cpu)[0]:
                if driver.setdefault(net, pin) != pin:
                    yield net, False

    def drives(self, use, how, what):
        return use == "out" if how == "run" else what == "drives"

    def off(self, net, use):
        return "high" if self.at(net, use).low else "low"

    def switched(self, p):
        """Whether *on* means something at this pin: the program switches or reads it, a timer drives it, or it is the fault line of a timer."""
        return any(u in ("in", "out") or re.fullmatch(CHANNEL + "|bkin", u.split(".")[1]) for u in p.uses)

    def on(self):
        """The nets that are on where they are safe, or by the pull of their own input."""
        return list(dict.fromkeys(p.net for p in self.pins if p.low and self.switched(p) and self.safe.get(p.net) == "low"
                                  or "in" in p.uses and p.pull and (p.pull == "up") != p.low))

    def edges(self):
        """The arrows whose pin shares its edge line with an earlier one: on a G474 the pins with one number."""
        lines = {}
        for net, _, how, _ in self.asks:
            pin = self.at(net, "in").pin if how == "arrow" else None
            if pin and lines.setdefault(pin[2:], pin) != pin:
                yield net


CHANNEL = "ch[0-9]n?|[ab]"                           # the outputs of timers: tim1.ch1n, timer0.a, pwm4.b
ONLY_DRIVE = "tx|txd|de|sck|mosi|swo|ch[0-9]n|a"     # the end of the name says what a function does (cuprite 2.8)
ONLY_READ = "rx|rxd|miso|bkin|etr|icp|in[0-9]+"


def does(use, cpu):
    """(the function can drive, it can read) as a digital pin. A channel of a timer can do both, on an ATmega it only drives."""
    end = "x" if use in ("in", "out") else use.split(".")[1]
    only = use == "out" or re.fullmatch(ONLY_DRIVE, end) or cpu == "avr" and end == "b"
    return use != "in" and not re.fullmatch(ONLY_READ, end), not only and not (cpu == "m4f" and use[:3] in ("adc", "dac"))


REASONS = [                                          # (code, what it finds in a program)
    ("Q03501", lambda g: [p.pin for p in g.pins if p.pull and p.pull not in PULLS[g.cpu].split()]),
    ("C52201", lambda g: [p.pin for p in g.pins if p.pull and not any(does(u, g.cpu)[1] for u in p.uses)]),
    ("C52202", lambda g: list(g.twice())),
    ("Q07126", lambda g: [p.pin for p in g.pins if g.switched(p) and (g.safe.get(p.net) == "high" and not p.low
                                   or p.low != next(q for q in g.pins if q.net == p.net and g.switched(q)).low)]),
    ("Q07104", lambda g: ["board"] if g.free and g.mode is None else []),
    ("Q03501", lambda g: ["board"] if g.free and g.mode not in MODES[g.cpu].split() else []),
    ("Q07101", lambda g: [net for net, use, _, _ in g.asks if not g.at(net, use)]),
    ("Q43005", lambda g: [net for net, both in g.owners() if both]),
    ("Q43001", lambda g: [net for net, both in g.owners() if not both]),
    ("Q07103", lambda g: [net + " " + g.off(net, use) for net, use, how, what in g.asks if g.drives(use, how, what) and net not in g.safe]),
    ("Q03501", lambda g: [net for net, _, how, _ in g.asks if how == "arrow" and g.cpu == "avr" and g.at(net, "in").pin not in EDGES]),
    ("Q03302", lambda g: list(g.edges()) if g.cpu == "m4f" else []),
    ("R20204", lambda g: [x[1] for x in g.calls if not any(a[:3] == (x[1], {"set": "out", "read": "in"}[x[0]], "run") for a in g.asks)]),
]


def steps(lines):
    """The steps of one program."""
    g = Program(lines)
    for code, finds in REASONS:
        found = finds(g)
        if found:
            return ["refused %s %s" % (code, found[0])]
    out_pins = {g.at(net, "out").pin: g.safe[net] for net, use, how, _ in g.asks if (use, how) == ("out", "run")}
    in_pins = {g.at(net, "in").pin: g.at(net, "in").pull or "none" for net, use, _, _ in g.asks if use == "in"}
    level, mode, pull = {}, {}, {}
    for p in g.order:                                # the pins of blocks, of nets that nobody uses and of the line `boot` are as behind a reset
        mode[p], pull[p] = "reset", "reset"
        if p in g.free:
            mode[p], pull[p] = {"analog": ("analog", "none"), "pull_up": ("input", "up"), "pull_down": ("input", "down"), "drive_low": ("output", "none")}[g.mode]
        if p in in_pins:
            mode[p], pull[p] = "input", in_pins[p]
        if p in out_pins:
            mode[p], pull[p] = "output", "none"
        if mode[p] == "output":
            level[p] = out_pins.get(p, "low")
    ports = list(dict.fromkeys(p[1] for p in g.order))
    pairs = lambda head, some: ["%s %s" % (head, " ".join("%s=%s" % x for x in some.items()))] if some else []
    out = ["on " + " ".join(g.on())] if g.on() else []
    if g.cpu == "avr":
        out += ["release " + " ".join(ports)]
        out += pairs("latch", {p: level.get(p) or ("high" if pull[p] == "up" else "low") for p in g.order})
        out += ["output " + (" ".join(level) or "none")]
    else:
        ports = ports if g.cpu == "m4f" else ["bank"]
        out += ["gate " + " ".join(ports), "release " + " ".join(ports)]
        out += ["push_pull " + " ".join(ports)] if g.cpu == "m4f" else []
        out += pairs("level", level)
        if g.cpu == "m0":
            out += ["enable " + (" ".join(level) or "none")]
            pull.update({p: "off" for p in g.order if mode[p] == "analog"})
        out += pairs("mode", mode)
        out += pairs("pull", pull)
    out += ["settle"] if in_pins else []
    for verb, net, value in g.calls:
        pin = g.at(net, "out" if verb == "set" else "in")
        if verb == "set":
            out += ["store %s=%s" % (pin.pin, "high" if (value == "true") != pin.low else "low")]
        else:
            out += ["true" if (value == "high") != pin.low else "false"]
    return out


def main():
    bad = n = 0
    for lines, want in read(sys.argv[-1]):
        out = steps(lines)
        n += 1
        if "--check" not in sys.argv:
            print("\n".join(lines + ["= " + x for x in out]) + "\n")
        elif want != out:
            bad += 1
            print("program %d differs: %s" % (n, out))
    if "--check" in sys.argv:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
