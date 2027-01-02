#!/usr/bin/env python3
"""Reference for chapter 22: what is a project, which board gets the image, in which order its pages are written, what the console prints.
Python 3.11, standard library only.

usage: python3 -I command.py <file>            answers every line of the file
       python3 -I command.py --check <file>    compares each answer with the one that stands behind `=>`
       python3 -I command.py -e '<line>'       answers one line

A line is `<kind> <question> => <answer>`, `#` starts a comment. The parts of a question are divided by ` | `.
  project <release> <folder> | <lithos.toml> | <files>
      The folder is the one in which the command is typed, `.` the one of the project. The lines of lithos.toml are divided by ` ; `, `-` says
      that there is no such file. A file is its path from the folder of the project, with `+` for a blank. Behind it stands
      `!` when it has a `runtime` line, `>x` when it is a link, `*` when it is no file (a pipe, a device), `#` when it is above 1 MiB.
      A path that ends with `/` is a folder with nothing in it, with `>x` behind that a link to a folder.
      Of the packages that lithos brings it knows lib.st, lib.arm and lib.generic.
  board <board> | <things that are plugged in> | <option or ->      `none` and `absent` name what else of this kind is there
      Boards: nucleo and pico have a drive that tells its name and a debug header, uno and winder a boot loader behind a serial port,
      own a debug header alone, sealed has none of them. A thing is  drive:<name>@<place>
      port:<place>=<numbers of its USB chip>/<what answers there>   probe:<number>=<the chip behind it>.  What answers can be `silent`, a `!` says `in use`.
  flash <pages> [wrong <page>]                 the steps with an image of so many pages; the page that reads back wrong
  console <time>:"<bytes>" ..                  the lines that are printed, each in quotes
  new <name>                                   `ok`, or `refused` and a name that would do
"""
import re
import sys
import tomllib

KEYS = ("edition", "members", "dependencies")
DEVICES = {"con", "prn", "aux", "nul"} | {w + d for w in ("com", "lpt") for d in "123456789"}      # no names of files on Windows
FILE = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_. ()-]*(?<![. ])")
PACKAGE = re.compile(r"[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*")
SHIPPED = ("lib.st", "lib.arm", "lib.generic")                  # of the packages that lithos brings, enough for the cases
NAME = re.compile(r"[a-z][a-z0-9_]*")

class Refused(Exception):
    """the answer is a code and what it speaks of"""

def refuse(*words):
    raise Refused(" ".join(words))

# ---- a project ----

def named(part):
    """may a folder or a file have this name, on every system?"""
    return FILE.fullmatch(part) is not None and part.split(".")[0].lower() not in DEVICES

def parts_of(path, outside=False):
    """the names in a relative path written with `/`, or None; `outside` allows `../` in front"""
    parts = path.split("/")
    ups = 0
    while outside and ups < len(parts) and parts[ups] == "..": ups += 1
    return parts if len(parts) > ups and all(map(named, parts[ups:])) else None

def below(path, folder):
    return folder == "." and not path.startswith("../") or path.startswith(folder + "/")

def exists(folder, folders, links, what):
    """a folder has to be there with exactly these letters, also on a system that does not look at capitals"""
    if folder in links or any(below(folder, x) for x in links): refuse(what, "link")
    if folder not in folders:
        near = min((f for f in folders if f.lower() == folder.lower()), default=None)
        refuse(what, "letters " + near if near else "missing")

