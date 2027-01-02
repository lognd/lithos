#!/usr/bin/env python3
"""The attack on the reference of chapter 18: random builds, judged by both programs, and the rules as properties.
Python 3, standard library only.

usage: python3 -I evidence_attack.py [--seed s] [--builds n] [--rules n]
  --builds n   n random builds: evidence.py and evidence_worlds.py must print the same line for each
  --rules n    each rule R1 to R12 on n random builds: the build is changed in a way that the rule speaks about, and the
               answers of evidence.py before and after are compared
"""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import evidence
import evidence_worlds

DAYS = ["2027-06-14", "2027-06-15", "2027-06-30", "2027-07-01", "2027-07-31"]
ENDS = DAYS + ["2027-05", "2027-06", "2027-07", "2028-01"]
SURE = ["exact", "limit"]                              # spelled here again, so that a mistake in the reference is seen
UNSURE = ["typical", "estimated", "measured", "fitted", "written"]


def line(word, *words, **keys):
    return [[word] + [w for w in words if w], {k: v for k, v in keys.items() if v}]


def text(build):
    return "\n".join(" ".join(w + ["%s=%s" % (k, ",".join(v) if isinstance(v, list) else v) for k, v in ks.items()]) for w, ks in build)


def random_build(r, release=None):
    """a list of lines.  `mess`: how often something is missing, broken or old; without it hardly any release would go out"""
    mess = r.choice([0.02, 0.08, 0.25, 0.5])
    bad = lambda f=1.0: r.random() < mess * f
    numbers = ["n%d" % i for i in range(r.randint(1, 4))]
    names = r.choice([["a", "b", "c"], ["a", "b", "c"], ["a/x", "a/y", "b"], ["a", "b/x", "b/y"]])[:r.randint(1, 3)]
    build = [None]
    for i, n in enumerate(numbers):
        if bad(0.4):
            continue                                   # a number that nobody wrote down
        if i and r.random() < 0.3:
            pool = numbers if bad(0.5) else numbers[:i]
            build.append(line("number", n, **{"from": r.sample(pool, r.randint(1, min(2, len(pool))))}))
        elif r.random() < 0.25:
            build.append(line("number", n, "assumed", until=r.choice(ENDS), by=r.choice(["", "", "std.motor"])))
        else:
            kind = "missing" if bad(0.3) else r.choice(SURE + SURE + UNSURE + [""])
            pool = numbers if bad(0.5) else numbers[:i]
            build.append(line("number", n, kind, under=r.sample(pool, 1) if pool and kind in SURE and r.random() < 0.3 else []))
    tests = [("t", "sim"), ("v", "sim"), ("u", "board"), ("up", "sim" if bad(0.3) else "board"), ("up2", "board")]
    texts = {}
    for t, place in tests:
        if t == "up" or r.random() < (0.7 if t in "tu" else 0.3):
            texts[t] = r.choice(["", "T1"])
            build.append(line("test", t, place, text=texts[t]))
    rules, facts, policy = {}, 0, r.choice([[], ["p"], ["q"], ["p", "q"]])
    for i, name in enumerate(names):
        rule = r.choice(["p", "q"])
        rules.setdefault(rule, set()).add(name.split("/")[0])
        answer, lacks = "yes", []
        if r.random() < 0.25:
            answer = ""
        elif bad(0.6) or rule in policy and r.random() < 0.1:
            answer = "no"
        elif bad(1.0) and facts < 2:
            answer, lacks = "", r.sample(["f", "g"], r.randint(1, 2 - facts))
            facts += len(lacks)
        rests = [x for x in names[:i] if r.random() < 0.4] + ([r.choice(names)] if bad(0.2) else [])
        build.append(line("row", name, rule, answer, lacks=lacks, reads=[n for n in numbers if r.random() < 0.4], rests=sorted(set(rests)),
                          when="" if rule in policy else r.choice(["", "", "comes", "unknown", "never" if bad() else "unknown", "off" if r.random() < 0.3 else ""]),
                          test=r.choice(["t", "u", "", "nobody" if bad(0.3) else "t", "t,u", "t,v"]), by=r.choice(["", "", "std.motor"])))
        if answer == "no" and r.random() < 0.6:
            build.append(line("waive", name, "broken", until=r.choice(ENDS)))
    if not bad(0.2):
        build.append(line("row", "bench", "bench", test="" if bad(0.3) else "up"))
        if "up2" in texts and r.random() < 0.8:
            build.append(line("row", "bench2", "bench", test="up2"))
            build.append(line("rule", "bench", "2" if r.random() < 0.8 else "1"))
    day = r.choice(DAYS)
    for t, place in tests:
        for _ in range(r.choice([0, 1, 1, 1, 2, 3]) if t[:2] != "up" else 0 if bad() else 1 if not bad() else 2):
            result = "fail" if bad(0.7) else "absent" if bad(0.7) else "pass"
            build.append(line("run", t, result, "aside" if r.random() < (0.6 if result == "fail" else 0.04) else "", image=r.choice(["", "I1", "I0" if bad() else ""]),
                              netlist=r.choice(["", "N1", "N0" if bad() else ""]), text="T0" if bad(0.5) else texts.get(t, ""),
                              day="" if place == "sim" or r.random() < 0.5 else r.choice(DAYS) if r.random() < 0.2 else min(day, r.choice(DAYS))))
        if t == "up" and r.random() < 0.15 + mess / 4:     # the policy does without a board
            build.append(line("waive", r.choice(["bench", "bench,bench2"]) if "bench2" in [w[1] for w, _ in build[1:]] else "bench", "broken", until=r.choice(ENDS)))
    if r.random() < 0.15:                              # a record of a test that has another name today
        build.append(line("run", "old", r.choice(["fail", "fail", "pass"]), r.choice(["", "", "aside"]), image=r.choice(["", "", "I0"]),
                          netlist=r.choice(["", "", "N0"]), text=r.choice(["", "T1"]), day=r.choice(["", r.choice(DAYS)])))
    left = [t for t, place in tests if t in texts and place == "sim"]
    for t in left:
        if r.random() < 0.15 + mess / 2:
            both = sorted({t, r.choice(left)}) + (["nobody"] if bad(0.05) else [])
            build.append(line("skip", ",".join(both), until=r.choice(ENDS), by=r.choice(["", "", "std.motor"])))
    for name in names + ["bench"] + r.choice([[], ["u"]]):
        for _ in range(r.choice([0, 0, 1, 1, 2]) if r.random() < 0.3 + mess else 0):
            whats = r.sample(["f", "g", "broken", "broken", r.choice(numbers)], r.choice([1, 1, 2, 3]))
            at = ",".join(sorted({"ghost" if bad(0.1) else name, r.choice(names)}))
            build.append(line("waive", at, ",".join(whats), until=r.choice(ENDS), by=r.choice(["", "", "std.motor"])))
    for rule, things in rules.items():
        build.append(line("rule", rule, "-" if bad(0.15) else str(len(things) + bad(0.15)), "policy" if rule in policy else ""))
    release = r.random() < 0.7 if release is None else release
    many = str(r.choice([0, 1, 2, 9, 9, 9, 9]))
    head = line("release", day, waivers=many) if release else line("build", waivers=many)
    head[1].update(image="I1", netlist="N1")
    build[0] = head
    body = build[1:]
    keep = [x for x in body if x[0][0] == "row"]       # rows stand in their order, all other lines anywhere
    r.shuffle(body)
    rows = iter(keep)
    return [head] + [next(rows) if x[0][0] == "row" else x for x in body]


