#!/usr/bin/env python3
"""Reference for chapter 18: the state of every row, the waivers that count, and whether a release goes out.
Python 3, standard library only.

usage: python3 -I evidence.py <file>           judges every build of the file and says why
       python3 -I evidence.py --check <file>   compares every build with the result that stands behind it (`= ..`)

A build is a list of lines; a blank line ends it, `#` starts a comment.
  build [waivers=<n>] [image=<h>] [netlist=<h>]           a normal build; it knows no day
  release <day> [waivers=<n>] [image=<h>] [netlist=<h>]   a release that is judged on that day, as 2027-01-05
        waivers: how many the policy admits, 0 if absent.  image, netlist: the hashes of today
  rule <rule> <n>|- [policy]
        this rule looked at n things; `-`: it said nothing, a defect of the tool.  policy: an entry of the policy, which can be
        loosened; its rows have no case.  One line for every rule there is; `rule bench 1 policy` ("brought up on a board")
        stands in every build, written or not
  number <number> exact|limit [under=<number>,..]          under: the numbers of its conditions, such as the temperature
  number <number> [typical|estimated|measured|fitted|written|missing]        without a kind it is `written`
  number <number> assumed until=<end> [by=<package>]       somebody answers for it, for a while: one waiver
  number <number> from=<number>,..                         computed from these
  row <thing>[/<what>] <rule> [yes|no|lacks=<fact>,..] [when=comes|never|unknown|off] [reads=<number>,..] [rests=<row>,..]
      [test=<test>,..] [by=<package>]
        its name begins with the thing that it speaks about.  Then what the check of the rule says: it holds, it is broken, or
        these facts are missing, no numbers.  None of them: only a test can say it.  when: the sentence speaks of a case, and
        the check knows that it comes, that it never comes, or neither; off: the constants say that it is not about this
        program.  rests: rows that it takes for granted; one that does not stand above counts as open.  test: the tests that
        answer it, one is enough
  test <test> sim|board [text=<h>]
        what a run judges: a test, an `expect` of it, or a bring-up.  Where it runs; the hash of its text today, in which each
        constant stands with its value.  When the board itself fails a test, each `expect` of it has failed.  Every test has a
        row with its name beside those that name it; for a bring-up it is that of the rule `bench`
  run <test> pass|fail|absent [image=<h>] [netlist=<h>] [text=<h>] [day=<day>] [aside]
        absent: the case of the row did not come in this run.  day: that of a record of the bench.  aside: somebody wrote why
        this run does not count.  A hash that is left out is that of today.  A run of a test that has no line is an old record
        of the bench: runs on the simulated board are made anew each time
  skip <test>,.. until=<end> [by=<package>]                these are left out, and somebody answers for it: one waiver; no
        bring-up can be, there the policy says `release.bench: optional`, a waiver of `broken` at its row
  waive <row>,.. <what>,.. until=<end> [by=<package>]      somebody answers for this at these rows: one waiver
        what: a missing fact, or `broken` for an entry of the policy that is not kept here, or of which nobody can tell
An end is a day or a month (2027-06-30, 2027-06); what is written until then holds to its end.
The result has the state of every row, the count of the waivers, and names where there are some: waivers that nothing needs, that
have ended, that name nothing; runs that somebody discarded; other failed records of this image on this board, of a test that has
changed since, its name included; records younger than the release.  For a normal build the days of a release that it speaks for:
since the newest record that counts, until the first end of a waiver that is needed.
"""
import sys

SURE = ("exact", "limit")
UNSURE = ("typical", "estimated", "measured", "fitted", "written", "assumed")
GOOD = ("proved", "tested", "assumed")


class Line:
    """the words of one line in order, and its `key=a,b` parts as lists"""

    def __init__(self, words):
        self.words = [w for w in words if "=" not in w]
        self.keys = {k: [x for x in v.split(",") if x] for k, v in (w.split("=", 1) for w in words if "=" in w)}
        self.name = self.words[1] if len(self.words) > 1 else ""
        self.names = self.name.split(",")

    def all(self, key):
        return self.keys.get(key, [])

    def one(self, key, other=None):
        return self.all(key)[0] if self.all(key) else other


