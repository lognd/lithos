#!/usr/bin/env python3
"""The attack on require.py: a program without a rule for `not`, `and` and `or` puts every value into every place and looks.
Python 3, standard library only.

usage: python3 -I require_attack.py [--seed s] [--sentences n]
       python3 -I require_attack.py --wrong <vectors> [--sentences n]      the wrong versions of require.py, on the vectors and at random
"""
import itertools
import os
import random
import sys
import types
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import require


def random_sentence(r):
    """(the words, {name: (a, b) or None}, {constants})"""
    names = r.sample(["a", "b", "c", "n", "m"], r.randint(2, 4))
    values, constants = {}, set()
    for x in names:
        lo = r.randint(0, 3)
        values[x] = (lo, lo if x in "nm" or r.random() < 0.2 else r.randint(lo, 3))
        if x in "nm":
            constants.add(x)
        elif r.random() < 0.06:
            values[x] = None
        elif r.random() < 0.02:
            values[x] = (lo + 1, lo)                     # the ends stand the wrong way round

    def comparison():
        x, y = r.choice(names), r.choice(names + [str(r.randint(-1, 4))] * 4)
        op = r.choice(["<", "<=", ">", ">=", "==", "!=", "in", "in"])
        if op == "in":
            lo = r.randint(-1, 3)
            y = "%d..%d" % (lo, r.randint(lo + 1, 4)) if r.random() < 0.5 else "%d..=%d" % (lo, r.randint(lo, 4))
            y = "%d%s%d" % (lo, r.choice(["..", "..="]), lo - r.randint(0, 2)) if r.random() < 0.03 else y
        return (["not"] if r.random() < 0.3 else []) + [x, op, y]

    def side(more):
        words, joint = comparison(), r.choice(["and", "or"])
        for _ in range(r.choice(more)):
            words += [joint] + comparison()
        return words

    return (side([0, 1, 1, 2]) + ["implies"] if r.random() < 0.6 else []) + side([0, 0, 1, 1, 2]), values, constants


def true(words, places):
    """is the condition true with these values, one for each place at which a name stands?"""
    out, part, places = [], [], iter(places)
    joint = [w for w in words if w in ("and", "or")]
    for w in words + ["end"]:
        if w not in ("and", "or", "end"):
            part.append(w)
            continue
        ws = part[1:] if part[0] == "not" else part
        value = lambda x: next(places) if x.isalpha() else int(x)
        x = value(ws[0])
        if ws[1] == "in":
            lo, hi = ws[2].replace("..=", "..").split("..")
            t = int(lo) <= x and (x <= int(hi) if "..=" in ws[2] else x < int(hi))
        else:
            y = value(ws[2])
            t = {"<": x < y, "<=": x <= y, ">": x > y, ">=": x >= y, "==": x == y, "!=": x != y}[ws[1]]
        out.append(t != (part[0] == "not"))
        part = []
    return any(out) if "or" in joint else all(out)


def looked_at(words, values, constants):
    """the answer from all values; a name that stands twice counts as two numbers, but not in front of `implies`"""
    for a, dots, b in [(v[0], "..=", v[1]) for v in values.values() if v] + [(int(w.split(".")[0]), w.strip("-0123456789"), int(w.replace("=", ".").split(".")[-1])) for w in words if ".." in w]:
        if not [x for x in range(-9, 9) if a <= x <= b and (dots == "..=" or x < b)]:
            return "refused %d%s%d" % (a, dots, b)
    at = words.index("implies") if "implies" in words else 0
    case, rest = words[:at], words[at + 1:] if at else words
    names = lambda ws: [w for w in ws if w.isalpha() and w not in ("not", "and", "or", "in", "implies")]
    span = lambda n, anywhere: range(-3, 7) if anywhere and n not in constants else range(values[n][0], values[n][1] + 1)
    all_values = lambda ws, anywhere=False: itertools.product(*[span(n, anywhere) for n in names(ws)])
    if case and not any(true(case, v) for v in all_values(case, True)):
        return "off"                                     # not true, whatever the numbers of the board are
    gone = sorted({n for n in names(words) if values[n] is None})
    if gone:
        return "missing " + ",".join(gone)
    if case and not any(true(case, [one[w] for w in case if w in one]) for one in one_value_each(case, values)):
        return "nothing"
    return "holds" if all(true(rest, v) for v in all_values(rest)) else "refuted"