def judged(build):
    b = evidence.read(text(build))[0][0]
    b.judge()
    return b


def compare(r):
    """None, or the build on which the two programs differ"""
    build = random_build(r)
    one, two = judged(build).text(), evidence_worlds.judge(text(build).split("\n"))
    return None if one == two else (text(build), one, two)


# -------------------------------------------------------------------- the rules as properties

GOOD = ("proved", "tested", "assumed")
FAR = "2099-12"
of = lambda build, word: [x for x in build if x[0][0] == word]
copy = lambda build: [[list(w), dict(k)] for w, k in build]
tests_of = lambda row: [t for t in row[1].get("test", "").split(",") if t]
names_of = lambda x: x[0][1].split(",")


def going_out(r):
    """a release that nothing stops, with room for more waivers"""
    while True:
        b = random_build(r, True)
        b[0][1]["waivers"] = "99"
        if not judged(b).refused:
            return b


def valid_run(build, test, result, **keys):
    """a run of this test that is made with everything of today"""
    texts = [k.get("text", "") for w, k in of(build, "test") if w[1] == test]
    return line("run", test, result, text=texts[0] if texts else "", **keys)


def r1(r):
    """a run never proves"""
    b = random_build(r)
    for x in of(b, "row"):
        x[0] = [w for w in x[0] if w != "yes"]
        b += [valid_run(b, t, "pass") for t in tests_of(x)]
    return "proved" not in judged(b).states.values()


