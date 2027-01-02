#!/usr/bin/env python3
"""Reference for the timers of quartzite 1.0 (pages 9 and 9c): what the outputs of a channel do, which pulses a stepper gets, what an encoder counts.
Python 3, standard library only, exact.

usage: python3 -I timers.py <file>             prints every question of the file with its answer
       python3 -I timers.py --check <file>     compares every answer with the one that stands behind the question (`= ..`)

A question is a few lines; a blank line ends it, `#` starts a comment. The first line says what there is, each other one what happens at which moment.
What happens at the same moment as an update, a pulse or an edge happens behind it. The last line, `until 120`, ends the look.

  timer edge count 24                    a channel, in clocks; moment 0 is an update. `center`: it counts up and down, the period has 48 clocks and
                                         begins in the middle of the gap. More words: `repeat 2`, `dead 5` (a pair with this dead time), `break`,
                                         `max 88%`, `bits 5` (the compare register; 16 without it), `fall 4` (how
                                         long a gate conducts at most when all outputs are switched off)
    7 duty 50%   30 enable   33 disable   35 line low   40 line high   41 tripped   50 panic
  = out 24-36 48-60 | out_n .. | enable yes | tripped no | update 0 24 48        when each output is on, what the calls give, when `update` comes

  steps rate 50..8000                    a stepper, in microseconds; each rate divides 1,000,000. `setup 20`: it has a direction, with this time
                                         from its change to a pulse
    0 rate 1000   0 stop_after 3   0 stop_at 200   0 start   5 start back   6 endless   6 endless back   9 done
  = pulses 0 1000 2000 | start yes | done 1 | back 5          `endless` is the call `start_endless`

  encoder entry 3 read 5 a 0 b 0         a count by a handler: how long behind an edge of A it begins, and how long until it looks at both lines
    10 a 1   40 b 1
  = count 1
  encoder edge 12.5% fastest 6000        its deadline; edge: the least share of a period of a line that lies between two edges of the two lines
  = deadline 41.6667us, edges of a 83.3333us apart
"""
import sys
from fractions import Fraction as F
from math import floor

ROUND = 2**32


def share(t):
    return F(t.rstrip("%")) / 100


# ---- the outputs of a channel ------------------------------------------------------------------------------------------------------------------------

def gates(events, has_break, starts_on, wait):
    """When the outputs are let through, and what the calls give. `wait`: how long they stay off at least. Of a fault the program only knows that it was
    before its next call, so the time runs from there."""
    unseen, free = False, 0
    on, active, tripped, dead, since, open_, said = starts_on, False, False, False, 0, [], []
    for t, what, *more in events:
        before = on
        if unseen and what in ("enable", "tripped", "disable"):
            unseen, free = False, t + wait
        if what == "line":
            active = more[0] == "low"
            if active and has_break:
                unseen = unseen or on
                on, tripped = False, True
        elif what == "enable":
            works = not (active and has_break) and not dead and t >= free
            if works:
                on, tripped = True, False
            said.append("enable " + ("yes" if works else "no"))
        elif what == "tripped":
            said.append("tripped " + ("yes" if tripped else "no"))
        elif what in ("disable", "panic"):
            free = t + wait if on else free
            on, dead = False, dead or what == "panic"
        if on and not before:
            since = open_.pop()[0] if open_ and open_[-1][1] == t else t
        if before and not on:
            open_.append((since, t))
    return open_ + [(since, float("inf"))] * on, said


def outputs(has, center, events, until):
    """A pulse is the share of the period that the duty asks for. An output goes on `dead` clocks behind the moment at which the other one goes off."""
    count, repeat, dead = int(has["count"]), int(has.get("repeat", 1)), int(has.get("dead", 0))
    top = 2 ** int(has.get("bits", 16)) - 1 - center                         # 100% needs a compare value that the counter never reaches
    if count > top:
        return "refused: the counter ends at %d" % top
    most, period = floor(share(has.get("max", "100%")) * count), count * (2 if center else 1)
    duties = [(-1, 0)] + [(t, min(floor(share(more[0]) * count + F(1, 2)), most)) for t, what, *more in events if what == "duty"]
    updates = range(0, until, period * repeat)
    on = []                                                                  # the pulses, with no gap between two that touch
    for start in range(0, until + period, period):
        steps = [n for t, n in duties if t < start - start % (period * repeat)][-1]
        a, b = (start + count - steps, start + count + steps) if center else (start, start + steps)
        if a < b:
            if on and on[-1][1] == a:
                a = on.pop()[0]
            on.append((a, b))
    off = [(a, b) for a, b in zip([-dead] + [b for a, b in on], [a for a, b in on] + [until + dead]) if a < b]
    open_, said = gates(events, "break" in has, not ("dead" in has or "break" in has), int(has.get("fall", -dead)) + dead)
    def line(name, pulses):
        seen = [(max(a + dead, c, 0), min(b, d, until)) for a, b in pulses for c, d in open_]
        return " ".join([name] + ["%d-%d" % s for s in seen if s[0] < s[1]])
    return " | ".join([line("out", on)] + [line("out_n", off)] * ("dead" in has) + said + ["update " + " ".join(map(str, updates))])


