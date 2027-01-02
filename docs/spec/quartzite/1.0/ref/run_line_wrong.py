#!/usr/bin/env python3
"""Runs wrong versions of run_line.py: the clock of run_line_attack.c has to see each, and so have at least five of the vectors.
usage: python3 -I run_line_wrong.py <programs>"""
import importlib.util
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("a late release counts once, however late", "-(-(end - due - deadline) // period) ", "1 "),
    ("one error too many at a whole period", "-(-(end - due - deadline) // period) ", "(end - due - deadline) // period + 1 "),
    ("it counts again at each time that the task is due", "-(-(end - due - deadline) // period) ", "1 + max(0, -(-(end - due - period) // period)) "),
    ("n late periods go by, the next one is a panic", "(limit - row if limit", "(limit - row + 1 if limit"),
    ("n errors go by, the next one is a panic", 'answer in ("none", "panic") or row == limit', 'answer in ("none", "panic") or limit and row > limit'),
    ("a good release does not end the row", "            row = 0\n            out.append", "            out.append"),
    ("a good release sets the counter back", "            row = 0\n            out.append", "            row = counter = 0\n            out.append"),
    ("a late release ends the row when it ends", "row, counter = row + errors, counter + errors\n", "row, counter = 0, counter + errors\n"),
    ("the error of a late release counts beside it", "row, counter = row + errors, counter + errors\n", "row, counter = row + errors + (w[1] == 'error'), counter + errors + (w[1] == 'error')\n"),
    ("a release that falls due meanwhile is kept", "if due < end and (not event or begin > due):", "if due < end and begin > due:"),
    ("a start by an event is lost while a release is open", "if due < end and (not event or begin > due):", "if due < end:"),
    ("every start by an event is kept", "if due < end and (not event or begin > due):", "if due < end and not event:"),
    ("the time of a kept start runs from its begin", "            continue\n        end = NEVER", "            continue\n        due = begin\n        end = NEVER"),
    ("a kept start can be found late before it begins", "max(due + deadline + (left - 1) * period, begin)", "due + deadline + (left - 1) * period"),
    ("a release that is left out is an error", 'out.append("left_out")\n', 'out.append("left_out")\n            row, counter = row + 1, counter + 1\n'),
    ("every task may be late", 'may_be_late = answer == "count" and not never_late', "may_be_late = True"),
    ("a task that ignores errors may be late", 'may_be_late = answer == "count" and', 'may_be_late = answer in ("count", "ignore") and'),
    ("a task that a ring starts may be late", '("ring", "group", "duties")', '("group", "duties")'),
    ("a task that reads a group may be late", '("ring", "group", "duties")', '("ring", "duties")'),
    ("a task that writes duties may be late", '("ring", "group", "duties")', '("ring", "group")'),
    ("no task may be late", 'may_be_late = answer == "count" and not never_late', "may_be_late = False"),
    ("only the tick looks at the clock", "if end - due > deadline: ", "if end > max(-(-(due + deadline) // tick) * tick, begin): "),
    ("only the end of a release looks at the clock", "min(end, -(-passed // tick) * tick, part)", "min(end, part)"),
    ("a panic waits for the tick", "min(end, -(-passed // tick) * tick, part)", "min(-(-passed // tick) * tick, part)"),
    ("the tick before the deadline finds it", "min(end, -(-passed // tick) * tick, part)", "min(end, passed // tick * tick, part)"),
    ("a release that ends at its deadline is late", "if end - due > deadline: ", "if end - due >= deadline: "),
    ("the period counts from the end of the release before", "due = int(w[1]) if event else k * period", "due = int(w[1]) if event else max(k * period, end)"),
    ("without a least time a late release counts once", "-(-(end - due - deadline) // period) ", "1 if not (d['every'] or d['least']) else -(-(end - due - deadline) // period) "),
    ("the bound forgets the number", "(limit if may_be_late else 1) * period + deadline", "period + deadline"),
    ("the bound forgets the deadline", "(limit if may_be_late else 1) * period + deadline", "(limit if may_be_late else 1) * period"),
    ("ignored errors are counted", 'counter + (answer == "count")', "counter + 1"),
    ("the panic at the first late period", "deadline + (left - 1) * period, begin", "deadline, begin"),
    ("the tick writes the counter while the release is open", "                break\n            if end == NEVER:",
     "                counter += left if may_be_late else 0\n                break\n            if end == NEVER:"),
    ("`panic` ends the release only", 'answer in ("none", "panic") or', 'answer in ("none",) or'),
    ("the counter begins at 0 again behind its greatest value", 'min(counter, d["most"])', 'counter % (d["most"] + 1)'),
    ("a late ring task is found by the clock and the tick only", "min(end, -(-passed // tick) * tick, part)", "min(end, -(-passed // tick) * tick)"),
    ("every late task is found by its next start", "part = NEVER if not ring or event", "part = NEVER if event"),
    ("a late release that ends with an error says `errors_in_a_row`", '"panic %d late" % min(end, -(-passed // tick) * tick, part)', '"panic %d %s" % (min(end, -(-passed // tick) * tick, part), "errors_in_a_row" if w[1:] == ["error"] else "late")'),
    ("the last error of a row by a late release says `errors_in_a_row`", '"panic %d late" % min(end, -(-passed // tick) * tick, part)', '"panic %d %s" % (min(end, -(-passed // tick) * tick, part), "errors_in_a_row" if may_be_late else "late")'),
    ("the first error under `panic` says `late`", '"panic %d errors_in_a_row" % end', '"panic %d %s" % (end, "late" if answer == "panic" else "errors_in_a_row")'),
    ("the row has eight bits", "row, counter = row + errors, counter + errors\n", "row, counter = row + errors & 255, counter + errors\n"),
    ("a number of errors has 16 bits", "            errors = -(-(end - due - deadline) // period) ", "            errors = -(-(end - due - deadline) // period) & 65535 "),
    ("the time has 32 bits", 'due = int(w[1]) if event else k * period', 'due = int(w[1]) & 0xFFFFFFFF if event else k * period'),
    ("the row has four bits", "row, counter = row + 1, counter + (answer == \"count\")", "row, counter = (row + 1) % 16, counter + (answer == \"count\")"),
]


def load(path):
    spec = importlib.util.spec_from_file_location("wrong", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def main():
    source, missed = open(os.path.join(HERE, "run_line.py")).read(), 0
    vectors = load(os.path.join(HERE, "run_line.py")).read(os.path.join(HERE, "run_line.txt"))
    for k, (name, old, new) in enumerate(WRONG):
        assert source.count(old) == 1, (name, source.count(old))
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "wrong.py")
            open(path, "w").write(source.replace(old, new))
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "run_line_attack.py"), str(1000 + k), sys.argv[1], path], capture_output=True, text=True).stdout
            m = load(path)
        assert got, name                                                # no output: the wrong version does not run at all
        seen, by = sum(int(x) for x in re.findall(r"(?:other answers|than the bound|may go on) (\d+)", got)), 0
        for p in vectors:
            body = [x for x in p if not x[0].startswith("= ")]
            try:
                out, counter = m.judge([x[0] for x in body])
            except Exception:
                out, counter = None, 0
            by += out != [x[1] or "" for x in body] or ["= counter %d" % counter] != [x[0] for x in p if x[0].startswith("= ")]
        missed += seen == 0 or by < 5
        print("%-56s seen by the clock %6d times, by %3d vectors%s" % (name, seen, by, "" if seen and by >= 5 else "   MISSED"), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))


main()
