#!/usr/bin/env python3
"""The part of the reference for page 23 of quartzite 1.0 that reads the text of the low-level form (23.2). low_level.py uses it, and has the
usage; here are the grammar, the types of each line, and the one spelling. Python 3, standard library only; needs low_level_sums.py beside it."""
import importlib.util
import os
import re
import sys
from types import SimpleNamespace as Record

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("low_level_sums", os.path.join(os.path.dirname(os.path.abspath(__file__)), "low_level_sums.py"))
sums = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sums)
BITS = sums.BITS


# ---- 23.2: the text. For each operation what may follow it, and the types of its operands and of its result (23.3 to 23.7)

I, N = r"(?:0|[1-9][0-9]*)", r"[A-Za-z_][A-Za-z0-9_.]*"
V, T = f"v{I}", "(?:i1|i8|i16|i32|i64|f32|mask)"
LIST, PARAMS = rf"(?:{V}(?:, {V})*)?", rf"((?:{V}: {T}(?:, {V}: {T})*)?)"
TO, PLACE = rf"b{I}\({LIST}\)", rf".+:{I}:{I}|generated\({N}\)"
LETTERS = {"n": ["i8", "i16", "i32", "i64"], "v": ["i8", "i16", "i32"], "w": ["i32"], "b": ["i1"], "f": ["f32"], "m": ["mask"]}
LETTERS.update(a=["i1"] + LETTERS["n"], A=["i1"] + LETTERS["n"], d=LETTERS["n"] + ["f32"], x=["i1", "f32"] + LETTERS["n"])
V1, V2, V3 = (rf" (?P<v>{', '.join([V] * n)})" for n in (1, 2, 3))
FORMS = {}
for names, follows, types in (
        ("add sub mul udiv sdiv urem srem shl lshr ashr", V2, "nn n"), ("and or xor", V2, "aa a"), ("not", V1, "a a"),
        ("icmp.eq icmp.ne icmp.ult icmp.ule icmp.slt icmp.sle", V2, "nn b"), ("zext sext trunc", V1, "a A"), ("select", V3, "bxx x"),
        ("fadd fsub fmul fdiv", V2, "ff f"), ("fcmp.oeq fcmp.olt fcmp.ole fcmp.uno", V2, "ff b"), ("fneg fabs fsqrt", V1, "f f"),
        ("itof.s itof.u bitcast", V1, "w f"), ("ftoi.s ftoi.u bitcast", V1, "f w"),
        ("iconst", rf" (?P<m>0x[1-9a-f][0-9a-f]*|{I})", " a"), ("fconst", r" (?P<m>[0-9a-f]{8})", " f"),
        ("addr", rf" @(?P<m>{N}(?: \+ [1-9][0-9]*)?)", " p"), ("slot_addr", rf" s(?P<m>{I})", " p"), ("mask_raise", rf" (?P<m>all|{I})", " m"),
        ("load", rf" (?P<m>plain|const){V1}", "p d"), ("load", rf" (?P<m>volatile){V1}", "p v"), ("entry_sp", "", " p"),
        ("store", rf" (?P<m>plain){V2}", "pd "), ("store", rf" (?P<m>volatile){V2}(?: within (?P<n>[1-9][0-9]*))?", "pv "),
        ("mask_restore", V1, "m "), ("sp_set", V1, "p "), ("mask_open wait wait_open barrier", "", " "), ("core", rf" (?P<m>{N})", " "),
        ("call", rf" @(?P<m>{N})\((?P<v>{LIST})\)", "call"), ("jump", rf" (?P<t>{TO})", "last"), ("br", rf"{V1}, (?P<t>{TO}, {TO})", "last"),
        ("ret", rf"(?:{V1})?", "last"), ("trap", rf" #(?P<m>{I})", "last")):
    for op in names.split():
        FORMS.setdefault(op, []).append((re.compile(re.escape(op) + follows), types))


class Refused(Exception):
    def __init__(self, rule, where, why):
        self.short, self.long = f"refused {rule} {where.split(' ')[0]}", f"refused {rule}: {where}: {why}"


