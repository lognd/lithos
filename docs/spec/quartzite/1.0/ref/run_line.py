#!/usr/bin/env python3
"""Reference for page 14 of quartzite 1.0: what a run line does with errors and with late releases. Python 3, standard library only.

usage: python3 -I run_line.py <file>             prints every program of the file with its results
       python3 -I run_line.py --check <file>     compares every program with the results that stand in it

A program is a run line and then one line for each time at which its task is due; a blank line ends it, `#` starts a comment.
Times are whole numbers of one unit, as small as you like; the tick comes at 0, tick, 2 tick, .. What stands behind `=>` is the result.
  run tick=<n> every=<n> deadline=<n> <answer>             the task is due at 0, every, 2 every, ..; `every` is whole ticks
  run tick=<n> event [least=<n>] deadline=<n> <answer>     an event starts the task; `least` is the least time between two events
        <answer> is what the run line says about errors, with its number n if it has one: `count [n]`, `ignore [n]`, `panic`, or
        `none` where nothing is said (then no error can leave the task); behind it `ring`: a ring starts the task, and the
        event of its next part finds a release that is still open; `group`: the task reads a group of a trigger (9a.3);
        `duties`: it writes duties (9.4). With each of the three a late release is a panic, with `count` too;
        `most=<n>`: the greatest value of the counter of `count(c)`. The deadline is no longer than `every` or `least`.
        result: the longest time from the end of a release to the end of the next one, for a task with `every` that has such a bound
  <length> ok | <length> error | forever                   how long the release runs from its begin to its end, and how it ends
  at <time> <length> ok | at <time> <length> error | at <time> forever              the same for an event that comes at this time, or that
                                                                                    the tick gives then, behind its spacing (10.5)
        result, <sum> being the number of errors since the last good release:
          good                     it ends in time and without an error
          error <sum>              it ends in time with an error
          late <errors> <sum>      it ends late and counts as so many errors
          left_out                 it never begins: the release before is still open (and for an event one start waits already)
          open                     it never ends, and no number ends the program
          waits                    the start is kept behind a release that never ends
          panic <time> <cause>     the program ends; the cause is `late` or `errors_in_a_row`, and `late` if both hold
          -                        after a panic
At the end `= counter <c>`: what the task has added to the counter of `count(c)`. It adds the errors of a release when the release ends,
so those of a release that is still open are not in it.
"""
import sys

NEVER = 1 << 60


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
    """The result of each line, and the counter."""
    head = lines[0].split()
    d = {"tick": 1, "every": 0, "least": 0, "deadline": 0, "most": 65535}
    d.update((k, int(v)) for k, v in (w.split("=") for w in head if "=" in w))
    words = [w for w in head[1:] if "=" not in w]
    event, ring = "event" in words, "ring" in words
    never_late = any(w in words for w in ("ring", "group", "duties"))      # the hardware does not wait for such a task
    answer = next(w for w in words if w in ("none", "panic", "ignore", "count"))
    limit = next((int(w) for w in words if w.isdigit()), 0)
    deadline, tick = d["deadline"], d["tick"]
    period = d["every"] or d["least"] or deadline                       # where nobody says how often the event comes, the deadline stands for it
    may_be_late = answer == "count" and not never_late

    bound = ""
    if not event and (limit or not may_be_late):
        bound = str((limit if may_be_late else 1) * period + deadline)
    out, row, counter, begin, end = [bound], 0, 0, -1, 0                # begin and end of the last release that begins
    for k, line in enumerate(lines[1:]):
        w = line.split()
        due = int(w[1]) if event else k * period
        w = w[2:] if event else w
        if due < end and (not event or begin > due):
            out.append("left_out")
            continue
        begin = max(due, end)
        if begin == NEVER:
            out.append("waits")
            continue
        end = NEVER if w[0] == "forever" else begin + int(w[0])
        if end - due > deadline:                                        # late
            errors = -(-(end - due - deadline) // period)               # the deadlines due + deadline, one period more, .. before its end
            left = (limit - row if limit else NEVER) if may_be_late else 1                # so many errors more are a panic
            if errors >= left:
                passed = max(due + deadline + (left - 1) * period, begin)
                part = NEVER if not ring or event and k + 2 == len(lines) else int(lines[k + 2].split()[1]) if event else (k + 1) * period
                out.append("panic %d late" % min(end, -(-passed // tick) * tick, part))   # at its end, at the first tick that finds it open, or at the next part
                break
            if end == NEVER:
                out.append("open")
                continue
            row, counter = row + errors, counter + errors
            out.append("late %d %d" % (errors, row))
        elif w[1] == "error":
            row, counter = row + 1, counter + (answer == "count")
            if answer in ("none", "panic") or row == limit:
                out.append("panic %d errors_in_a_row" % end)
                break
            out.append("error %d" % row)
        else:
            row = 0
            out.append("good")
    out += ["-"] * (len(lines) - len(out))
    return out, min(counter, d["most"])


def main():
    check = "--check" in sys.argv
    bad = n = 0
    for p in read(sys.argv[-1]):
        body = [x for x in p if not x[0].startswith("= ")]
        want = [x[0][2:] for x in p if x[0].startswith("= ")]
        out, counter = judge([x[0] for x in body])
        n += 1
        if check:
            ok = [x[1] or "" for x in body] == out and want == ["counter %d" % counter]
            if not ok:
                bad += 1
                print("program %d differs: %s, counter %d" % (n, out, counter))
        else:
            for (text, _), r in zip(body, out):
                print(text + (" => " + r if r else ""))
            print("= counter %d\n" % counter)
    if check:
        print("%d programs, %d differ" % (n, bad))
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
