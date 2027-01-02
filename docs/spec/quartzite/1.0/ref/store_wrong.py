#!/usr/bin/env python3
"""Runs wrong versions of store.py. store_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I store_wrong.py <programs>       against the second program and the vectors
       python3 -I store_wrong.py --search         what the search over every history says of each: the first record that is lost. It counts numbers from
                                                  the lowest one and knows no bits, so it passes over the wrong widths and heads"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
AGAIN = '        yield "zero", at, last                                               # step 1: the record holds from now on\n'
HEAD = '    yield "zero", page, "head"\n    run.pages[page] = None\n'
BOTH = "        yield from clear(run, B, eeprom, marks)\n        yield from clear(run, A, eeprom, marks)\n"
RECORD = '    yield "write", to, "record", record                                      # step 4\n'
FIRST = '    yield "zero", to, 0                                                      # step 5: from here on this is the record\n'
KNOWN = "    run.pages[to] = record, number, 0, False\n    run.at = to\n"
DONE = '    yield "zero", to, "done"\n'
WHILE = "while run.pages[to] and rank(run.pages[to]) + 2 > rank(run.pages[at]):"
NUMBER = "number += 2 * (last + 1) + 1"
SAME = "if record == old and done and last + 1 < marks:"
FREE = "if eeprom and last + 1 < marks:  "
BACK = "range(last + 1, 0, -1)"
SKIP = '                out.append(text(step))\n'
SUM = 'for byte in layout.encode("ascii") + record + low:'
WRONG = [
    ("the mark of the record is not programmed again", AGAIN, ""),
    ("the record is not raised above the other page", WHILE, "while False:"),
    ("it is raised above the marks that the other page shows, not above its next one", "rank(run.pages[to]) + 2 >", "rank(run.pages[to]) >"),
    ("it is raised by one mark only", WHILE, WHILE.replace("while", "for _ in range(1) if").replace(":", " else ():")),
    ("the usual store of two copies with a number and a checksum: neither", AGAIN, "", WHILE, "while False:"),
    ("the number is one above the last mark, not above the next one", NUMBER, "number += 2 * last + 1"),
    ("the number is the number before plus one", NUMBER, "number += 1"),
    ("the number has 8 bits", NUMBER, NUMBER + "; number &= 0xFF"),
    ("the number has 16 bits", NUMBER, NUMBER + "; number &= 0xFFFF"),
    ("the number has a sign", "    return page[1] + 2 * page[2]", "    return (page[1] + 2 * page[2] + 2 ** 31) % 2 ** 32 - 2 ** 31"),
    ("nothing is stored: only the page to be written is cleared", BOTH, "        yield from clear(run, A, eeprom, marks)\n"),
    ("nothing is stored: nothing is cleared", BOTH, ""),
    ("the head is not overwritten before the page is erased", HEAD, ""),
    ("the head is overwritten after the page was erased", HEAD + '    if eeprom:\n        yield "erase", page, "done"\n', '    if not eeprom:\n        yield "erase", page, "all"\n' + HEAD + '    if eeprom:\n        yield "erase", page, "done"\n'),
    ("the mark comes before the record", RECORD, FIRST + RECORD),
    ("the mark comes before the head", '    yield "write", to, "head", (number, record)\n', FIRST + '    yield "write", to, "head", (number, record)\n'),
    ("`done` comes before the mark", FIRST, DONE + FIRST),
    ("the same record ends early, also when its save did not return", SAME, SAME.replace(" and done", "")),
    ("the same record is always written anew", SAME, "if False:"),
    ("this run believes in a record that it has only read", "    run.sure = False\n", "    if record == load(run):\n        return\n    run.sure = False\n"),
    ("an error in the first mark: the run believes that the new record is there", FIRST + KNOWN, "    run.at = to\n" + FIRST + KNOWN.splitlines(True)[0]),
    ("an error in a later save: the run is still sure of its record", "    run.sure = False\n    if run.at is None:", "    if run.at is None:"),
    ("an error in the mark: the run forgets the head that it wrote", "    run.pages[to] = record, number, -1, False\n", ""),
    ("a start takes the higher number", "key=lambda p: rank(pages[p])", "key=lambda p: pages[p][1]"),
    ("a start takes page a when both count", "max(counting, key=lambda p: rank(pages[p]))", "counting[0]"),
    ("a start takes a page without a set mark", "pages[p] and pages[p][2] >= 0]", "pages[p]]"),
    ("a start asks for `done`", "pages[p] and pages[p][2] >= 0]", "pages[p] and pages[p][2] >= 0 and pages[p][3]]"),
    ("no mark is free: the save ends and stores nothing", "                break\n            yield", "                return\n            yield"),
    ("no mark is free: the same record ends early", SAME, "if record == old and done:"),
    ("EEPROM: a page without a free mark gives its marks back", FREE, "if eeprom:", BACK, "range(min(last + 1, marks - 1), 0, -1)"),
    ("EEPROM: the marks of the record are never taken back", BACK, "[]"),
    ("EEPROM: they are taken back from the last set one, not from the one behind it", BACK, "range(last, 0, -1)"),
    ("EEPROM: they are taken back from the second one up", BACK, "range(1, last + 2)"),
    ("EEPROM: the first mark is taken back too", BACK, "range(last + 1, -1, -1)"),
    ("EEPROM: one mark of the other page is not erased", "for i in reversed(range(marks)):", "for i in reversed(range(marks - 1)):"),
    ("EEPROM: bytes that read right already are not written", SKIP, '                if step[0] == "write" and ["page", "ab"[step[1]], "damaged", step[3]] in words:\n                    continue\n' + SKIP,
     "            words[i] = frozenset([new])\n", '            words[i] = words[i] if kind == "write" and self.eeprom and new in words[i] else frozenset([new])\n'),
    ("the time counts one page for the first save", "last([None, None])", 'last([("old", 1, 0, True), None])'),
    ("the time of a later save forgets the marks that raise the record", "beside = lambda top: [None] +", "beside = lambda top: [None] or"),
    ("the time of a later save forgets the marks that are taken back", 'held = [("old", 1, i, True) for i in range(marks)]', 'held = [("old", 1, 0, True)]'),
    ("the time counts a byte of the head as a word of a flash", '"head": 8 if eeprom else 1}', '"head": 1}'),
    ("the checksum leaves out the layout", SUM, "for byte in record + low:"),
    ("the checksum leaves out the number", SUM, SUM.replace(" + low", "")),
    ("the checksum has the record before the layout", SUM, 'for byte in record + layout.encode("ascii") + low:'),
    ("the checksum has the number before the record", SUM, 'for byte in layout.encode("ascii") + low + record:'),
    ("the checksum begins with 0", "crc, low = 0xFFFFFFFF,", "crc, low = 0,"),
    ("the checksum is not turned over at the end", "(crc ^ 0xFFFFFFFF)", "crc"),
    ("the head has the high byte first", '.to_bytes(4, "little")\n    for', '.to_bytes(4, "big")\n    for'),
]
BLIND = "the number has ", "the checksum ", "the head has ", "the time "
SMALL = [("flash", False, 1, 1, 3, True), ("flash", False, 1, 1, 3, False), ("EEPROM", True, 1, 1, 3, False)]


def main(args):
    source, missed, lost = open(os.path.join(HERE, "store.py")).read(), 0, 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "store.txt"))
    for name, *change in WRONG:
        text = source
        for old, new in zip(change[::2], change[1::2]):
            assert text.count(old) == 1, (name, text.count(old))
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        if args[0] == "--search":
            if name.startswith(BLIND):
                continue
            verdict = "loses no record"
            for kind, *how in SMALL:
                try:
                    bad = wrong.Search(*how).run()
                except ValueError as e:
                    bad = str(e)
                if bad and "runs out" not in bad:                            # that alone loses nothing; the search with 3 marks tells more
                    verdict = "%s: %s" % (kind, bad)
                    lost += 1
                    break
            print("%-90s %s" % (name, verdict), flush=True)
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
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "store_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        count = found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles"
        missed += seen < 5 or found.returncode == 0
        print("%-90s %4d vectors, %6s of %s programs" % (name, seen, count, args[0]), flush=True)
    print("%d wrong versions, %s" % (len(WRONG), "%d lose a record" % lost if args[0] == "--search" else "%d missed" % missed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
