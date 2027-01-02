#!/usr/bin/env python3
"""Runs wrong versions of i2c.py. i2c_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I i2c_wrong.py <programs>       against the second program and the vectors
       python3 -I i2c_wrong.py --search         what the search over every order says of each"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
NACK = """    if "NACKF" in flags:
        d.on = False
        return [("off",)], "Nack"
"""
BUS = """    if "ARLO" in flags or "BERR" in flags:
        d.on = False
        return [("off",)], "Bus"
"""
TAKE = """    if "RXNE" in flags:                                                      # before STOPF: both can stand there together
"""
STOP = """    if "STOPF" in flags and "RXNE" in flags and d.want:
        return made + [("clear", "STOPF")], "ok"
"""
READ = 'made.append(("start", "read") + piece(d.want, True))'
NEXT = 'made.append(("next",) + (piece(rest, not d.want) if rest else piece(d.want - len(d.got), True)))'
CUT = 'return (PIECE, "more") if rest > PIECE else (rest, "stop" if ends else "")'
EARLY = ' and (d.sent < len(d.out) or len(d.got) < d.want):'
PIECES = """    if "TCR" in flags:                                                       # behind RXNE: then what is left is what was not taken yet
"""
FILL = "d.out, d.want, d.sent, d.got = call[0], call[1], 0, ()"
START = '("start", "write") + piece(len(d.out), not d.want)'
OVER = """    d.on = False
    return [("off",)], "Timeout"
"""
FREE = 'return made + [("pins back",)] + [("on",)] * d.on, d.on'
WRONG = [
    ("the stop is looked at before the last byte is taken", TAKE, STOP + TAKE),
    ("a missing acknowledge is passed over", NACK, ""),
    ("a lost arbitration is passed over", 'if "ARLO" in flags or "BERR" in flags:', 'if "BERR" in flags:'),
    ("a start at a wrong place is passed over", 'if "ARLO" in flags or "BERR" in flags:', 'if "ARLO" in flags:'),
    ("a lost arbitration reads as a missing acknowledge", BUS, BUS.replace("Bus", "Nack")),
    ("a missing acknowledge goes before a lost arbitration", BUS + NACK, NACK + BUS),
    ("the block stays on behind a missing acknowledge", NACK, NACK.replace("        d.on = False\n", "").replace('[("off",)]', "[]")),
    ("the block stays on behind a lost arbitration", BUS, BUS.replace("        d.on = False\n", "").replace('[("off",)]', "[]")),
    ("the bus is not freed behind a missing acknowledge", NACK, NACK.replace("d.on = False", "d.on = True").replace('[("off",)]', '[("off",), ("on",)]')),
    ("the stop is not cleared", 'return made + [("clear", "STOPF")], "ok"', 'return made, "ok"'),
    ("all sent counts as the end", READ, 'return made, "ok"'),
    ("the second start asks for no stop", READ, READ.replace("True", "False")),
    ("the second start asks for one byte too many", READ, READ.replace("d.want", "d.want + 1")),
    ("a count is cut to eight bits", CUT, 'return rest % (PIECE + 1), "stop" if ends else ""'),
    ("a piece of 256", CUT, CUT.replace("(PIECE,", "(PIECE + 1,").replace("> PIECE", "> PIECE + 1")),
    ("255 bytes are two pieces", CUT, CUT.replace("> PIECE", ">= PIECE")),
    ("the first piece ends with a stop", CUT, CUT.replace('"more"', '"stop"')),
    ("each piece has the number of all", NEXT, NEXT.replace("rest, not", "len(d.out), not").replace("d.want - len(d.got)", "d.want")),
    ("the last piece of a write asks for no stop", NEXT, NEXT.replace("not d.want", "False")),
    ("a second piece of a write in front of a read asks for a stop", NEXT, NEXT.replace("not d.want", "True")),
    ("the next piece begins with a start", '"next",) + (piece(rest', '"start", "read" if not rest else "write") + (piece(rest'),
    ("the end of a piece is passed over", PIECES, '    if False:\n'),
    ("a stop that comes too early is believed", EARLY, " and False:"),
    ("a stop that comes too early is believed when bytes go out", EARLY, " and len(d.got) < d.want:"),
    ("a stop that comes too early is believed when bytes come in", EARLY, " and d.sent < len(d.out):"),
    ("places for eight bytes", '        d.got += (byte,)', '        d.got = (d.got + (byte,))[:8]'),
    ("a byte goes before a missing acknowledge", NACK, NACK.replace('[("off",)]', '([("take", byte)] if "RXNE" in flags else []) + [("off",)]')),
    ("a write in front of a read asks for a stop", START, START.replace("not d.want", "True")),
    ("a write alone asks for no stop", START, START.replace("not d.want", "False")),
    ("the bytes go out in the wrong order", "d.out[d.sent]", "d.out[len(d.out) - 1 - d.sent]"),
    ("the start names one byte too few", START, START.replace("len(d.out)", "len(d.out) - 1")),
    ("the block stays on when the time is over", OVER, '    return [], "Timeout"\n'),
    ("the bus is not freed when the time was over", OVER, '    return [("off",), ("on",)], "Timeout"\n'),
    ("nobody looks at the lines", "made, free = free_lines(d, lines)", 'made, free = [("on",)], True\n        d.on = True'),
    ("the lines are freed in front of every transaction", "    if not d.on: ", "    if True:     "),
    ("the bytes of the last transaction are not forgotten", FILL, "d.out, d.want, d.sent = call[0], call[1], 0"),
    ("the place of the next byte is not put back", FILL, "d.out, d.want, d.got = call[0], call[1], ()"),
    ("eight clocks", "clocks < 9", "clocks < 8"),
    ("one clock at least", "while held > clocks and", "while (held > clocks or not clocks) and"),
    ("clocks although the clock line hangs", ' and lines != "scl stuck":', ":"),
    ("a line that stays low is passed over", "d.on = held <= clocks", "d.on = True"),
    ("the block stays off when the lines are free", FREE, 'return made + [("pins back",)], d.on'),
]


def main(args):
    source, missed, bad = open(os.path.join(HERE, "i2c.py")).read(), 0, 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "i2c.txt")) if args[0] != "--search" else []
    for name, *pairs in WRONG:
        text = source
        for old, new in zip(pairs[::2], pairs[1::2]):
            assert text.count(old) == 1, (name, text.count(old))
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        if args[0] == "--search":
            try:
                verdict = wrong.search()[0]
            except Exception as e:
                verdict = "stumbles: %r" % e
            bad += verdict is not None
            print("%-68s %s" % (name, verdict or "holds"), flush=True)
            continue
        seen = 0
        for lines, want in vectors:
            try:
                seen += wrong.steps(lines) != want
            except Exception:
                seen += 1
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "i2c_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-68s %4d vectors, %6s of %s programs" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0]), flush=True)
    print("%d wrong versions, %s" % (len(WRONG), "%d go wrong in some order" % bad if args[0] == "--search" else "%d missed" % missed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