def r2(r):
    """what is missing never helps, and the word of a rule, a row or a number that is needed stops a release when it is gone"""
    b = random_build(r)
    b[0][1]["waivers"] = "99"
    against = {w[1] for w, _ in of(b, "run") if "fail" in w} | set(judged(b).younger)      # runs that speak against it: without them it can go out
    against |= {w[1] for w, _ in of(b, "test")} - {t for x in of(b, "row") if x[0][2] == "bench" for t in tests_of(x)}       # and a test takes its own row with it
    can = [x for x in b if x[0][0] == "number" or x[0][0] == "row" and "yes" in x[0] or x[0][0] in ("run", "test") and x[0][1] not in against]
    if can:
        c, x = copy(b), r.choice(can)
        c[b.index(x)] = [[w for w in x[0] if w != "yes"], x[1]] if x[0][0] == "row" else line("rule", "nothing", "0")
        one, two = judged(b), judged(c)
        if [n for n in two.states if two.states[n] in GOOD and one.states[n] not in GOOD] or one.refused and not two.refused:
            return False
    b = going_out(r)
    x = r.choice(of(b, "rule") + of(b, "row"))
    if x[0][0] == "rule":
        gone = [y for y in b if y is not x] + [line("rule", x[0][1], "-")]
    else:                                              # with the row all that is said about it goes, the count of its rule stays
        gone = [y for y in b if y is not x and not (y[0][0] == "waive" and x[0][1] in names_of(y))]
        said = [w[2] for w, _ in of(b, "rule") if w[1] == x[0][2]] or ["1"]
        things = lambda rows: len({y[0][1].split("/")[0] for y in rows if y[0][2] == x[0][2]})
        gone = [y for y in gone if y[0][0] != "row" or y[0][1].split("/")[0] != x[0][1].split("/")[0]]        # and all other rows about this thing
        gone += [line("row", "gone%d" % k, x[0][2]) for k in range(things(of(b, "row")) - int(said[0]))]
    if not judged(gone).refused:
        return False
    checked = [(x, n) for x in of(b, "row") if "yes" in x[0] and x[1].get("when") != "off" and not tests_of(x) for n in x[1].get("reads", "")]
    if checked:
        x, n = r.choice(checked)
        gone = [y for y in b if not (y[0][0] == "number" and y[0][1] == n)]
        state = judged(gone).states[x[0][1]]
        return state == "open" and bool(judged(gone).refused) or state == "loosened" and judged(gone).states[x[0][1]] not in GOOD
    return True


