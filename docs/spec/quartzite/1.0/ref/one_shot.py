#!/usr/bin/env python3
"""Reference for page 7b of quartzite 1.0: when the two pins of a one-shot close and open, and how `arm`, `fire` and `disarm` end.
Python 3, standard library only. The bodies that may call them are judged by one_shot_bodies.py.

usage: python3 -I one_shot.py <file>             prints every program of the file with its results
       python3 -I one_shot.py --check <file>     compares every program with the results that stand in it

A program is a line for the channel and then what its task does, one after the other; a blank line ends it, `#` starts a comment.
Times are whole numbers of one unit, by the clock of the program; the tick comes at 0, tick, 2 tick, .. What stands behind `=>` is the result.
`hold:` and `for:` are counted in ticks, `ceil(d * f_max) + 1` of them as for every wait (4.6): the tick of this number behind the call ends them.
  channel tick=<n> [band=<n>] [start=<n>] [switch] [mode=<n> [stays]] [fault=<n>]
        band: the tick can be faster by so many parts of 10,000;
        start: the time at which the first release begins; switch: the arm element is a switch that the program does not drive;
        mode: at this time an event asks for another mode, which stops the task; it comes when no release is open. `stays`:
        that one has `arms` for the channel too, and the task goes on in it, so the change does not wait for it and holds up no release; fault: at this time the core takes the panic path
  arm hold=<n>              => ok <t> | Used <t>, t being the time at which the call returns
  wait <n>                  the task waits or computes for n units
  fire for=<n>              => ok <t> | Lapsed <t>
  disarm                    => <t>
  end <n>                   => <t>, the release ends, and the next one begins n units later; the last line is an `end`
A call that fails leaves the body: the lines up to the next `end` are `skipped`. A program that no body can have, such as `fire` without
`arm`, is refused. `reset <t>` stands at the line that is under way when the fault comes, `-` at each line that does not begin.
At the end `= arm <a>..<b> ..` and `= fire <a>..<b> ..`: from when to when each pin is closed, or `-`; `= mode <t>`: when the mode changes.
At one time the fault comes before the tick, and the tick before the task.
"""
import sys

NEVER = 1 << 60


class Illegal(Exception):
    pass


def read(path):
    """The programs of a file: lists of [text of the line, result or None], and the results at the end."""
    out, cur = [], []
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            text, _, result = line.partition("=>") if "=>" in line else (line, "", None)
            cur.append([text.strip(), result and result.strip()])
        elif cur:
            out.append(cur)
            cur = []
    return out


def judge(lines):
    """The result of each line, and the lines at the end."""
    numbers = lambda line: {k: int(v) for k, v in (w.split("=") for w in line.split() if "=" in w)}
    d = dict({"tick": 1, "band": 0, "start": 0, "mode": NEVER, "fault": NEVER}, **numbers(lines[0]))
    tick, switch, stays, fault = d["tick"], "switch" in lines[0].split(), "stays" in lines[0].split(), d["fault"]
    ticks = lambda n: -(-n * (10000 + d["band"]) // (10000 * tick)) + 1   # so many of the shortest ticks last n at least, and the first may come at once
    over = lambda t, n: (t // tick + ticks(n)) * tick                   # a tick that comes at t has come before
    up = lambda t: -(-t // tick) * tick                                 # the first tick at or after t
    asked = up(d["mode"]) if d["mode"] < NEVER else NEVER               # the tick that sees the event: where that mode stops the task no release begins from now on
    t, used, armed, left, last_end = d["start"], False, None, False, -1
    done, arm, fire = [], [], []                                        # done: (when a line begins, when it is over, its result)
    turn = lambda: asked if stays or last_end < asked else (last_end // tick + 1) * tick          # a release that ends at a tick is open for this tick
    change = None
    begins = True                                                       # the next line is the first one of a release
    for line in lines[1:]:
        w, n = line.split(), numbers(line)
        if begins and t >= asked and change is None:
            change = turn()
            if not stays:
                break
        begins, start, res = w[0] == "end", t, ""
        if armed is None and w[0] in ("fire", "disarm") and not left or armed and w[0] in ("arm", "end"):
            raise Illegal(line)
        if w[0] == "end":
            res, last_end, left = str(t), t, False
        elif left:
            res = "skipped"
        elif w[0] == "wait":
            t += int(w[1])
        elif w[0] == "arm" and used:
            res, left = "Used %d" % t, True
        elif w[0] == "arm":
            res, armed = "ok %d" % t, (t, over(t, n["hold"]))            # closed since the first; the tick at the second opens it
        elif w[0] == "disarm":
            arm.append((armed[0], min(t, armed[1])))
            res, armed = str(t), None
        elif t >= armed[1]:
            arm.append(armed)                                           # the tick has opened it already
            res, armed, left = "Lapsed %d" % t, None, True
        else:
            t = over(t, n["for"])                                       # the tick opens both pins
            fire.append((start, t)), arm.append((armed[0], t))
            res, armed, used = "ok %d" % t, None, True
        done.append((start, t, res))
        t += int(w[1]) if w[0] == "end" else 0
    if not begins:
        raise Illegal("the last line is no `end`")
    change = turn() if change is None else change
    out = [""] + [res if over < fault else "reset %d" % fault if start < fault else "-" for start, over, res in done] + ["-"] * (len(lines) - 1 - len(done))
    closed = lambda some: " ".join("%d..%d" % (a, min(b, fault)) for a, b in some if a < min(b, fault)) or "-"
    ends = ["arm " + ("-" if switch else closed(arm)), "fire " + closed(fire)]
    return out, ends + ["mode %s" % (change if change < fault else "-")] * (asked < NEVER)


def main():
    check = "--check" in sys.argv
    bad = n = 0
    for p in read(sys.argv[-1]):
        body = [x for x in p if not x[0].startswith("= ")]
        want = [x[0][2:] for x in p if x[0].startswith("= ")]
        out, ends = judge([x[0] for x in body])
        n += 1
        if check:
            if [x[1] or "" for x in body] != out or want != ends:
                bad += 1
                print("program %d differs: %s, %s" % (n, out, ends))
        else:
            for (text, _), r in zip(body, out):
                print(text + (" => " + r if r else ""))
            print("\n".join("= " + x for x in ends) + "\n")
    if check:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
