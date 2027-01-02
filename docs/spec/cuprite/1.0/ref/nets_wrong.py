#!/usr/bin/env python3
"""Wrong versions of nets.py, each with one plausible mistake. Every one must give another answer on at least five cases of nets.txt, and the
opponent (nets_attack.py), which never saw the text, must side with the right version on a random board.

usage: python3 -I nets_wrong.py [<first> <last>]      tries the versions with these numbers, all without them
"""
import os
import random
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import nets                                                                     # noqa: E402
import nets_attack                                                              # noqa: E402

WRONG = [
    ("a pin may stand in two nets", "for m in where if where.count(m) > 1}", "for m in where if False}"),
    ("a pin that stands nowhere is passed over", "if m not in at and m not in bound and", "if False and"),
    ("a line about the free pins of a processor covers its supply pins too", 'not (facts["kind"] == "signal" and m.rsplit(".", 1)[0] in s.covered)', 'not m.rsplit(".", 1)[0] in s.covered'),
    ("a pin that the maker wants open may stand in a net", 'if facts["kind"] == "dnc" and at.get(m):', "if False:"),
    ("a net may have one pin", "if len(what) == 1 and isinstance(what[net.members[0]], dict) and net.name not in s.pads:", "if False:"),
    ("a test point does not make up for the second pin", " and net.name not in s.pads:", ":"),
    ("a module may join two nets outside", "and joined.setdefault(within[role], out[here]) is not out[here]:", "and False:"),
    ("a role that is used inside may be missing outside", "if here not in out and (must or within.get(role)):", "if here not in out and must:"),
    ("a role that is used outside may be missing inside", "if out.get(here) and role not in within:", "if False:"),
    ("a role that has to be there may be missing inside", 'if must and "%s.%s" % (p, r) not in at]', "if False]"),
    ("two kinds with an inherited net between them are not seen", "for x in n.sides if x.kind != \"inherited\"], {x.safe", "for x in n.sides[:2] if x.kind != \"inherited\"], {x.safe"),
    ("a board may leave the kind of a net open", 'if net.kind == "inherited" and not leaves:', "if False:"),
    ("nobody asks for the kind of a net whose roles are left open outside", "if not kinds and not alone:", "if False:"),
    ("a module may excuse a net that leaves it", "if net.excuse and leaves:", "if False:"),
    ("the two sides of a wire may want different safe levels", "if len(safe) > 1:", "if False:"),
    ("a word about a pin may stand behind a role", "for m in net.suffix if not isinstance(what[m], dict)]", "for m in ()]"),
    ("a gate or an enable may be left open", 'if "off" in x or x["kind"] in ("power_in", "ground"):', 'if x["kind"] in ("power_in", "ground"):'),
    ("a net with two pins that is left open outside is left open", "len(n.pins) < 2 and not n.held", "len(n.pins) < 3 and not n.held"),
    ("a net may join nothing but roles that are left open", "if not n.pins and n.held or alone and", "if alone and"),
    ("a supply pin may stand in any net", 'if x["kind"] == "power_in" and len(set(kinds)) == 1 and n.kind != "rail"]', "if False]"),
    ("a supply may have no source", "n.pins and len(n.source) != 1:", "n.pins and len(n.source) > 1:"),
    ("a supply may have two sources", "n.pins and len(n.source) != 1:", "n.pins and len(n.source) < 1:"),
    ("pins of one metal may stand in two nets", "if part + pin in where}) > 1:", "if part + pin in where}) > 9:"),
    ("a port on a connector in a module is a port of the module", "for p, x in self.ports.items() if not x[1]}", "for p, x in self.ports.items()}"),
    ("one position of a connector may serve two roles", "or len(set(used)) < len(used) \\\n", "\\\n"),
    ("a role may have no position", "or any(must and r not in pins for r, must in roles(proto).items())", ""),
    ("a module that holds itself through another one is not seen", "todo += [self.mod[m] for m in more]", "pass"),
    ("a parameter may be given twice", "elif sorted(args) != sorted(self.mod[module].params):", "elif set(args) != set(self.mod[module].params):"),
    ("a name may be given twice", "for n in s.names if s.names.count(n) > 1]", "for n in ()]"),
    ("a line about the whole board may stand in a module", "for w in s.words if w in BOARD_ONLY and not s.board]", "for w in ()]"),
    ("a hand in a module is taken for a wrong name", 'return "C53135"', 'return "R20201"'),
    ("an excuse without a semicolon swallows the next line", ' or c == ")" and "assumed" in out[-1]', ""),
    ("a rail from a list has its first source alone", 'list_of(m[2][1:-1]) if m[2][0] == "[" else [m[2]]', 'list_of(m[2][1:-1])[:1] if m[2][0] == "[" else [m[2]]'),
]


def version(old, new):
    text = open(os.path.join(HERE, "nets.py")).read()
    assert text.count(old) == 1, (text.count(old), old)
    space = {"__name__": "wrong"}
    exec(compile(text.replace(old, new), "wrong", "exec"), space)

    def answer(body, kinds):
        try:
            return space["Judge"](space["read"](body), kinds).answer()
        except Exception as e:                                                  # a crash is a wrong answer
            return ["crash " + repr(e)]
    return answer


def main():
    first, last = (int(a) for a in (sys.argv[1:] + [0, len(WRONG) - 1])[:2]) if len(sys.argv) != 2 else (int(sys.argv[1]),) * 2
    every, unseen = list(nets.cases(open(os.path.join(HERE, "nets.txt")).read())), 0
    kinds = nets.parts(nets_attack.FACETS)
    for k, (name, old, new) in list(enumerate(WRONG))[first:last + 1]:
        judge, seen, shown = version(old, new), 0, None
        for body, want, parts in every:
            seen += judge(body, parts) != want
            if seen >= 5:
                break
        for case in range(20000):
            r = random.Random("w %d" % case)
            world = nets_attack.make(r)
            body = nets_attack.text(r, world)
            if judge(body, kinds) != nets.Judge(nets.read(body), kinds).answer() and not nets_attack.alike(judge(body, kinds), nets_attack.truth(world)):
                shown = case
                break
        unseen += seen < 5 or shown is None
        print("%2d %s: %d cases, %s" % (k, name, seen, "shown by the opponent on board %d" % shown if shown is not None else "NOT SHOWN"), flush=True)
    print("%d wrong versions, %d not seen" % (last + 1 - first, unseen))


if __name__ == "__main__":
    main()