class Build:
    def __init__(self, lines):
        head, of = lines[0], lambda word: [x for x in lines if x.words[0] == word]
        self.date = head.words[1] if head.words[0] == "release" else None
        self.ceiling, self.image, self.netlist = int(head.one("waivers", "0")), head.one("image"), head.one("netlist")
        self.rows, self.runs, self.waivers, self.skips = of("row"), of("run"), of("waive"), of("skip")
        self.numbers, self.tests = {x.name: x for x in of("number")}, {x.name: x for x in of("test")}
        benched = {t for r in self.rows if r.words[2] == "bench" for t in self.tests_of(r)}
        self.rows = self.rows + [Line(["row", t, "test", "test=" + t]) for t in self.tests if t not in benched]      # every test has a row
        self.rules = {x.name: x.words[2] for x in of("rule")}
        self.rules["bench"] = max(self.rules.get("bench", "1"), "1") if self.rules.get("bench") != "-" else "-"
        self.policy = {x.name for x in of("rule") if "policy" in x.words} | {"bench"}
        self.answered = [x for x in of("number") if "assumed" in x.words]
        self.standing = self.waivers + self.answered + self.skips
        self.refuse_input(of)

    def refuse_input(self, of):
        """what no build can have"""
        wrong = ["%s: a waiver without an end" % x.name for x in self.standing if not x.one("until")]
        wrong += ["the day of a release is a day"] * (self.date is not None and len(self.date) != 10)
        wrong += ["%s: a number has one kind, `assumed` is one" % x.name for x in of("number") if len(x.words) > (2 if x.all("from") else 3)]
        wrong += ["%s: a bring-up is not left out" % t for x in self.skips for t in x.names if t in self.tests and self.tests[t].words[2] == "board"]
        wrong += ["%s: each bring-up has a row of its own" % r.name for r in self.rows if r.words[2] == "bench" and len(r.all("test")) > 1]
        wrong += ["%s: only a promise has conditions" % x.name for x in of("number") if x.all("under") and x.words[2:] not in (["exact"], ["limit"])]
        wrong += ["two lines `%s` have one name" % w for w in ("rule", "number", "test") if len({x.name for x in of(w)}) < len(of(w))]
        wrong += ["two rows have one name"] * (len({r.name for r in self.rows}) < len(self.rows))
        wrong += ["%s: a row of a rule that has no line" % r.name for r in self.rows if r.words[2] not in list(self.rules) + ["test"]]
        wrong += ["%s: an entry of the policy with a case" % r.name for r in self.rows if r.words[2] in self.policy and r.one("when")]
        wrong += ["%s: a number that is missing stands under `reads`" % r.name for r in self.rows if set(r.all("lacks")) & set(self.numbers)]
        if wrong:
            sys.exit(wrong[0])

    def over(self, x):
        """is the end of this waiver behind us?  Only a release has a day"""
        return self.date is not None and self.date[:len(x.one("until"))] > x.one("until")

    def under(self, name, above=()):
        """the numbers at the bottom of this one, those of its conditions too: sure, unsure, or none where nobody states one"""
        x = self.numbers.get(name)
        if x is None or name in above:
            return {name: "none"}
        parts = {k: v for n in x.all("from") + x.all("under") for k, v in self.under(n, above + (name,)).items()}
        if x.all("from"):
            return parts
        kind = x.words[2] if len(x.words) > 2 else "written"
        mine = "sure" if kind in SURE else "unsure" if kind in UNSURE and not (kind == "assumed" and self.over(x)) else "none"
        return {name: mine, **parts}                                 # one that hangs on itself is missing: then `parts` has its name

    # ---------------------------------------------------------------- runs

    def of_today(self, run, but_for_the_text=False):
        """a run speaks only about the image, the netlist and the text that it was made with"""
        text = self.tests[run.name].one("text") if run.name in self.tests else None
        same = run.name in self.tests and run.one("text", text) == text
        return (run.one("image", self.image), run.one("netlist", self.netlist)) == (self.image, self.netlist) and same != but_for_the_text

    def set_aside(self, run):
        """a failure on the real board can come from the measurement or from that one board; a simulated board has neither"""
        return "aside" in run.words and self.tests[run.name].words[2] == "board"

    def tests_of(self, row):
        """the tests whose runs answer this row; that the program was brought up on a board only a board can say"""
        return [t for t in row.all("test") if t in self.tests and (row.words[2] != "bench" or self.tests[t].words[2] == "board")]

    def results(self, row):
        return [r.words[2] for r in self.runs if r.name in self.tests_of(row) and self.of_today(r) and not self.set_aside(r)]

    # ---------------------------------------------------------------- one row

    def bare(self, row):
        """the state without any waiver, and the reasons; a reason with a blank in it cannot be named by a waiver.  A run stands for the
        run alone: a number, a fact or a row that is missing stays missing, whatever a run has shown on a board without it"""
        said, answer, when = self.results(row), row.words[3:4], row.one("when")
        why = {"a run failed"} if "fail" in said else set()
        if answer == ["no"]:
            why.add("broken")
        if why:
            return "failed", why
        if when == "off":
            return "off", {"not about this program"}
        numbers, checked = {k: v for n in row.all("reads") for k, v in self.under(n).items()}, answer == ["yes"] or row.all("lacks")
        why = set(row.all("lacks")) | {"number " + n for n, kind in numbers.items() if kind == "none"}
        why |= {"rests on " + r for r in row.all("rests") if r not in self.carries}
        if when == "never":
            why.add("never comes")
        elif (when == "unknown" or not checked) and "pass" not in said:
            why.add("no run in which its case comes" if when else "no run")
        if why:
            return "open", why
        ifs = {"number " + n for n, kind in numbers.items() if kind == "unsure"}
        ifs |= {"row " + r for r in row.all("rests") if self.carries.get(r) != "proved"}
        return ("assumed", ifs) if ifs and checked else ("proved" if checked else "tested", set())

    def left_out(self, row, why):
        """a run of a test that is left out would have been the one that is missing: the waiver and the test"""
        return [(x, t) for x in self.skips for t in x.names if t in self.tests_of(row) and not self.over(x) and [w for w in why if w[:6] == "no run"]]

    # ---------------------------------------------------------------- all rows, the waivers, the gate

    def judge(self):
        what = lambda w: set(w.words[2].split(","))
        self.states, self.why, self.carries, used = {}, {}, {}, set()    # used: the waiver and the name at which it is needed
        for row in self.rows:
            state, why = self.bare(row)
            mine = [w for w in self.waivers if row.name in w.names and not self.over(w)]
            loosened = [w for w in mine if "broken" in what(w) and row.words[2] in self.policy and (state == "open" or "broken" in why)]
            used |= {(w, row.name) for w in loosened}               # it is not so, or nobody can tell, and somebody answers for it
            if loosened and "a run failed" in why:
                why = why - {"broken"} | {"loosened too"}           # the run is what is left, and nobody answers for that
            elif loosened:
                state = "loosened"
            elif state == "open":
                left_out, named = self.left_out(row, why), {x for w in mine for x in what(w) & why}
                used |= {(w, row.name) for w in mine if what(w) & why} | set(left_out)
                named |= {w for w in why if left_out and w[:6] == "no run"}
                state, why = ("assumed", {"waived: " + x for x in why}) if why <= named else (state, why - named)
            self.states[row.name], self.why[row.name] = state, why
            if state in GOOD:
                self.carries[row.name] = state
        for rule, n in self.rules.items():                           # a rule that says nothing, or has no row for a thing: a defect of the tool
            things = {r.name.split("/")[0] for r in self.rows if r.words[2] == rule}
            if n == "-" or len(things) < int(n):
                self.states[rule + ".missing"] = "open"
                self.why[rule + ".missing"] = {"the rule said nothing" if n == "-" else "rows for %d of %s things" % (len(things), n)}
        read = {k for r in self.rows for n in r.all("reads") for k in self.under(n)}
        used |= {(x, x.name) for x in self.answered if x.name in read}
        today, changed = [[r for r in self.runs if self.of_today(r, c)] for c in (False, True)]
        self.discarded = [r.name for r in today if self.set_aside(r)]
        self.outdated = sorted({r.name for r in changed if "fail" in r.words and (r.name not in self.tests or self.tests[r.name].words[2] == "board")})
        self.count = len(self.standing) + len(self.discarded)
        self.younger = sorted({r.name for r in today if self.date and r.one("day", "") > self.date})
        known = {"waive": self.states, "skip": self.tests, "number": self.numbers}
        each = [(w, n) for w in self.standing for n in w.names]
        self.ended = [n for w, n in each if self.over(w)]
        self.nameless = [n for w, n in each if n not in known[w.words[0]]]
        self.unused = [n for w, n in each if (w, n) not in used and not self.over(w) and n in known[w.words[0]]]
        ends = sorted((e + "-31")[:10] + " " + e for e in (x.one("until") for x in self.standing if x in [w for w, _ in used]))
        self.first_end = [ends[0].split()[1]] if ends and not self.date else []      # up to here the build can say what a release would say
        days = [r.one("day") for r in today if r.one("day") and not self.date]
        self.newest = [max(days)] if days else []                                    # and from here on
        stops = lambda r: self.states[r] in ("open", "failed") if self.date else self.states[r] == "failed" and "broken" in self.why[r] or r.endswith(".missing")
        self.refused = [r for r in self.states if stops(r)] + ["nothing has the name " + n for n in self.nameless]
        self.refused += ["%d waivers, admitted are %d" % (self.count, self.ceiling)] * (self.count > self.ceiling)
        self.refused += ["%s has a record that is younger than this release" % t for t in self.younger]

    def text(self):
        out = ["%s:%s" % x for x in self.states.items()] + ["waivers=%d" % self.count]
        for word, names in (("unused", self.unused), ("ended", self.ended), ("nameless", self.nameless), ("discarded", self.discarded),
                            ("outdated", self.outdated), ("younger", self.younger), ("since", self.newest), ("until", self.first_end)):
            out += [word + "=" + ",".join(names)] * bool(names)
        return " ".join(out + ["refused" if self.refused else "goes_out" if self.date else "builds"])

    def report(self):
        bad = [n for n, x in self.states.items() if x in ("failed", "open")]
        days = "".join(" from " + x for x in self.newest) + "".join(" up to " + x for x in self.first_end)
        if self.newest and self.first_end and self.newest[0] > (self.first_end[0] + "-31")[:10]:
            days, bad = " on any day, for a waiver ends before the last record,", ["no day"]
        out = ["release of " + self.date if self.date else "normal build; a release%s would%s be refused" % (days, "" if bad or self.refused else " not")]
        for state in ("failed", "open", "loosened", "off", "assumed", "tested", "proved"):
            for name in [n for n, s in self.states.items() if s == state]:
                out.append("  %-8s %s%s" % (state, name, "".join("\n             " + w for w in sorted(self.why[name]))))
        out.append("  %d waivers, admitted are %d" % (self.count, self.ceiling))
        out += ["  covers nothing, delete it: the waiver of " + n for n in self.unused] + ["  has ended: the waiver of " + n for n in self.ended]
        out += ["  a run of %s was discarded" % n for n in self.discarded] + ["  %s failed with this image, and was changed since" % n for n in self.outdated]
        return "\n".join(out + ["  refused: " + ", ".join(self.refused) if self.refused else "  goes out" if self.date else "  builds"])


def read(text):
    """[(build, the expected result or None)]"""
    builds, now, want = [], [], None
    for line in text.splitlines() + [""]:
        words = line.split("#")[0].split()
        if words and words[0] == "=":
            want = " ".join(words[1:])
        elif words:
            now.append(Line(words))
        elif now and not line.strip():
            builds.append((Build(now), want))
            now, want = [], None
    return builds


def main():
    files = [x for x in sys.argv[1:] if x != "--check"]
    if len(files) != 1:
        sys.exit(__doc__)
    differ, builds = 0, read(open(files[0]).read())
    for k, (b, want) in enumerate(builds, 1):
        b.judge()
        if "--check" not in sys.argv:
            print("%d. %s\n" % (k, b.report()))
        elif b.text() != want:
            differ += 1
            print("build %d: %s\n   expected: %s" % (k, b.text(), want))
    if "--check" in sys.argv:
        print("%d builds, %d differ" % (len(builds), differ))
        sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
