#!/usr/bin/env python3
"""A second way to the answers of command.py. It never reads the text of a lithos.toml and compares no paths: it makes a tree of folders and
walks through it, and for a part of the cases it lays the tree on the disk. For a board it looks at every world of up to three things and asks
which answer keeps the four promises of 22a.3; for the pages it cuts the supply after every step.
usage: python3 -I command_attack.py [cases] [seed]"""
import itertools
import os
import random
import shutil
import string
import sys
import tempfile

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import command as ref

# ---- projects ----

WORDS = ["a", "b", "fw", "board", "Board", "tests", "sub", "lib", "derived", ".git", "old", "FW", "b b"]        # and .lithos, see grow
FILES = ["blink.qz", "esc.qz", "Blink.qz", "x.cup", "X.cup", "readme.md", "y.QZ", "z.Cup", ".hid.qz", "my-prog.qz", "a.cupp", "aux.qz", "k(1).qz", "q&.qz", "loop.qz"]

def grow(rng, depth=0):
    """a tree: a folder is a dict, a file is a word that says what it is"""
    out = {}
    for _ in range(rng.choice([0, 1, 2, 2, 3, 4]) if depth else rng.choice([2, 3, 4, 5])):
        if depth < 3 and rng.random() < 0.45: out[rng.choice(WORDS)] = grow(rng, depth + 1) if rng.random() < 0.97 else "linked folder"
        elif rng.random() < 0.75: out[rng.choice(["blink.qz", "esc.qz", "x.cup", "a.cupp", "k(1).qz", "a.qz", "b.qz", "sub.qz"])] = rng.choice(["file"] * 5 + ["runs"])
        else: out[rng.choice(FILES)] = rng.choice(["file"] * 12 + ["runs"] * 3 + ["link", "pipe", "big"])
    if depth and rng.random() < 0.03: out["lithos.toml"] = "file"
    if not depth and rng.random() < 0.05: out[rng.choice([".lithos", "derived"])] = rng.choice([{"x.qz": "file"}, "file", "link", "linked folder"])
    return out

def paths(tree, at=""):
    """the notation of the reference"""
    out = []
    for name, x in tree.items():
        p = at + name
        if isinstance(x, dict): out += paths(x, p + "/") or [p + "/"]
        else: out.append(p + {"file": "", "runs": "!", "link": ">x", "pipe": "*", "big": "#", "linked folder": "/>x"}[x])
    return out

def folders(tree, at=()):
    yield at
    for name, x in tree.items():
        if isinstance(x, dict): yield from folders(x, at + (name,))

def quoted(rng, text):
    if not isinstance(text, str): return str(text)
    return "'%s'" % text if rng.random() < 0.2 and "'" not in text else '"%s"' % text.replace("\\", "\\\\")

def toml(rng, facts):
    """the same facts in one of the ways that TOML has"""
    lines = []
    for k, v in facts["top"]:
        if k == "members" and isinstance(v, list): lines.append("members = [%s%s]" % (", ".join(quoted(rng, x) for x in v), "," if v and rng.random() < 0.2 else ""))
        else: lines.append("%s = %s" % (k, quoted(rng, v) if isinstance(v, str) else v))
    if facts["packages"] is not None:
        rows = ['"%s" = %s' % (n, quoted(rng, x) if isinstance(x, str) else x) for n, x in facts["packages"].items()]
        if rng.random() < 0.2: lines.append("dependencies = { %s }" % ", ".join(rows))
        else: lines += ["[dependencies]"] + rows
    if rng.random() < 0.1: lines.insert(0, "# a project")
    if facts["broken"]: lines.insert(rng.randrange(len(lines) + 1), rng.choice(["members =", "edition = 1.0.0", "[dependencies", 'members = ["a" "b"]']))
    return " ; ".join(lines)

GOOD = set(string.ascii_letters + string.digits + "_-. ()")
def fine(name):
    """a name that every system can write and every eye can tell"""
    return (set(name) <= GOOD and name[:1] not in ("", ".", "-", " ", "(", ")") and name[-1:] not in (".", " ")
            and name.split(".")[0].upper() not in ("CON", "PRN", "AUX", "NUL", *("COM%d" % i for i in range(1, 10)), *("LPT%d" % i for i in range(1, 10))))

