#!/usr/bin/env python3
"""Runs wrong versions of ports.py. ports_attack.py has to find each of them, and at least five vectors have to see it. The search is asked too;
it looks at the order of the frames on CAN alone.
usage: python3 -I ports_wrong.py <programs>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
CUT = "                del self.queue[self.at:]                                     # what stands between two errors goes with them\n"
CRLF = "                if self.at != 0 and self.queue[0] == LF:\n"
BAD = 'kind, self.bad = self.bad or ("TooLong" if end > self.buf else None), None'
LOW = "free is None or any(x and x[0] == name for x in self.buffers[free:])"
WRONG = [
    ("a second error is one of its own only", CUT, "                pass\n"),
    ("the last error gives the name", CUT, CUT + '                self.kind = item if item in ("Frame", "Parity") else "Lost"\n'),
    ("a full queue says nothing", ' or sum(x != "pause" for x in self.queue) == self.size:', ":\n            pass\n        elif sum(x != \"pause\" for x in self.queue) == self.size:\n            return\n        if item in (\"Frame\", \"Parity\", \"Lost\"):"),
    ("a full queue drops its oldest byte", "        self.queue.append(item)\n\n", "        self.queue.append(item)\n        del self.queue[:max(0, len(self.queue) - self.size + 1)]\n\n"),
    ("the queue holds one byte less", "== self.size:", ">= self.size - 1:"),
    ("the queue holds one byte more", "== self.size:", "== self.size + 1:"),
    ("a pause takes a place", 'sum(x != "pause" for x in self.queue)', "len(self.queue)"),
    ("the error comes before the bytes in front of it", 'if self.at == 0 else', 'if self.at is not None else'),
    ("the error comes only when nothing else is there", 'if self.at == 0 else', 'if self.at is not None and not self.queue else'),
    ("\\r\\n gives an empty line", CRLF, CRLF.replace("if ", "if False and ")),
    ("a \\n is skipped behind \\n too", "self.feed = self.take() == CR", "self.take()\n            self.feed = True"),
    ("only \\n ends a line", "else (CR, LF)", "else (LF,)"),
    ("only \\r ends a line", "else (CR, LF)", "else (CR,)"),
    ("an empty line is passed over", 'if line or self.way == "lines":', "if line:"),
    ("a pause behind nothing is a frame", 'if line or self.way == "lines":', "if True:"),
    ("a line as long as buf is too long", BAD, BAD.replace("> self.buf", ">= self.buf")),
    ("a line that is too long is cut", BAD, "kind, self.bad, line = self.bad, None, line[:self.buf]"),
    ("the broken part of a line is dropped and the rest is given", BAD, 'kind, self.bad = ("TooLong" if end > self.buf else None), None'),
    ("the error is given at once, and the rest as a line", "                self.bad = self.bad or kind\n                continue\n", '                return "error " + (self.bad or kind)\n'),
    ("a line that is too long is left in the queue", 'self.bad = self.bad or "TooLong"', "pass"),
    ("the last error names the line", "self.bad = self.bad or kind", "self.bad = kind"),
    ("the error is given again at the next line", BAD, 'kind = self.bad or ("TooLong" if end > self.buf else None)'),
    ("the line gives its end too", "line = [self.take() for _ in range(end)]", "line = [self.take() for _ in range(end)] + self.queue[:1]"),
    ("one byte less in the gap", "(100 * 1000000 * bits) + 1", "(100 * 1000000 * bits)"),
    ("a gap for a speed without an error", "(100 + tolerance)", "100"),
    ("no place for a line that is not whole", "return buf + gap", "return gap"),
    ("eight bits are a byte", "1000000 * bits)", "1000000 * 8)"),
    ("a frame goes into any free buffer", LOW, "free is None"),
    ("a second frame of one id is refused always", LOW, "free is None or any(x and x[0] == name for x in self.buffers)"),
    ("a frame goes only behind all others", LOW, "free is None or any(self.buffers[free:])"),
    ("the highest id goes first", "k = min(waiting)[1]", "k = max(waiting, key=lambda x: (x[0], -x[1]))[1]"),
    ("the lowest buffer goes first", "k = min(waiting)[1]", "k = waiting[0][1]"),
    ("the oldest frame goes first", "k = min(waiting)[1]", "k = min(waiting, key=lambda x: self.buffers[x[1]][1])[1]"),
]


def main(args):
    source, missed, bad = open(os.path.join(HERE, "ports.py")).read(), 0, 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "ports.txt"))
    for name, *pairs in WRONG:
        text = source
        for old, new in zip(pairs[::2], pairs[1::2]):
            assert text.count(old) == 1, (name, old, text.count(old))
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        seen, verdict = 0, None
        for lines, want in vectors:
            try:
                seen += wrong.steps(lines) != want
            except Exception:
                seen += 1
        try:
            verdict = wrong.search(wrong.Can)
        except Exception as e:
            verdict = "stumbles: %r" % e
        bad += verdict is not None
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "ports_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-62s %4d vectors, %6s of %s programs; %s" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0],
                                                              verdict or "the search says nothing"), flush=True)
    print("%d wrong versions, %d missed; %d go wrong in some order" % (len(WRONG), missed, bad))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