class Reader:
    """reads the units of a text; what the grammar does not have, and a second spelling, is refused as `text`"""

    def __init__(self, lines):
        self.lines, self.at, self.now, self.units = lines, 0, 0, []
        while self.at < len(lines) or not self.units:
            self.units.append(self.unit())

    def need(self, good, why="this is not in the grammar"):
        if not good:
            raise Refused("text", f"line_{self.now}", why)

    def next(self, pattern, must=True):
        self.now = self.at + 1
        m = re.fullmatch(pattern, self.lines[self.at]) if self.at < len(self.lines) else None
        self.need(m or not must)
        self.at += m is not None
        return m

    def given(self, text):
        out = [(int(v), t) for v, t in re.findall(r"v([0-9]+): (\w+)", text)]
        self.need([v for v, _ in out] == list(range(self.count, self.count + len(out))), "values are counted from 0 in the order of the text")
        self.count += len(out)
        return out

    def unit(self):
        u = Record(core=self.next("lir 1 (thumbv7em priority_bits [3-7]|thumbv6m|avr)")[1], name=self.next(rf"unit ({N}) context {N}")[1], all=[])
        part = rf"(?:(?:[0-9a-f][0-9a-f])+|zero [1-9][0-9]*|addr @{N}(?: \+ [1-9][0-9]*)?)"
        while m := self.next(rf"data @({N}) (rodata|data|bss|retained) ({N})( vectors)? align ({I}) = ({part}(?:, {part})*)", False):
            u.all.append(Record(sort="item", name=m[1], kind=m[2], area=m[3], vectors=m[4], align=int(m[5]), init=m[6].split(", "), unit=u))
        while m := self.next(rf"extern @({N})\(((?:{T}(?:, {T})*)?)\) -> ({T}|void)", False):
            u.all.append(Record(sort="extern", name=m[1], takes=m[2].split(", ") if m[2] else [], gives=m[3], params=[], noreturn=None, handler=False,
                                trap=False, slots=[], blocks=[], unit=u))
        while m := self.next(rf"fn @({N})\({PARAMS}\) -> ({T}|void)( noreturn)?( handler| trap)? \{{ ; ({PLACE})", False):
            self.count, self.place = 0, m[6]
            f = Record(sort="fn", name=m[1], params=self.given(m[2]), gives=m[3], noreturn=m[4], handler=m[5] == " handler", trap=m[5] == " trap",
                       slots=[], blocks=[], unit=u)
            f.takes = [t for _, t in f.params]
            self.body(f)
            u.all.append(f)
        return u

    def body(self, f):
        while m := self.next(rf"slot s({I}) ([1-9][0-9]*) align ({I})", False):
            self.need(int(m[1]) == len(f.slots), "slots are counted from 0")
            f.slots.append((int(m[2]), int(m[3])))
        while m := self.next(rf"b({I})\({PARAMS}\)(?: bound ({I})| bound ({N}) / ([1-9][0-9]*)| (unbounded))?:", not f.blocks):
            self.need(int(m[1]) == len(f.blocks), "blocks are counted from 0")
            bound = int(m[3]) if m[3] else (m[4], int(m[5])) if m[4] else m[6]
            f.blocks.append(Record(params=self.given(m[2]), bound=bound, lines=[None]))
            while f.blocks[-1].lines[-1] is None or f.blocks[-1].lines[-1].types != ["last"]:
                f.blocks[-1].lines.append(self.line(f.blocks[-1].lines[-1]))
            del f.blocks[-1].lines[0]
        self.next(r"\}")

    def line(self, above):
        text, semi, place = self.next(r"    ([^ ].*)")[1].partition(" ; ")
        self.need(not semi or re.fullmatch(PLACE, place))
        res = re.match(rf"v{I}: ({T}) = ", text)
        text = text[res.end():] if res else text
        op = text.split(" ")[0]
        hits = [(m, types) for p, types in FORMS.get(op, []) if (m := p.fullmatch(text)) and (types == "call" or bool(res) == (types[-2:-1] == " "))]
        self.need(hits)
        got = {**dict.fromkeys("vmnt"), **hits[0][0].groupdict()}
        self.need(op != "iconst" or (int(got["m"], 0) > 65535) == (got["m"][:2] == "0x"))
        self.need(not semi or place != self.place, "this is the place of the line above")
        self.place = place or self.place
        numbers = lambda s: [int(v) for v in re.findall(r"v([0-9]+)", s or "")]
        to = [(int(b), numbers(a)) for b, a in re.findall(r"b([0-9]+)\((.*?)\)", got["t"] or "")]
        self.given(res[0] if res else "")
        args = numbers(got["v"])
        return Record(op=op, types=[t for _, t in hits], args=args, uses=args + [v for _, a in to for v in a], more=got["m"], within=got["n"], to=to,
                      res=self.count - 1 if res else None, ty=res[1] if res else None, no=self.now, above=above)
