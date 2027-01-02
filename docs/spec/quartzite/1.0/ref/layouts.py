#!/usr/bin/env python3
"""Reference for chapter 5: enums, layouts, words of bits, bytes, and parts of arrays. Python 3, standard library only. Numbers and units are those of quantities.py.

usage: python3 -I layouts.py <file> | --check <file> | -e '<line>'
  a line    items, then one question, parted by `;`   an item is an enum, a layout, or names with their types:
              t: [8]u8     const t: [3]u8 = [1, 5, 2]     i: u8 in 0..=4 (what a test has proved)
              s: &[]u8     s.len in 2..=64     i in 1..s.len - 1 (the counter of a `for`)
  question  Status(low: true, mode: .armed)     Mode: .armed      the value, checked     a value == another     Vec3<u8>: .zero     where the type stands in front
            Status(..).bits()     Mode: .armed.bits()       its number, as 0x..
            raw.to(Status) for 0 11     raw.to(Status, .check) for 0 11     `raw` with its type stands among the names: its value for each of the numbers
            Frame(..).bytes()     bytes 01 12 34 .parse(Frame)     slice 01 12 .parse(Frame)       the bytes of a value, a value from an array or a slice
            size Frame            size in RAM on a processor with words of 32 bits, and how its fields are aligned; bytes of a byte layout
            u8.hi     V<u8>.step  what a type says of its numbers
            t[i]     t[i..i + 4]     t.get(i)     t.len      an element, a part of an array: its type, or the code
"""
import os
import re
import sys
from fractions import Fraction as Q

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import lines                                                                      # noqa: E402
import number_law as whole                                                        # noqa: E402
import quantities                                                                 # noqa: E402
from lines import No, run                                                         # noqa: E402

ERROR, BYTES = ("error.RangeError", "error.Malformed"), (8, 16, 24, 32, 64)
class Bad(Exception): """a pattern of bits or bytes that no value has"""

def split(text):
    """at the commas outside all brackets"""
    out, deep = [""], 0
    for c in text:
        deep += (c in "([{<") - (c in ")]}>")
        if c == "," and not deep: out.append("")
        else: out[-1] += c
    return [z.strip() for z in out if z.strip()]

class Type:
    """sort: number, real (f32), exact (a unit alone), bool, enum, word (bits), layout, array, option, wire (another number, enum or word in a stated order of bytes)"""
    def __init__(self, sort, text, **more):
        self.sort, self.text = sort, text
        self.__dict__.update(more)

def width(t):
    """how many bits a field of a word has, or None where its type does not say it"""
    if t.sort == "number": return t.bits
    return {"bool": 1, "enum": t.bits, "word": t.bits}.get(t.sort) if t.sort in ("bool", "enum", "word") else None

def holds(t, sort):
    return t.sort == sort or any(holds(f, sort) for f in ([t.of] if hasattr(t, "of") else dict(getattr(t, "fields", ())).values()))

def fields_of(text, items):
    out = []
    for f in split(text):
        k, t = (z.strip() for z in f.split(":", 1))
        if k != "_" and k in [n for n, _ in out]: raise No("R20203", k)
        out.append((k, read(t, items)))
    return out

