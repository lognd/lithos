#!/usr/bin/env python3
"""Reference for page 15 of quartzite 1.0: the start. It says what a program is told about the end of its last run, also when starts were cut off in
between, and in which order a start touches the blocks of a chip. Python 3, standard library only.

usage: python3 -I start.py <file>             prints every program of the file with its result
       python3 -I start.py --check <file>     compares every result with the lines that stand behind it (`= ..`)
       python3 -I start.py --search           every history of runs and starts, with a reset behind each store of a start and of the panic path

A blank line ends a program, `#` starts a comment. The first line is `chip g474 | rp2040 | atmega | uno`; an `uno` is an ATmega whose boot loader has
cleared the flags. A program is a history or a list of blocks.

A history, one line for each run of the tasks and each start:
  no record                         `runtime { panic: reset_system }`
  run <end>                         the tasks ran until one of these resets: `power`, the supply came on and the RAM holds anything; `dip`, it was too
                                    low for a moment and the RAM kept its words; `pin`; `probe`; `watchdog`; `panic <kind> <number>`; `other`,
                                    which only a g474 and an uno have
  start <n> <end>                   a start came as far as step n; `fails`: this step gave up and took the panic path
  .. behind <store> <end>           in a line with step 1 or a panic: the reset came behind this store. Step 1 has, in this order, `nothing`, the
                                    `record` if it writes one, the `note`, the `count` and the `flags`; a panic has the `words` and the `mark`
  repeat <n> <one of these lines>   n times one after the other; of the results only the last one stands
  start                             a start that came to its end. Its line of the result is what the program reads:
  = <cause> | none                      board.reset_cause, and board.blackbox: no record
  = <cause> | <kind> <number> starts <n>    .. or this one. The number of a `place` is that of the step here

A list of blocks:
  watchdog                          the program has a `watchdog` line
  identity <pin> ..                 the pins that name the board
  input <pin> | output <pin>        a pin of its own
  pin <pin> <block>                 a pin that a timer, a port or a converter uses
  block <block> | store | parts     a block without a pin; the stored record; parts on a bus
Each line of the result is one action, with the step of 15.2 in front:
  clock <block>                     the block gets its clock (rp2040: it leaves its reset), and this is read back
  the others                        stack stop cause watchdog values compare speed pins set eeprom store drivers parts kick tick sources tasks
"""
import sys

ENDS = ("power", "dip", "pin", "probe", "watchdog", "other", "path")
FLAGS = {                                           # what a reset leaves in the flags of the chip, in the order of ENDS
    "g474": ("bor pin", "bor pin", "pin", "software pin", "iwdg pin", "option pin", "software pin"),
    "atmega": ("por", "bor", "ext", "ext", "wdt", None, "wdt"),
    "uno": ("",) * 7,
    "rp2040": ("por", "por", "run", "debug", "timer", None, "force"),
}
CAUSE = {                                           # the flags in the order in which they count
    "g474": "bor power, iwdg watchdog, software asked, option unknown, pin pin",             # every reset sets the flag of the pin
    "atmega": "por power, bor power, wdt watchdog, ext pin",
    "uno": "",
    "rp2040": "timer watchdog, force panic, por power, run pin, debug pin",                  # the last three stay when the watchdog resets the chip
}


class Memory:
    """What outlives a reset. The note is a `retained` value (15.6), so a store of it is done or not done."""

    def __init__(self, chip, record=True):
        self.chip, self.keeps = chip, record
        self.flags, self.note, self.box, self.starts = set(), None, None, 0

    def reset(self, end):
        new = set(FLAGS[self.chip][ENDS.index(end)].split())
        if self.chip == "rp2040":
            if end in ("watchdog", "path"):
                self.flags -= {"timer", "force"}
            else:
                self.flags = set()
        self.flags |= new
        if end == "power":
            self.note, self.box, self.starts = None, None, 0

    def shown(self):
        """The cause that the flags show."""
        for pair in filter(None, CAUSE[self.chip].split(", ")):
            flag, cause = pair.split()
            if flag in self.flags:
                return cause if cause != "asked" else "pin" if self.keeps else "panic"       # a debug probe asks for a reset too
        return "unknown"

    def hung(self):
        """The reset came from the watchdog, or the chip shows nothing."""
        return not self.flags or any(pair.split()[0] in self.flags for pair in CAUSE[self.chip].split(", ") if pair.endswith("watchdog"))

    # Each `yield` is a store that is done; a reset can come behind it, or in front of the first one.

    def path(self, kind, number):
        """Step 4 of the panic path. A record that no program has seen yet stays."""
        step, _, seen = self.note or (0, None, True)
        if self.keeps and not (self.box and (self.starts == 0 or step and not seen)):
            yield from self.write(kind, number)

    def write(self, kind, number):
        self.box = None
        yield "away"
        self.starts = 0
        yield "words"
        self.box = kind, number                     # the mark, behind all words
        yield "mark"

    def begin(self):
        """Step 1. The note holds the step at which a start stands, 0 while the tasks run, then what ended the last run, and whether a program has seen
        the record."""
        step, cause, seen = self.note or (0, None, True)
        shown = self.shown()
        yield "nothing"
        if self.box and self.starts == 0:
            seen = False                            # a new one
            cause = cause if step else "panic"
        elif step > 1 and self.hung() and self.keeps and (seen or not self.box):
            yield from self.write("place", step)    # the start before this one stood still there
            seen = False
        yield "record"
        self.note = 1, cause if cause else shown, seen or not self.box
        yield "note"
        self.starts = min(self.starts + 1, 255)
        yield "count"
        if self.chip != "rp2040":
            self.flags = set()
        yield "flags"

    def reaches(self, step):
        self.note = (step,) + self.note[1:]
        yield

    def end(self):
        """The last store before the first task. What the program reads: the cause and the record."""
        told = self.note[1], self.box and self.box + (self.starts,)
        self.note = 0, None, True
        yield
        return told


