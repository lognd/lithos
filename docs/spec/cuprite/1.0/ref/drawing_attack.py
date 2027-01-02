#!/usr/bin/env python3
"""The opponent of drawing.py. For references it keeps the whole history of a board and its branches and asks whether any number moved or came twice.
For values it goes the other way: from a number to every way in which people write it, and for other texts it reads letter by letter. For names
it asks whether they are legal, all different, and the same the second time.

usage: python3 -I drawing_attack.py <cases> <seed>      random cases, each of the three kinds so often
       python3 -I drawing_attack.py --wrong             each wrong version against drawing.txt and random cases
"""
import os
import random
import re
import sys
from fractions import Fraction as F

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drawing                                                                  # noqa: E402

WRONG = [
    ("the number of a part that is gone is given again", "max(used, default=0) + 1", "min(set(range(1, 99)) - {int(r[len(letter):]) for r, q in rows.items() if q in here and r.startswith(letter) and r[len(letter):].isdigit()})"),
    ("the numbers of all letters are counted together", 're.fullmatch(letter + "([0-9]+)", r)', 're.fullmatch("[A-Z]+([0-9]+)", r)'),
    ("the number that a part had before a line named it is free", 'rows.update({r: "-" for r, q in rows.items() if q == p})', "rows = {r: q for r, q in rows.items() if q != p}"),
    ("the list goes before the board file", "rows.update({ref: p for p, ref in wish})", "rows.update({ref: p for p, ref in wish if p not in mine0})"),
    ("two parts may be given one number by hand", "[r for _, r in wish].count(ref) > 1 or", "False or"),
    ("a number may be taken from a part that is there", "if owner != p and owner in here and owner not in dict(wish):", "if False:"),
    ("the number of a part that is gone cannot be taken by hand", "if owner != p and owner in here and", 'if owner != p and owner != "-" and'),
    ("parts are numbered anew at each export", "if p not in rows.values():", "if p not in dict(wish):"),
    ("one number in two branches is not seen", "for k in (0, 1):", "for k in (1,):"),
    ("one part with two numbers from two branches is not seen", "for k in (0, 1):", "for k in (0,):"),
    ("m is mega on a resistor", "* MILLI[m[2]]", '* MILLI[m[2].replace("m", "M") if kind == "R" else m[2]]'),
    ("a multiplier in the middle is not read", ' or re.fullmatch("([0-9]+)([%s])([0-9]+)%s" % (SIGN[kind], unit), w)', ""),
    ("4k7 is 47k", '("." + m[3] if', '(m[3] if'),
    ("a bare number on a capacitor is farad", 'if not m or kind != "R" and not m[2]:', "if not m:"),
    ("a text that cannot be read is zero", '            if not m or', '            if not m:\n                return "0 0"\n            if not m or'),
    ("a word that nobody knows is passed over", 'elif w not in SIZES and not re.fullmatch("[XYZ][4-8][PRSTUV]|C0G|NP0", w):', "elif False:"),
    ("the micro sign has one form", '.replace("\\u03bc", "u")', ""),
    ("a stated tolerance is not used", "t = tolerance if tolerance is not None else", "t = "),
    ("a capacitor without a tolerance has 5 percent", 'F(5 if kind == "R" else 20, 100)', "F(5, 100)"),
    ("nobody is told that a tolerance is assumed", '" assumed" * (tolerance is None and lo > 0)', '""'),
    ("two names of KiCad may become one", "while x in out or k > 1 and x in want:", "while False:"),
    ("a name that is made new may be one that comes later", "while x in out or k > 1 and x in want:", "while x in out:"),
    ("a name may begin with a digit", 'want.append("n" + n if not re.match("[a-z]", n) else n)', "want.append(n)"),
    ("plus and minus in front are the same", 're.sub("^-", "m", ', 're.sub("^-", "p", '),
]
TEN = {"p": -12, "n": -9, "u": -6, "m": -3, "k": 3, "K": 3, "M": 6}