def read(text, items):
    """a type"""
    text = text.strip()
    if re.match(r"&|[A-Z]\w*\[|(Output|Input)$|.*\+/-", text): raise No("Q20001", "`%s`: a field and an element have no handle, no slice and no bound" % text)
    m = re.fullmatch(r"\[(\d+)\](.*)", text)
    if m:
        if not int(m[1]): raise No("Q25514", text)
        return Type("array", text, n=int(m[1]), of=read(m[2], items))
    if text == "bool": return Type("bool", text, bits=1)
    if text[0] == "?": return Type("option", text, of=read(text[1:], items))
    head, _, args = text.partition("<")
    if head in items:
        if items[head] is None: raise No("Q20329", "`%s` holds itself" % text)
        if isinstance(items[head], Type) and not args: return items[head]
        names, fields = items[head] if isinstance(items[head], tuple) else ([], "")
        args = split(args[:-1])
        if len(args) != len(names): raise No("Q20327", "`%s` takes %d types" % (head, len(names)))
        items[head], t = None, items[head]                                       # its fields, with the types in the places of their names
        out = Type("layout", text, fields=fields_of(re.sub(r"\b(%s)\b" % "|".join(names), lambda k: args[names.index(k[0])], fields), items))
        items[head] = t
        return out
    m = re.fullmatch(r"(be|le)(16|24|32|64)|(be|le)<(.*)>", text)
    if m:
        t = read(m[4] if m[3] else "u" + m[2], items)
        if t.sort not in ("number", "enum", "word") or width(t) not in BYTES: raise No("Q21304", "`%s`: a number, an enum or a word of 8, 16, 24, 32 or 64 bits has bytes" % text)
        return Type("wire", text, order="big" if (m[1] or m[3]) == "be" else "little", of=t)
    n = lines.read_type(text)
    if n.how in ("any", "f32"): return Type("real" if n.how == "f32" else "exact", text, num=n)      # exact: a unit alone, for constants
    w = next((w for w in range(1, 65) if (n.lo, n.hi) in ((0, 2 ** w - 1), (-2 ** (w - 1), 2 ** (w - 1) - 1))), None) if n.point != "Instant" else None
    bits = getattr(n, "width", 0) or w                                           # `u8` is `int<0..=255>`; a percentage has the bits of its integer
    return Type("number", text, num=n, bits=bits, exact=w is not None and w == bits)

def item(text, items):
    """an enum or a layout enters `items`"""
    m = re.fullmatch(r"(enum|layout) (\w+)(<[^>]*>)?(?:: (\w+))? \{(.*)\}", text.strip(), re.S)
    name = m[2]
    if name in items: raise No("R20203", name)
    items[name] = None
    w = lines.read_type(m[4]).hi.bit_length() if re.fullmatch(r"u\d+", m[4] or "") else None
    if m[4] and not w: raise No("R25223", "`%s` is no width: write one from `u1` to `u64`" % m[4])
    if m[1] == "enum":
        at, members = 0, {}
        for c in split(m[5]):
            k, _, v = (z.strip() for z in c.partition("="))
            at = int(v.replace("_", ""), 0) if v else at
            if k in members: raise No("R20203", k)
            if at in members.values(): raise No("Q21303", "`%s` and another member have the number %d" % (k, at))
            members[k], at = at, at + 1
        if members.get("zero"): raise No("Q21303", "`.zero` is the member with the number 0, and `zero` has %d" % members["zero"])
        need = max(max(members.values()).bit_length(), 1)
        if need > (w or 64): raise No("Q21303", "%d does not fit u%d" % (max(members.values()), w or 64))
        return items.update({name: Type("enum", name, bits=w or need, members=members)})
    if m[3]: return items.update({name: (split(m[3][1:-1]), m[5])})
    fields = fields_of(m[5], items)
    if w:
        widths = [width(t) for _, t in fields]
        if None in widths: raise No("Q21302", "`%s` does not say how many bits it has" % fields[widths.index(None)][0])
        if sum(widths) != w: raise No("Q21302", "the fields have %d bits, the word %d" % (sum(widths), w))
        items[name] = Type("word", name, bits=w, fields=fields)
    else: items[name] = Type("layout", name, fields=fields)

# ---- values ----