def one_value_each(words, values):
    """every value in steps of a quarter: three comparisons with open ends between two whole numbers need no finer ones"""
    names = sorted({w for w in words if w in values})
    return (dict(zip(names, v)) for v in itertools.product(*[[Fraction(q, 4) for q in range(4 * values[n][0], 4 * values[n][1] + 1)] for n in names]))


def as_text(words, values, constants):
    lines = ["%s %s %s" % ("const" if n in constants else "number", n, "missing" if v is None else v[0] if n in constants else "%d..=%d" % v) for n, v in values.items()]
    return "\n".join(lines + ["require " + " ".join(words)])


def judged(module, text):
    return module.answer(*module.read(text)[0][:2])


def together(words, values, constants):
    """what holds is true for every value of the names, each name with one value"""
    names = sorted({w for w in words if w in values})
    if any(values[n] is None for n in names) or "implies" in words:
        return True
    for v in itertools.product(*[range(values[n][0], values[n][1] + 1) for n in names]):
        one = dict(zip(names, v))
        if not true(words, [one[w] for w in words if w in one]):
            return False
    return True


WRONG = [
    ("`not` means that it does not hold", "        return ALL - comparison(words[1:], numbers)", "        return NONE if comparison(words[1:], numbers) == ALL else ALL"),
    ("`not` is passed over", "        return ALL - comparison(words[1:], numbers)", "        return comparison(words[1:], numbers)"),
    ("`!=` means that `==` does not hold", 'return equal if op == "==" else ALL - equal', 'return equal if op == "==" else NONE if equal == ALL else ALL'),
    ("`==` holds when the two can be equal", "equal = ALL if a == b == c == d else NONE if b < c or a > d else SOME", "equal = NONE if b < c or a > d else ALL"),
    ("`==` holds when the two bands are the same", "equal = ALL if a == b == c == d else", "equal = ALL if (a, b) == (c, d) else"),
    ("`<` lets the two be equal", "return ALL if b < c else NONE if a >= d else SOME", "return ALL if b <= c else NONE if a > d else SOME"),
    ("`<=` does not let the two be equal", "return ALL if b <= c else NONE if a > d else SOME", "return ALL if b < c else NONE if a >= d else SOME"),
    ("a comparison looks at the least values", "return ALL if b <= c else NONE if a > d else SOME", "return ALL if a <= c else NONE if a > d else SOME"),
    ("true for some value is enough", "== ALL else \"refuted\"", "!= NONE else \"refuted\""),
    ("`and` is as good as the best", '(max if joint == "or" else min)', "max"),
    ("`or` wants both", '(max if joint == "or" else min)', "min"),
    ("the end of `a..b` belongs to it", 'closed = Fraction(lo), Fraction(hi), "..=" in words[2]', "closed = Fraction(lo), Fraction(hi), True"),
    ("the end of `a..=b` does not belong to it", 'closed = Fraction(lo), Fraction(hi), "..=" in words[2]', "closed = Fraction(lo), Fraction(hi), False"),
    ("a value at the end of `a..b` is not seen as outside", "b < hi or closed and b == hi, a > hi or not closed and a == hi", "b < hi or closed and b == hi, a > hi"),
    ("a case that comes for some values counts as never", "    if case and not comes(case, numbers):", "    if case and condition(case, numbers) != ALL:"),
    ("a case that never comes is passed over", "    if case and not comes(case, numbers):", "    if False:"),
    ("a name that stands twice in the case counts as two numbers", "    if case and not comes(case, numbers):", "    if case and condition(case, numbers) == NONE:"),
    ("the case may leave the band of a number", "            less += [(numbers[n][0][0], n, False), (n, numbers[n][0][1], False)]\n", "            pass\n"),
    ("a circle without a `<` is a contradiction", "if not any(strict.get((x, x)) for x in nodes):", "if not any((x, x) in strict for x in nodes):"),
    ("`!=` in the case is only `<`", "else [[(x, y, True)], [(y, x, True)]]", "else [[(x, y, True)]]"),
    ("`or` in the case wants all its parts", 'if "or" in words else itertools', 'if False else itertools'),
    ("`and` in the case wants one of its parts", 'if "or" in words else itertools', 'if True else itertools'),
    ("a range without a value is taken", "    if wrong:\n", "    if False:\n"),
    ("only a range in the sentence is looked at", "for v, _ in numbers.values() if v and v[0] > v[1]]", "for v, _ in numbers.values() if False]"),
    ("`3..3` has a value", ' or dots == ".." and Fraction(lo) == Fraction(hi))', ")"),
    ("a case that never comes makes the sentence hold", 'return "nothing"', 'return "holds"'),
    ("a case that constants decide says nothing", 'return "off"', 'return "nothing"'),
    ("a case that the board decides is off too", "condition(case, numbers, constants_alone=True) == NONE:", "not any(numbers[n][0] is None for n in names(case)) and condition(case, numbers) == NONE:"),
    ("only a case of constants alone is off", "    if case and condition(case, numbers, constants_alone=True) == NONE:", "    if case and all(numbers[n][1] for n in names(case)) and condition(case, numbers) == NONE:"),
    ("a missing number in the case is not seen", "for n in names(words) if numbers[n][0] is None", "for n in names(rest) if numbers[n][0] is None"),
    ("a missing number behind the case is not seen", "for n in names(words) if numbers[n][0] is None", "for n in names(case or rest) if numbers[n][0] is None"),
    ("a missing number counts as 0", "        return numbers[word][0]\n", "        return numbers[word][0] or (Fraction(0), Fraction(0))\n",
     "if numbers[n][0] is None", "if False"),
    ("a missing number makes the sentence wrong", 'return "missing " + ",".join(gone)', 'return "refuted"'),
    ("a sentence whose case is off is still asked for its numbers", 'return "off"\n', 'return "off" if not [n for n in names(words) if numbers[n][0] is None] else "missing " + ",".join(sorted({n for n in names(words) if numbers[n][0] is None}))\n'),
]