# ---- steps -------------------------------------------------------------------------------------------------------------------------------------------

def steps(has, events, until):
    """`begins` is the moment of the next pulse, or None: then the motor rests. `target` is the end, and stays when it is reached; at first it is 0, where
    the motor stands. None: it has no end."""
    period, setup = 10**6 // int(has["rate"].split("..")[0]), int(has.get("setup", 0))
    made, target, begins, free, back, turns, pulses, said = 0, 0, None, 0, False, 0, [], []
    for t, what, *more in events + [(until - 1, "end")]:
        while begins is not None and begins <= t:
            pulses.append(begins)
            made += 1
            free = begins + period                                           # until then the last pulse has its time
            begins = free
            if made == target:
                begins = None
        if what == "rate":
            period = 10**6 // int(more[0])
        elif what in ("stop_after", "stop_at"):
            n = int(more[0]) if what == "stop_after" else (int(more[0]) - made) % ROUND
            target = made + (n if what == "stop_after" or n < ROUND // 2 else 0)
            if target == made and begins is not None:
                begins = None
                if turns > t:                                                # the direction has not changed yet, and stays
                    back = not back
                    said = [s for s in said if s[0] != turns or s[1][:2] in ("do", "st")]
                turns = 0
        elif what in ("start", "endless"):
            other = "setup" in has and back != (more == ["back"])
            works = not other if begins is not None else what == "endless" or target != made
            said.append((t, "start " + ("yes" if works else "no")))
            if works and what == "endless":
                target = None
            if begins is not None or not works:
                continue
            begins = max(t, free)
            if other:
                back, turns = not back, begins
                said.append((begins, "%s %d" % ("back" if back else "forward", begins)))
                begins += setup
        elif what == "done":
            said.append((t, "done %d" % (made % ROUND)))
    said = [text for t, text in sorted(said, key=lambda s: s[0]) if t < until]
    return " | ".join([" ".join(["pulses"] + [str(p) for p in pulses if p < until])] + said)


# ---- an encoder --------------------------------------------------------------------------------------------------------------------------------------

def encoder(has, events, until):
    """An edge of A asks for the handler. It takes the order away when it begins and looks at the lines later. One step for each level of A that is not the
    last one: up when the two lines differ then, else down."""
    entry, read = int(has["entry"]), int(has["read"])
    level = lambda line, t: [int(v) for when, what, v in [(-1, line, has[line])] + events if what == line and when <= t][-1]
    edges = [t for (t, what, v), old in zip([e for e in events if e[1] == "a"], [has["a"]] + [e[2] for e in events if e[1] == "a"]) if v != old]
    count, last, ends, k = 0, int(has["a"]), 0, 0
    while k < len(edges):
        begins = max(edges[k] + entry, ends)
        ends = begins + read - entry
        if ends >= until:
            break
        while k < len(edges) and edges[k] <= begins:
            k += 1
        a, b = level("a", ends), level("b", ends)
        if a != last:
            count, last = count + (1 if a != b else -1), a
    return "count %d" % count


def deadline(has):
    """A period of a line has two edges of A, so it lasts 2 / fastest."""
    hold = share(has["edge"]) * 2 / int(has["fastest"]) * 10**6
    return "deadline %.6gus, edges of a %.6gus apart" % (float(hold), float(2 * hold))


def answer(lines):
    kind, *words = lines[0].split()
    center = kind == "timer" and words.pop(0) == "center"
    bare = [w for w in words if w == "break"]
    words = [w for w in words if w != "break"]
    has = dict(zip(words[::2], words[1::2]), **{w: "" for w in bare})
    if "edge" in has:
        return deadline(has)
    events = [(int(t), *what) for t, *what in (line.split() for line in lines[1:-1])]
    until = int(lines[-1].split()[1])
    return outputs(has, center, events, until) if kind == "timer" else {"steps": steps, "encoder": encoder}[kind](has, events, until)


def read(path):
    """The questions of a file: (their lines, their answer)."""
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
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    questions, bad = read(args[-1]), 0
    for lines, want in questions:
        got = answer(lines)
        if args[0] != "--check":
            print("\n".join(lines + ["= " + got]) + "\n")
        elif [got] != want:
            bad += 1
            print("\n".join(lines) + "\n  expected: %s\n  computed: %s" % ("; ".join(want), got))
    if args[0] == "--check":
        print("%d questions, %d differ" % (len(questions), bad))
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
