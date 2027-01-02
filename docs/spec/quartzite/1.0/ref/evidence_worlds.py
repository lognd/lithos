#!/usr/bin/env python3
"""The second program for chapter 18.  It has no table of states: it looks at every world that the evidence leaves possible.
Python 3, standard library only.

usage: python3 -I evidence_worlds.py --check <file>      the same file and the same results as evidence.py

A world says of every number whether it is true, of every missing fact whether it does harm, and of every sentence two things:
`held`: a case of it comes in which it is true, `broke`: a case comes in which it is false.  A sentence is good in a world if it
held and never broke.  It is *grounded* there if its numbers are true, its missing facts do no harm and the rows that it rests on
are good.  Evidence takes worlds away:
  a promise is true where its conditions are, a sum where its parts are;
  a check that says yes: where the sentence is grounded it did not break;       a check that says no: it broke;
  a run that passed: where it is grounded it held, for the board of the run is made of the same numbers;       a run that failed: it broke;
  a run with another image, board or text speaks about another sentence, which no row of today has;
  the constants say that a sentence is not about this program: then no case of it comes.
What contradicts bad news is not believed.  What somebody answers for takes no world away: it is an assumption, or it takes the
demand of a rule of the policy away.  Then these words are looked for from the top:
  failed    it broke in every world that is left
  off       no case of it comes in any of them, and the constants say so
  proved    it is good in every world that is left
  assumed   it is good in every one of them in which the assumptions are true, and there is one
  tested    it held in every one of them; `assumed` too if one of the assumptions is a waiver of this row
  open      otherwise
Where somebody took the demand away, `failed` and `open` become `loosened`, but for a row that has failed without the demand too.
A set of worlds is one integer with a bit for each world; at most 18 things can be true or false.
"""
import sys
from functools import lru_cache


@lru_cache(maxsize=None)
def worlds(i, n):
    """of 2**n worlds those in which thing number i is true"""
    return ((1 << (1 << n)) - 1) // ((1 << (1 << i)) + 1) << (1 << i)


def parse(line):
    words = line.split("#")[0].split()
    return [w for w in words if "=" not in w], dict(w.split("=", 1) for w in words if "=" in w)


def day_of(text, last=31):
    """a day as three numbers; a month stands for its last day"""
    parts = [int(x) for x in text.split("-")]
    return tuple(parts + [last]) if len(parts) == 2 else tuple(parts)


def several(keys, key):
    return [x for x in keys.get(key, "").split(",") if x]