def r3(r):
    """more good evidence never refuses what went out"""
    c = going_out(r)
    for _ in range(r.randint(1, 4)):
        x, now = r.choice(c[1:]), judged(c)
        if x[0][0] == "number" and "from" not in x[1]:
            x[0][2:] = [r.choice(SURE)]
            x[1].pop("until", None)
        elif x[0][0] == "row" and x[0][2] != "bench":
            there = all(k != "none" for n in x[1].get("reads", []) for k in now.under(n).values()) and all(q in now.carries for q in x[1].get("rests", []))
            if "no" in x[0]:
                x[0][3] = "yes" if there else "no"     # the entry of the policy is kept now
            elif x[1].get("lacks"):
                x[1]["lacks"] = x[1]["lacks"][1:]      # one fact more is there
            elif x[1].get("when") == "unknown" and r.random() < 0.5:
                x[1]["when"] = "comes"
            elif "yes" not in x[0] and there:          # a check learned to answer
                x[0].insert(3, "yes")
            if not x[1].get("lacks") and "lacks" in x[1]:
                del x[1]["lacks"]
                x[0].insert(3, "yes")
        elif x[0][0] == "test":
            c.append(valid_run(c, x[0][1], "pass"))
    return not judged(c).refused


def r4(r):
    """a run that failed refuses the release, whatever a waiver says; on the real board it can be explained, and that counts as one"""
    b = random_build(r, True)
    places = {w[1]: w[2] for w, _ in of(b, "test")}
    can = [(x, t) for x in of(b, "row") for t in tests_of(x) if t in places and (x[0][2] != "bench" or places[t] == "board")]
    if not can:
        return True
    x, test = r.choice(can)
    b += [line("waive", x[0][1], "f,g,broken", until=FAR), line("skip", test if places[test] == "sim" else "nobody", until=FAR)]
    b[0][1]["waivers"] = "99"
    one, two = judged(b), judged(b + [valid_run(b, test, "fail")])
    three = judged(b + [[valid_run(b, test, "fail")[0] + ["aside"], valid_run(b, test, "fail")[1]]])
    explained = three.states == one.states and three.count == one.count + 1 if places[test] == "board" else three.states == two.states and three.count == one.count
    return two.states[x[0][1]] == "failed" and x[0][1] in two.refused and explained


def r5(r):
    """after its end a waiver is none in a release, on its last day it still is one; a normal build knows no day"""
    b = random_build(r)
    c = copy(b)
    if b[0][0][0] != "release":
        for x in c:
            if "until" in x[1]:
                x[1]["until"] = r.choice(ENDS)
        one, two = judged(b), judged(c)
        return (one.states, one.unused, one.refused) == (two.states, two.unused, two.refused)
    day = b[0][0][1]
    past = [x for x in c if "until" in x[1] and (x[1]["until"] + "-31")[:10] < day]
    if judged([line("number", x[0][1], "missing") if x in past else x for x in c if x not in past or x[0][0] == "number"]).states != judged(b).states:
        return False
    for x in c:
        if "until" in x[1] and x not in past:
            x[1]["until"] = r.choice([day, day[:7], FAR])
    return judged(c).states == judged(b).states


def r6(r):
    """a sentence is good only if its case comes: never open to a waiver where it never comes, and to be shown where nobody knows"""
    b = random_build(r)
    x = r.choice(of(b, "row")[:3])
    if x[0][2] == "bench" or "no" in x[0] or x[0][2] in [w[1] for w, _ in of(b, "rule") if "policy" in w]:
        return True
    x[1]["when"] = "never"
    more = [valid_run(b, t, "pass") for t in tests_of(x)] + [line("waive", x[0][1], "f,g,broken", until=FAR)] + [line("skip", w[1], until=FAR) for w, _ in of(b, "test") if w[2] == "sim"]
    if judged(b + (more if r.random() < 0.5 else [])).states[x[0][1]] in GOOD:
        return False
    x[1]["when"] = "unknown"
    b = [y for y in b if y[0][0] not in ("run", "skip")] + [valid_run(b, t, "absent") for t in tests_of(x)]
    return judged(b).states[x[0][1]] == "open"