def history(r, judge):
    """a board that lives: parts come, go and get other names, lines are written, a branch goes its own way and comes back"""
    log, rows, parts, fixed, given = [], [], [], {}, {}                         # given: every number that anybody ever saw -> its part
    for _ in range(r.randint(2, 7)):
        fixed, by_hand = {p: x for p, x in fixed.items() if r.random() < 0.7}, {}
        for _ in range(r.randint(0, 3)):
            k = r.random()
            if k < 0.5 or not parts:
                parts.insert(r.randint(0, len(parts)), (r.choice("abcdefgh") + str(r.randint(1, 3)), r.choice(["R", "R", "C", "D"])))
                parts = list({p: (p, x) for p, x in reversed(parts)}.values())[::-1]
            elif k < 0.75:
                parts.pop(r.randrange(len(parts)))
            else:
                by_hand[r.choice(parts)[0]] = r.choice(["R", "C"]) + str(r.randint(1, 6))
        here = [p for p, _ in parts]
        fixed = {p: x for p, x in {**fixed, **by_hand}.items() if p in here}
        ask = "refs %s | %s | %s" % (" ".join(rows), " ".join("%s:%s" % x for x in parts), " ".join("%s=%s" % x for x in fixed.items()))
        got, before = judge(ask), dict(x.split(":") for x in rows)
        now = {q: x for x, q in before.items() if q in here}
        clash = len(set(fixed.values())) < len(fixed) or any(before.get(x) in here and before.get(x) not in (p, *fixed) for p, x in fixed.items())
        if clash != got.startswith("C53120"):
            return ask, got, "a clash" if clash else "no clash"
        if clash:
            fixed = {}
            continue
        mine, new = [x.split() for x in got.split("|")]
        mine = dict(x.split("=") for x in mine)
        table = [x.split(":") for x in new]
        if list(mine) != here or len(set(mine.values())) < len(mine) or len({x for x, _ in table}) < len(table) or {x for x in before} - {x for x, _ in table}:
            return ask, got, "a number twice, or one forgotten"
        for p, letter in parts:
            if mine[p] != fixed.get(p, now.get(p, mine[p])):
                return ask, got, "a reference moved: " + p
            if p not in fixed and p not in now and (not re.fullmatch(letter + "[0-9]+", mine[p]) or mine[p] in given or any(
                    int(x[1:]) >= int(mine[p][1:]) for x in [*given, *fixed.values()] if x[0] == letter) or
                    mine[p] != letter + "1" and letter + str(int(mine[p][1:]) - 1) not in [x for x, _ in table]):
                return ask, got, "not the next number: " + p
            if [q for x, q in table if x == mine[p]] != [p]:
                return ask, got, "the list says something else"
        given.update({x: p for p, x in mine.items()})
        log.append(list(new))
        if len(log) > 1 and r.random() < 0.3:                                   # two branches begin with one list and both export
            a, b = [judge("refs %s | %s | " % (" ".join(new), " ".join(here[k] + ":" + parts[k][1] for k in range(len(here))) + " " + more)).split(" | ")
                    for more in r.choice([("x1:R", "x2:R"), ("x1:R", "x1:R"), ("x1:R", "x2:C"), ("x1:R x2:C", "x1:C"), ("x1:R x2:R", "x2:R"), ("x1:R", "x1:C")])]
            a, b = a[1].split(), b[1].split()
            got = judge("join %s | %s" % (" ".join(a), " ".join(b)))
            both = [x.split(":") for x in {*a, *b}]
            twice = any(len({x[k] for x in both if x[k] != "-"}) < len([x for x in both if x[k] != "-"]) for k in (0, 1))
            if twice != got.startswith("C53120") or not twice and {*got.split()} != {*a, *b}:
                return "join %s | %s" % (" ".join(a), " ".join(b)), got, "two branches: %s" % twice
        rows = list(new)
    return None


def spell(r, kind):
    """a number and one of the ways to write it"""
    digits, sign = r.choice([1, 2, 3, 10, 22, 47, 68, 100, 150, 330, 470, 999]), r.choice({"R": ["", "R", "k", "K", "M", "m"], "C": "pnum", "L": "num"}[kind])
    after = r.randint(1, 9)
    form = r.choice(["plain", "point", "middle"] if sign else ["plain", "point"])
    text = {"plain": "%d%s" % (digits, sign), "point": "%d.%d%s" % (digits, after, sign), "middle": "%d%s%d" % (digits, sign, after)}[form]
    x = (F(digits) + (F(after, 10) if form != "plain" else 0)) * F(10) ** TEN.get(sign, 0)
    text = text.replace("u", r.choice(["u", "\u00b5", "\u03bc"])) + r.choice(["", {"R": r.choice(["ohm", "\u03a9", "\u2126"]), "C": "F", "L": "H"}[kind]])
    more, t, v = [], None, None
    if r.random() < 0.5:
        t = r.choice(["1", "5", "0.1", "10"])
        more.append(t + "%")
    if r.random() < 0.4:
        v = r.choice(["16", "6.3", "50"])
        more.append(v + "V")
    more += [w for w in ["0402", "X7R", "C0G"] if r.random() < 0.15]
    r.shuffle(more)
    d = F(t) / 100 if t else F(5 if kind == "R" else 20, 100)
    return " ".join([text] + more), "%g %g%s%s" % (x * (1 - d), x * (1 + d), " %gV" % F(v) if v else "", "" if t else " assumed")


