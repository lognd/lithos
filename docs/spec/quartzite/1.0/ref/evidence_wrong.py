#!/usr/bin/env python3
"""Wrong versions of evidence.py: each has one plausible mistake, and each must be seen by the vectors and by the second program.
usage: python3 -I evidence_wrong.py <vectors> <random builds for each> <random builds for each of the rules R1 to R12> [k/n]
       k/n: only the k-th of n parts of the list
A line says how many vectors and how many random builds see the mistake, and which of these rules notice it by themselves."""
import os
import random
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import evidence_attack

WRONG = [
    # numbers
    ('a typical number is sure', 'SURE = ("exact", "limit")', 'SURE = ("exact", "limit", "typical")'),
    ('an estimate is sure', 'SURE = ("exact", "limit")', 'SURE = ("exact", "limit", "estimated")'),
    ('a measured number is sure', 'SURE = ("exact", "limit")', 'SURE = ("exact", "limit", "measured")'),
    ('a fitted number is sure', 'SURE = ("exact", "limit")', 'SURE = ("exact", "limit", "fitted")'),
    ('a written number is sure', 'SURE = ("exact", "limit")', 'SURE = ("exact", "limit", "written")'),
    ('a computed number is always sure', '        if x.all("from"):\n            return parts\n', '        if x.all("from"):\n            return {name: "sure"}\n'),
    ('a computed number is as sure as its first part', 'for n in x.all("from") + x.all("under") for', 'for n in x.all("from")[:1] + x.all("under") for'),
    ('a number that nobody wrote down is taken as unsure', '            return {name: "none"}', '            return {name: "unsure"}'),
    ('a missing number is taken as unsure', '"written", "assumed")', '"written", "assumed", "missing")'),
    ('a number without a kind is missing', 'else "written"\n', 'else "missing"\n'),
    ('a number without a kind is exact', 'else "written"\n', 'else "exact"\n'),
    ('a waiver can name a missing number', '{"number " + n for n, kind in numbers.items() if kind == "none"}', '{n for n, kind in numbers.items() if kind == "none"}'),
    # what a row rests on
    ('what a row rests on is not looked at', '        why |= {"rests on " + r for r in row.all("rests") if r not in self.carries}\n', ''),
    ('a row that stands below counts', 'if r not in self.carries}\n', 'if r in self.states and r not in self.carries}\n'),
    ('on a tested row stands a proved one', 'if self.carries.get(r) != "proved"}', 'if self.carries.get(r) == "assumed"}'),
    ('on an assumed row stands a proved one', 'if self.carries.get(r) != "proved"}', 'if self.carries.get(r) == "tested"}'),
    ('an accepted breach carries other rows', '            if state in GOOD:\n', '            if state in GOOD + ("loosened",):\n'),
    ('an open row carries other rows', '            if state in GOOD:\n', '            if state not in ("failed", "loosened"):\n'),
    ('the conditions of a promise are not looked at', 'for n in x.all("from") + x.all("under") for', 'for n in x.all("from") for'),
    ('a promise that hangs on itself is sure', 'return {name: mine, **parts}', 'return {**parts, name: mine}'),
    ('a promise without its conditions counts as missing one', '        parts = {k: v for n in x.all("from")', '        if x.words[2:] == ["limit"] and not x.all("under"):\n            return {name: "none"}\n        parts = {k: v for n in x.all("from")'),
    # the case of a sentence
    ('a case that never comes does not matter', '            why.add("never comes")\n', '            pass\n'),
    ('a sentence that is not about this program is proved', '            return "off", {"not about this program"}\n', '            return "proved", set()\n'),
    ('it is open', '            return "off", {"not about this program"}\n', '            return "open", {"never comes"}\n'),
    ('it hides a failed run', '        if why:\n            return "failed", why\n        if when == "off":\n            return "off", {"not about this program"}\n', '        if when == "off":\n            return "off", {"not about this program"}\n        if why:\n            return "failed", why\n'),
    ('other rows can rest on it', '            if state in GOOD:\n', '            if state in GOOD + ("off",):\n'),
    ('a case that nobody saw is taken as coming', 'elif (when == "unknown" or not checked) and', 'elif not checked and'),
    ('a run in which the case did not come counts', 'and "pass" not in said:', 'and not {"pass", "absent"} & set(said):'),
    ('a run can pass a case that never comes', '        if when == "never":\n', '        if when == "never" and "pass" not in said:\n'),
    ('a test that is left out covers a case that never comes', 'why.add("never comes")', 'why.add("no run, it never comes")'),
    # runs
    ('a run proves', '("proved" if checked else "tested", set())', '("proved", set())'),
    ('a run on another image counts', '(run.one("image", self.image),', '(self.image,'),
    ('a run on another netlist counts', 'run.one("netlist", self.netlist)) ==', 'self.netlist) =='),
    ('a run of another text counts', 'same = run.name in self.tests and run.one("text", text) == text', 'same = run.name in self.tests'),
    ('one good run is enough', '{"a run failed"} if "fail" in said else set()', '{"a run failed"} if "fail" in said and "pass" not in said else set()'),
    ('the last run decides', 'and self.of_today(r) and not self.set_aside(r)]\n', 'and self.of_today(r) and not self.set_aside(r)][-1:]\n'),
    ('a failure on the simulated board can be explained away', 'return "aside" in run.words and self.tests[run.name].words[2] == "board"', 'return "aside" in run.words'),
    ('a failure that was explained counts as passed', 'return [r.words[2] for r in self.runs if r.name in self.tests_of(row) and self.of_today(r) and not self.set_aside(r)]', 'return ["pass" if self.set_aside(r) else r.words[2] for r in self.runs if r.name in self.tests_of(row) and self.of_today(r)]'),
    ('explained failures are not counted', 'len(self.standing) + len(self.discarded)', 'len(self.standing)'),
    ('explained failures of older images are counted', 'self.discarded = [r.name for r in today if self.set_aside(r)]', 'self.discarded = [r.name for r in self.runs if r.name in self.tests and self.set_aside(r)]'),
    ('a simulated board answers the bench row', ' and (row.words[2] != "bench" or self.tests[t].words[2] == "board")]', ']'),
    ('a row looks at its first test only', 'return [t for t in row.all("test") if t in self.tests and', 'return [t for t in row.all("test")[:1] if t in self.tests and'),
    ('a run closes a row whose number is missing', '        if why:\n            return "open", why\n', '        if why and not [w for w in why if w[:7] != "number "] and "pass" in said:\n            return "tested", set()\n        if why:\n            return "open", why\n'),
    ('a run closes a row that lacks a fact', '        if why:\n            return "open", why\n', '        if why and not [w for w in why if " " in w] and "pass" in said:\n            return "tested", set()\n        if why:\n            return "open", why\n'),
    ('a run closes a row that rests on an open one', '        if why:\n            return "open", why\n', '        if why and not [w for w in why if w[:5] != "rests"] and "pass" in said:\n            return "tested", set()\n        if why:\n            return "open", why\n'),
    ('where only a run can answer, missing numbers are not looked at', 'for n, kind in numbers.items() if kind == "none"}', 'for n, kind in numbers.items() if kind == "none" and checked}'),
    ('a tested row with an unsure number is assumed', 'if ifs and checked else', 'if ifs else'),
    ('a case that is known to come has to be seen in a run', 'elif (when == "unknown" or not checked) and', 'elif (when or not checked) and'),
    ('a row with two tests needs a passed run of each', ' and "pass" not in said:', ' and not (self.tests_of(row) and all([1 for r in self.runs if r.name == t and r.words[2] == "pass" and self.of_today(r) and not self.set_aside(r)] for t in self.tests_of(row))):'),
    ('a run that passed and was discarded still counts', 'return "aside" in run.words and self', 'return "aside" in run.words and "fail" in run.words and self'),
    ('a failed run on the simulated board fails the bench row', '{"a run failed"} if "fail" in said else', '{"a run failed"} if "fail" in said or [1 for r in self.runs if r.name in row.all("test") and r.name in self.tests and "fail" in r.words and self.of_today(r) and not self.set_aside(r)] else'),
    ('a test without a row is passed over', 'for t in self.tests if t not in benched]', 'for t in self.tests if False]'),
    ('only a test that no row names has a row of its own', 'for t in self.tests if t not in benched]', 'for t in self.tests if t not in {q for r in self.rows for q in r.all("test")}]'),
    ('a test has a row of its own unless a row names it alone', 'for t in self.tests if t not in benched]', 'for t in self.tests if t not in {r.all("test")[0] for r in self.rows if len(r.all("test")) == 1}]'),
    ('a test that a simulated board made for the bench has no row', 'benched = {t for r in self.rows if r.words[2] == "bench" for t in self.tests_of(r)}', 'benched = {t for r in self.rows if r.words[2] == "bench" for t in r.all("test")}'),
    ('a record under an old name is not told', '("text") if run.name in self.tests else None\n', '("text") if run.name in self.tests else None\n        if run.name not in self.tests:\n            return False\n'),
    ('a test has a row of its own only when it has failed', 'for t in self.tests if t not in benched]', 'for t in self.tests if t not in benched and [1 for r in of("run") if r.name == t and "fail" in r.words]]'),
    # what a waiver covers
    ('a waiver covers whatever is missing at its place', 'if why <= named else (state', 'if named else (state'),
    ('a waiver covers a broken limit', 'if "broken" in what(w) and row.words[2] in self.policy and', 'if "broken" in what(w) and'),
    ('a waiver of an entry is not needed where nobody can tell', '(state == "open" or "broken" in why)]', '"broken" in why]'),
    ('only what is known to be broken is loosened, the rest is assumed', '            elif loosened:\n                state = "loosened"\n', '            elif loosened:\n                state = "loosened" if state == "failed" else "assumed"\n'),
    ('the bench row cannot be loosened', ' if "policy" in x.words} | {"bench"}', ' if "policy" in x.words}'),
    ('a waiver covers a failed run', '            if loosened and "a run failed" in why:', '            if False:'),
    ('a failed run hides a broken rule', '        if answer == ["no"]:', '        if answer == ["no"] and not why:'),
    ('a test that is left out covers its own failure', '            elif state == "open":\n', '            elif state == "open" or why == {"a run failed"}:\n', 'if w[:6] == "no run"]]', 'if w[:6] in ("no run", "a run ")]]', 'if left_out and w[:6] == "no run"}', 'if left_out and w[:6] in ("no run", "a run ")}'),
    ('a test that is left out covers only that it did not run', 'if left_out and w[:6] == "no run"}', 'if left_out and w == "no run"}'),
    ('a waiver that names nothing is passed over', ' + ["nothing has the name " + n for n in self.nameless]', ''),
    ('a waiver covers only the first that it names', 'if row.name in w.names and not self.over(w)]', 'if row.name == w.names[0] and not self.over(w)]'),
    ('a waiver is needed at all rows or at none', '(w, n) not in used and', 'w not in [u for u, _ in used] and'),
    ('an entry that is loosened for one is loosened for all', 'if row.name in w.names and not self.over(w)]', 'if (row.name in w.names or row.words[2] in self.policy and any(r.words[2] == row.words[2] for r in self.rows if r.name in w.names)) and not self.over(w)]'),
    ('a test that is left out covers whatever is missing', 'if left_out and w[:6] == "no run"}', 'if left_out}'),
    ('a row with two tests is covered only when both are left out', 'if t in self.tests_of(row) and not self.over(x) and', 'if t in self.tests_of(row) and all(any(q in y.names and not self.over(y) for y in self.skips) for q in self.tests_of(row)) and not self.over(x) and'),
    ('only the last waiver at a row counts', 'for w in self.waivers if row.name in w.names and not self.over(w)]', 'for w in self.waivers if row.name in w.names and not self.over(w)][-1:]'),
    ('a test that is left out but does not exist is passed over', 'if n not in known[w.words[0]]]', 'if n not in known[w.words[0]] and w.words[0] != "skip"]'),
    ('a wrong name in a waiver that has ended is passed over', 'if n not in known[w.words[0]]]', 'if n not in known[w.words[0]] and not self.over(w)]'),
    ('an entry that is not kept, but tested, is tested', '            elif loosened:\n                state = "loosened"\n', '            elif loosened:\n                state = "tested" if "pass" in self.results(row) else "loosened"\n'),
    ('a loosened entry is printed as assumed', '            elif loosened:\n                state = "loosened"\n', '            elif loosened:\n                state = "assumed"\n'),
    ('a failed run of a loosened entry stops a normal build', '                why = why - {"broken"} ', '                why = why '),
    # its end
    ('no waiver ever ends', 'return self.date is not None and', 'return False and'),
    ('an ended waiver is listed and still covers', 'if row.name in w.names and not self.over(w)]', 'if row.name in w.names]'),
    ('an assumed number is listed and still counts', ' and not (kind == "assumed" and self.over(x))', ''),
    ('the last day is over', '] > x.one("until")', '] >= x.one("until")'),
    ('a month is over on its first day', 'self.date[:len(x.one("until"))] >', 'self.date >'),
    ('a normal build knows the day', 'return self.date is not None and self.date[', 'return (self.date or "2027-06-20")['),
    ('a waiver that has ended does not count', 'self.count = len(self.standing) +', 'self.count = len([x for x in self.standing if not self.over(x)]) +'),
    ('the first end is that of the first waiver in the file', 'ends = sorted(', 'ends = list('),
    ('a month ends on its first day', '(e + "-31")[:10]', '(e + "-01")[:10]'),
    # what counts
    ('waivers that are not needed do not count', 'len(self.standing) +', 'len({w for w, _ in used}) +'),
    ('a waiver counts for each name in it', 'len(self.standing) +', 'sum(len(x.names) for x in self.standing) +'),
    ('waivers of packages do not count', 'len(self.standing) +', 'len([x for x in self.standing if not x.one("by")]) +'),
    ('assumed numbers do not count', 'len(self.standing) +', 'len([x for x in self.standing if x.words[0] != "number"]) +'),
    ('tests that are left out do not count', 'len(self.standing) +', 'len([x for x in self.standing if x.words[0] != "skip"]) +'),
    ('as many as admitted are too many', '(self.count > self.ceiling)', '(self.count >= self.ceiling)'),
    ('too many waivers are only printed', '* (self.count > self.ceiling)', '* 0'),
    # the gate
    ('a rule that says nothing is passed over', 'if n == "-" or len(things) < int(n):', 'if n != "-" and len(things) < int(n):'),
    ('a rule can forget a thing', 'if n == "-" or len(things) < int(n):', 'if n == "-":'),
    ('the bench row can be missing', 'self.rules.get("bench", "1"), "1")', 'self.rules.get("bench", "0"), "0")'),
    ('a row of a package does not stop a release', 'self.states[r] in ("open", "failed") if self.date', 'self.states[r] in ("open", "failed") and r not in [x.name for x in self.rows if x.one("by")] if self.date'),
    ('a failed test does not stop a release', 'self.states[r] in ("open", "failed") if self.date', 'self.states[r] == "open" if self.date'),
    ('an open row does not stop a release', 'self.states[r] in ("open", "failed") if self.date', 'self.states[r] == "failed" if self.date'),
    ('an open row stops a normal build', 'self.states[r] in ("open", "failed") if self.date else self.states[r] == "failed" and "broken" in self.why[r] or r.endswith(".missing")', 'self.states[r] in ("open", "failed")'),
    ('a defect of the tool lets a normal build through', ' or r.endswith(".missing")', ''),
    ('a waiver that is not needed refuses', '["nothing has the name " + n for n in self.nameless]', '["nothing has the name " + n for n in self.nameless + self.unused]'),
    ('a rule counts its rows and not the things', 'or len(things) < int(n):', 'or sum(r.words[2] == rule for r in self.rows) < int(n):'),
    ('a rule with more rows than things is a defect too', 'or len(things) < int(n):', 'or len(things) < int(n) or sum(r.words[2] == rule for r in self.rows) > int(n):'),
    ('a failed run stops a normal build', 'else self.states[r] == "failed" and "broken" in self.why[r] or', 'else self.states[r] == "failed" or'),
    ('a release can be older than its records', '        self.refused += ["%s has a record that is younger than this release" % t for t in self.younger]\n', ''),
    ('a release on the day of its record is refused', 'if self.date and r.one("day", "") > self.date', 'if self.date and r.one("day", "") >= self.date'),
    ('the record of another image makes a release too old', 'for r in today if self.date and r.one("day"', 'for r in self.runs if r.name in self.tests and self.date and r.one("day"'),
    ('a loosened entry stops a release', 'self.states[r] in ("open", "failed") if self.date', 'self.states[r] in ("open", "failed", "loosened") if self.date'),
    ('a run that was discarded is not told', '("discarded", self.discarded)', '("discarded", [])'),
    ('a failure before the text was changed is not told', 'self.outdated = sorted(', 'self.outdated = [] and sorted('),
    ('a failure with an older image is told too', ') == (self.image, self.netlist) and same != but_for_the_text', ') == (self.image, self.netlist) and same if not but_for_the_text else not same'),
    ('a failure that was discarded before the change is not told', 'if "fail" in r.words and (r.name not in', 'if "fail" in r.words and "aside" not in r.words and (r.name not in'),
    ('the days of a normal build have no beginning', 'self.newest = [max(days)] if days else []', 'self.newest = []'),
    ('they begin with the first record', 'self.newest = [max(days)]', 'self.newest = [min(days)]'),
    ('a waiver that nothing needs ends them', 'for x in self.standing if x in [w for w, _ in used])', 'for x in self.standing)'),
]