def project(question):
    head, toml, files = question
    release, start = head.split()
    entries = [f.replace("+", " ") for f in files.split()]
    paths, marks = [], {}
    for e in entries:
        m = re.fullmatch(r"([^!>*#]+)(!|>.*|\*|#)?", e)
        paths.append(m[1])
        marks[m[1]] = (m[2] or "")[:1]
    links = {p[:-1] for p in paths if p.endswith("/") and marks[p] == ">"}
    folders = {"."} | {"/".join(p.split("/")[:n]) for p in paths for n in range(1, len(p.split("/")))} - links
    others = {p[:-len("/lithos.toml")] for p in paths if p.endswith("/lithos.toml") and not p.startswith("../")}
    for o in sorted(others, key=len, reverse=True):               # the nearest lithos.toml, in this folder or above it
        if start == o or below(start, o): return "another project " + o
    if toml == "-": refuse("M00125 project missing")
    try: keys = tomllib.loads(toml.replace(" ; ", "\n"))
    except tomllib.TOMLDecodeError: refuse("M00125 toml")

    # what the file says
    m = re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)", keys["edition"]) if isinstance(keys.get("edition"), str) else None
    if not m or m[1] == "0": refuse("M00125 edition")
    if (int(m[1]), int(m[2])) > tuple(map(int, release.split("."))): refuse("M00113", m[0])
    for k in keys:
        if k not in KEYS: refuse("M00125 key", k)
    members, packages = keys.get("members"), keys.get("dependencies", {})
    if not isinstance(members, list) or not members or not all(isinstance(x, str) for x in members): refuse("M00125 members")
    if not isinstance(packages, dict): refuse("M00125 dependencies")
    for n, x in enumerate(members):
        what = "M00125 member " + x
        if x == "." and len(members) == 1: continue
        if not parts_of(x) or x.split("/")[0] == "derived": refuse(what, "form")
        exists(x, folders, links, what)
        if any(x == o or below(x, o) for o in others): refuse(what, "another project")
        for y in members[:n]:
            if x == y or below(x, y) or below(y, x): refuse(what, "twice")
    for n, (name, x) in enumerate(packages.items()):
        what = "M00125 package " + name
        if not PACKAGE.fullmatch(name) or name.split(".")[0] == "std" or name.startswith("lib.") and name not in SHIPPED: refuse(what, "name")
        if not isinstance(x, str) or not parts_of(x, outside=True): refuse(what, "form")
        exists(x, folders, links, what)
        if any(m == x or below(m, x) for m in members + ["tests"]): refuse(what, "holds a member")
        if any(x == y or below(x, y) or below(y, x) for y in list(packages.values())[:n]): refuse(what, "twice")

    # what lies in its folders
    for p in ("derived", ".lithos"):                                # here lithos writes, so nothing may lead away from it
        if p in links or p in paths: refuse("M00125 file", p, "no folder")
    def mine(p):
        """does this file or folder belong to a member?"""
        return any(below(p, x) for x in members) or p == "tests" or below(p, "tests")     # the tests belong to it, named or not
    def passed(p):
        """is it one that nobody asks for?"""
        return (p.startswith("../") or any(q.startswith(".") for q in p.split("/")) or below(p, "derived")
                or any(p == x or below(p, x) for x in list(packages.values()) + sorted(others)))
    sources, seen = [], {}
    for p in sorted(paths):
        folder = p.endswith("/")
        name = p.rstrip("/").split("/")[-1]
        ending = "." + name.split(".")[-1]
        if passed(p.rstrip("/")) or not (folder and marks[p] == ">" or not folder and ending.lower() in (".qz", ".cup")): continue
        what = "file " + p
        if not mine(p.rstrip("/")):
            if not folder: refuse("M00125", what, "outside")
            continue
        if marks[p] == ">": refuse("M00125", what, "link")
        if marks[p] == "*": refuse("M00125", what, "no file")
        if marks[p] == "#": refuse("R10217", what)
        if ending not in (".qz", ".cup"): refuse("M00125", what, "ending")
        if not all(map(named, p.split("/"))): refuse("M00125", what, "name")
        for n in range(1, p.count("/") + 2):
            q = "/".join(p.split("/")[:n])
            if seen.setdefault(q.lower(), q) != q: refuse("M00125", what, "letters", seen[q.lower()])
        sources.append(p)
    for x in members:
        if not any(below(p, x) for p in sources): refuse("M00125 member", x, "empty")
    boards = [p for p in sources if p.endswith(".cup")]
    tests = [p for p in sources if p.endswith(".qz") and below(p, "tests")]
    program = [p for p in sources if p.endswith(".qz") and p not in tests]
    main = [p for p in program if marks[p] == "!"]
    if not main and (program or tests): refuse("M00125 program none")
    if len(main) > 1: refuse("M00125 program two", main[0], main[1])
    if main and not NAME.fullmatch(main[0].split("/")[-1][:-3]): refuse("M00125 program name", main[0])
    out = [("program", [main[0].split("/")[-1][:-3]] if main else ["none"]), ("sources", program), ("tests", tests), ("boards", boards),
           ("packages", ["%s=%s" % x for x in packages.items()])]
    return "; ".join(k + " " + " ".join(w) for k, w in out if w)