def value(text, t, items):
    """a value as a program writes it, checked against its type: a count, a truth value, the name of a member, a dictionary, a list"""
    text = text.strip()
    if text == ".zero": return zero(t)
    if t.sort == "option" and text == "none": return None
    if t.sort in ("wire", "option"): return value(text, t.of, items)
    if t.sort in ("number", "real", "exact"):
        v = quantities.into(quantities.law(lines.Parser(text).whole(), {}, []), t.num, [], "=")
        return v.at({}) * v.unit / t.num.unit if t.sort != "number" else int(v.at({}) * v.unit / t.num.unit)
    if t.sort == "bool":
        if text not in ("true", "false"): raise No("R25301", "`%s` is no truth value" % text)
        return text == "true"
    if t.sort == "enum":
        if text[0] != ".": raise No("R20204" if "." in text else "R25301", "`%s` is no `%s`; a member is written `.name`" % (text, t.text))
        if text[1:] not in t.members: raise No("R20204", "`%s` has no `%s`" % (t.text, text))
        return text[1:]
    if t.sort == "array":
        if text[0] != "[": raise No("R25301", text)
        v = split(text[1:-1])
        if len(v) != t.n: raise No("R25705", "%d values for `%s`" % (len(v), t.text))
        return [value(z, t.of, items) for z in v]
    m = re.fullmatch(r"(\w+(?:<[^()]*>)?)\((.*)\)", text, re.S)
    if not m or m[1] not in (t.text, t.text.split("<")[0]): raise No("R25301", "`%s` is no `%s`" % (text, t.text))
    given = {}
    for a in split(m[2]):
        k, _, v = (z.strip() for z in a.partition(":"))
        if not v or k not in dict(t.fields) or k == "_" or k in given: raise No("Q25522", "`%s`" % k)
        given[k] = v
    missing = [k for k, _ in t.fields if k not in given and k != "_"]
    if missing: raise No("Q25522", "`%s` is missing" % missing[0])
    return {k: value(given[k], f, items) for k, f in t.fields if k != "_"}

def zero(t):
    if t.sort == "wire": return zero(t.of)
    if t.sort in ("number", "real", "exact"):
        if not t.num.lo <= 0 <= t.num.hi: raise No("Q25102", "`%s` has no zero" % t.text)
        return 0
    if t.sort == "enum":
        if 0 not in t.members.values(): raise No("Q25102", "no member of `%s` has the number 0" % t.text)
        return next(k for k, v in t.members.items() if v == 0)
    return False if t.sort == "bool" else None if t.sort == "option" else [zero(t.of)] * t.n if t.sort == "array" else {k: zero(f) for k, f in t.fields if k != "_"}

def show(v, t):
    if t.sort in ("wire", "option"): return "none" if v is None else show(v, t.of)
    if t.sort in ("number", "real", "exact"): return lines.show(v * t.num.unit) + (" " + t.num.point if t.num.point == "degC" else lines.kind_name(t.num.kind))
    if t.sort == "bool": return str(v).lower()
    if t.sort == "enum": return "." + v
    if t.sort == "array": return "[" + ", ".join(show(z, t.of) for z in v) + "]"
    return "%s(%s)" % (t.text, ", ".join("%s: %s" % (k, show(v[k], f)) for k, f in t.fields if k != "_"))

# ---- bits ----

def bits(v, t):
    """the number that a value is; in a word the first field has the lowest bits, and a free place is 0"""
    if t.sort == "number": return v % 2 ** t.bits
    if t.sort == "bool": return int(v)
    if t.sort == "enum": return t.members[v]
    out = at = 0
    for k, f in t.fields:
        if k != "_": out |= bits(v[k], f) << at
        at += width(f)
    return out

def of_bits(n, t):
    if t.sort == "number":
        v = n - 2 ** t.bits if t.num.lo < 0 and n >> (t.bits - 1) else n
        if not t.num.lo <= v <= t.num.hi: raise Bad()
        return v
    if t.sort == "bool": return n == 1
    if t.sort == "enum":
        name = next((k for k, v in t.members.items() if v == n), None)
        if name is None: raise Bad()
        return name
    out, at = {}, 0
    for k, f in t.fields:
        if k != "_": out[k] = of_bits(n >> at & 2 ** width(f) - 1, f)
        at += width(f)
    return out

def takes(t, lo, hi):
    """every number from lo to hi is a value of t"""
    if lo < 0 or hi >= 2 ** t.bits: return False
    if t.sort == "enum": return sum(lo <= v <= hi for v in t.members.values()) == hi - lo + 1
    if t.sort in ("number", "bool"): return t.sort == "bool" or t.exact or t.num.lo <= lo and hi <= t.num.hi
    at = 0
    for k, f in t.fields:                                            # the numbers that this field gets lie side by side, and go round
        n = 2 ** width(f)
        a, b = (0, n - 1) if (hi >> at) - (lo >> at) >= n - 1 else ((lo >> at) % n, (hi >> at) % n)
        if k != "_" and not (takes(f, a, b) if a <= b else takes(f, a, n - 1) and takes(f, 0, b)): return False
        at += width(f)
    return True