def all_of(stores, last=None):
    """Carries out stores, up to this one or all, and gives their result."""
    try:
        while next(stores) != last or last is None:
            pass
    except StopIteration as e:
        return e.value


def history(chip, record, lines):
    out, m = [], Memory(chip, record)

    def one(w):
        behind = w[w.index("behind") + 1] if "behind" in w else None
        if w[0] == "start":
            all_of(m.begin(), behind)
        if w == ["start"]:
            cause, box = all_of(m.end())
            return ".%s | %s" % (cause, "%s %s starts %d" % box if box else "none")
        if w[0] == "start" and w[1] != "1":
            all_of(m.reaches(int(w[1])))
        if w[-1] == "fails" or w[1] == "panic":
            all_of(m.path("place", w[1]) if w[-1] == "fails" else m.path(w[2], w[3]), behind)
        m.reset("path" if w[-1] == "fails" or w[1] == "panic" and not behind else w[-1])
    for w in lines:
        many = w[0] == "repeat"
        for k in range(int(w[1]) if many else 1):
            told = one(w[2:] if many else w)
        out += [told] if told else []
    return out


# ---- the order of a start --------------------------------------------------------------------------------------------------------------------------

def port(chip, pin):
    return "gpio" + pin[1] if chip == "g474" else "io" if chip == "rp2040" else None


def order(chip, lines):
    """The actions of a start. Each step first gives the blocks that it touches their clock."""
    said = lambda name: any(w[0] == name for w in lines)
    identity = [p for w in lines if w[0] == "identity" for p in w[1:]]
    own = [w[1] for w in lines if w[0] in ("input", "output")]
    used = [(w[2], w[1]) if w[0] == "pin" else (w[1], None) for w in lines if w[0] in ("pin", "block")]
    blocks = list(dict.fromkeys(b for b, _ in used))                         # in the order of the text
    out, on = [], set()

    def do(step, action, *touched):
        for block in dict.fromkeys(touched):
            if block and block not in on and chip in ("g474", "rp2040"):                     # an ATmega has all clocks on
                on.add(block)
                out.append("%d clock %s" % (step, block))
        out.append("%d %s" % (step, action))
    do(1, "stack")
    do(1, "stop")                                                            # what a boot loader or an earlier run has left running
    do(1, "cause")
    if said("watchdog"):
        do(2, "watchdog startup")
    elif chip in ("atmega", "uno"):
        do(2, "watchdog off")                                                # it still runs behind a panic
    do(3, "values")
    if chip in ("atmega", "uno"):
        do(4, "eeprom")                                                      # while a byte that the reset met is written, no fuse can be read (to check)
    do(4, " ".join(["compare chip"] + identity), {"rp2040": "sysinfo"}.get(chip), *[port(chip, p) for p in identity])
    do(5, "speed", {"g474": "pwr", "rp2040": "pll_sys"}.get(chip))
    if own:
        do(6, "pins " + " ".join(own), *[port(chip, p) for p in own])
    for b in blocks:
        do(7, "set " + b, b)
        pins = [p for c, p in used if c == b and p]
        if pins:
            do(7, "pins %s of %s" % (" ".join(pins), b), *[port(chip, p) for p in pins])
    if said("store"):
        do(7, "store")
    if blocks:
        do(8, "drivers")
    if said("parts"):
        do(8, "parts")
    if said("watchdog"):
        do(9, "kick")                                                        # until the new count is there the old one runs, maybe faster
        do(9, "watchdog run")
        do(9, "kick")
    do(9, "tick", {"g474": "tim6"}.get(chip))                                # the other two take a timer of the core, or one that has its clock
    do(9, "sources")
    do(9, "tasks")
    return out