def judge(release, start, facts, tree, beside):
    """the answer of 22.2, from the tree"""
    if facts is None: at, broken = None, False
    else: at, broken = (), facts["broken"]
    here = tree
    for n, name in enumerate(start):                                 # from the top down; the last project on the way is the nearest
        here = here.get(name, {})
        if "lithos.toml" in here: at = start[:n + 1]
    if at is None: return "M00125 project missing"
    if at: return "another project " + "/".join(at)
    if broken: return "M00125 toml"
    top = dict(facts["top"])
    if facts["packages"] is not None: top["dependencies"] = facts["packages"]
    e = top.get("edition")
    number = e.split(".") if isinstance(e, str) else []
    if len(number) != 2 or not all(x.isdigit() and str(int(x)) == x for x in number) or number[0] == "0": return "M00125 edition"
    if [int(x) for x in number] > [int(x) for x in release.split(".")]: return "M00113 " + e
    for k, _ in facts["top"]:
        if k not in ("edition", "members", "dependencies"): return "M00125 key " + k
    members = top.get("members")
    if type(members) is not list or not members or any(type(x) is not str for x in members): return "M00125 members"
    owner = {}                                                      # a folder, as the names on the way to it, and who owns it
    def find(way, root):
        """walks down; what is wrong with the way to this folder, or None"""
        here = root
        for name in way:
            here = here.get(name)
            if here == "linked folder": return "link"
            if type(here) is not dict: break
        else: return None
        other = [f for f in folders(root) if [x.lower() for x in f] == [x.lower() for x in way]]
        return "letters " + min("/".join(f) for f in other) if other else "missing"
    for x in members:
        if x == "." and members == ["."]: owner[()] = "member"; continue
        way = tuple(x.split("/"))
        if not all(map(fine, way)) or way[0] == "derived": return "M00125 member %s form" % x
        wrong = find(way, tree)
        if wrong: return "M00125 member %s %s" % (x, wrong)
        here = tree
        for name in way:
            here = here[name]
            if "lithos.toml" in here: return "M00125 member %s another project" % x
        if any(way[:len(o)] == o or o[:len(way)] == way for o in owner): return "M00125 member %s twice" % x
        owner[way] = "member"
    outside, packages = [], top.get("dependencies", {})
    for name, x in packages.items():
        what = "M00125 package " + name
        pieces = name.split(".")
        if len(pieces) != 2 or pieces[0] == "std" or pieces[0] == "lib" and pieces[1] not in ("st", "arm", "generic") or not all(p and p[0] in string.ascii_lowercase and set(p) <= set(string.ascii_lowercase + string.digits + "_") for p in pieces): return what + " name"
        way = x.split("/") if type(x) is str else []
        ups = len(list(itertools.takewhile(lambda p: p == "..", way)))
        if len(way) == ups or not all(map(fine, way[ups:])): return what + " form"
        root, way = (tree if not ups else beside if ups == 1 else {}), tuple(way[ups:])
        wrong = find(way, root)
        if wrong: return "%s %s" % (what, wrong.replace("letters ", "letters " + "../" * ups))
        if ups:
            if any(way[:len(o)] == o or o[:len(way)] == way for o in outside): return what + " twice"
            outside.append(way)
            continue
        if way == ("tests",) or any(o[:len(way)] == way and k == "member" for o, k in owner.items() if o or not way): return what + " holds a member"
        if any((way[:len(o)] == o or o[:len(way)] == way) and k == "package" for o, k in owner.items()): return what + " twice"
        owner[way] = "package"
    for name in ("derived", ".lithos"):
        if name in tree and type(tree[name]) is not dict: return "M00125 file %s no folder" % name
    found, bad, full = [], [], set()                                # what a walk meets, with the member it belongs to
    def walk(folder, at, who, deep):
        deep = at[:1] == ("tests",)
        if at in owner: who = owner[at]
        elif at and "lithos.toml" in folder: who = "another project"
        elif at == ("tests",) and who == "outside": who = "member"
        elif at == ("derived",) or at and at[-1].startswith("."): who = "nobody"
        mine = max((o for o in owner if o == at[:len(o)] and owner[o] == "member"), key=len, default=None)
        for name in folder:
            x, path = folder[name], "/".join(at + (name,))
            if type(x) is dict: walk(x, at + (name,), who, deep); continue
            if who == "outside" and name.lower().endswith((".qz", ".cup")) and name[0] != "." and x != "linked folder": bad.append((path, "M00125 file %s outside" % path))
            if who == "outside" and not at and name == "tests" and x == "linked folder": bad.append(("tests/", "M00125 file tests/ link"))
            if who != "member" or name.startswith(".") or at + (name,) in owner: continue
            if x == "linked folder": bad.append((path + "/", "M00125 file %s/ link" % path)); continue
            end = name.lower()[name.rfind("."):] if "." in name else ""
            if end != ".qz" and end != ".cup": continue
            for kind, word in (("link", "link"), ("pipe", "no file")):
                if x == kind: bad.append((path, "M00125 file %s %s" % (path, word)))
            if x == "big": bad.append((path, "R10217 file " + path))
            if x in ("link", "pipe", "big"): continue
            if not name.endswith(end): bad.append((path, "M00125 file %s ending" % path))
            elif not all(map(fine, at + (name,))): bad.append((path, "M00125 file %s name" % path))
            else: found.append((path, name, end, x, deep)); full.add(mine)
    walk(tree, (), "outside", False)
    found.sort()
    for n, (p, *_) in enumerate(found):                              # a name on the way that an earlier path has with other capitals
        ways = [(k, q[:k]) for k in range(1, len(p) + 1) if (p + "/")[k] == "/" for q, *_ in found[:n] if (q + "/")[k:k + 1] == "/"]
        clash = [q for k, q in ways if q != p[:k] and q.upper() == p[:k].upper()]
        if clash: bad.append((p, "M00125 file %s letters %s" % (p, clash[0])))
    if bad: return min(bad)[1]
    for x in members:
        if (() if x == "." else tuple(x.split("/"))) not in full: return "M00125 member %s empty" % x
    text = lambda rows: " ".join(r[0] for r in rows)
    qz = [f for f in found if f[2] == ".qz"]
    starts = [f for f in qz if f[3] == "runs" and not f[4]]
    if qz and not starts: return "M00125 program none"
    if len(starts) > 1: return "M00125 program two %s %s" % (starts[0][0], starts[1][0])
    stem = starts[0][1][:-3] if starts else "none"
    if stem[0] not in string.ascii_lowercase or not set(stem) <= set(string.ascii_lowercase + string.digits + "_"): return "M00125 program name " + starts[0][0]
    rows = [("program", stem), ("sources", text(f for f in qz if not f[4])), ("tests", text(f for f in qz if f[4])),
            ("boards", text(f for f in found if f[2] == ".cup")), ("packages", " ".join("%s=%s" % x for x in packages.items()))]
    return "; ".join("%s %s" % r for r in rows if r[1])

