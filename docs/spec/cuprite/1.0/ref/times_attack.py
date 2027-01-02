#!/usr/bin/env python3
"""Random questions for times.py, its opponent times_attack.c, which builds each circuit and lets it run, and wrong versions of times.py.

usage: python3 -I times_attack.py <questions> <seed> [<tries for each>]     compares both, prints what differs, stops after 100 s
       python3 -I times_attack.py --lines <questions> <seed>                prints questions with the answers of times.py
       python3 -I times_attack.py --wrong [<first> <last>]                  each wrong version has to answer five lines of times.txt otherwise, and the
                                                                            opponent has to break one of its answers
"""
import os
import random
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import times                                                                    # noqa: E402

WRONG = [
    ("the capacitance at the pin is left out", "rsrc[1] * (c[1] + csh[1])", "rsrc[1] * csh[1]"),
    ("the sample time reaches to two counts, not to a quarter", "(bits + 2) * ln(2)", "(bits - 1) * ln(2)"),
    ("five time constants are enough", "max(F(10), (bits + 2) * ln(2))", "F(5)"),
    ("the resistance inside the converter is left out", "+ rain[1] * csh[1])", ")"),
    ("a capacitor at the pin is large enough at a tenth", "c[0] >= 2 ** (bits + 1) * csh[1] and", "c[0] >= 2 ** (bits + 1) * csh[1] / 10 and"),
    ("nobody asks how soon the next sample comes", "every[0] >= 2 ** (bits + 1) * rsrc[1] * csh[1] and", ""),
    ("the time constant of a line is its rise time, 0.7 of it", "ln((F(7, 10) - drop) / (F(3, 10) - drop))", "F(7, 10)"),
    ("a line without its leakage", "drop = r[1] * leak[1] / v[0]", "drop = F(0)"),
    ("a line with its smallest pull", "show(r[1] * c[1] * ln", "show(r[0] * c[1] * ln"),
    ("an amplifier that settles to one percent is right", "t1[1] * ln(step[1] / count) / F(math.log(100)) * UP", "t1[1]"),
    ("an amplifier as fast as it likes", "step[1] / slew[0] +", "0 +"),
    ("a typical settling time is a promise", "settle * (1 + margin[1])", "settle"),
    ("the current range from the middle values", 'show_down(step[0] / (r[1] * gain[1]), "A")', 'show_down(step[0] * 4 / ((r[0] + r[1]) * (gain[0] + gain[1])), "A")'),
    ("a bridge without the skew of its driver", "/ ioff[0] + skew[1]", "/ ioff[0]"),
    ("the outputs may come back before the skew of the driver is over", 'show(fall, "s")', 'show(fall - skew[1], "s")'),
    ("a skew that nobody states is none", "if lack:", 'if lack and lack != ["skew"] or (skew := skew or (F(0),) * 2) is None:'),
    ("a gate is empty at the largest current of the driver", "qg[1] / ioff[0]", "qg[1] / ioff[1]"),
    ("the whole low time is there before the sample", "(1 - max[1]) / (2 * f[1])", "(1 - max[1]) / f[1]"),
    ("the dead time takes nothing from the low time", "/ (2 * f[1]) - dead[1]", "/ (2 * f[1])"),
    ("nobody looks at the end of the last sample", "there >= end[1]", "True"),
    ("the ripple is a quarter smaller", "v[1] / (8 * f[0] * l[0])", "v[1] * 3 / (32 * f[0] * l[0])"),
    ("the ripple at the nominal coil", "(8 * f[0] * l[0])", "(4 * f[0] * (l[0] + l[1]))"),
    ("a thermistor is as warm as the nearest rows of its middle", "[(t, at(lo, r[1]), at(hi, r[0])) for t, (lo, hi) in table]", "[(t, at((lo + hi) / 2, r[1]), at((lo + hi) / 2, r[1])) for t, (lo, hi) in table]"),
    ("the resistor beside a thermistor is exact", "[(t, at(r[0], hi), at(r[1], lo)) for t, (lo, hi) in table]", "[(t, at((r[0] + r[1]) / 2, hi), at((r[0] + r[1]) / 2, lo)) for t, (lo, hi) in table]"),
    ("a count beside the table is its last row", 'if warmer and colder else "none"', 'if warmer and colder else "%s %s" % (show(table[0][0], "degC"), show(table[-1][0], "degC"))'),
    ("the error of the converter is not counted", "(count[0] - F(1, 2) - off[1]) / 2 ** bits, (count[0] + 1 + off[1]) / 2 ** bits", "(count[0] - F(1, 2)) / 2 ** bits, (count[0] + 1) / 2 ** bits"),
    ("a count begins at its step, whatever the sheet says", "count[0] - F(1, 2) - off[1]", "count[0] - off[1]"),
    ("a divider with the nominal values", "scale = 1 + top[0] / bottom[1], 1 + top[1] / bottom[0]", "scale = (1 + (top[0] + top[1]) / (bottom[0] + bottom[1]),) * 2"),
    ("a divider without the leakage of the pin", "wrong = top[1] * leak[1] +", "wrong ="),
    ("a divider without the error of the sample", "leak[1] + off[1] * vref[1] / 2 ** bits * scale[1]", "leak[1]"),
    ("an amplifier without its offset", "wrong = voff[1] / r[0] +", "wrong ="),
]
OHM = [100, 220, 1000, 2200, 4700, 10000, 47000, 100000, 470000, 1000000]