def result(lines):
    words = [x.split() for x in lines]
    chip, rest = words[0][1], words[1:]
    record = ["no", "record"] not in rest
    rest = [w for w in rest if w != ["no", "record"]]
    return history(chip, record, rest) if any(w[0] in ("run", "start", "repeat") for w in rest) else order(chip, rest)


# ---- every history --------------------------------------------------------------------------------------------------------------------------------

def search(chip, record=True, rule=Memory):
    """All histories, with a reset behind each store. The truth is kept beside the memory: the cause that a program has to be told, or the flags that the
    chip shows as long as no start has noted one; the record that it has to be told, the one that it knows already, and how many starts there were since, at
    least and at most. The watchdog cannot bite in step 1, for it is not on yet. Gives what a program is told wrongly, or None; and the number of states."""
    others = [e for e in ENDS if e not in ("power", "path") and FLAGS[chip][ENDS.index(e)] is not None]
    seen, todo = set(), []

    def put(m, running, cause, owes, known, least, most):
        key = tuple(sorted(m.flags)), m.note, m.box, min(m.starts, 3), running, cause, owes, known, min(least, 3), min(most, 3)
        if key not in seen:
            seen.add(key)
            todo.append((m, running, cause, owes, known, least, most))

    def after(m, end):
        c = rule(chip, record)
        c.flags, c.note, c.box, c.starts = set(m.flags), m.note, m.box, m.starts
        if end:
            c.reset(end)
        return c

    def flags(end, before=()):
        c = Memory(chip, record)
        c.flags = set(before)
        c.reset(end)
        return frozenset(c.flags)

    def said(cause):
        c = Memory(chip, record)
        c.flags = set(cause)
        return cause if isinstance(cause, str) else c.shown()
    silent = others if chip == "uno" else ["watchdog"]                       # a start that these end stood still, as far as one can see
    put(after(rule(chip, record), "power"), False, flags("power"), None, None, 0, 0)
    while todo:
        m, running, cause, owes, known, least, most = todo.pop()
        if running:                                                          # the run ends with a reset, or with a panic that is cut off behind each store
            for end in ["power"] + others:
                put(after(m, end), False, flags(end), None, known if end != "power" else None, 0, 0)
            c = after(m, None)
            for _ in c.path("index", 7):
                for end in others:
                    put(after(c, end), False, "panic" if c.box else flags(end), ("index", 7) if c.box else None, None, 0, 0)
            put(after(c, "path"), False, "panic" if record else flags("path"), ("index", 7) if record else None, None, 0, 0)
            continue
        c, noted = after(m, None), False                                     # a start
        lies = m.box and m.note and (m.starts == 0 or not m.note[2])         # a record that waits, else this start has to write the one that is owed
        for step, part in [(1, c.begin), (2, lambda: c.reaches(2)), (5, lambda: c.reaches(5))]:
            for _ in part():
                noted = noted or c.note != m.note
                for end in others if step > 1 else [e for e in others if e != "watchdog"]:            # it is cut off
                    fixed = said(cause) if noted or isinstance(cause, str) else flags(end, cause)     # else two resets show their flags together
                    cut, debt = after(c, end), owes
                    if owes and not lies and not noted and (c.box is None or c.box is m.box) and not cut.hung():
                        debt = None                                          # the second reset wipes out what the first one showed
                    if not owes and step > 1 and end in silent and record:
                        debt = "place", step
                    put(cut, False, fixed, debt, known if c.box is m.box else None, least if debt and owes else 0, most + 1 if debt and owes else 0)
                put(after(c, "power"), False, flags("power"), None, None, 0, 0)
            if step > 1:                                                     # the step gives up
                f = after(c, None)
                all_of(f.path("place", step))
                new = not owes and record
                put(after(f, "path"), False, said(cause), ("place", step) if new else owes, known, 0 if new else least + 1, 0 if new else most + 1)
        told, box = all_of(c.end())
        if told != said(cause):
            return "a program is told .%s, and it was .%s" % (told, said(cause)), len(seen)
        if (box and box[:2]) != (owes or known):
            return "a program is told %s, and it was %s" % (box, owes or known), len(seen)
        if owes and not min(least + 1, 3) <= box[2] <= most + 1:
            return "a program is told of %d starts since, and it were %d" % (box[2], most + 1), len(seen)
        put(c, True, "", None, box and box[:2], 0, 0)
    return None, len(seen)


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


def main(args):
    if args == ["--search"]:
        for chip in FLAGS:
            for record in (True, False):
                bad, states = search(chip, record)
                print("%-7s %-14s %s, %d states" % (chip, "with a record" if record else "without one", bad or "holds", states), flush=True)
        return 0
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    programs, bad = read(args[-1]), 0
    for lines, want in programs:
        got = result(lines)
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