def a_project(rng):
    tree, beside = grow(rng), {"parts": {"gear": {"a.cupp": "file"}, "Lib": {"b.cupp": "file"}}, "more": {}}
    ways = ["/".join(f) for f in folders(tree) if f] + [n for n, x in tree.items() if x == "linked folder"]
    if rng.random() < 0.05:                                          # a project in a project in a project
        for f in ("a", "sub"): tree = {f: {**tree, "lithos.toml": "file"}, "x.cup": "file"} if rng.random() < 0.7 else tree
    pick = lambda: rng.choice(ways) if ways and rng.random() < 0.96 else rng.choice(["nothing", "a/", "/a", "a\\b", "..", "../a", "*", "a//b", "", "Fw", "BOARD", "derived"])
    members = ["."] if rng.random() < 0.45 else [pick() for _ in range(rng.choice([1, 1, 2, 2, 3]))]
    if rng.random() < 0.02: members = rng.choice([[], "board", 3, [1], [".", "a"]])
    if members != ["."] and rng.random() < 0.8:                       # mostly nothing lies beside the members
        def clear(folder, at):
            for name in list(folder):
                if isinstance(folder[name], dict): clear(folder[name], at + name + "/")
                elif name.lower().endswith((".qz", ".cup")) and not at.startswith("tests/") and not any(isinstance(m, str) and at.startswith(m + "/") for m in (members if isinstance(members, list) else [])): del folder[name]
        clear(tree, "")
    packages = None
    if rng.random() < 0.35:
        packages = {}
        for _ in range(rng.choice([0, 1, 1, 2])):
            packages[rng.choice(["lib.ours", "acme.a.b", "std.control", "motor", "Acme.x", "acme..x", "std", "acme.x-y"] if rng.random() < 0.3 else ["lib.st", "acme.a", "acme.b_2"])] = \
                rng.choice(["../parts/gear", "../parts/Lib", "../parts", "../more", "../parts/LIB", "../../x", "..", 3]) if rng.random() < 0.4 else pick()
    edition = rng.choice(["1.0"] * 120 + ["1.1", "1.2", "1.10", "2.0", "0.1", "1", "1.0.1", "banana", "01.0", "1.x", 1.0])
    top = [("edition", edition), ("members", members)]
    if rng.random() < (0.03 if edition == "1.0" else 0.2): top.append((rng.choice(["name", "workspace", "edtion"]), 1))
    if rng.random() < 0.02: top.pop(rng.randrange(len(top)))
    rng.shuffle(top)
    facts = {"top": top, "packages": packages, "broken": rng.random() < 0.01}
    if rng.random() < 0.01: facts = None
    start = rng.choice([()] * 6 + list(folders(tree)))
    return rng.choice(["1.0"] * 4 + ["1.1", "1.3", "1.12"]), start, facts, tree, beside