def plain(x, digits=6):
    """a number without an exponent"""
    return ("%.10f" % float("%.*g" % (digits, x))).rstrip("0").rstrip(".")


class Maker:
    def __init__(self, seed):
        self.r = random.Random(seed)

    def some(self, *x):
        return self.r.choice(x)

    def wide(self, x, unit, *shares):
        s = self.some(*shares)
        return "%s%s..=%s%s" % (plain(x * (1 - s)), unit, plain(x * (1 + s)), unit) if s else plain(x) + unit

    def question(self):
        return getattr(self, self.some("converter", "converter", "converter", "bus", "chain", "bridge", "window", "ripple", "ntc", "ntc", "divider", "amplifier"))()

    def converter(self):
        r, bits, s = self.r, self.some(8, 10, 12, 12, 12, 14), self.some(2, 5, 5, 14)
        rs, ra = self.some(10, 50, *OHM), self.some(100, 1000, 1500, 6000)
        c = self.some(0, 5, 10, 20, r.uniform(1, 60)) if r.random() < 0.6 else self.some(100, 1000, 10000, 47000, 100000, 1000000)      # pF
        need = 10 * (rs * (c + s) + ra * s) * 1e-12
        ts = min(need * r.choice([0.3, 0.6, 0.9, 1.01, 1.05, 1.3, 1.5]), 1.0)
        if c > 60:
            ts = r.choice([0.3, 1.01, 2, 5]) * 10 * ra * s * 1e-12
        every = r.choice([0.3, 0.8, 1.001, 1.01, 2, 20]) * 2 ** (bits + 1) * rs * s * 1e-12
        return "converter bits:%d csh:%spF rain:%dohm rsrc:%dohm c:%s sample:%sus every:%sus" % (
            bits, s, ra, rs, self.wide(c, "pF", 0, 0.1, 0.2, 0.5), plain(ts * 1e6), plain(max(every, ts) * 1e6))

    def bus(self):
        v = self.some(1.8, 2.5, 3.3, 5)
        return "bus v:%s r:%s c:%s%s" % (self.wide(v, "V", 0.02, 0.05), self.wide(self.some(330, 1000, 2200, 4700, 10000), "ohm", 0, 0.01, 0.05), self.wide(self.some(10, 50, 90, 200, 400), "pF", 0, 0.2, 0.5),
                                         self.some("", " leak:1uA", " leak:10uA", " leak:50uA", " leak:200uA"))

    def chain(self):
        g = self.some(5, 10, 20, 40, 50)
        return "chain bits:%d vref:%s step:%s r:%s gain:%s slew:%s t1:%dns%s" % (self.some(10, 12, 12), self.wide(self.some(3.3, 3, 5), "V", 0, 0.01), self.wide(self.some(1.4, 1.25, 2.2), "V", 0, 0.02),
            self.wide(self.some(0.5, 1, 5, 10), "mohm", 0, 0.01), self.wide(g, "", 0, 0.005, 0.02), self.wide(self.some(0.5, 9, 10, 20), "V/us", 0, 0.1), g * self.some(30, 30, 50, 5), self.some("", " margin:100%", " margin:50%"))

    def bridge(self):
        self.lost = self.some("qg", "ioff", "skew", "", "", "", "", "", "", "", "", "")      # a number that nobody states
        i = self.some(0.12, 0.5, 1, 2)
        line = "bridge qg:%s ioff:%s skew:%dns%s" % (self.wide(self.some(3, 10, 62, 120), "nC", 0, 0.2), self.wide(i, "A", 0, 0.1, 0.3), self.some(0, 10, 40, 150), self.some("", " margin:50ns", " margin:0ns"))
        return " ".join(w for w in line.split() if w.split(":")[0] != self.lost)

    def window(self):
        f, dead, m, r = self.some(10, 20, 40, 100), self.some(50, 105, 300), self.some(50, 80, 88, 90, 95, 98), self.r
        there = (100 - m) / 100 / (2e3 * f) - dead * 1e-9
        valid, end = [max(there * r.choice([0.5, 0.9, 0.99, 1.01, 1.1, 1.8]), 1e-8) for _ in range(2)]
        return "window f:%dkHz max:%d%% dead:%dns valid:%sus end:%sus" % (f, m, dead, plain(valid * 1e6), plain(end * 1e6))

    def ripple(self):
        return "ripple v:%s f:%s l:%s" % (self.wide(self.some(12, 24, 30, 48), "V", 0, 0.1), self.wide(self.some(10, 20, 40), "kHz", 0, 0.01, 0.05), self.wide(self.some(10, 30, 100, 470), "uH", 0, 0.1, 0.2))

    def ntc(self):
        r, nominal, beta, tol = self.r, self.some(1000, 10000, 100000), self.some(3380, 3950, 4250), self.some(0, 0.01, 0.03, 0.05)
        rows, t = [], self.some(-40, -20, 0, 0)
        for _ in range(self.some(2, 4, 6, 9)):
            x = nominal * 2.718281828 ** (beta * (1 / (t + 273.15) - 1 / 298.15))
            rows.append("%ddegC/%sohm..=%sohm" % (t, plain(x * (1 - tol), 5), plain(x * (1 + tol), 5)))
            t += self.some(1, 5, 10, 20, 25)
        side, bits, fix = self.some("low", "high"), self.some(10, 12), nominal * self.some(0.2, 1, 1, 4.7)
        lo, hi = [float(rows[k].split("/")[1].split("ohm")[0]) for k in (-1, 0)]
        x = r.uniform(lo, hi) if r.random() < 0.8 else r.choice([lo * 0.8, hi * 1.2, lo, hi])
        share = x / (x + fix) if side == "low" else fix / (x + fix)
        return "ntc side:%s bits:%d off:%s r:%s count:%d rows:%s" % (side, bits, self.some("0", "2", "7.25", "20"), self.wide(fix, "ohm", 0, 0.01, 0.05), min(int(share * 2 ** bits), 2 ** bits - 1), ",".join(rows))

    def divider(self):
        return "divider top:%s bottom:%s leak:%s bits:%d vref:%s off:%s" % (self.wide(self.some(*OHM[2:]), "ohm", 0, 0.01, 0.05), self.wide(self.some(*OHM[2:]), "ohm", 0, 0.01, 0.05),
            self.some("0A", "50nA", "1uA", "5uA"), self.some(8, 10, 12), self.wide(self.some(1.1, 3.3, 5), "V", 0, 0.02), self.some("0.25", "1.25"))

    def amplifier(self):
        return "amplifier r:%s gain:%s voff:%s bits:%d vref:%s off:%s" % (self.wide(self.some(0.5, 1, 5, 10, 100), "mohm", 0, 0.01, 0.05), self.wide(self.some(5, 20, 50, 100), "", 0, 0.005, 0.02),
            self.some("0V", "0.1mV", "0.5mV", "4mV"), self.some(10, 12), self.wide(3.3, "V", 0, 0.02), self.some("0.25", "1.25"))