def load(source):
    module = types.ModuleType("wrong")
    exec(compile(source, "wrong", "exec"), module.__dict__)
    return module


def changed(source, changes):
    """the text with each old piece (they stand at even places) replaced by the new one behind it"""
    for old, new in zip(changes[::2], changes[1::2]):
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    return source


def seen(module, texts):
    """how many builds with a known result does this version judge wrongly?"""
    out = 0
    for text, want in texts:
        b = module.read(text)[0][0]
        b.judge()
        out += b.text() != want
    return out


def main():
    vectors, count, rules = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    part, parts = [int(x) for x in (sys.argv[4] if len(sys.argv) > 4 else "1/1").split("/")]
    mine = WRONG[part - 1::parts]
    source = open(os.path.join(HERE, "evidence.py")).read()
    texts = []
    for block in open(vectors).read().split("\n\n"):
        lines = [x for x in block.split("\n") if x.split("#")[0].strip()]
        if lines:
            texts.append(("\n".join(lines[:-1]), lines[-1][1:].strip()))
    r = random.Random(7)
    builds = [evidence_attack.text(evidence_attack.random_build(r)) for _ in range(count)]
    builds = [(b, evidence_attack.evidence_worlds.judge(b.split("\n"))) for b in builds]
    assert seen(load(source), texts + builds) == 0
    weak, notice = 0, {rule.__name__.upper(): 0 for rule in evidence_attack.RULES}
    for name, *changes in mine:
        wrong = load(changed(source, changes))
        a, b = seen(wrong, texts), seen(wrong, builds)
        weak += a < 5 or b == 0
        evidence_attack.evidence = wrong
        by = [rule.__name__.upper() for rule in evidence_attack.RULES if not all(rule(r) for _ in range(rules))]
        for x in by:
            notice[x] += 1
        print("%-58s %4d vectors %5d builds  %s%s" % (name, a, b, " ".join(by), "   NOT SEEN" if not a or not b else "   weak" if a < 5 else ""), flush=True)
    print("%d wrong versions on %d vectors and %d random builds; %d seen too rarely" % (len(mine), len(texts), count, weak))
    print("wrong versions that each rule notices in %d builds: %s" % (rules, ", ".join("%s %d" % x for x in notice.items())))
    sys.exit(1 if weak else 0)


if __name__ == "__main__":
    main()