def line_of(rng, release, start, facts, tree, beside):
    text = "-" if facts is None else toml(rng, facts)
    files = [p.replace(" ", "+") for p in paths(tree) + ["../" + p for p in paths(beside)]]
    rng.shuffle(files)
    return "project %s %s | %s | %s" % (release, "/".join(start).replace(" ", " ") or ".", text, " ".join(files))

def on_disk(tree):
    """lays the tree on the disk and reads it back: a dict of what lies there"""
    top = tempfile.mkdtemp(dir="/dev/shm" if os.path.isdir("/dev/shm") else None)
    try:
        def lay(t, at):
            for name, x in t.items():
                p = os.path.join(at, name)
                if isinstance(x, dict): os.mkdir(p); lay(x, p)
                elif x in ("link", "linked folder"): os.symlink("/etc" if x != "link" else "/etc/hostname", p)
                elif x == "pipe": os.mkfifo(p)
                else:
                    with open(p, "w") as f: f.write("runtime { }\n" if x == "runs" else "")
                    if x == "big": os.truncate(p, 2 ** 20 + 1)
        def read(at):
            out = {}
            with os.scandir(at) as entries:
                for e in entries:
                    if e.is_symlink(): out[e.name] = "linked folder" if os.path.isdir(e.path) else "link"
                    elif e.is_dir(): out[e.name] = read(e.path)
                    elif not e.is_file(): out[e.name] = "pipe"
                    elif e.stat().st_size > 2 ** 20: out[e.name] = "big"
                    else: out[e.name] = "runs" if "runtime" in open(e.path).read() else "file"
            return out
        lay(tree, top)
        return read(top)
    finally: shutil.rmtree(top)

def projects(cases, seed, disk):
    rng, bad, kinds = random.Random(seed), [], {}
    for n in range(cases):
        case = a_project(rng)
        if any(" " in x for x in case[1]): continue                  # the folder of the question stands without a sign for a blank
        line = line_of(rng, *case)
        if n < disk: case = (*case[:3], on_disk(case[3]), case[4])
        a, b = ref.answer(line), judge(*case)
        kinds[" ".join(w for w in b.split()[:2] if w[0] != "/")[:16] if b[0] in "MR" else b.split()[0]] = kinds.get(" ".join(b.split()[:2])[:16] if b[0] in "MR" else b.split()[0], 0) + 1
        if a != b: bad.append((line, a, b))
    return bad, kinds

# ---- the board on the desk ----

POOL = ["drive:NOD_G474RE@d1", "drive:NOD_G474RE@d2", "drive:NOD_G431RB@d3", "drive:RPI-RP2@d4", "drive:NOD_G474RE@d5!", "port:p1=2341:0043/m328p", "port:p2=2341:0043/m328p",
        "port:p3=1a86:7523/m328p", "port:p4=1a86:7523/silent", "port:p5=2341:0036/m32u4", "port:p6=2341:0043/m328p!", "port:p7=2341:0043/m168", "port:p8=2341:0043/silent",
        "port:p9=1a86:7523/m168", "probe:q1=g474", "probe:q2=g431", "probe:q3=silent", "probe:q4=g474!", "probe:q5=rp2040"]