# ---- the board on the desk ----

BOARDS = {                   # its way, how it says who it is, its chip, a debug header
    "nucleo": ("drive", ("NOD_G474RE",), "g474", True), "pico": ("drive", ("RPI-RP2",), "rp2040", True),
    "uno": ("port", ("2341:0043", "2a03:0043"), "m328p", False), "winder": ("port", ("2341:0036",), "m32u4", False),
    "own": ("probe", (), "g474", True), "sealed": (None, (), "g474", False)}

def board(question):
    name, things, option = question
    way, says, chip, header = BOARDS[name]
    seen = []                                                       # kind, place, what it tells by itself, what answers when it is asked, in use
    for t in things.split():
        kind, rest = t.split(":", 1)
        busy, rest = rest.endswith("!"), rest.rstrip("!")
        if kind == "drive": who, place = rest.split("@"); seen.append((kind, place, who, who, busy))
        elif kind == "port": place, rest = rest.split("="); seen.append((kind, place, *rest.split("/"), busy))
        else: place, who = rest.split("="); seen.append((kind, place, None, who, busy))
    kind = option.split()[0].strip("-") if option != "-" else way
    if kind is None or kind != way and not (kind == "probe" and header): refuse("M00127", kind or "none")
    if option != "-": found = [t for t in seen if t[0] == kind and t[1] == option.split()[1]]
    else: found = [t for t in seen if t[0] == kind and (kind == "probe" or t[2] in says)]
    if not found: refuse("M00114", "absent" if option != "-" else "none", *(t[1] for t in seen if t[0] == kind))
    if len(found) > 1: refuse("M00114 two", *(t[1] for t in found))
    _, place, who, answer, busy = found[0]
    if kind == "drive" and who not in says: refuse("M00114 other", place)     # the drive says it by itself, nothing was touched
    if busy: refuse("M00114 busy", place)
    if kind != "drive" and answer != chip: refuse("M00114", "silent" if answer == "silent" else "other", place, "asked")
    return "write " + place

def flash(question):
    words = question[0].split()
    pages, wrong = int(words[0]), int(words[2]) if len(words) > 1 else None
    out = ["away 0"]
    for k in list(range(1, pages)) + [0]:
        out += ["write %d" % k, "compare %d" % k]
        if k == wrong: return ", ".join(out + ["away 0"] * (k == 0) + ["stop"])
    return ", ".join(out + ["start"])

# ---- the console ----

def console(question):
    out, open_line = [], False
    for time, text in re.findall(r'(\d+\.\d+):"((?:[^"\\]|\\.)*)"', question[0]):
        for b in text.encode("ascii").decode("unicode_escape").encode("latin-1"):
            if b == 13: continue
            if not open_line: out.append("%9.3f  " % float(time)); open_line = True
            if b == 10: open_line = False
            else: out[-1] += chr(b) if 32 <= b < 127 or b == 9 else "<%02x>" % b
    return " ".join('"%s"' % x.replace("\\", "\\\\").replace('"', '\\"').replace("\t", "\\t") for x in out)

def new(question):
    name = question[0]
    if NAME.fullmatch(name) and name not in DEVICES: return "ok"
    better = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_") or "blink"
    return "refused " + (better if better[0].isalpha() and better not in DEVICES else "my_" + better)

def answer(line):
    kind, rest = line.split(" ", 1)
    question = [x.strip() for x in (re.split(r"(?:^| )\|(?: |$)", rest) if kind in ("project", "board") else [rest])]
    try: return {"project": project, "board": board, "flash": flash, "console": console, "new": new}[kind](question)
    except Refused as r: return r.args[0]

def main(args):
    if args[:1] == ["-e"]: print(answer(args[1])); return 0
    check, bad, count = args[0] == "--check", 0, 0
    for raw in open(args[-1], encoding="ascii"):
        line, _, want = raw.rstrip("\n").partition(" => ")
        if not line or line.startswith("#"): continue
        got, count = answer(line), count + 1
        if not check: print(line, "=>", got)
        elif got != want: bad += 1; print("DIFFERENT  %s\n  file     %s\n  program  %s" % (line, want, got))
    if check: print("%d lines, %d differ" % (count, bad))
    return bad > 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
