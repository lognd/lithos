#!/usr/bin/env python3
"""Reference for page 12 of quartzite 1.0: how long a release and how long a transaction can last. Python 3, standard library only.

usage: python3 -I response_times.py [--terms] <file>     solves every program of the file, one line of results for each
       python3 -I response_times.py --check <file>       compares every program with the results that stand behind it (`= ..`)

A program is a list of lines, the rows in the order of their `run` lines; a blank line ends it, `#` starts a comment. Times are
whole numbers of one unit, rounded against the program: work and waits up, periods down. A higher level is more urgent.
  idle <n>                                      the core sleeps when nothing runs, and needs <n> to run again (12.4)
  masks all                                     a core that cannot mask by level: every section holds every row up
  row <name> <level> C=<n> [T=<n>] [D=<n>] [J=<n>] [from=<row>] [n=<n>] [by=<name>:<k>,..] [q=<n>]
        C      processor time of one release                T      least time between two releases, `?` where starts can pile up
        D      deadline, T if absent                        J      how long after it is due a release can become ready, 0 if absent
        from   its starter (12.5); J follows, do not write it. Without T a signal of one release of that row starts one release of
               this one, T is that of the starter, and from a row with n > 1 starts can pile up. With T the starter is the tick: it
               releases this one, or lets a start go that had to wait
        n      the most releases in any time T, 1 if absent; C is that of one of them
        by     a driver's interrupt: releases of these causes bring it about, one of them at most k times
        q      how many of its events can still come from releases that have ended (the queue of a serial port)
  back <name> C=<n>                             a background context, below every row
Then what is inside the context that stands above:
  wait <n>                                      one wait outside its transactions, at most so long
  sec <n> <ceiling>                             a section: a `lock` body or a generated one of that length (inside C)
  hold <c> <w> <ceiling> [<m>]                  a transaction: c the processor time in it (inside C), w the sum of the waits in it,
                                                m their number, 1 if absent and w > 0
The result: `a=6` the number R of each row, from the moment it is ready, or its starter with it where the two are one job (12.5);
`lo.0=32` the number W of each transaction that can hold up a row; or
  Q34501 a 12       the highest row that misses (of one level the first), and J + R; not one whose J holds the R of a row that misses
  Q34501 a over 12  J + R is above T, so it can still be open when it is due again, and nobody knows how long: J and the work that
                    falls into one period make 12
  w:starts_can_pile_up  low:rests_on(w)         rows without a number, and why: w is the first open row that `low` needs
Refused before anything is computed, the first of these: `Q34220 a`, a row in a ring of starts; `Q34001 h`, a row with `n` > 1 or with
`by` that waits (it is a handler); `Q34504 a`, D > T.
"""
import sys

class Context:
    def __init__(self, w, line):
        self.back, self.name, self.line = w[0] == "back", w[1], line
        self.level = -1 if self.back else int(w[2])
        d = {"C": 0, "T": 0, "D": 0, "J": 0, "n": 1, "q": 0, "from": None, "by": ""}
        d.update(p.split("=") for p in w[2 if self.back else 3:])
        self.starter, self.piles = d.pop("from"), d["T"] == "?"
        self.by = [(g.split(":")[0], int(g.split(":")[1])) for g in d.pop("by").split(",") if g]
        for k, v in d.items():
            setattr(self, k, 0 if v == "?" else int(v))
        self.waits, self.secs, self.holds = [], [], []


def read(text):
    """[(contexts, wake-up time, masks all, the expected line)]"""
    programs, now, wake, every, want = [], [], 0, False, None
    for line in text.splitlines() + [""]:
        w = line.split("#")[0].split()
        if not w:
            if now:
                programs.append((now, wake, every, want))
            now, wake, every, want = [], 0, False, None
        elif w[0] == "=":
            want = " ".join(w[1:])
        elif w[0] == "idle":
            wake = int(w[1])
        elif w[0] == "masks":
            every = True
        elif w[0] in ("row", "back"):
            now.append(Context(w, len(now)))
        elif w[0] == "wait":
            now[-1].waits.append(int(w[1]))
        elif w[0] == "sec":
            now[-1].secs.append((int(w[1]), int(w[2])))
        else:
            c, s = int(w[1]), int(w[2])
            now[-1].holds.append((c, s, int(w[3]), int(w[4]) if len(w) > 4 else int(s > 0)))
    return programs