def sure(t):
    """every pattern of its bits is a value"""
    return sure(t.of) if t.sort == "wire" else takes(t, 0, 2 ** t.bits - 1)

# ---- bytes ----

def places(t):
    """how many bytes a type has; refused where it does not say in which order they lie"""
    if t.sort == "wire": return width(t.of) // 8
    if t.sort == "array": return t.n * places(t.of)
    if t.sort == "layout": return sum(places(f) for _, f in t.fields)
    if t.sort == "bool": return 1
    if t.sort == "exact": ram(t)
    if width(t) not in BYTES: raise No("Q21304", "`%s` has no fixed bytes" % t.text)
    if width(t) != 8: raise No("Q21301", "`%s` does not say which of its bytes comes first" % t.text)
    return 1

def to_bytes(v, t):
    if t.sort == "wire": return bits(v, t.of).to_bytes(width(t.of) // 8, t.order)
    if t.sort == "array": return b"".join(to_bytes(z, t.of) for z in v)
    if t.sort == "layout": return b"".join(bytes(places(f)) if k == "_" else to_bytes(v[k], f) for k, f in t.fields)
    return bytes([bits(v, t)])

def of_bytes(b, t):
    if t.sort == "wire": return of_bits(int.from_bytes(b, t.order), t.of)
    if t.sort == "bool" and b[0] > 1: raise Bad()
    if t.sort == "array": return [of_bytes(b[k * places(t.of):(k + 1) * places(t.of)], t.of) for k in range(t.n)]
    if t.sort != "layout": return of_bits(b[0], t)
    out, at = {}, 0
    for k, f in t.fields:
        if k != "_": out[k] = of_bytes(b[at:at + places(f)], f)
        at += places(f)
    return out

def certain(t):
    """no array of the right length is refused"""
    if t.sort == "bool": return False
    return certain(t.of) if t.sort == "array" else all(certain(f) for k, f in t.fields if k != "_") if t.sort == "layout" else sure(t)

def ram(t):
    """size and alignment in RAM: a number in the least of 1, 2, 4 or 8 bytes that has its bits"""
    if t.sort == "wire": return places(t), 1
    if t.sort == "array": return t.n * ram(t.of)[0], ram(t.of)[1]
    if t.sort == "option": return ram(Type("layout", "", fields=[("value", t.of), ("there", Type("bool", ""))]))
    if t.sort == "layout":
        at, most = 0, 1
        for size, align in (ram(f) for _, f in t.fields): at, most = -(-at // align) * align + size, max(most, align)
        return -(-at // most) * most, most
    if t.sort == "bool": return 1, 1
    if t.sort == "real": return 4, 4
    if t.sort == "exact": raise No("R20102", "`%s` alone says no number: only a constant has it" % t.text)
    need = t.bits or max(t.num.hi.bit_length(), (-t.num.lo - 1).bit_length() if t.num.lo < 0 else 0) + (t.num.lo < 0)      # `u12` and a percentage say it, an `int` has what its range needs
    size = next(s for s in (1, 2, 4, 8) if need <= 8 * s)
    return size, size

# ---- elements and parts of arrays ----

def element(text, names, items):
    """`t[i]` and `t[a..b]`: inside for every value that the names can have. A slice has a length that is a name of its own, `s.len`"""
    name, index = re.fullmatch(r"(\w+)\[(.*)\]", text).groups()
    t, size = names[name], "%s_len" % name
    if isinstance(t, lines.Num) or ":" in index: raise No("Q25707", "`%s`: bits are `x[7:4]`, a part of an array is `t[4..8]`" % text)
    known = {k: x for k, x in names.items() if isinstance(x, lines.Num)}
    read_end = lambda z: lines.Parser(re.sub(r"\b(\w+)\.len\b", lambda k: k[1] + "_len" if k[1] + "_len" in names else str(names[k[1]].n), z)).whole()

    def end(z, more=0):
        """an end of a part: the least and the greatest value, and `name + k` where it has this form"""
        n = read_end(z)
        x = whole.whole(quantities.law(n, known, []), text)
        base, factor, k = whole.line(n)
        return x.lo + more, x.hi + more, (base.text, factor) if base.op == "name" else None, k + more

    zero, full = (0, 0, None, 0), (known[size].lo, known[size].hi, (size, 1), 0) if size in known else (t.n, t.n, None, 0)

    def above(x, y):
        """a number that x - y never exceeds"""
        out = [x[0] * 0 + x[1] - y[0]]
        if x[2] and x[2] == y[2]: out.append(x[3] - y[3])
        below = names.get("below", {}).get(x[2][0]) if x[2] and x[2][1] == 1 else None
        if below and y[2] == (below[0], 1): out.append(x[3] + below[1] - 1 - y[3])       # a counter stays below its end
        return min(out)

    m = re.fullmatch(r"(.*?)\.\.(=?)(.*)", index)
    if not m:
        x = end(index)
        if x[0] < 0 or above(x, full) >= 0: raise No("Q45302", "`%s`" % text)
        return t.of.text + (" in %s" % "..=".join(show(z, t.of) for z in (min(t.values), max(t.values))) if getattr(t, "values", None) and t.of.sort == "number" else "")
    x, y = end(m[1]) if m[1].strip() else zero, end(m[3], 1 if m[2] else 0) if m[3].strip() else full
    if x[0] < 0 or above(y, full) > 0 or above(x, y) > 0: raise No("Q45302", "`%s`" % text)
    length = -above(x, y) if -above(x, y) == above(y, x) else 0
    return "[%d]%s" % (length, t.of.text) if length else "[]" + t.of.text

def declare(text, names, items):
    """names with their types; a constant array has values, a slice a length, a counter an end"""
    for d in split(text):
        m = re.fullmatch(r"const (\w+): (\[.*?) = (\[.*\])", d)
        if m:
            t = read(m[2], items)
            names[m[1]] = Type("array", t.text, n=t.n, of=t.of, values=value(m[3], t, items))
            continue
        m = re.fullmatch(r"(\w+)\.len in (\d+)\.\.=(\d+)|(\w+) in (\d+)\.\.(\w+)\.len(?: - (\d+))?|(\w+): &(?:mut )?\[\](.*)|(\w+): (\[\d+\].*)", d)
        if not m: names.update(lines.names_of(d, quantities))
        elif m[1]: names[m[1] + "_len"] = lines.names_of("%s_len: u32 in %s..=%s" % m.group(1, 2, 3), quantities)[m[1] + "_len"]
        elif m[4]:
            size = names[m[6] + "_len"]
            names[m[4]] = lines.names_of("%s: u32 in %s..=%d" % (m[4], m[5], max(int(m[5]), size.hi - int(m[7] or 0) - 1)), quantities)[m[4]]
            names.setdefault("below", {})[m[4]] = m[6] + "_len", -int(m[7] or 0)
        elif m[8]:
            names[m[8]] = Type("slice", d, of=read(m[9], items))
            names[m[8] + "_len"] = lines.names_of("%s_len: u32" % m[8], quantities)[m[8] + "_len"]
        else: names[m[10]] = read(m[11], items)

# ---- a line ----

def question(q, items, names):
    if q[:5] == "size ":
        t = read(q[5:], items)
        size, align = ram(t)
        try: return "%d in RAM, at a multiple of %d; %d bytes" % (size, align, places(t))
        except No: return "%d in RAM, at a multiple of %d" % (size, align)
    m = re.fullmatch(r"([A-Z]\w*|.+(?=\.(?:lo|hi|step)$))\.(\w+)", q)
    if m:
        t = read(m[1], items)
        if m[2] not in ("lo", "hi", "step") or t.sort not in ("number", "real") or m[2] == "step" and t.sort == "real": raise No("R20204", "`%s` has no `%s`" % (t.text, m[2]))
        if m[2] == "step": return lines.show(t.num.unit) + lines.kind_name(t.num.kind)      # a distance, also on a scale
        return show(t.num.lo if m[2] == "lo" else t.num.hi, t)
    m = re.fullmatch(r"(bytes|slice) ((?:[0-9A-F]{2} ?)*) ?\.parse\((.*)\)", q)
    if m:
        t, b = read(m[3], items), bytes.fromhex(m[2])
        n = places(t)
        if m[1] == "bytes" and len(b) != n: raise No("R25705", "%d bytes for a layout of %d" % (len(b), n))
        plain = m[1] == "bytes" and certain(t)
        if len(b) != n: return ERROR[1]
        try: return ("" if plain else "ok ") + show(of_bytes(b, t), t)
        except Bad: return ERROR[1]
    m = re.fullmatch(r"(\w+)\.to\((\w+)(, \.check)?\)(?: for (.*))?", q)
    if m:
        t, x = read(m[2], items), names[m[1]] if m[1] in names else lines.const(Q(int(m[1], 0)))
        if t.sort not in ("enum", "word"): raise No("R25301", q)
        x = whole.whole(x, q)
        if not m[3] and not takes(t, x.lo, x.hi): raise No("R25006", "not every number from %d to %d is a `%s`" % (x.lo, x.hi, t.text))
        def one(n):
            if not x.lo <= n <= x.hi: raise ValueError("%d is no value of `%s`" % (n, m[1]))
            try:
                if not 0 <= n < 2 ** t.bits: raise Bad()
                return ("ok " if m[3] else "") + show(of_bits(n, t), t)
            except Bad: return ERROR[0]
        return " | ".join(one(int(n, 0)) for n in m[4].split()) if m[4] else t.text + ("!RangeError" if m[3] else "")
    if re.fullmatch(r"\w+\[.*\]", q): return element(q, names, items)
    m = re.fullmatch(r"(\w+)\.(?:len|get\((.*)\))", q)
    if m and m[1] in names:                                                     # an index for `get` is any whole number
        if m[2] is None: return "u32" if m[1] + "_len" in names else str(names[m[1]].n)
        whole.whole(quantities.law(lines.Parser(m[2]).whole(), {k: x for k, x in names.items() if isinstance(x, lines.Num)}, []), q)
        return "?" + names[m[1]].of.text
    m = re.fullmatch(r"(?:([^():]+): )?(.*?)(\.bits\(\)|\.bytes\(\))?", q, re.S)
    t = read(m[1] or re.match(r"\w+(<[^()]*>)?", m[2])[0], items)
    two = re.split(r" (==|!=|<=|>=|<|>) ", m[2])
    if len(two) == 3:
        same = two[1] in ("==", "!=")
        if not same or holds(t, "real"): raise No("R25506" if same else "R25301", "`%s` beside a `%s`" % (two[1], t.text))
        v, w = (value(z, t, items) for z in two[::2])
        return str((v == w) == (two[1] == "==")).lower()
    v = value(m[2], t, items)
    if m[3] == ".bits()":
        if t.sort not in ("enum", "word"): raise No("R20204", "`%s` is no word" % t.text)
        return "0x%0*X" % (-(-t.bits // 4), bits(v, t))
    if m[3] == ".bytes()":
        places(t)
        return " ".join("%02X" % z for z in to_bytes(v, t))
    return show(v, t)

def judge(text, ref):
    try:
        items, names = {}, {}
        *first, q = [z.strip() for z in text.split(";")]
        for z in first:
            if re.match(r"(enum|layout) ", z): item(z, items)
            elif z: declare(z, names, items)
        return question(q, items, names), ""
    except No as no: return no.args

law, into, operand, least, exact, count = quantities.law, quantities.into, quantities.operand, quantities.least, quantities.exact, quantities.count

if __name__ == "__main__":
    run(sys.modules[__name__])
