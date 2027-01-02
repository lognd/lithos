#!/usr/bin/env python3
"""Runs wrong versions of response_times.py, each with one plausible mistake. At least five programs of response_times.txt have to see
each, and response_times_attack.c has to pass one of its numbers. The last thirteen are wrong readings that say too much, or speak about
programs that are refused and rows without a number; no run can pass those, so only the file can see them.

usage: gcc -O2 -o response_times_attack response_times_attack.c
       python3 -I response_times_wrong.py <programs> <random runs> <changed runs> [<first> <last>]
25 60 150 shows all of them; that takes some minutes, so a part can be asked for, such as 1 10."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CARRY, SECOND = "self.end(j, R) - j.E if j.o else self.late(j, R)", "if j.by and all(g in R for g, _ in j.by):"
SAME, OWN, HELD = "if j is not i and j.level >= i.level]", '("own", i.n * i.C)', "(i.o + 1) * b)]"
LATE = "return self.late(self.by[j.starter], R) if self.tied(j) else self.end(self.by[j.starter], R)"
TIED = "return self.by[j.starter].level >= j.level and not self.by[j.starter].o"
WAKE, TOP = 'most, source = self.wake, "waking up"', "enumerate(l.holds2) if h[2] >= i.level]"
WAITS, LO = "if (c.n > 1 or c.by) and (c.o or c.S)", {"name": "lo", "back": 1, "level": -1, "C": 8, "sections": [(4, 9), (4, 9)]}
WRONG = [                                                           # the mistake; the shapes, or the program, that show it; what is put in whose place
    ("no carry of a row that waits", [{"name": "hi", "level": 9, "C": 7, "T": 20, "waits": [1]}, {"name": "mid", "level": 5, "C": 8, "T": 40}, LO], CARRY, "self.late(j, R)"),
    ("the carry without the lateness", [{"name": "hi", "level": 9, "C": 7, "T": 28, "J": 8, "waits": [1]}, {"name": "mid", "level": 5, "C": 8, "T": 40}, LO], CARRY, "R[j.name] - j.E if j.o else self.late(j, R)"),
    ("held up once, however often it waits", "w,wb,ew", HELD, "b)]"),
    ("held up once for each wait, not before the first", "w,wb,ew", HELD, "max(1, i.o) * b)]"),
    ("the longest wait instead of all", "w,ew", "c.S = sum(c.waits) + c.H", "c.S = max(c.waits, default=0) + c.H"),
    ("its own waits left out", "w,ew", '("waits", i.S)', '("waits", i.H)'),
    ("its waits in transactions left out", "x,t,xb", '("waits", i.S)', '("waits", i.S - i.H)'),
    ("the waits in transactions of other rows left out", "x,xe,xb", "c.E = c.C + c.H", "c.E = c.C"),
    ("bursts of other rows left out", "n,ne", "c = j.n * up(", "c = up("),
    ("its own burst left out", "n,ne", OWN, '("own", i.C)'),
    ("whole periods only", "e,j,w", "return -(-a // b) if a > 0 else 0", "return a // b if a > 0 else 0"),
    ("rows of the same level left out", "e", SAME, "if j is not i and j.level > i.level]"),
    ("a driver's cause that is under way left out", [{"name": "g", "level": 8, "C": 2, "T": 30, "waits": [20]}, {"name": "d", "level": 22, "C": 4, "T": 5, "by": [("g", 1)]},
                                                     {"name": "x", "level": 5, "C": 16, "T": 60}], "self.end(self.by[g], R), self.by[g].period)", "self.late(self.by[g], R), self.by[g].period)"),
    ("one interrupt for each release", "d,dw", "sum(k * self.by[g].n", "sum(self.by[g].n"),
    ("only the first cause of a driver", "d,dn", "for g, k in j.by))", "for g, k in j.by[:1]))"),
    ("the queue behind a driver left out", "sd,sdb", "j.q + sum(", "sum("),
    ("a cause that comes in bursts counts once", "sdn", "k * self.by[g].n * up(", "k * up("),
    ("a cause without a number is passed over", "db", SECOND, "if j.by:", "for g, k in j.by))", "for g, k in j.by if g in R))"),
    ("the lateness of a driver left out", [{"name": "g", "level": 8, "C": 1, "T": 30}, {"name": "d", "level": 22, "C": 4, "T": 20, "J": 15, "by": [("g", 1)]},
                                           {"name": "x", "level": 5, "C": 16, "T": 60}], "up(t + self.late(j, R) + self.end(", "up(t + self.end("),
    ("a section at its own ceiling holds nobody up", "b,wb", "for n, top in l.secs2 if top >= i.level]", "for n, top in l.secs2 if top > i.level]"),
    ("a transaction holds nobody up", "xb,b", "c += [(W[l.name, k],", "c += [(0,"),
    ("a transaction at its own ceiling holds nobody up", "xb,b", TOP, "enumerate(l.holds2) if h[2] > i.level]"),
    ("a transaction that holds everything off holds nobody up", "t,tb", TOP,
     "enumerate(l.holds2) if i.level <= h[2] <= max(x.level for x in self.rows)]"),
    ("nobody runs while a transaction lasts", "xb,b", "for j in self.rows if j.level > top)", "for j in self.rows if False)"),
    ("rows above a transaction without their carry", [{"name": "j", "level": 9, "C": 4, "T": 30, "waits": [20]}, {"name": "i", "level": 5, "C": 1, "T": 60},
                                                      {"name": "l", "level": 3, "C": 14, "T": 200, "transactions": [(14, 2, 5, 1)]}], "sum(self.count(j, W[l.name, k], R) * j.E", "sum(j.n * up(W[l.name, k] + self.late(j, R), j.period) * j.E"),
    ("a transaction lasts as long as its work", "xb,b", "min(c + w + sum(", "min(c + sum("),
    ("the background holds nobody up", "b,wb", "for l in self.all:", "for l in self.rows:"),
    ("a started row is never late", "scj,scjw", LATE, "return 0"),
    ("one job with a starter that waits", [{"name": "g", "level": 9, "C": 1, "T": 40, "waits": [10]}, {"name": "w", "level": 7, "C": 4, "start": "g"},
                                           {"name": "x", "level": 5, "C": 26, "T": 60}], TIED, "return self.by[j.starter].level >= j.level"),
    ("one job with a starter below it", [{"name": "g", "level": 5, "C": 11, "T": 40}, {"name": "w", "level": 7, "C": 4, "start": "g"}, {"name": "x", "level": 3, "C": 9, "T": 90}],
     TIED, "return not self.by[j.starter].o"),
    ("one job, and the lateness of the starter is lost", "coj,scoj", LATE, "return 0 if self.tied(j) else self.end(self.by[j.starter], R)"),
    ("one job, and what stands before the starter in a chain is lost", [{"name": "a", "level": 9, "C": 1, "T": 40, "waits": [10]}, {"name": "b", "level": 8, "C": 1, "start": "a"},
                                                                        {"name": "c", "level": 7, "C": 4, "start": "b"}, {"name": "x", "level": 5, "C": 19, "T": 60}], LATE,
     "return self.by[j.starter].J if self.tied(j) else self.end(self.by[j.starter], R)"),
    ("one job, and the work of the starter is lost", "co,cok,sco", SAME, "if j is not i and j.level >= i.level and not (i.starter == j.name and self.tied(i))]"),
    ("a chain adds only its last starter", [{"name": "a", "level": 9, "C": 1, "T": 40, "waits": [10]}, {"name": "b", "level": 8, "C": 1, "start": "a", "waits": [10]},
                                            {"name": "c", "level": 7, "C": 4, "start": "b"}, {"name": "x", "level": 5, "C": 19, "T": 60}], LATE,
     "return self.late(self.by[j.starter], R) if self.tied(j) else R[j.starter] + self.by[j.starter].J"),
    ("lateness left out", "j,jw", "            return j.J\n", "            return 0\n"),
    ("the lateness is not compared with the deadline", "j,jw", "self.late(i, R) + sum(v for _, v in terms[i.name])", "sum(v for _, v in terms[i.name])"),
    ("waking up holds nobody up", "i,iw", WAKE, 'most, source = 0, "nothing"'),
    ("waking up behind a wait in a transaction left out", "ixb,ib", "h[1] + h[3] * wake", "h[1]"),
    ("waking up once for each transaction", "ixb,ib", "h[3] * wake", "(h[3] > 0) * wake"),
    ("waking up is lateness and holds nobody up", "iw,iwb", WAKE, 'most, source = 0, "nothing"', "            return j.J\n", "            return j.J + self.wake\n"),
    ("every core masks by level", "m,mw", "self.top if every else t", "t"),
    ("a deadline above the period is let through", "r,re", "if c.period and c.D > c.period)", "if False)"),
    ("a burst starts a row that gets a number", "rcn,rnc", "c.piles or bool(c.starter) and not c.T and self.by[c.starter].n > 1 ", "c.piles "),
    ("a burst may wait", "rn", WAITS, "if c.by and (c.o or c.S)"),
    ("a driver's handler may wait", [{"name": "g", "level": 10, "C": 1, "T": 30}, {"name": "d", "level": 9, "C": 4, "T": 28, "by": [("g", 1)], "waits": [20]},
                                     {"name": "x", "level": 5, "C": 20, "T": 60}], WAITS, "if c.n > 1 and (c.o or c.S)"),
]
READINGS = [                                                        # they say too much, or a wrong line for programs that are refused and rows without a number
    ("the lowest row that misses is named", "max(bad, key=lambda c: (c.level, -c.line))", "min(bad, key=lambda c: (c.level, -c.line))"),
    ("of one level the last row is named", "max(bad, key=lambda c: (c.level, -c.line))", "max(bad, key=lambda c: (c.level, c.line))"),
    ("a row is named that only its starter makes late", "miss and not led(i)]", "miss]"),
    ("the chain behind a row that misses is not followed", "(i.starter in miss and not self.tied(i) or led(self.by[i.starter]))", "i.starter in miss and not self.tied(i)"),
    ("a row that is one job with a starter that misses is not named", "(i.starter in miss and not self.tied(i) or", "(i.starter in miss or"),
    ("J + R above the period is printed as a number that holds", '"over " if ends[i.name] > i.period', '"over " if ends[i.name] - self.late(i, R) > i.period'),
    ("the lateness is missing in the work of a period", "ends[i.name])]\n", "ends[i.name] - self.late(i, R))]\n"),
    ("a row that hangs on a ring is named", "if seen and g is c:", "if g.name in seen:"),
    ("all rows behind a burst can pile up", "g, known = c, not c.piles\n",
     "g, known = c, not c.piles\n            while g.starter and not g.T:\n                g = self.by[g.starter]\n                c.piles = c.piles or g.n > 1\n            g = c\n"),
    ("a started row always pays for its starter in J", TIED, "return False"),
    ("a starter of the same level is no job with its row", TIED, "return self.by[j.starter].level > j.level and not self.by[j.starter].o"),
    ("a starter that waits inside a transaction is no job with its row", TIED, "return self.by[j.starter].level >= j.level and not self.by[j.starter].S"),
    ("the last open row is named that a row needs", '"rests_on(%s)" % roots[0]', '"rests_on(%s)" % roots[-1]'),
]


def changed(source, name, change):
    for old, new in zip(change[::2], change[1::2]):
        if source.count(old) != 1:
            sys.exit("%s: `%s` stands %d times in response_times.py" % (name, old, source.count(old)))
        source = source.replace(old, new)
    m = type(sys)("wrong")
    exec(compile(source, "wrong version", "exec"), m.__dict__)
    return m


def main():
    if len(sys.argv) not in (4, 6):
        sys.exit(__doc__)
    count, runs, changes = (int(x) for x in sys.argv[1:4])
    first, last = (int(x) for x in sys.argv[4:6]) if len(sys.argv) == 6 else (1, len(WRONG) + len(READINGS))
    sys.path.insert(0, HERE)
    sys.dont_write_bytecode = True
    from response_times_attack import attack, load
    reference = load(os.path.join(HERE, "response_times.py"))
    source, vectors = open(os.path.join(HERE, "response_times.py")).read(), open(os.path.join(HERE, "response_times.txt")).read()
    missed = 0
    for k, (name, families, *change) in enumerate(WRONG + [(name, "", *change) for name, *change in READINGS], 1):
        if not first <= k <= last:
            continue
        m = changed(source, name, change)
        by_file = 0
        for contexts, wake, every, want in m.read(vectors):
            by_file += m.Program(contexts, wake, every).text()[0] != want
        by_runs = len(attack(m, 1000 + k, count, runs, changes, families.split(",") if isinstance(families, str) else [families], reference)[1]) if families else None
        bad = by_file < 5 or by_runs == 0
        missed += bad
        print("%2d %-58s %3d programs of the file%s%s" % (k, name, by_file, "" if by_runs is None else ", %d numbers in runs" % by_runs, "   NOT SEEN" if bad else ""), flush=True)
    print("%d wrong versions, %d not seen" % (last - first + 1, missed))
    sys.exit(1 if missed else 0)


if __name__ == "__main__":
    main()