def judge(lines):
    lines = [parse(x) for x in lines]
    (head, given), lines = lines[0], lines[1:]
    release = head[0] == "release"
    in_force = lambda keys: not release or day_of(head[1]) <= day_of(keys["until"])
    of = lambda word: [(i, w, k) for i, (w, k) in enumerate(lines) if w[0] == word]
    places = {w[1]: (w[2], k.get("text")) for _, w, k in of("test")}
    rows = [(w, k) for _, w, k in of("row")]
    benched = {t for w, k in rows if w[2] == "bench" for t in several(k, "test") if places.get(t, ("sim",))[0] == "board"}
    rows += [(["row", t, "test"], {"test": t}) for t in places if t not in benched]         # what is run is told
    policy = {w[1] for _, w, k in of("rule") if "policy" in w} | {"bench"}
    answers = [(w[1].split(","), set(w[2].split(",")), i) for i, w, k in of("waive") if in_force(k)]
    left_out = [(w[1].split(","), i) for i, w, k in of("skip") if in_force(k)]

    # the things that can be true or false; what one row says about nothing but itself is looked at in worlds of its own
    alone = lambda w, k: not k.get("reads") and not k.get("rests") and not any(w[1] in several(x, "rests") for _, x in rows)
    numbers = {y for _, k in rows for y in several(k, "reads")} | {w[1] for _, w, _ in of("number")}
    numbers |= {y for _, _, k in of("number") for y in several(k, "from") + several(k, "under")}
    groups = [[x for x in rows if not alone(*x)]] + [[x] for x in rows if alone(*x)]
    words, needed, stops = {}, set(), []
    for group in groups:
        things = [("number", x) for x in sorted(numbers)] * (group is groups[0])
        things += [(what, w[1]) for w, k in group for what in ("held", "broke")] + [("harmless", w[1], f) for w, k in group for f in several(k, "lacks")]
        if len(things) > 18:
            raise OverflowError("too many worlds")
        look(group, {x: worlds(i, len(things)) for i, x in enumerate(things)}, (1 << (1 << len(things))) - 1,
             lines, given, in_force, places, policy, answers, left_out, words, needed, stops, release)
    words = {w[1]: words[w[1]] for w, _ in rows}

    rules = {w[1]: w[2] for _, w, k in of("rule")}
    if rules.get("bench") in (None, "0"):
        rules["bench"] = "1"
    for rule, n in rules.items():
        if n == "-" or len({w[1].partition("/")[0] for w, k in rows if w[2] == rule}) < int(n):
            words[rule + ".missing"] = "open"
            stops.append(rule + ".missing")
    parts, used = {w[1]: several(k, "from") + several(k, "under") for _, w, k in of("number")}, {x for w, k in rows for x in several(k, "reads")}
    while not used >= {p for x in used for p in parts.get(x, [])}:
        used |= {p for x in used for p in parts.get(x, [])}
    standing = of("waive") + [x for x in of("number") if "assumed" in x[1]] + of("skip")
    lists = {"unused": [], "ended": [], "nameless": []}
    there = {"waive": set(words), "number": {w[1] for _, w, _ in of("number")}, "skip": set(places)}
    for i, w, k in standing:
        for name in w[1].split(","):
            if not in_force(k):
                lists["ended"].append(name)
            elif name in there[w[0]] and (i, name) not in needed and not (w[0] == "number" and name in used):
                lists["unused"].append(name)
            if name not in there[w[0]]:
                lists["nameless"].append(name)
    lists["discarded"], old, late, days = [], set(), set(), set()
    for _, w, k in of("run"):
        if all(k.get(x, given.get(x)) == given.get(x) for x in ("image", "netlist")):
            place, text = places.get(w[1], ("board", None))
            if w[1] in places and k.get("text", text) == text:
                days |= {day_of(k["day"])} if k.get("day") else set()
                lists["discarded"] += [w[1]] if place == "board" and "aside" in w else []
                late |= {w[1]} if release and k.get("day") and day_of(k["day"]) > day_of(head[1]) else set()
            elif place == "board" and "fail" in w:
                old.add(w[1])
    lists["outdated"], lists["younger"] = sorted(old), sorted(late)
    lists["since"] = ["%d-%02d-%02d" % max(days)] if days and not release else []
    counts = [k for i, w, k in standing if any((i, n) in needed or w[0] == "number" and n in used for n in w[1].split(","))]
    lists["until"] = [] if release else sorted((k["until"] for k in counts), key=lambda x: (day_of(x), x))[:1]
    count = len(standing) + len(lists["discarded"])
    out = ["%s:%s" % x for x in words.items()] + ["waivers=%d" % count] + [a + "=" + ",".join(b) for a, b in lists.items() if b]
    bad = stops or lists["nameless"] or late or count > int(given.get("waivers", "0"))
    return " ".join(out + ["refused" if bad else "goes_out" if release else "builds"])