def slow(kind, text):
    """a text letter by letter: None if nobody can read its first word"""
    w, seen, point, scale, got = text.split()[0] if text.split() else "", "", 0, None, 0
    for end in {"R": ["ohm"], "C": ["F"], "L": ["H"]}[kind]:
        w = w[:-len(end)] if w.endswith(end) else w
    for c in w:
        if c.isdigit():
            if scale is not None and point != 1:
                return None
            got, seen, point = got * 10 + int(c), seen + ("d" if point == 0 else "e"), point
        elif c == "." and "d" in seen and point == 0 and scale is None:
            point, seen = 2, seen + "."
        elif c in {"R": "mRkKM", "C": "pnum", "L": "num"}[kind] and seen and seen[-1] in "de" and scale is None:
            scale, seen, point = TEN.get(c, 0), seen + "s", 1 if point == 0 else 3
        else:
            return None
    after = seen.count("e")
    if not seen or seen[-1] == "." or kind != "R" and scale is None or kind != "R" and got == 0:
        return None
    return F(got) * F(10) ** ((scale or 0) - after)


def same(x, a):
    """could the name x of KiCad become a, seen without what stands in front of its first letter or digit?"""
    x, a = ["".join(c if c.isalnum() else "_" for c in w.lower()).lstrip("_") for w in (x, a)]
    return a.endswith(x) and len(a) - len(x) < 4


def trial(r, judge):
    """one case of each kind; what is wrong, or None"""
    bad = history(r, judge)
    if bad:
        return bad
    kind = r.choice("RCL")
    text, want = spell(r, kind)
    if judge("value %s %s" % (kind, text)) != want:
        return text, judge("value %s %s" % (kind, text)), want
    text = "".join(r.choice("0147.RkKmMunpFH%V") for _ in range(r.randint(1, 6)))
    got, x = judge("value %s %s" % (kind, text)), slow(kind, text)
    d = F(5 if kind == "R" else 20, 100)
    want = "unreadable" if x is None else "%g %g%s" % (x * (1 - d), x * (1 + d), " assumed" * (x > 0))
    if got != want:
        return kind + " " + text, got, want
    got, text = judge("value %s 10%s %s" % (kind, "k" if kind == "R" else "u", text)), text
    if got != "unreadable" and not re.fullmatch(r"[0-9.]+[%V]", text):
        return "10k " + text, got, "unreadable"
    pool = ["a", "A", "/a", "a_2", "A_2", "a_3", "+a", "-a", "pa", "1", "n1", "a_2_2"]
    some = list(dict.fromkeys(r.choice(pool) if r.random() < 0.5 else "".join(r.choice("+-/Aa1_.b2") for _ in range(r.randint(1, 4))) for _ in range(r.randint(2, 6))))
    got = judge("names " + " ".join(some)).split()
    if len(got) != len(some) or len(set(got)) < len(got) or not all(re.fullmatch("[a-z][a-z0-9_]*", n) for n in got) or judge("names " + " ".join(got)).split() != got:
        return some, got, "illegal, twice, or not the same the second time"
    for a, b in zip(some, got):                                                 # a good name stays; a sign in front is heard
        if re.fullmatch("[a-z][a-z0-9_]*", a) and b != a and not any(x != a and same(x, a) for x in some) or a[0] in "+-" and b[0] != {"+": "p", "-": "m"}[a[0]]:
            return some, got, "%s became %s" % (a, b)
    return None


def version(old, new):
    text = open(os.path.join(HERE, "drawing.py"), encoding="utf-8").read()
    assert text.count(old) == 1, (text.count(old), old)
    text = text.replace(old, new).replace("    for p, ref in wish:                                              # a line", "    mine0 = set(rows.values())\n    for p, ref in wish:  # a line")
    space = {"__name__": "wrong"}
    exec(compile(text, "wrong", "exec"), space)

    def answer(line):
        try:
            return space["answer"](line)
        except Exception as e:
            return "crash " + repr(e)
    return answer


def main():
    if "--wrong" in sys.argv:
        lines, unseen = [x.split(" => ") for x in re.sub(r"\\u([0-9a-f]{4})", lambda m: chr(int(m[1], 16)), open(os.path.join(HERE, "drawing.txt"), encoding="utf-8").read()).splitlines() if x and x[0] != "#"], 0
        for k, (name, old, new) in enumerate(WRONG):
            judge = version(old, new)
            seen = sum(judge(a) != b for a, b in lines)
            shown = next((c for c in range(4000) if trial(random.Random("w %d" % c), judge)), None)
            unseen += seen < 5 or shown is None
            print("%2d %s: %d lines, %s" % (k, name, seen, "shown by case %d" % shown if shown is not None else "NOT SHOWN"))
        print("%d wrong versions, %d not seen" % (len(WRONG), unseen))
        return
    n, seed, bad = int(sys.argv[1]), sys.argv[2], 0
    for c in range(n):
        x = trial(random.Random("%s %d" % (seed, c)), drawing.answer)
        if x:
            bad += 1
            if bad < 6:
                print("DIFFERS", c, *x, sep="\n  ")
    print("seed %s: %d cases, %d differ" % (seed, n, bad))


if __name__ == "__main__":
    main()