OWN = {"nucleo": ("drive", ["NOD_G474RE"], "g474", ["drive", "probe"]), "pico": ("drive", ["RPI-RP2"], "rp2040", ["drive", "probe"]),
       "uno": ("port", ["2341:0043", "2a03:0043"], "m328p", ["port"]), "winder": ("port", ["2341:0036"], "m32u4", ["port"]), "own": ("probe", [], "g474", ["probe"]), "sealed": (None, [], "g474", [])}

def allowed(name, things, option):
    """every answer that keeps the promises; there has to be exactly one"""
    way, ids, chip, ways = OWN[name]
    kind = option.split()[0][2:] if option != "-" else way
    if kind not in ways: return ["M00127 " + str(kind or "none")]
    world = []
    for t in things:
        k, rest = t.rstrip("!").split(":", 1)
        a, b = rest.split("@") if k == "drive" else rest.split("=")
        place = b if k == "drive" else a
        tells = a if k == "drive" else b.split("/")[0] if k == "port" else None
        real = {"drive": tells in ids, "port": b.split("/")[-1] == chip, "probe": b == chip}[k]      # is it our board, if somebody looks?
        world.append(dict(kind=k, place=place, tells=tells, real=real, silent=b.endswith("silent"), busy=t.endswith("!")))
    same = [w for w in world if w["kind"] == kind]
    ours = [w for w in same if w["tells"] in ids or w["tells"] is None]                              # says so, or cannot say anything
    if option != "-": meant = [w for w in same if w["place"] == option.split()[1]]
    else: meant = ours
    out = []
    # 1. what is written is our board, and it was meant alone
    for w in same:
        if meant == [w] and w["real"] and not w["busy"]: out.append("write " + w["place"])
    # 2. nothing is touched unless it was meant alone, and a thing that says that it is another board is not touched
    if not meant: out.append(" ".join(["M00114", "none" if option == "-" else "absent"] + [w["place"] for w in same]))
    if len(meant) > 1: out.append("M00114 two " + " ".join(w["place"] for w in meant))
    if len(meant) == 1:
        w = meant[0]
        if kind == "drive" and not w["real"]: out.append("M00114 other " + w["place"])
        elif w["busy"]: out.append("M00114 busy " + w["place"])
        elif not w["real"]: out.append("M00114 %s %s asked" % ("silent" if w["silent"] else "other", w["place"]))
    return out

def boards(cases, seed, most=3):
    bad, count, rng = [], 0, random.Random(seed)
    def look(name, things, option):
        line = "board %s | %s | %s" % (name, " ".join(things), option)
        got, want = ref.answer(line), allowed(name, things, option)
        if [got] != want: bad.append((line, got, want))
    for size in range(most + 1):
        for things in itertools.combinations(POOL, size):
            options = ["-", "--drive d9", "--port p99", "--probe q9"]
            options += ["--%s %s" % (t.split(":")[0], t.rstrip("!").split("@")[-1] if t[0] == "d" else t.split(":")[1].split("=")[0]) for t in things]
            for name in OWN:
                for o in options: look(name, things, o); count += 1
    for _ in range(cases):
        things = rng.sample(POOL, rng.randrange(4, 9))
        t = rng.choice(things)
        o = rng.choice(["-", "--%s %s" % (t.split(":")[0], t.rstrip("!").split("@")[-1] if t[0] == "d" else t.split(":")[1].split("=")[0])])
        look(rng.choice(list(OWN)), things, o); count += 1
    return bad, count

# ---- the pages ----

