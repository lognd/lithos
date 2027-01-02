#!/usr/bin/env python3
"""Wrong versions of command.py, each with one plausible mistake. Each has to be found by command_attack.py and to be seen by at least five
lines of command.txt.      usage: python3 -I command_wrong.py [cases [first last]]"""
import os
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(HERE)
import command_attack as attack

W = [
    ("a newer project is told of its unknown keys first", '''    if (int(m[1]), int(m[2])) > tuple(map(int, release.split("."))): refuse("M00113", m[0])
    for k in keys:
        if k not in KEYS: refuse("M00125 key", k)
''', '''    for k in keys:
        if k not in KEYS: refuse("M00125 key", k)
    if (int(m[1]), int(m[2])) > tuple(map(int, release.split("."))): refuse("M00113", m[0])
'''),
    ("1.10 is older than 1.9", '(int(m[1]), int(m[2])) > tuple(map(int, release.split(".")))', "m[0] > release"),
    ("the edition is not looked at", 'if (int(m[1]), int(m[2])) > tuple(map(int, release.split("."))): refuse("M00113", m[0])', "pass"),
    ("an unknown key passes", 'if k not in KEYS: refuse("M00125 key", k)', "pass"),
    ("only the folder of the command is looked at for a project", "if start == o or below(start, o): return", "if start == o: return"),
    ("the outermost project counts", "sorted(others, key=len, reverse=True)", "sorted(others, key=len)"),
    ("a member may lead out of the project", "if not parts_of(x) or", "if not parts_of(x, outside=True) or"),
    ("any path is a member", "if not parts_of(x) or x.split(\"/\")[0] == \"derived\": refuse(what, \"form\")", "pass"),
    ("capitals do not count, as on Windows", '''    if folder not in folders:
''', '''    if folder.lower() not in [f.lower() for f in folders]:
'''),
    ("a member may lie in another one", 'if x == y or below(x, y) or below(y, x): refuse(what, "twice")', 'if x == y: refuse(what, "twice")'),
    ("a link to a folder is followed", 'if folder in links or any(below(folder, x) for x in links): refuse(what, "link")', "pass"),
    ("std can be replaced", 'or name.split(".")[0] == "std"', ""),
    ("a new name with lib in front is taken", 'or name.startswith("lib.") and name not in SHIPPED', ""),
    ("the name of a package may have three words", 'if not PACKAGE.fullmatch(name)', 'if not re.fullmatch(r"[a-z][a-z0-9_]*(\\.[a-z][a-z0-9_]*)+", name)'),
    ("a package has to lie in the project", "not parts_of(x, outside=True)", "not parts_of(x)"),
    ("a package may hold a member", 'if any(m == x or below(m, x) for m in members + ["tests"]): refuse(what, "holds a member")', "pass"),
    ("the files of a package belong to the program too", "p == x or below(p, x) for x in list(packages.values()) + sorted(others)", "p == x or below(p, x) for x in sorted(others)"),
    ("a project inside belongs to the outer one", "for x in list(packages.values()) + sorted(others)", "for x in list(packages.values())"),
    ("files with a dot in front are sources", 'any(q.startswith(".") for q in p.split("/")) or', ''),
    ("a folder derived is nobody's anywhere", 'or below(p, "derived")', 'or "derived" in p.split("/")'),
    ("b.QZ is passed over in silence", 'ending.lower() in (".qz", ".cup")', 'ending in (".qz", ".cup")'),
    ("a link is read like a file", 'if marks[p] == ">": refuse("M00125", what, "link")', "pass"),
    ("a pipe is read", 'if marks[p] == "*": refuse("M00125", what, "no file")', "pass"),
    ("a source of any size is read", 'if marks[p] == "#": refuse("R10217", what)', "pass"),
    ("any name of a file will do", 'if not all(map(named, p.split("/"))): refuse("M00125", what, "name")', "pass"),
    ("two names may differ in capitals only", 'if seen.setdefault(q.lower(), q) != q:', "if False:"),
    ("a member without a source passes", 'if not any(below(p, x) for p in sources): refuse("M00125 member", x, "empty")', "pass"),
    ("a program without `runtime` passes", 'if not main and (program or tests): refuse("M00125 program none")', "pass"),
    ("the first of two programs is taken", 'if len(main) > 1: refuse("M00125 program two", main[0], main[1])', "pass"),
    ("a `runtime` in a test counts", 'main = [p for p in program if marks[p] == "!"]', 'main = [p for p in program + tests if marks[p] == "!"]'),
    ("the program is named after its folder", 'main[0].split("/")[-1][:-3]] if main', '(["blink"] + main[0].split("/")[:-1])[-1]] if main'),
    ("derived may be a link", 'if p in links or p in paths: refuse("M00125 file", p, "no folder")', "pass"),
    ("the first of two boards is taken", 'if len(found) > 1: refuse("M00114 two", *(t[1] for t in found))', "pass"),
    ("the probe is taken before the drive", 'else way', 'else ("probe" if header and any(t[0] == "probe" for t in seen) else way)'),
    ("the only drive there is will be the right one", 'and (kind == "probe" or t[2] in says)]', 'and (kind != "port" or t[2] in says)]'),
    ("the only port there is will be the right one", 'and (kind == "probe" or t[2] in says)]', 'and (kind != "drive" or t[2] in says)]'),
    ("a named drive is not asked who it is", 'if kind == "drive" and who not in says: refuse("M00114 other", place)', "pass"),
    ("a file beside the members is passed over in silence", 'if not folder: refuse("M00125", what, "outside")', "pass"),
    ("a board beside the members is passed over in silence", 'if not folder: refuse("M00125", what, "outside")', 'if ending.lower() == ".qz" and not folder: refuse("M00125", what, "outside")'),
    ("the tests have to be named", ' or p == "tests" or below(p, "tests")', ''),
    ("a package may be the folder of the tests", ' for m in members + ["tests"]):', ' for m in members):'),
    ("only the small ending is seen beside the members", 'if not folder: refuse("M00125", what, "outside")', 'if ending in (".qz", ".cup") and not folder: refuse("M00125", what, "outside")'),
    ("a file of a package is refused beside the members", "for x in list(packages.values()) + sorted(others)))", "for x in sorted(others)))"),
    ("a folder `tests` counts in any depth", 'p.endswith(".qz") and below(p, "tests")]', 'p.endswith(".qz") and "tests" in p.split("/")[:-1]]'),
    ("a folder `tests` counts at the top of each member", 'p.endswith(".qz") and below(p, "tests")]', 'p.endswith(".qz") and any(below(p, x + "/tests" if x != "." else "tests") for x in members)]'),
    ("there is no folder for tests", 'p.endswith(".qz") and below(p, "tests")]', 'False]'),
    ("the order is that of the folders, name by name", "for p in sorted(paths):", 'for p in sorted(paths, key=lambda p: p.split("/")):'),
    ("the order does not look at capitals", "for p in sorted(paths):", "for p in sorted(paths, key=str.lower):"),
    ("the chip is not compared", 'if kind != "drive" and answer != chip:', 'if answer == "silent":'),
    ("a port in use is opened", 'if busy: refuse("M00114 busy", place)', "pass"),
    ("an option for another board is obeyed", 'if kind is None or kind != way and not (kind == "probe" and header): refuse("M00127", kind or "none")', 'if kind is None: refuse("M00127 none")'),
    ("the first page is written first", "list(range(1, pages)) + [0]", "range(pages)"),
    ("the old first page stays until the end", 'out = ["away 0"]', 'out = []'),
    ("nothing is compared before the first page is written", 'out += ["write %d" % k, "compare %d" % k]', 'out += ["write %d" % k] + (["compare %d" % j for j in range(pages)] if k == 0 else [])'),
    ("a wrong first page stays", '["away 0"] * (k == 0)', "[]"),
    ("a line gets the time of its end", 'if b == 10: open_line = False', 'if b == 10: open_line = False; out[-1] = "%9.3f  " % float(time) + out[-1].split("  ", 1)[1] if len(out[-1]) > 11 else out[-1]'),
    ("a return ends a line", "if b == 13: continue", "if b == 13: b = 10"),
    ("control characters reach the terminal", 'chr(b) if 32 <= b < 127 or b == 9 else "<%02x>" % b', 'chr(b) if b < 127 else "<%02x>" % b'),
    ("a name may begin with a digit", 'better if better[0].isalpha() and better not in DEVICES', 'better if better not in DEVICES'),
]

