#!/usr/bin/env python3
"""Runs wrong versions of spi.py. spi_attack.py has to find each of them, and at least five vectors have to see it. The search is asked too: it finds
those that lose a byte, let go too early or stand still, and not those that only take the wrong level or send the wrong byte.
usage: python3 -I spi_wrong.py <programs>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
LIMIT = " and self.given - len(self.got) < self.queue:"
END = "if len(self.got) == total and not busy:"
FIRST = 'return ["rest %s of %s" % (rest, part), "select " + part]'
TAKE = """        if byte is not None:                                                 # first out of the block, then into it
            self.got.append(byte)
            made.append("take " + byte)
"""
WRONG = [
    ("a byte is given whenever there is room", LIMIT, ":"),
    ("one byte too many is under way", LIMIT, LIMIT.replace("<", "<=")),
    ("one byte too few is under way", LIMIT, LIMIT.replace("self.queue", "max(self.queue - 1, 1)")),
    ("one byte at a time", LIMIT, LIMIT.replace("self.queue", "1")),
    ("the queue of a G474 on every chip", LIMIT, LIMIT.replace("self.queue", "4")),
    ("nobody asks whether there is room", "if room and", "if"),
    ("the select falls before the clock line rests", FIRST, 'return ["select " + part, "rest %s of %s" % (rest, part)]'),
    ("the clock line is not brought to its rest level", FIRST, 'return ["select " + part]'),
    ("the clock always rests low", '"rest %s of %s" % (rest, part)', '"rest low of %s" % part'),
    ("the rest level of the part before", "        self.part, self.out, self.want",
     "        rest, self.old = getattr(self, 'old', rest), rest\n        self.part, self.out, self.want"),
    ("the select rises with the last byte", END, "if len(self.got) == total:"),
    ("the select rises when all is given", END, "if self.given == total and not busy:"),
    ("the select rises while bytes lie in the block", END, "if self.given == total and not busy and byte is None:"),
    ("the select stays as it is", 'return made + ["release " + self.part], True', "return made, True"),
    ("the byte is given before one is taken", TAKE, "", "        if len(self.got) == total and not busy:", TAKE + "        if len(self.got) == total and not busy:"),
    ("ones go out while the driver only wants bytes", 'else "00"', 'else "ff"'),
    ("the bytes that came while sending are given too", "d.got[len(d.out):]", "d.got"),
    ("the first byte that is wanted is dropped", "d.got[len(d.out):]", "d.got[len(d.out) + 1:]"),
    ("the bytes go out in the wrong order", "self.out[self.given] if", "self.out[len(self.out) - 1 - self.given] if"),
    ("bytes that come while sending are left in the block", "        if byte is not None: ", "        if byte is not None and self.given >= len(self.out): "),
    ("the bytes of the last transaction are not forgotten", "want, 0, []\n        return", "want, 0, self.got\n        return"),
]


def main(args):
    source, missed, bad = open(os.path.join(HERE, "spi.py")).read(), 0, 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "spi.txt"))
    for name, *pairs in WRONG:
        text = source
        for old, new in zip(pairs[::2], pairs[1::2]):
            assert text.count(old) == 1, (name, old, text.count(old))
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        seen, verdict = 0, None
        for lines, want in vectors:
            try:
                seen += wrong.steps(lines) != want
            except Exception:
                seen += 1
        for queue, total in ((1, 3), (2, 5), (4, 9)):
            try:
                verdict = verdict or wrong.search(queue, total, wrong.Driver)[0]
            except Exception as e:
                verdict = "stumbles: %r" % e
        bad += verdict is not None
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "spi_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-62s %4d vectors, %6s of %s programs; %s" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0],
                                                              verdict or "the search says nothing"), flush=True)
    print("%d wrong versions, %d missed; %d go wrong in some order" % (len(WRONG), missed, bad))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