def r7(r):
    """a run speaks only about the image, the netlist and the text that it was made with"""
    b = random_build(r)
    c, d = copy(b), [x for x in copy(b) if x[0][0] != "run"]
    what = r.choice(["image", "netlist", "text"])
    if what == "text":
        for x in of(c, "test"):
            x[1]["text"] = "T9"
    for x in of(c, "run"):
        x[1][what] = x[1].get(what, "before")
    if what != "text":
        c[0][1][what] = "other"
    one, two = judged(c), judged(d)
    return one.states == two.states and one.count == two.count and one.refused == two.refused


def r8(r):
    """the state of a row depends on itself and on the rows that it rests on"""
    b = random_build(r)
    rows = of(b, "row")
    x = r.choice(rows)
    cone, grown = {x[0][1]}, None
    while grown != cone:
        grown = set(cone)
        cone |= {q for w, k in rows if w[1] in cone for q in k.get("rests", [])}
    c = [y for y in copy(b) if not (y[0][0] in ("row", "waive") and not set(names_of(y)) & cone and r.random() < 0.7)]
    return judged(c).states[x[0][1]] == judged(b).states[x[0][1]]


def r9(r):
    """a waiver covers what it names at the rows that it names, and nothing else"""
    b = random_build(r)
    numbers, policy = [w[1] for w, _ in of(b, "number")], {w[1] for w, _ in of(b, "rule") if "policy" in w}
    rows, what = of(b, "row"), r.choice(["f", "g", "broken", "broken"] + numbers[:1])
    x, y = r.choice(rows), r.choice(rows)
    before, after = judged(b), judged(b + [line("waive", x[0][1], what, until=FAR)])
    changed = [n for n in before.states if before.states[n] != after.states[n]]
    if what == "broken" and before.states[x[0][1]] == "assumed" and after.states[x[0][1]] == "loosened":
        on = {x[0][1]}                                 # an entry that a waiver covered is loosened now: what rests on it is open
        for w, k in rows:
            on |= {w[1]} if on & set(k.get("rests", [])) else set()
        return x[0][2] in policy | {"bench"} and any(w.startswith("waived: ") for w in before.why[x[0][1]]) and all(n in on and after.states[n] in ("open", "loosened") and (after.states[n] == "open" or any(n in v[1].split(",") for v, _ in of(b, "waive"))) for n in changed if n != x[0][1])
    if [n for n in changed if before.states[n] in GOOD] or changed and x[0][1] not in changed:
        return False                                   # what is good stays, and others change only because they rest on this one
    if after.states[x[0][1]] == "loosened" and x[0][1] in changed:
        return what == "broken" and x[0][2] in policy | {"bench"} and changed == [x[0][1]] and "a run failed" not in before.why[x[0][1]]
    if changed and (what in numbers or not before.why[x[0][1]] <= {what} or before.states[x[0][1]] == "failed" and x[0][2] not in policy):
        return False                                   # a number, something else that is missing, or a limit that is broken
    both = judged(b + [line("waive", "%s,%s" % (x[0][1], y[0][1]), what, until=FAR)]) if x is not y else after
    each = judged(b + [line("waive", z[0][1], what, until=FAR) for z in (x, y)])
    return both.states == each.states and bool(judged(b + [line("waive", "ghost", what, until=FAR)]).refused)


def r10(r):
    """every waiver counts one, wherever it stands and whether it is needed or not, and one more than admitted stops the build"""
    b = random_build(r)
    a, today = judged(b), b[0][1]
    mine = len(of(b, "waive")) + sum("assumed" in w for w, _ in of(b, "number")) + len(of(b, "skip"))
    places = {w[1]: (w[2], k.get("text", "")) for w, k in of(b, "test")}
    for w, k in of(b, "run"):
        if "aside" in w and w[1] in places and places[w[1]][0] == "board":
            mine += (k.get("image", today["image"]), k.get("netlist", today["netlist"]), k.get("text", places[w[1]][1])) == (today["image"], today["netlist"], places[w[1]][1])
    if a.count != mine or judged([[w, {x: y for x, y in k.items() if x != "by"}] for w, k in copy(b)]).text() != a.text():
        return False
    c = going_out(r)
    count = judged(c).count
    c[0][1]["waivers"] = str(count)
    d = copy(c)
    d[0][1]["waivers"] = str(count - 1)
    return not judged(c).refused and (count == 0 or bool(judged(d).refused))