def version(old, new):
    text = open(os.path.join(HERE, "command.py"), encoding="ascii").read()
    assert text.count(old) >= 1, old
    m = types.ModuleType("wrong")
    exec(compile(text.replace(old, new, 1), "wrong", "exec"), m.__dict__)
    inner = m.answer
    def answer(line):
        try: return inner(line)
        except Exception as e: return "a crash: %s" % type(e).__name__          # a wrong version may fall over; that is seen too
    m.answer = answer
    return m

def main(cases, first=0, last=99):
    lines = [l.rstrip("\n").split(" => ") for l in open(os.path.join(HERE, "command.txt"), encoding="ascii") if l[0] != "#"]
    missed = 0
    for name, old, new in W[first:last]:
        m = version(old, new)
        seen = sum(m.answer(q) != a for q, a in lines)
        attack.ref = m
        found = len(attack.projects(cases, 7, 0)[0]) or len(attack.pages()[0]) or len(attack.terminal(attack.random.Random(1), 300)) or len(attack.names()[0]) or len(attack.boards(0, 1, 2)[0])
        missed += found == 0 or seen < 5
        print("%-6s %7d cases differ, %3d lines of the file  %s" % ("ok" if found and seen >= 5 else "MISSED", found, seen, name))
    print("%d wrong versions, %d missed" % (len(W[first:last]), missed))
    return missed > 0

if __name__ == "__main__":
    sys.exit(main(*map(int, sys.argv[1:]) if len(sys.argv) > 1 else [3000]))
