#!/usr/bin/env python3
"""Runs wrong versions of start.py. start_attack.py has to find each of them, and at least five vectors have to see it; the last column says what the
search over every history, or the machine that carries out a list, says of it.
usage: python3 -I start_wrong.py <programs>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
WRITE = "        if self.keeps and not (self.box and (self.starts == 0 or step and not seen)):\n"
HANG = "        elif step > 1 and self.hung() and self.keeps and (seen or not self.box):\n"
MADE = '            yield from self.write("place", step)    # the start before this one stood still there\n            seen = False\n'
NOTE = "        self.note = 1, cause if cause else shown, seen or not self.box\n        yield \"note\"\n"
COUNT = "        self.starts = min(self.starts + 1, 255)\n        yield \"count\"\n"
CLEAR = '        if self.chip != "rp2040":\n            self.flags = set()\n        yield "flags"\n'
END = "        self.note = 0, None, True\n        yield\n        return told"
TOLD = "        told = self.note[1], self.box and self.box + (self.starts,)\n"
SPEED = '    do(5, "speed", {"g474": "pwr", "rp2040": "pll_sys"}.get(chip))\n'
SET = '        do(7, "set " + b, b)\n'
WRONG = [
    ("the start takes the record away as soon as it has read it", NOTE, NOTE + "        self.box = None if self.starts else self.box\n"),
    ("a start that fails writes over a record that waits", WRITE, "        if self.keeps:\n"),
    ("the record is never written over", WRITE, "        if self.keeps and not self.box:\n"),
    ("a start that stood still leaves nothing", HANG, "        elif False:\n"),
    ("a start that stood still writes over a record that waits", "self.keeps and (seen or not self.box):", "self.keeps:"),
    ("a start that stood still does not replace an old record", "self.keeps and (seen or not self.box):", "self.keeps and not self.box:"),
    ("every start that was cut off leaves a record", "elif step > 1 and self.hung() and", "elif step > 1 and"),
    ("a start that was cut off in step 1 leaves one too", "elif step > 1 and", "elif step and"),
    ("a flag that the loader has cleared is no sign of a start that stood still", "return not self.flags or any(", "return any("),
    ("the last reset gives the cause, not the one that ended the run", "        self.note = 1, cause if cause else shown,", '        self.note = 1, "panic" if self.box and self.starts == 0 else shown,'),
    ("a start that gave up is told as a panic", 'cause = cause if step else "panic"', 'cause = "panic"'),
    ("a new record does not make the cause a panic", 'cause = cause if step else "panic"', "cause = cause"),
    ("the count of starts runs over", "min(self.starts + 1, 255)", "(self.starts + 1) % 256"),
    ("the count does not count the start that tells it", "self.box and self.box + (self.starts,)", "self.box and self.box + (self.starts - 1,)"),
    ("only starts that came to their end are counted", COUNT, "", TOLD, "        self.starts = min(self.starts + 1, 255)\n" + TOLD),
    ("the count comes before the note", NOTE + COUNT, COUNT + NOTE),
    ("the note comes behind the flags", NOTE + COUNT + CLEAR, CLEAR + NOTE + COUNT),
    ("the count begins behind the mark", "        self.starts = 0\n        yield \"words\"\n", "        yield \"words\"\n", '        yield "mark"\n', '        yield "mark"\n        self.starts = 0\n        yield\n'),
    ("the flags are never cleared", CLEAR, '        yield "flags"\n'),
    ("the end of a start is not noted", END, "        yield\n        return told"),
    ("g474: the pin counts before the others", "bor power, iwdg watchdog, software asked, option unknown, pin pin", "bor power, pin pin, iwdg watchdog, software asked, option unknown"),
    ("g474: the supply counts last", "bor power, iwdg watchdog, software asked, option unknown, pin pin", "iwdg watchdog, software asked, option unknown, pin pin, bor power"),
    ("rp2040: the supply counts before the watchdog", "timer watchdog, force panic, por power, run pin, debug pin", "por power, run pin, debug pin, timer watchdog, force panic"),
    ("a reset that a probe asks for is a panic", '"pin" if self.keeps else "panic"', '"panic"'),
    ("without records a reset that was asked for is a pin", '"pin" if self.keeps else "panic"', '"pin"'),
    ("all clocks come in step 6", "    def do(step, action, *touched):\n        for block in dict.fromkeys(touched):\n", "    def do(step, action, *touched):\n        for block in dict.fromkeys(touched if step > 5 else ()):\n"),
    ("the port of the identity pins gets no clock", ", *[port(chip, p) for p in identity])", ")"),
    ("the regulator gets no clock", SPEED, '    do(5, "speed")\n'),
    ("the pins of a timer come before its settings", SET + "        pins = [p for c, p in used if c == b and p]\n        if pins:\n            do(7, \"pins %s of %s\" % (\" \".join(pins), b), *[port(chip, p) for p in pins])\n",
     "        pins = [p for c, p in used if c == b and p]\n        if pins:\n            do(7, \"pins %s of %s\" % (\" \".join(pins), b), *[port(chip, p) for p in pins])\n" + SET),
    ("the pins move before the clock of the program is there", SPEED, "", '    for b in blocks:\n', SPEED + '    for b in blocks:\n'),
    ("the watchdog starts behind the clock", '        do(2, "watchdog startup")\n', "        pass\n", SPEED, SPEED + '    if said("watchdog"):\n        do(5, "watchdog startup")\n'),
    ("the watchdog of a panic is not switched off", '        do(2, "watchdog off")', "        pass"),
    ("the watchdog keeps the time of the start", '        do(9, "watchdog run")\n', ""),
    ("no kick behind the new time", '        do(9, "watchdog run")\n        do(9, "kick")\n', '        do(9, "watchdog run")\n'),
    ("no kick before the new time", '        do(9, "kick")                                                        # until', "        pass  # until"),
    ("the fuses are read while the EEPROM writes", '        do(4, "eeprom")', "        pass"),
    ("the EEPROM is waited for in step 7 alone", '        do(4, "eeprom")', "        pass", '        do(7, "store")\n', '        do(7, "eeprom") if chip in ("atmega", "uno") else None\n        do(7, "store")\n'),
    ("the tick gets no clock", '{"g474": "tim6"}.get(chip)', "None"),
    ("the block with the number of an RP2040 stays in its reset", '{"rp2040": "sysinfo"}.get(chip)', "None"),
    ("the flags are read behind the start of the watchdog", '    do(1, "cause")\n', "", '    do(3, "values")\n', '    do(3, "cause")\n    do(3, "values")\n'),
]


def main(args):
    source, missed, harmed = open(os.path.join(HERE, "start.py")).read(), 0, 0
    right, judge = types.ModuleType("right"), types.ModuleType("judge")
    exec(source, right.__dict__)
    judge.__dict__["__file__"] = __file__
    exec(open(os.path.join(HERE, "start_attack.py")).read(), judge.__dict__)
    vectors = right.read(os.path.join(HERE, "start.txt"))
    for name, *change in WRONG:
        text = source
        for old, new in zip(change[::2], change[1::2]):
            assert text.count(old) == 1, (name, text.count(old), old)
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        seen, says = 0, ""
        for lines, want in vectors:
            try:
                got = wrong.result(lines)
                says = says or not want[0].startswith(".") and judge.harm(lines, got) or ""
            except Exception as e:
                got = [repr(e)]
            seen += got != want
        for chip in ("uno", "atmega", "rp2040", "g474"):
            if not says and list(change[::2])[0] not in open(os.path.join(HERE, "start.py")).read().split("# ---- the order of a start")[1]:
                says = right.search(chip, True, wrong.Memory)[0] or ""
        harmed += bool(says)
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "start_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        count = found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles"
        missed += seen < 5 or found.returncode == 0
        print("%-76s %4d vectors, %6s of %s programs; %s" % (name, seen, count, args[0], says or "-"), flush=True)
    print("%d wrong versions, %d missed; %d come to harm" % (len(WRONG), missed, harmed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