def look(rows, true, every, lines, given, in_force, places, policy, answers, left_out, words, needed, stops, release):
    """finds the word of each row of a group; `left`: the worlds that evidence leaves, `sure`: those in which all assumptions are true"""
    def both(sets):
        out = every
        for s in sets:
            out &= s
        return out

    left = sure = every
    for w, k in lines:
        if w[0] == "number" and ("number", w[1]) in true:
            it, below = true["number", w[1]], both(true["number", p] for p in several(k, "from") + several(k, "under"))
            if k.get("from") or w[2:] in (["exact"], ["limit"]):
                left &= every & ~below | it
            elif len(w) < 3 or w[2] != "missing" and (w[2] != "assumed" or in_force(k)):
                sure &= it
    for w, k in rows:
        name, rule, check = w[1], w[2], w[3] if len(w) > 3 else "facts are missing" if k.get("lacks") else ""
        held, broke = true["held", name], true["broke", name]
        good, tests = held & ~broke, [t for t in several(k, "test") if t in places and (rule != "bench" or places[t][0] == "board")]
        ground = lambda other: both([true["number", x] for x in several(k, "reads")] + [true["harmless", name, f] for f in several(k, "lacks")]
                                    + [true["held", r] & ~true["broke", r] if r in words else other for r in several(k, "rests")])
        grounded = ground(0)                           # what does not stand above is not good
        runs = []
        for x, y in lines:
            if x[0] == "run" and x[1] in tests and not ("aside" in x and places[x[1]][0] == "board"):
                made = (y.get("image", given.get("image")), y.get("netlist", given.get("netlist")), y.get("text", places[x[1]][1]))
                runs += [x[2]] if made == (given.get("image"), given.get("netlist"), places[x[1]][1]) else []

        def news(check, runs, start, grounded=grounded):
            """the worlds that are left of these when all this is known about the row; bad news first"""
            if check == "no" or "fail" in runs:
                return start & broke
            case = every & ~held & ~broke if k.get("when") in ("never", "off") else every if k.get("when") == "unknown" else held | broke
            start &= case & (every & ~(grounded & broke) if check else every)
            shown = start & (held | every & ~grounded) if "pass" in runs else start
            return shown if k.get("when") not in ("never", "off") else start      # a run cannot show what never comes

        def word(left, sure):
            if left & ~broke == 0:
                return "failed"
            if k.get("when") == "off" and left & (held | broke) == 0:
                return "off"
            if left & ~good == 0:
                return "proved"
            if left & sure and left & sure & ~good == 0:
                return "assumed"
            return "tested" if left & sure and left & sure & ~held == 0 else "open"

        before, left = left, news(check, runs, left)
        found = word(left, sure)
        mine = [(what, i) for at, what, i in answers if name in at]
        demand = [i for what, i in mine if "broken" in what and rule in policy]
        if demand and (check == "no" or found == "open"):
            needed |= {(i, name) for i in demand}
            check = "" if check == "no" else check     # without the demand of the rule
            found = "loosened" if word(news(check, runs, before), sure) != "failed" else found
        if found == "open":
            more = sure
            for what, i in mine:
                says = left & both(true["harmless", name, f] for f in several(k, "lacks") if f in what)
                if says != left:                       # it says something that the evidence does not say
                    needed.add((i, name))
                    more &= says
            # if all that the row rests on were good, would it have held?  If not, a run is missing, and a test that is left out stands for it
            hope = ground(every)
            if k.get("when") != "never" and news(check, runs, every, hope) & hope & ~held:
                out = [(i, t) for names, i in left_out for t in names if t in tests]
                needed |= set(out)
                more &= held | every & ~grounded if out else every
            if word(left, more) != "open":
                found, sure = "assumed", more & good
        elif found == "tested":
            sure &= good                               # a row above others: they take it as true
        words[name] = found
        if found == "open" and release or found == "failed" and (release or word(news(check, [], before), sure) == "failed"):
            stops.append(name)


def main():
    if len(sys.argv) != 3 or sys.argv[1] != "--check":
        sys.exit(__doc__)
    differ = builds = 0
    for block in open(sys.argv[2]).read().split("\n\n"):
        lines = [x for x in block.splitlines() if x.split("#")[0].strip()]
        want = [x.split("#")[0].strip()[1:].strip() for x in lines if x.startswith("=")]
        lines = [x for x in lines if not x.startswith("=")]
        if lines:
            builds += 1
            got = judge(lines)
            if want and " ".join(want[0].split()) != got:
                differ += 1
                print("build %d: %s\n   expected: %s" % (builds, got, want[0]))
    print("%d builds, %d differ" % (builds, differ))
    sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
