#!/usr/bin/env python3
"""Reference for page 15a of quartzite 1.0: the stored record. It says which of two pages holds the record, gives the steps of a save and the bytes
of a head, and goes through every history of saves, errors and power cuts. Python 3, standard library only.

usage: python3 -I store.py <file>             prints every program of the file with its steps
       python3 -I store.py --check <file>     compares every program with the steps that stand behind it (`= ..`)
       python3 -I store.py --search           the search over every history, for a flash and for an EEPROM (under a minute)

A program is one start and its saves; a blank line ends it, `#` starts a comment:
  memory flash | eeprom <n>         the kind of memory, and the number of marks in a page
  page a .. and page b ..           what the start has read: `damaged` when the checksum is wrong, else `<record> <number> <done> <marks>`.
                                    The word `done` and each mark read as 0, set, or as -, free: `page a slow 7 0 00--`.
                                    A mark is begun when the one before it holds, so the set ones are a row without a gap.
                                    `damaged <record>`: the words of the record read as this one all the same
  save <record>                     st.save(..)
  save <record> fails <k>           the memory reports an error in step k of this save, and the program goes on
Each line of the result is one step:
  load <record> | load none         what st.load() gives, after the start and after each save
  zero <page> mark <i> | done | head      these words are programmed with zeros
  erase <page>                      a flash erases the page as a whole
  erase <page> mark <i> | done     an EEPROM erases single bytes
  write <page> record <record>      one word after another, each of them, also one that reads right already
  write <page> head <number>        the number, with the checksum over layout, record and number
  saved | error Failed              how the save ends
Or a program is one line. `head <bytes of the record> of <text of its layout> number <n>` gives the eight bytes of the head.
`time flash <marks> record <words> erase <t> word <t>` and `time eeprom <marks> record <bytes> erase <t> write <t> both <t>` give the longest time of the
first save on a new device, and of any later one: `first <t> later <t>`. On an EEPROM zeros are written alone, `write`, and a byte of the record or of
the head is erased and written, `both`.
"""
import sys

A, B = 0, 1


class Run:
    """What a start has read, kept up to date by its saves."""
    __slots__ = ("pages", "at", "sure", "bare")

    def __init__(self, pages, at=None, sure=False, bare=False):
        self.pages = list(pages)                    # for each page None, when its checksum is wrong, or (record, number, last set mark or -1, done)
        self.at = at                                # the page that holds the record, or None
        self.sure = sure                            # this run has made sure of the record
        self.bare = bare                            # a save went on without a free mark, and none has returned since; only the search asks


def rank(page):
    """The rank of the last mark that is set."""
    return page[1] + 2 * page[2]


def head(record, layout, number):
    """The eight bytes of a head: the number, and the CRC-32 over the text of the layout, the record and the number; the low byte first."""
    crc, low = 0xFFFFFFFF, number.to_bytes(4, "little")
    for byte in layout.encode("ascii") + record + low:
        crc ^= byte
        for _ in range(8):
            crc = crc >> 1 ^ (0xEDB88320 if crc & 1 else 0)
    return low + (crc ^ 0xFFFFFFFF).to_bytes(4, "little")


def start(pages):
    """The page whose last mark has the highest rank holds the record."""
    counting = [p for p in (A, B) if pages[p] and pages[p][2] >= 0]
    return Run(pages, max(counting, key=lambda p: rank(pages[p])) if counting else None)


def load(run):
    return None if run.at is None else run.pages[run.at][0]


def save(run, record, eeprom, marks):
    """The steps of a save. A step is done when the generator goes on; what `run` says holds at each step, also when the step fails."""
    if run.sure and record == load(run):
        return
    run.sure = False
    if run.at is None:                                                       # nothing is stored: both pages are cleared
        to, number = A, 1
        yield from clear(run, B, eeprom, marks)
        yield from clear(run, A, eeprom, marks)
    else:
        at, to = run.at, B - run.at
        old, number, last, done = run.pages[at]
        yield "zero", at, last                                               # step 1: the record holds from now on
        while run.pages[to] and rank(run.pages[to]) + 2 > rank(run.pages[at]):         # and stands above all that the other page can still show
            if last + 1 == marks:
                run.bare = True                                              # no mark is free: the save goes on without this
                break
            yield "zero", at, last + 1
            last += 1
            run.pages[at] = old, number, last, done
        if record == old and done and last + 1 < marks:                      # step 2
            run.sure = True
            return
        yield from clear(run, to, eeprom, marks)                             # step 3
        if eeprom and last + 1 < marks:                                      # a page without a free mark stays full: so the next save writes a new copy
            for i in range(last + 1, 0, -1):
                yield "erase", at, i
                last = min(last, i - 1)
                run.pages[at] = old, number, last, done
        number += 2 * (last + 1) + 1
    yield "write", to, "record", record                                      # step 4
    yield "write", to, "head", (number, record)
    run.pages[to] = record, number, -1, False
    yield "zero", to, 0                                                      # step 5: from here on this is the record
    run.pages[to] = record, number, 0, False
    run.at = to
    yield "zero", to, "done"
    run.pages[to] = record, number, 0, True
    run.sure, run.bare = True, False