def up(a, b):
    return -(-a // b) if a > 0 else 0


class Program:
    def __init__(self, contexts, wake=0, every=False):
        self.all, self.rows = contexts, [c for c in contexts if not c.back]
        self.top = 1 + max([c.level for c in contexts] + [t for c in contexts for _, t in c.secs] + [h[2] for c in contexts for h in c.holds])
        self.by = {c.name: c for c in self.rows}
        for c in contexts:
            c.secs2 = [(n, self.top if every else t) for n, t in c.secs]
            c.holds2 = [(h[0], h[1] + h[3] * wake, h[2]) for h in c.holds]            # a wait in a transaction ends when the core is awake
            c.H = sum(h[1] for h in c.holds2)                        # its waits inside its transactions
            c.S = sum(c.waits) + c.H                                 # all its waits
            c.o = len(c.waits)                                       # the number of those outside
            c.E = c.C + c.H                                          # what one release can take from the rows below
        self.wake = wake
        self.refused = self.first_mistake()
        if self.refused:
            return
        for c in self.rows:
            c.piles = c.piles or bool(c.starter) and not c.T and self.by[c.starter].n > 1        # a burst can start the next one while the last runs
        for c in self.rows:
            g, known = c, not c.piles
            while g.starter and not g.T:
                g = self.by[g.starter]
                known = known and not g.piles
            c.period = g.T if known else 0                           # its own, or that of its starter
            c.D = c.D or c.period
        self.refused = next(("Q34504 " + c.name for c in self.rows if c.period and c.D > c.period), None)
        asks = {c.name: {j.name for j in self.rows if j is not c and (j.level >= c.level or j.name == c.starter)} for c in self.rows}
        for _ in self.rows:
            asks = {a: b.union(*(asks[x] for x in b)) for a, b in asks.items()}       # .. and what those ask for
        self.why = {}                                                # the rows without a number, and the reason
        for c in self.rows:
            roots = [j.name for j in self.rows if j.piles and j.name in asks[c.name]]
            if c.piles or roots:
                self.why[c.name] = "starts_can_pile_up" if c.piles else "rests_on(%s)" % roots[0]
        self.solved = [c for c in self.rows if c.name not in self.why]
        # only a transaction that can hold up a row with a number takes part
        self.holds = [(l, k) for l in contexts for k, h in enumerate(l.holds2) if any(l.level < i.level <= h[2] for i in self.solved)]

    def first_mistake(self):
        for c in self.rows:
            seen, g = set(), c
            while g.starter and g.name not in seen:
                seen.add(g.name)
                g = self.by[g.starter]
            if seen and g is c:                                      # not a row that only hangs on a ring
                return "Q34220 " + c.name
        return next(("Q34001 " + c.name for c in self.rows if (c.n > 1 or c.by) and (c.o or c.S)), None)

    def tied(self, j):
        """is j one job with its starter: that lies at or above it and never waits outside a transaction, so one of the two is always open"""
        return self.by[j.starter].level >= j.level and not self.by[j.starter].o

    def late(self, j, R):
        """J: how long after it is due a release can become ready, or its starter with it (12.5)"""
        if not j.starter:
            return j.J
        return self.late(self.by[j.starter], R) if self.tied(j) else self.end(self.by[j.starter], R)

    def end(self, j, R):
        """how long after it is due a release can end; one that is open for longer than its period is refused, and counts as ending then"""
        return min(self.late(j, R) + R[j.name], j.period)

    def count(self, j, t, R):
        """the most releases of j that can take time from a row in a window t"""
        c = j.n * up(t + (self.end(j, R) - j.E if j.o else self.late(j, R)), j.period)
        if j.by and all(g in R for g, _ in j.by):
            c = min(c, j.q + sum(k * self.by[g].n * up(t + self.late(j, R) + self.end(self.by[g], R), self.by[g].period) for g, k in j.by))
        return c

    def blocking(self, i, W):
        most, source = self.wake, "waking up"
        for l in self.all:
            if l.level < i.level:
                c = [(n, "a section of %s" % l.name) for n, top in l.secs2 if top >= i.level]
                c += [(W[l.name, k], "transaction %d of %s" % (k, l.name)) for k, h in enumerate(l.holds2) if h[2] >= i.level]
                for n, s in c:
                    if n > most:
                        most, source = n, s
        return most, source

    def terms(self, i, R, W):
        """the right side of the equation of row i, term by term"""
        b, source = self.blocking(i, W)
        t = [("own", i.n * i.C), ("waits", i.S), ("%d x %s" % (i.o + 1, source), (i.o + 1) * b)]
        return t + [(j.name, self.count(j, R[i.name], R) * j.E) for j in self.rows if j is not i and j.level >= i.level]

    def solve(self):
        """the least numbers that satisfy every equation; R ends at T, and W where the rows above have taken the longest T of a row that it
        can hold up: more is refused anyway"""
        R = {i.name: 0 for i in self.solved}
        W = {(l.name, k): 0 for l, k in self.holds}
        cap = {(l.name, k): sum(l.holds2[k][:2]) + max(i.period for i in self.solved if l.level < i.level <= l.holds2[k][2]) for l, k in self.holds}
        old = None
        while old != (R, W):
            old = (dict(R), dict(W))
            for i in self.solved:
                R[i.name] = min(sum(v for _, v in self.terms(i, R, W)), i.period)
            for l, k in self.holds:
                c, w, top = l.holds2[k]
                W[l.name, k] = min(c + w + sum(self.count(j, W[l.name, k], R) * j.E for j in self.rows if j.level > top), cap[l.name, k])
        return R, W

    def text(self):
        """(the line of results, the terms of the row that misses or of all rows)"""
        if self.refused:
            return self.refused, {}
        R, W = self.solve()
        terms = {i.name: self.terms(i, R, W) for i in self.solved}
        ends = {i.name: self.late(i, R) + sum(v for _, v in terms[i.name]) for i in self.solved}           # J + R, or more where R was cut
        miss = {i.name for i in self.solved if ends[i.name] > i.D}

        def led(i):                                                  # its J holds the R of a row that misses
            return bool(i.starter) and (i.starter in miss and not self.tied(i) or led(self.by[i.starter]))

        bad = [i for i in self.solved if i.name in miss and not led(i)]
        out = ["%s=%d" % x for x in R.items()] + ["%s.%d=%d" % (a, k, v) for (a, k), v in W.items()]
        if bad:
            i = max(bad, key=lambda c: (c.level, -c.line))
            out = ["Q34501 %s %s%d" % (i.name, "over " if ends[i.name] > i.period else "", ends[i.name])]
            terms = {i.name: [("before it is ready", self.late(i, R))] + terms[i.name]}
        return " ".join(out + ["%s:%s" % x for x in self.why.items()]), terms


def main():
    a = sys.argv[1:]
    flags = [x for x in a if x.startswith("--")]
    files = [x for x in a if not x.startswith("--")]
    if len(files) != 1:
        sys.exit(__doc__)
    bad = n = 0
    for n, (contexts, wake, every, want) in enumerate(read(open(files[0]).read()), 1):
        got, terms = Program(contexts, wake, every).text()
        if "--check" in flags:
            if got != want:
                bad += 1
                print("program %d: %s, expected %s" % (n, got, want))
            continue
        print(n, got)
        if "--terms" in flags:
            for name, t in terms.items():
                print("   ", name, "=", " + ".join("%d (%s)" % (v, k) for k, v in t if v))
    if "--check" in flags:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