def r11(r):
    """nothing is surer than what it rests on, and a run does not stand for a number, a fact or a row that is missing"""
    b = random_build(r)
    a = judged(b)
    kinds, parts = {w[1]: w[2] if len(w) > 2 else "" if k.get("from") else "written" for w, k in of(b, "number")}, {w[1]: k.get("from", k.get("under", [])) for w, k in of(b, "number")}
    def bottom(n, above=()):                           # the kinds of all numbers that this one hangs on, its conditions too
        return {"none"} if n in above or not kinds.get(n) and not parts.get(n) else {kinds[n]}.union(*[bottom(p, above + (n,)) for p in parts[n]]) - {""}
    above = set()
    for x in of(b, "row"):
        name, state = x[0][1], a.states[x[0][1]]
        under, rests = set().union(*[bottom(n) for n in x[1].get("reads", [])]), x[1].get("rests", [])
        if state == "proved" and (under - set(SURE) or [q for q in rests if q not in above or a.states[q] != "proved"]):
            return False
        carried = [q in above and (a.states[q] == "tested" or a.states[q] == "proved" or a.states[q] == "assumed" and "no" not in of_name(b, q)[0]) for q in rests]
        if (state == "assumed" and not tests_of(x) and "yes" in x[0] or state == "tested") and (under & {"none", "missing"} or not all(carried)):
            return False
        if state == "tested" and (x[1].get("lacks") or "yes" in x[0]):
            return False                               # a run stands for the run alone, and where a check answers it is printed beside it
        above.add(name)
    return True


def r12(r):
    """a normal build speaks for the days that it names: in between a release says what it says, and before the last record it is refused"""
    b = random_build(r, False)
    a = judged(b)
    if a.refused:
        return True
    good = not [n for n in a.states if a.states[n] in ("open", "failed")]
    since, until = (a.newest or ["2027-01-01"])[0], (a.first_end[0] + "-31")[:10] if a.first_end else "2099-12-31"
    on = lambda day: judged([line("release", day, **b[0][1])] + b[1:]).refused
    days = [d for d in DAYS + ["2027-05-01", "2028-06-01", since] if since <= d <= until]
    return all(bool(on(d)) != good for d in days) and (not a.newest or bool(on("2027-01-01")))


def of_name(b, name):
    return [x for x in of(b, "row") if x[0][1] == name][0]


RULES = [r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12]


def main():
    args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    if set(args) - {"--seed", "--builds", "--rules"} or len(sys.argv) % 2 == 0:
        sys.exit(__doc__)
    seed = int(args.get("--seed", 1))
    r, seen, bad = random.Random(seed), {}, 0
    for k in range(int(args.get("--builds", 0))):
        d = compare(r)
        if d:
            bad += 1
            if bad < 4:
                print("the two programs differ:\n%s\n  evidence: %s\n  worlds:   %s\n" % d)
        if k % 10 == 0:
            for word in judged(random_build(r)).text().split():
                word = word.split(":")[-1] if ":" in word else word if word in ("refused", "goes_out", "builds") else ""
                seen[word] = seen.get(word, 0) + 1
    if "--builds" in args:
        print("%s builds, %d differ; in every tenth: %s" % (args["--builds"], bad, ", ".join("%s %d" % x for x in sorted(seen.items()) if x[0])))
    for rule in RULES if "--rules" in args else []:
        broken = 0
        for _ in range(int(args["--rules"])):
            state = r.getstate()
            if not rule(r):
                broken += 1
                if broken < 3:                         # the first build that the rule made
                    r.setstate(state)
                    print("%s does not hold, for one with\n%s\n" % (rule.__name__.upper(), text(random_build(r))))
        bad += broken
        print("%-4s %s: %s builds, %d do not keep it" % (rule.__name__.upper(), rule.__doc__.split(":")[0].split(";")[0], args["--rules"], broken), flush=True)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