def clear(run, page, eeprom, marks):
    """First the page can never count again, then it is made empty."""
    yield "zero", page, "head"
    run.pages[page] = None
    if eeprom:
        yield "erase", page, "done"
        for i in reversed(range(marks)):
            yield "erase", page, i
    else:
        yield "erase", page, "all"


def longest(eeprom, marks, words, erase, word, both=0):
    """The longest time of the first save, and of a save that finds something stored, over all that a start can read."""
    def last(pages):
        part = {"record": words, "head": 8 if eeprom else 1}
        return sum((erase if s[0] == "erase" else both if eeprom and s[0] == "write" else word) * part.get(s[2], 1) for s in save(start(pages), "new", eeprom, marks))
    held = [("old", 1, i, True) for i in range(marks)]
    beside = lambda top: [None] + [("half", top + more, i, False) for more, i in ((3, -1), (1, -1), (-1, 0))]           # as high as the other page can stand
    return last([None, None]), max(last([a, b]) for a in held for b in beside(rank(a)) if not b or b[1] > 1)


# ---- programs and vectors --------------------------------------------------------------------------------------------------------------------------

def read(path):
    """The programs of a file: (their lines, the lines of their result)."""
    out, cur = [], ([], [])
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            cur[line.startswith("= ")].append(line[2:] if line.startswith("= ") else line)
        elif cur[0]:
            out.append(cur)
            cur = ([], [])
    return out


def text(step):
    part = step[2] if isinstance(step[2], str) else "mark %d" % step[2]
    line = "%s %s" % (step[0], "ab"[step[1]]) + ("" if part == "all" else " " + part)
    return line + (" %s" % (step[3][0] if part == "head" else step[3]) if step[0] == "write" else "")


def steps(lines):
    """The result of one program."""
    words = [x.split() for x in lines]
    if words[0][0] == "head":
        w = words[0]
        return [" ".join("%02x" % x for x in head(bytes(int(x, 16) for x in w[1:w.index("of")]), w[w.index("of") + 1], int(w[-1])))]
    if words[0][0] == "time":
        return ["first %d later %d" % longest(words[0][1] == "eeprom", *(int(x) for x in words[0][2::2]))]
    kind, marks = next((w[1] == "eeprom", int(w[2])) for w in words if w[0] == "memory")
    pages = [None, None]
    for w in words:
        if w[0] == "page" and w[2] != "damaged":
            pages["ab".index(w[1])] = w[2], int(w[3]), w[5].rfind("0"), w[4] == "0"
    run = start(pages)
    out = ["load %s" % (load(run) or "none")]
    for w in words:
        if w[0] == "save":
            fails, end = int(w[3]) if len(w) > 2 else 0, "saved"
            for k, step in enumerate(save(run, w[1], kind, marks), 1):
                out.append(text(step))
                if k == fails:
                    end = "error Failed"
                    break
            out += [end, "load %s" % (load(run) or "none")]
    return out


# ---- every history --------------------------------------------------------------------------------------------------------------------------------

E, ZEROS, OTHER = "-", "0", "?"                     # what a word can read as, beside the words of a record and a head