def fight(exe, file, lines, tries, seed, count):
    """what the opponent says to each line"""
    with open(file, "w") as f:
        f.write("\n".join(lines) + "\n")
    out = subprocess.run([exe, file, str(tries), str(seed)], capture_output=True, text=True, check=True)
    count["points"] = count.get("points", 0) + int(out.stderr.split()[0])
    return out.stdout.splitlines()


def answers(space, asks):
    return ["%s => %s" % (q, space["answer"](q)) for q in asks]


def wrong(exe, file, args):
    with open(os.path.join(HERE, "times.py")) as f:
        text = f.read()
    with open(os.path.join(HERE, "times.txt")) as f:
        lines = [x.strip() for x in f if "=>" in x and x[0] != "#"]
    first, last = (int(a) for a in args[:2]) if len(args) > 1 else (0, len(WRONG) - 1)
    bad = 0
    for k, (name, old, new) in list(enumerate(WRONG))[first:last + 1]:
        assert text.count(old) == 1, (k, text.count(old), old)
        space = {"__name__": "wrong"}
        exec(compile(text.replace(old, new), "wrong", "exec"), space)
        other = [x for x in answers(space, [q.split(" => ")[0] for q in lines]) if x not in set(lines)]
        said = fight(exe, file, other, 20000, 1, {}) if other else []
        shown = sum(x.startswith("BROKEN") for x in said)
        bad += len(other) < 5 or not shown
        print("%2d %s: %d lines, %d broken by the opponent" % (k, name, len(other), shown), flush=True)
    print("%d wrong versions, %d not seen" % (last + 1 - first, bad))


