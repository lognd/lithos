#!/usr/bin/env python3
"""Random histories and random lists of blocks: start.py and the second program, start_attack.c, have to give the same results, and a machine carries out
each list of actions and looks whether it comes to harm.
usage: gcc -O2 -o start_attack start_attack.c
       python3 -I start_attack.py <seed> <programs> [a wrong version of start.py]"""
import importlib.util
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
KINDS = ["late", "index", "not_alive", "processor_fault", "stack_full"]


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def history(r, chip):
    ends = ["dip", "pin", "probe", "watchdog", "watchdog"] + ["other"] * (chip in ("g474", "uno"))
    lines, running = ["run power"], False
    for _ in range(r.randint(1, 11)):
        if running:
            lines.append("run " + ("panic %s %d" % (r.choice(KINDS), r.randint(0, 65535)) if r.random() < .4 else r.choice(ends + ["power"])))
            if "panic" in lines[-1] and r.random() < .2:
                lines[-1] += " behind %s %s" % (r.choice(["words", "mark"]), r.choice(ends))
        elif r.random() < .5:
            lines.append("start")
        else:
            line = "start %d %s" % (r.randint(1, 9), r.choice(ends + ["fails", "fails", "power"]))
            if line.startswith("start 1"):                                   # step 1 waits for nothing
                line = "start 1 %s%s" % (r.choice(["", "behind nothing ", "behind record ", "behind note ", "behind count ", "behind flags "]), r.choice([e for e in ends if e != "watchdog"]))
            lines.append(("repeat %d " % r.choice([2, 3, 253, 254, 255, 256, 257, 600]) if r.random() < .1 else "") + line)
        running = not running if running or lines[-1] == "start" else False
    if not running:
        lines.append("start")
    return ["no record"] * (r.random() < .15) + lines


def blocks(r, chip):
    pins = {"g474": ["p%s%d" % (p, n) for p in "abcdf" for n in range(16)], "rp2040": ["gp%d" % n for n in range(30)]}
    pins = pins.get(chip) or ["p%s%d" % (p, n) for p in "bcd" for n in range(8)]
    names = {"g474": ["tim1", "tim3", "usart2", "adc1", "spi1", "i2c1", "dma1"], "rp2040": ["pwm", "uart0", "adc", "spi0", "i2c1", "dma"]}
    names = names.get(chip) or ["timer1", "usart0", "adc", "spi", "twi"]
    r.shuffle(pins)
    lines = ["watchdog"] * (r.random() < .6)
    if r.random() < .4:
        lines.append("identity " + " ".join(pins.pop() for _ in range(r.randint(1, 3))))
    lines += ["%s %s" % (r.choice(["input", "output"]), pins.pop()) for _ in range(r.choice([0, 1, 2, 4]))]
    some = r.sample(names, r.randint(0, 4))
    for name in some:
        lines += ["pin %s %s" % (pins.pop(), name) for _ in range(r.randint(1, 3))] if r.random() < .7 else ["block " + name]
    lines += ["store"] * (r.random() < .4 and chip != "rp2040") + ["parts"] * (r.random() < .3)
    if r.random() < .5:
        r.shuffle(lines)
    return lines


def make(r):
    chip = r.choice(["g474", "g474", "rp2040", "atmega", "uno"])
    return ["chip " + chip] + (history if r.random() < .6 else blocks)(r, chip)


def harm(lines, actions):
    """A chip on which a block without its clock does not answer, a pin follows its block, and the watchdog counts from the moment at which it is on."""
    words = [x.split() for x in lines]
    chip, gated = words[0][1], words[0][1] in ("g474", "rp2040")
    has = lambda name: any(w[0] == name for w in words[1:])
    port = lambda pin: "io" if chip == "rp2040" else "gpio" + pin[1]
    on, done, last, dog, kicked, open_pins = set(), [], 0, None, None, {p for w in words[1:] if w[0] in ("input", "output", "pin") for p in w[1:2]}
    for a in actions:
        w = a.split()
        step, what = int(w[0]), " ".join(w[1:])
        if step < last:
            return "step %d comes behind step %d" % (step, last)
        last = step
        touched = []
        if w[1] == "clock":
            if w[2] in on:
                return "a second clock for " + w[2]
            on.add(w[2])
            continue
        if w[1] in ("compare", "speed", "set", "eeprom", "store", "parts") and has("watchdog") and dog is None:
            return "a wait without the watchdog"
        if w[1] == "compare":
            touched = [port(p) for p in w[3:]] + ["sysinfo"] * (chip == "rp2040")
            if chip in ("atmega", "uno") and "eeprom" not in done:
                return "the fuses are read while a byte is being written"
        if w[1] == "speed":
            touched = [{"g474": "pwr", "rp2040": "pll_sys"}.get(chip)]
        if w[1] == "set":
            touched = [w[2]]
        if w[1] == "pins":
            mine = w[2:-2] if "of" in w else w[2:]
            touched = [port(p) for p in mine]
            if "of" in w and "set " + w[-1] not in done:
                return "the pins of %s come before it is set" % w[-1]
            if step < 6 or "speed" not in done:
                return "a pin moves too early"
            open_pins -= set(mine)
        if w[1] == "tick":
            touched = ["tim6"] * (chip == "g474")
        if w[1] == "watchdog" and w[2] == "run" and "kick" not in done:
            return "the old count ends while the new time is taken over"
        if w[1] == "watchdog":
            if "cause" not in done:
                return "the flags are read too late"
            dog = w[2]
        if w[1] == "kick":
            kicked, what = dog, "kick" if dog == "startup" else "kick again"
        if w[1] in ("tick", "sources", "tasks") and (open_pins or has("watchdog") and (dog != "run" or kicked != "run")):
            return "the tasks begin too early"
        if gated and any(t and t not in on for t in touched):
            return "a block without its clock does not answer: " + what
        if what in done:
            return "twice: " + what
        done.append(what)
    if done[-3:] != ["tick", "sources", "tasks"] or done[:3] != ["stack", "stop", "cause"] or "values" not in done:
        return "a part of the start is missing"
    if chip in ("atmega", "uno") and not has("watchdog") and dog != "off":
        return "the watchdog of the panic path bites"
    return None


def second(programs, program=os.path.join(HERE, "start_attack")):
    """The results of the second program for a list of programs."""
    done = subprocess.run([program, "steps"], input="\n".join("\n".join(p) + "\n" for p in programs) + "\n", capture_output=True, text=True, check=True)
    return [[x[2:] for x in part.splitlines()] for part in done.stdout.split("\n\n")[:len(programs)]]


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "start.py"))
    count, differ, harmed, lists = int(args[1]), 0, 0, 0
    for k in range(0, count, 5000):
        programs = [make(r) for _ in range(min(5000, count - k))]
        for lines, want in zip(programs, second(programs)):
            try:
                got = first.result(lines)
                bad = None if want[0].startswith(".") else harm(lines, got)
            except Exception as e:                                           # a wrong version may stumble
                got, bad = [repr(e)], None
            lists += not want[0].startswith(".")
            harmed += bad is not None
            if got != want or bad:
                differ += 1
                if differ <= 3 and len(args) < 3:
                    print("\n".join(lines), "\n  start.py: %s\n  second:   %s\n  harm:     %s" % ("; ".join(got), "; ".join(want), bad))
    print("%d programs, %d of them lists, %d of these come to harm: %d differ" % (count, lists, harmed, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