class Search:
    """Every history of starts, saves, errors and power cuts, for any number of them.

    A word is the set of what a start can read from it, anew at each start. After a step that is done it is one content. A step that is
    cut or fails leaves what was there before, the new content and anything else, on an EEPROM an erased byte too; a cut erase of a whole page
    leaves each word as it was, erased, zeros or anything else. Zeros that hold stay zeros when they are programmed again.
    A record is only `last`, the one of the last save that returned, `cut`, one of a save after it that did not, or `old`. The numbers of the two
    pages count from the lower one, and of marks that hold only the last one is kept when `endless` is asked for: so the states are finite.
    To hold: a start gives `last` or `cut`, and none only if no save has returned yet. When the marks have run out this is not asked of the save
    that goes on without them and of what follows until a save has returned; from then on it has to hold again."""

    def __init__(self, eeprom, words, heads, marks, endless):
        self.eeprom, self.marks, self.endless = eeprom, marks, endless
        self.first, self.done = words, words + heads                         # places: record words, head words, done, marks
        self.memo, self.plans = {}, {}
        self.pages, self.known = [], {}                                      # a page is a number here: its place in this list

    def once(self, what, page, *more):
        """what(page, ..), computed once; a page that comes out is given its number."""
        key = (what.__name__, page) + more
        if key not in self.memo:
            out = what(self.pages[page], *more)
            self.memo[key] = self.number(out) if isinstance(out, tuple) else out
        return self.memo[key]

    def number(self, words):
        if words not in self.known:
            self.known[words] = len(self.pages)
            self.pages.append(words)
        return self.known[words]

    def places(self, step):
        """A step of the rule as steps of the memory: (kind, place, new content)."""
        kind, _, part = step[:3]
        if part == "all":
            return [("all", 0, E)]
        new = step[3] if kind == "write" else ZEROS if kind == "zero" else E
        span = {"record": range(self.first), "head": range(self.first, self.done), "done": [self.done]}.get(part)
        return [(kind, i, new) for i in (span if span is not None else [self.done + 1 + part])]

    def after(self, page, one, cut):
        kind, i, new = one
        words = list(page)
        if kind == "all":
            words = [w | {E, ZEROS, OTHER} if cut else frozenset(E) for w in words]
        elif not cut:
            if kind == "write" and not self.eeprom and words[i] != frozenset(E):
                raise ValueError("the flash refuses to write over a word that is not erased")
            words[i] = frozenset([new])
        elif not (kind == "zero" and words[i] == frozenset(ZEROS)):
            words[i] = words[i] | {new, OTHER} | ({E} if kind == "write" and self.eeprom else set())
        return tuple(words)

    def readings(self, page):
        """All that a start can read: the pages for `Run`."""
        record, head, done, marks = page[:self.first], page[self.first:self.done], page[self.done], page[self.done + 1:]
        whole = [h for h in head[0] if isinstance(h, tuple) and all(h in w for w in head) and all(h[1] in w for w in record)]
        lasts = [i for i, w in enumerate(marks) if w != frozenset(E) and all(E in x for x in marks[i + 1:])] + [-1] * all(E in w for w in marks)
        out = [(h[1], h[0], i, d) for h in whole for i in lasts for d in {x != E for x in done}]
        return out + [None] * (not whole or any(len(w) > 1 for w in record + head))

    def rename(self, page, *names):
        """Other names for records, `cut last` for example: the record `cut` is called `last` from now on."""
        to = dict(n.split() for n in names)
        return tuple(frozenset((x[0], to.get(x[1], x[1])) if isinstance(x, tuple) else to.get(x, x) for x in w) for w in page)

    def count(self, page, by):
        return tuple(frozenset((x[0] + by, x[1]) if isinstance(x, tuple) else x for x in w) for w in page)

    def shape(self, page):
        """The lowest number in it, whether it is the only one, and how many of its marks hold beside the next one that holds too."""
        numbers, marks, drop = {x[0] for w in page for x in w if isinstance(x, tuple)}, page[self.done + 1:], 0
        while self.endless and len(numbers) == 1 and drop + 1 < self.marks and marks[drop] == marks[drop + 1] == frozenset(ZEROS):
            drop += 1
        return [min(numbers) + 2 * drop if numbers else None, drop]

    def shorter(self, page, drop):
        return self.count(page[:self.done + 1] + page[self.done + 1 + drop:] + (frozenset(E),) * drop, 2 * drop)

    def normal(self, pages, run):
        """The same state with the lowest numbers."""
        pages, known, low = list(pages), list(run.pages) if run else [None, None], []
        for q in (A, B):
            number, drop = self.once(self.shape, pages[q])
            if drop:
                pages[q] = self.once(self.shorter, pages[q], drop)
                known[q] = known[q] and (known[q][0], known[q][1] + 2 * drop, known[q][2] - drop, known[q][3])
            low += [number] * (number is not None)
        by = 1 - min(low or [1])
        if by:
            pages = [self.once(self.count, p, by) for p in pages]
            known = [p and (p[0], p[1] + by) + p[2:] for p in known]
        return pages[A], pages[B], run and tuple(known) + (run.at, run.sure, run.bare)

    def plan(self, known, record):
        """The steps of one save with what the run knows at each, and what it knows at the end."""
        if (known, record) not in self.plans:
            run, out = Run(known[:2], *known[2:]), []
            now = lambda: Run([p and ("cut" if p[0] == "new" else p[0],) + p[1:] for p in run.pages], run.at, run.sure, run.bare)
            for step in save(run, record, self.eeprom, self.marks):
                out += [(step[1], one, now()) for one in self.places(step)]
            self.plans[known, record] = out, run
        return self.plans[known, record]

    def run(self):
        """None when the rule holds in all states, else what a start gave."""
        todo, self.seen = [], set()

        def put(pages, returned, bare, run):
            state = self.normal(pages, run) + (returned, bare)
            if state not in self.seen:
                self.seen.add(state)
                todo.append(state)
        for before in (E, OTHER):                                            # a new device; two pages in which something else lay
            put([self.number((frozenset(before),) * (self.done + 1 + self.marks))] * 2, False, False, None)
        while todo:
            a, b, known, returned, bare = todo.pop()
            if known is None:                                                # the power is off: a start reads each word once
                for pages in ((x, y) for x in self.once(self.readings, a) for y in self.once(self.readings, b)):
                    run = start(pages)
                    if not bare and (load(run) == "old" or load(run) is None and returned):
                        return "a start gives %s" % ("an old record" if load(run) else "none")
                    put([a, b], returned, bare, run)
                continue
            put([a, b], returned, bare, None)
            given = known[known[2]][0] if known[2] is not None else None
            if given == "old" and not bare:
                return "load gives an old record behind a save"
            for record in ["new"] + [given] * (given is not None) + ["cut"] * (given != "cut"):           # one that was cut off is saved again too
                pages, (parts, end) = [a, b], self.plan(known, record)
                for q, one, run in parts:
                    if run.bare and self.endless:
                        return "a row of marks without an end runs out"
                    if one[:2] == ("write", 0):                              # what lay there before must not pass for a part of the new record
                        pages[q] = self.once(self.rename, pages[q], "last old", *["cut old"] * (record != "cut"))
                    before = pages[q]
                    pages[q] = self.once(self.after, before, one, True)
                    loose = [self.once(self.rename, p, "new cut") for p in pages]
                    put(loose, returned, bare or run.bare, None)             # the power is cut in this step
                    put(loose, returned, bare or run.bare, run)              # the memory reports an error, and the program goes on
                    pages[q] = self.once(self.after, before, one, False)
                    put([self.once(self.rename, p, "new cut") for p in pages], returned, bare or run.bare, None)            # .. behind this step
                names = [("last old", "cut old", "new last")] * 2
                if record != "new":
                    names = [("%s last" % record,) if q == end.at else ("last old", "cut old") for q in (A, B)]
                told = [p and (dict(x.split() for x in n).get(p[0], p[0]),) + p[1:] for p, n in zip(end.pages, names)]
                put([self.once(self.rename, p, *n) for p, n in zip(pages, names)], True, False, Run(told, end.at, end.sure))
        return None


SEARCHES = [("flash, a record of two words, marks without end", False, 2, 1, 3, True), ("flash with 4 marks, also when none is free any more", False, 1, 1, 4, False),
            ("EEPROM, a head of two bytes, 3 marks, also when none is free any more", True, 1, 2, 3, False)]


def main(args):
    if args == ["--search"]:
        for name, *how in SEARCHES:
            search = Search(*how)
            bad = search.run()
            print("%s: %s, %d states" % (name, bad or "holds", len(search.seen)), flush=True)
            if bad:
                return 1
        return 0
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    programs, bad = read(args[-1]), 0
    for lines, want in programs:
        got = steps(lines)
        if args[0] != "--check":
            print("\n".join(lines + ["= " + x for x in got]) + "\n")
        elif got != want:
            bad += 1
            print("\n".join(lines) + "\n  expected: %s\n  computed: %s" % ("; ".join(want), "; ".join(got)))
    if args[0] == "--check":
        print("%d programs, %d differ" % (len(programs), bad))
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