def pages():
    """a chip with an old program of some pages gets a new one; the supply goes after every step. It starts what its first page belongs to."""
    bad, count = [], 0
    for new in range(1, 7):
        for wrong in [None, *range(new)]:
            line = "flash %d%s" % (new, "" if wrong is None else " wrong %d" % wrong)
            steps = ref.answer(line).split(", ")
            for old in range(1, 7):
                for cut in range(len(steps) + 1):
                    chip, seen = ["old"] * old + ["empty"] * (8 - old), set()
                    for s in steps[:cut]:
                        w = s.split()
                        if w[0] == "away": chip[0] = "away"
                        if w[0] == "write": chip[int(w[1])] = "bad" if int(w[1]) == wrong else "new"
                        if w[0] == "compare": seen.add(int(w[1]))
                    count += 1
                    whole = chip[0] == "old" and chip[:old] == ["old"] * old or chip[0] == "new" and chip[:new] == ["new"] * new or chip[0] == "away"
                    between = cut > 0 and wrong == 0 and steps[cut - 1] in ("write 0", "compare 0")    # the first page is wrong and not yet taken away
                    if not whole and not between: bad.append((line, "cut after %s" % steps[:cut][-1:], chip))
                    if cut == len(steps) and (steps[-1] == "start") != (chip[:new] == ["new"] * new and seen == set(range(new))): bad.append((line, "end", chip))
    return bad, count

# ---- the console and the names ----

def terminal(rng, cases):
    bad = []
    for _ in range(cases):
        t, parts, stream = 0.0, [], []
        for _ in range(rng.randrange(1, 6)):
            t += rng.choice([0, 0.001, 0.25, 9.5, 1200])
            text = "".join(rng.choice('ab "\\\n\n\r\t\x00\x7f\xe9\xff~') for _ in range(rng.randrange(0, 6)))
            stream += [(c, t) for c in text]
            parts.append('%.3f:"%s"' % (t, "".join({"\n": "\\n", "\r": "\\r", '"': '\\"', "\\": "\\\\"}.get(c, c if " " <= c <= "~" else "\\x%02x" % ord(c)) for c in text)))
        stream = [x for x in stream if x[0] != "\r"]
        want = []
        while stream:                                                # cut off one line after the other
            end = next((i for i, x in enumerate(stream) if x[0] == "\n"), len(stream))
            shown = "".join({"\t": "\\t", "\\": "\\\\", '"': '\\"'}.get(c, c if " " <= c <= "~" else "<%02x>" % ord(c)) for c, _ in stream[:end])
            want.append('"' + ("%.3f" % stream[0][1]).rjust(9) + "  " + shown + '"')
            stream = stream[end + 1:]
        line = "console " + " ".join(parts)
        if ref.answer(line) != " ".join(want): bad.append((line, ref.answer(line), " ".join(want)))
    return bad

def names():
    bad, count = [], 0
    for size in range(1, 5):
        for t in itertools.product("aZ3-_ .", repeat=size):
            name = "".join(t)
            if name != name.strip(): continue
            count += 1
            words, word = [], ""                                      # letter by letter
            for c in name.lower() + "-":
                if c.isalnum(): word += c
                elif word: words.append(word); word = ""
            better = "_".join(words) or "blink"
            if better[0].isdigit(): better = "my_" + better
            good = name[0] in string.ascii_lowercase and all(c in string.ascii_lowercase + string.digits + "_" for c in name)
            want = "ok" if good else "refused " + better
            if ref.answer("new " + name) != want: bad.append((name, ref.answer("new " + name), want))
            if want != "ok" and ref.answer("new " + better) != "ok": bad.append((name, better, "is no name either"))
    for d in ("con", "nul", "com1", "lpt9", "CON"):
        if ref.answer("new " + d) != "refused my_" + d.lower(): bad.append((d, ref.answer("new " + d), "a device of Windows"))
    return bad, count + 5

def main(cases=100_000, seed=1, disk=3_000):
    a, kinds = projects(cases, seed, disk)
    b, n = boards(cases // 5, seed)
    c, m = pages()
    d = terminal(random.Random(seed), cases // 5)
    e, k = names()
    bad = a + b + c + d + e
    print("projects %d (%d on the disk), worlds of boards %d, cuts %d, texts %d, names %d: %d differ" % (cases, min(disk, cases), n, m, cases // 5, k, len(bad)))
    if "-v" in sys.argv: print(", ".join("%s %d" % x for x in sorted(kinds.items(), key=lambda x: -x[1])))
    for x in bad[:6]: print("\n  ".join(map(str, x)))
    return len(bad)

if __name__ == "__main__":
    nums = [int(x) for x in sys.argv[1:] if x.isdigit()]
    sys.exit(main(*nums) > 0)