def main():
    args, start, count, rate = [a for a in sys.argv[1:] if a[0] != "-"], time.time(), {}, {}
    if "--lines" in sys.argv:
        print("\n".join(answers(times.__dict__, [Maker("%s %d" % (args[1], k)).question() for k in range(int(args[0]))])))
        return
    with tempfile.TemporaryDirectory() as tmp:
        exe, file = os.path.join(tmp, "attack"), os.path.join(tmp, "lines")
        subprocess.run(["gcc", "-O2", "-w", "-o", exe, os.path.join(HERE, "times_attack.c"), "-lm"], check=True)
        if "--wrong" in sys.argv:
            return wrong(exe, file, args)
        n, seed, tries = int(args[0]), int(args[1]), int((args + ["2000"])[2])
        for k in range(0, n, 500):
            if time.time() - start > 100:                                       # no run is longer than two minutes
                break
            lines = answers(times.__dict__, [Maker("%d %d" % (seed, i)).question() for i in range(k, min(n, k + 500))])
            for x, said in zip(lines, fight(exe, file, lines, tries, seed, count)):
                word = said.split()[0]
                rate.setdefault(x.split()[0], {}).setdefault(word, []).append(1)
                count[word] = count.get(word, 0) + 1
                if word == "BROKEN":
                    print(x, "\n   ", said)
    print("seed %d: %s" % (seed, ", ".join("%d %s" % (v, k) for k, v in count.items())))
    print("; ".join("%s %s" % (k, " ".join("%d %s" % (len(v), w) for w, v in sorted(x.items()))) for k, x in sorted(rate.items())))


if __name__ == "__main__":
    main()