def changed(source, changes):
    """does this wrong version give another answer than the one that is right?"""
    for old, new in zip(changes[::2], changes[1::2]):
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    module = types.ModuleType("other")
    exec(compile(source, "other", "exec"), module.__dict__)

    def differs(words, numbers, right):
        try:
            return module.answer(words, numbers) != right
        except TypeError:                                # a missing number got into a comparison
            return True
    return differs


def wrong(vectors, n, r):
    source = open(os.path.join(HERE, "require.py")).read()
    known = [(w, v, want) for w, v, want, _ in require.read(open(vectors).read())]
    cases = []
    for _ in range(n):
        s = random_sentence(r)
        cases.append(tuple(require.read(as_text(*s))[0][:2]) + (looked_at(*s),))
    print("as it is: %d vectors and %d random sentences differ" % (sum(require.answer(w, v) != t for w, v, t in known), sum(require.answer(w, v) != t for w, v, t in cases)))
    unseen = 0
    for name, *changes in WRONG:
        differs = changed(source, changes)
        a, b = sum(differs(*x) for x in known), sum(differs(*x) for x in cases)
        unseen += a < 5 or b < 1
        print("%-60s vectors %4d   random %5d%s" % (name, a, b, "" if a >= 5 and b else "   NOT SEEN"))
    print("%d wrong versions, %d not seen" % (len(WRONG), unseen))
    return unseen


def main():
    a = sys.argv[1:]
    args = dict(zip(a[::2], a[1::2]))
    if set(args) - {"--seed", "--sentences", "--wrong"} or len(a) % 2:
        sys.exit(__doc__)
    r, n = random.Random(int(args.get("--seed", 1))), int(args.get("--sentences", 2000))
    if "--wrong" in args:
        sys.exit(1 if wrong(args["--wrong"], n, r) else 0)
    bad, seen = 0, {}
    for _ in range(n):
        s = random_sentence(r)
        one, two = judged(require, as_text(*s)), looked_at(*s)
        seen[two.split()[0]] = seen.get(two.split()[0], 0) + 1
        if one != two or one == "holds" and not together(*s):
            bad += 1
            if bad < 6:
                print("%s\n  require:    %s\n  all values: %s" % (as_text(*s), one, two))
    print("%d sentences, %d differ; %s" % (n, bad, ", ".join("%s %d" % x for x in sorted(seen.items()))))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
