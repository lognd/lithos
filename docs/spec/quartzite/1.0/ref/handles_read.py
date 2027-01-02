#!/usr/bin/env python3
"""The reader of handles.py: the part of quartzite 1.0 in which handles move, as a tree in which every name is known.
Python 3, standard library only.

What is read is GRAMMAR and nothing else; what a name stands for is worked out behind it. A form that is not in the grammar, or that
the second half does not know, is refused with `NotRead` and its place. Nothing is passed over: what comes out as `data` holds no call,
no jump and no handle that is not in its `parts`.
"""
import re

GRAMMAR = r"""
file:      item* END
item:      error | event | const | layout | shared | let | run | arrow | fn
error:     'error' NAME '=' NAME ('|' NAME)* ';'
event:     'event' NAME ';'
const:     'const' NAME ':' type '=' constant ';'
layout:    'layout' NAME '{' field (',' field)* ','? '}'
field:     NAME ':' type
shared:    'shared' NAME ':' type more* ('=' (path | constant))? ';'
more:      !'=' !';' ANY
run:       'run' NAME args clause* ';'
arrow:     NAME ('.' WORD)* '->' 'run'? NAME args clause* ';'
clause:    !';' !'{' ANY
fn:        'pub'? ('fn' | 'task') NAME params ('->' result | 'inside' 'interrupt')? (block | ('waits' ('to' 'its' 'end')?)? ';')
params:    '(' (param (',' param)* ','?)? ')'
param:     NAME ':' type
result:    '?'? type ('!' (NAME | '(' NAME ('|' NAME)* ')'))?
type:      'shared'? ('&' 'mut'?)? (array | '?'? NAME ('<' inner '>')? states?)
array:     '[' (NUMBER | NAME)? ']' NAME
inner:     '&' 'mut'? array | array | '-'? NUMBER '..=' '-'? NUMBER | NAME (',' (NAME | NUMBER))*
states:    '[' set ('->' set (',' on)*)? ']'
set:       '_' | 'same' | NAME ('|' NAME)*
on:        'on' WORD ('|' WORD)* '->' set
block:     '{' statement* '}'
statement: static | let | drop | jump ';' | if | match | while | for | limit | lock | cleanup | store | expr ';'
static:    ('static' | 'retained') NAME ':' type more* '=' constant more* ';'
let:       ('let' | 'var') (!'_' target | '(' target (',' target)* ')') (':' type)? '=' expr ';'
target:    '_' | NAME
drop:      '_' '=' expr ';'
store:     path ('=' | '+=' | '-=' | '*=' | '/=' | '+|=') expr ';'
jump:      'return' ('none' | 'error' '.' NAME | expr)? | 'break' | 'continue'
if:        'if' logic block ('else' (if | block))?
while:     ('while' logic | 'loop') ('bound' constant block 'orelse' block | block)
for:       'for' target 'in' logic (('..' | '..=') logic)? block
limit:     'within' constant block ('catch' block)?
lock:      'lock' (NAME | '(' NAME (',' NAME)* ')') ('budget' constant)? block
cleanup:   ('defer' | 'errdefer') (block | action)
action:    expr ';'
constant:  logic
expr:      choice | match | 'try'? 'await'? within (('catch' | 'orelse') (block | jump | logic))?
choice:    'if' logic branch 'else' (choice | branch)
branch:    '{' (jump ';' | expr) '}'
within:    logic ('within' constant)?
logic:     sum ('and' sum ('and' sum)* | 'or' sum ('or' sum)*)?
sum:       one (SIGN one)*
one:       ('-' | 'not') one | NUMBER | TEXT | 'true' | 'false' | 'none' | '.' (WORD | NUMBER) | '(' expr ')' | list | path
list:      '[' (expr (',' expr)*)? ']'
path:      NAME (dot | args | index)*
dot:       '.' WORD
index:     '[' logic? (('..' | '..=') logic?)? ']'
args:      '(' (arg (',' arg)* ','?)? ')'
arg:       (WORD ':')? (lent path | expr)
lent:      '&' 'mut'?
match:     'match' logic '{' (arm (',' arm)* ','?)? '}'
arm:       pattern ('|' pattern)* '=>' (block | jump | expr)
pattern:   '_' | 'none' | 'ok' bind? | 'error' ('.' NAME | bind)? | constant ('..=' constant)?
bind:      '(' (NAME | '_') ')'
"""
STD = """
Flash       fn unlock(f: &mut Flash[Locked -> Unlocked]);
Flash       fn erase(f: &mut Flash[Unlocked], page: u16) -> void!FlashError waits to its end;
Flash       fn write(f: &mut Flash[Unlocked], at: u32, data: u8) -> void!FlashError waits to its end;
Flash       fn lock_(f: &mut Flash[_ -> Locked]);
DmaChannel  fn start(ch: DmaChannel);
Transfer    fn wait(t: &mut Transfer<M>[Running -> Done, on error | cancelled -> Running]) -> void!DmaError waits;
Transfer    fn finish(t: Transfer<M>[Done]);
Transfer    fn cancel(t: Transfer<M>[_]) waits to its end;
Usart       fn split(u: Usart<Both>);
Usart       fn print(u: &mut Usart<Tx>, line: str) waits;
Pin         fn set(p: &mut Pin[Output], on: bool);
Pin         fn pressed(p: &Pin[Input]) -> bool;
Pin         fn asserted(p: &Pin[Input]) -> bool;
Store       fn load(s: &Store<M>) -> ?u8;
Store       fn save(s: &mut Store<M>, v: u8) -> void!Failed waits to its end;
shared      fn get() -> ?u8;
shared      fn set(v: u8);
shared      fn push(v: u8) -> ?void;
shared      fn push_overwrite(v: u8);
shared      fn pop() -> ?u8;
shared      fn len() -> u8;
shared      fn is_empty() -> bool;
shared      fn is_full() -> bool;
"""
STATES = {"Flash": ("Locked", "Unlocked"), "Transfer": ("Running", "Done"), "Pin": ("Input", "Output"), "DmaChannel": (), "Usart": (), "Store": ()}
ERRORS = {"FlashError": ["Protected", "Failed"], "DmaError": ["Bus"]}
CLAIMS = [(r"flash", ("Flash", ""), "Locked"), (r"dma\d\.ch\d", ("DmaChannel", ""), None), (r"(lpuart|usart|uart)\d", ("Usart", "Both"), None),
          (r"store", ("Store", ""), None)]
TOKEN = re.compile(r"""(?P<gap>\s+|//[^\n]*)|(?P<TEXT>"(?:[^"\\\n]|\\.)*")|(?P<NUMBER>\d[\d_]*(?:\.\d+)?[A-Za-z%]?\w*)|(?P<WORD>[A-Za-z_]\w*)
                    |(?P<sign>->|=>|\.\.=?|\+\|=?|[-+*/<>=!]=|<<|>>|[^\s\w])""", re.X)
HOLE = re.compile(r"(?<!\\)\{([a-z]\w*)")
SIGNS = {"+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "==", "!=", "<", "<=", ">", ">=", "+|"}
KEYWORDS = set("""_ and as auto await break catch continue defer else errdefer false for if implies in let lock loop match mut none not or
orelse retained return shared static true try var while within""".split())


class NotRead(Exception):
    def __init__(self, at, text):
        self.at, self.text = at, text


class Found(Exception):
    """a mistake in a type: it has a code, and the program is not looked at any further"""
    def __init__(self, code, at, text):
        self.code, self.at, self.text = code, at, text


# ---- the text as a tree of the grammar
class Tree:
    def __init__(self, rule, at, kids=(), text=""):
        self.rule, self.at, self.kids, self.text = rule, at, kids, text

    def all(self, rule):
        return [k for k in self.kids if k.rule == rule]

    def get(self, rule):
        return next((k for k in self.kids if k.rule == rule), None)

    def names(self):
        return [k.text for k in self.kids if k.rule in ("NAME", "WORD")]


def grammar(text):
    """each rule as a function of (words, the number of a word) that gives (the number behind what it read, trees), or None"""
    rules = {}

    def word(want):
        def read(t, i):
            text, kind, at = t[i]
            if kind != "TEXT" and text == want or want == kind or want == "ANY" and kind != "END" \
                    or want == "NAME" and kind == "WORD" and text not in KEYWORDS or want == "SIGN" and kind == "sign" and text in SIGNS:
                return i + 1, [Tree(want, at, (), text)]
            if i >= t.far[0]:
                t.far = i, want
            return None
        return read

    def rule(name):
        def read(t, i):
            got = rules[name](t, i)
            return got and (got[0], [Tree(name, t[i][2], got[1])])
        return read

    def row(parts):
        def read(t, i):
            out = []
            for p in parts:
                got = p(t, i)
                if got is None:
                    return None
                i = got[0]
                out += got[1]
            return i, out
        return read

    def either(options):
        def read(t, i):
            for p in options:
                got = p(t, i)
                if got is not None:
                    return got
            return None
        return read

    def some(p, sign):
        def read(t, i):
            got = p(t, i)
            if sign == "!":
                return None if got else (i, [])
            out = []
            while got is not None:
                i = got[0]
                out += got[1]
                got = p(t, i) if sign == "*" else None
            return i, out
        return read

    def options(w):
        out, parts = [], []
        while w and w[0] != ")":
            x = w.pop(0)
            if x == "|":
                out, parts = out + [row(parts)], []
                continue
            deny = x == "!" and w.pop(0)
            x = deny or x
            p = options(w) if x == "(" else word(x.strip("'")) if x[0] == "'" or x.isupper() else rule(x)
            if x == "(":
                w.pop(0)
            parts.append(some(p, "!") if deny else some(p, w.pop(0)) if w and w[0] in ("*", "?") else p)
        return either(out + [row(parts)]) if out else row(parts)
    for line in text.strip().splitlines():
        name, right = line.split(":", 1)
        rules[name] = options(re.findall(r"'[^']+'|\w+|[()|*?!]", right))
    return rule("file")


class Words(list):
    """(text, kind, (line, column)); far: how far the grammar came, and what it wanted there"""
    far = 0, ""

    def __init__(self, text):
        line, start = 1, 0
        for m in TOKEN.finditer(text):
            if m.lastgroup != "gap":
                self.append((m.group(), m.lastgroup, (line, m.start() - start + 1)))
            if "\n" in m.group():
                line, start = line + m.group().count("\n"), m.start() + m.group().rfind("\n") + 1
        self.append(("", "END", (line, len(text) - start + 1)))


FILE = grammar(GRAMMAR)


def tree(text):
    t = Words(text)
    got = FILE(t, 0)
    if got is None:
        text, _, at = t[t.far[0]]
        raise NotRead(at, "`%s` where `%s` is due" % (text, t.far[1]))
    return got[1][0]


# ---- the tree in which every name is known
class Node:
    """at: the place of its first word; gives: the type of its value, a list where there are several, None for data"""
    def __init__(self, kind, at, **parts):
        self.kind, self.at, self.gives = kind, at, None
        self.__dict__.update(parts)


class Name:
    """type: ("Flash", ""), ("Transfer", "&mut [8]u8"), ("memory", "&[8]u8"), ("event", ""), or None for data.
    how: `own`, a place that holds what it names; `&` or `&mut`, a reference; `shared`; `array`, an array of data; `data`.
    open: what its `lock` opens; lasting: a `static` of the body, which is there at the start of each run and has to be there at its end;
    fixed: a `const`; ways: of an outcome that it keeps, the ways out but for the good one"""
    open, lasting, fixed, ways = False, False, False, ()

    def __init__(self, text, at, type=None, how="data"):
        self.text, self.at, self.type, self.how = text, at, type, how

    @property
    def kept(self):
        """whether what it names can be gone from it"""
        return self.type is not None and self.type[0] != "event" and self.how in ("own", "&", "&mut")


class Param(Name):
    """pre: the states at the start, None for every one; arrow: whether the bracket has one; post: the states on the normal return, None or
    `same`; exits: [(the ways out that it names, their states, its place)]; odd: why it is not in 1.0; taken: `start` keeps this memory;
    loan: it has a `&`; place: for a `&u8` or a `&mut u8` a parameter that gets the memory of which an element is lent"""
    pre, arrow, post, exits, written, odd, taken, loan, place = None, False, None, (), False, None, False, False, None


class Fn:
    """kind: `fn`, `task` or `op`; waits: `stop` when a limit can stop it, `end` when none can: known of a header without a body;
    lends, stopped, locks and handler are found by the walk"""
    def __init__(self, kind, name, at):
        self.kind, self.name, self.at, self.params, self.errors, self.none = kind, name, at, [], [], False
        self.gives = self.states = self.waits = self.body = self.odd = None
        self.array = False                                           # whether its result is an array
        self.never = self.pub = self.inside = self.started = self.stopped = self.locks = self.handler = False
        self.lends = set()


def no(at, text):
    raise NotRead(at, text)


def data(at, *parts):
    """a value without a handle; its parts run from left to right"""
    return Node("data", at, parts=[p for x in parts for p in (x.parts if x.kind == "data" else [x])])


def plain(e):
    return no(e.at, "a handle or its memory where a value is due") if e.gives is not None or e.kind in ("name", "copy") else e


def array(e):
    """an array as a value: it is read"""
    return data(e.at, *(e.parts if e.kind == "copy" else uses(e.name, e.at))) if e.kind == "copy" or e.kind == "name" and e.gives and \
        e.gives[0] == "memory" else plain(e)


def can_fail(e):
    return e.kind in ("limit", "kept") or e.kind == "call" and bool(e.g.errors or e.g.none)


def ways_of(e):
    """the ways out, but for the good one, that an outcome keeps when it gets a name"""
    return ways_of(e.e) + ["Timeout"] if e.kind == "limit" else e.ways if e.kind == "kept" else e.g.errors + ["none"] * e.g.none if e.kind == "call" else []


def uses(x, at, writes=False):
    return [Node("use", at, name=x, writes=writes)] * x.kept


def words(t):
    return t.text + (" " if t.rule == "mut" else "") if not t.kids else "".join(words(k) for k in t.kids)


def element(type):
    """the type of an element: `u8` of `&mut [8]u8`"""
    return type.split("]")[1]


def length(x, t):
    """the length of the part `x[a..b]` where numbers say it, `[2]`, else an empty text"""
    a, dots, b = re.fullmatch(r"\[(.*?)(\.\.=?)(.*)\]", words(t)).groups()
    a, b = a or "0", b or x.type[1].split("[")[1].split("]")[0]
    return "[%d]" % (int(b) - int(a) + (dots == "..=")) if a.isdecimal() and b.isdecimal() else ""


def states(t):
    return "same" if t.get("same") else None if t.get("_") else frozenset(t.names())


def typed(t, p):
    """reads the type t into the parameter p"""
    p.loan = bool(t.get("&"))
    p.how = "shared" if t.get("shared") else ("&mut" if t.get("mut") else "&") if t.get("&") else "own"
    array, inner, bracket = t.get("array"), t.get("inner"), t.get("states")
    if array:
        p.type, p.how = ("memory", {"&": "&", "&mut": "&mut "}.get(p.how, "") + words(array)), "array" if p.how == "own" else p.how
        p.odd = "a handle in an array" if array.names()[-1] in STATES else None
        return p
    word = t.names()[0]
    if word in STATES["Pin"]:                                        # `Output` is short for `Pin[Output]`
        p.type, p.written, p.pre, p.odd = ("Pin", ""), True, frozenset([word]), "a handle in an option" if t.get("?") else None
        return p if not bracket and not inner else no(p.at, "states of `%s`" % word)
    if word not in STATES:
        if word[0].isupper():
            no(p.at, "the type `%s`" % word)
        p.odd = "a handle in a `%s`" % word if inner and set(inner.names()) & set(STATES) else None
        if p.loan and word != "event":
            p.place = Param(p.text, p.at, ("memory", ""), p.how)
        p.type, p.how = (("event", ""), "own") if word == "event" else (None, p.how if p.how == "shared" else "data")
        return p if not bracket else no(bracket.at, "states of `%s`" % word)
    if word in ("Transfer", "Store") and not inner:
        no(p.at, "a `Transfer` names its memory, `Transfer<&mut [64]u8>`, and a `Store` its record")
    p.type, p.odd = (word, words(inner) if inner else ""), "a handle in an option" if t.get("?") else None
    if bracket:
        sets = [states(s) for s in bracket.all("set")]
        p.written, p.pre, p.arrow = True, sets[0], len(sets) > 1
        p.post = sets[-1] if p.arrow else None
        p.exits = [(on.names(), states(on.get("set")), on.at) for on in bracket.all("on")]
    return p


class Reader:
    def __init__(self, ops):
        self.ops, self.errors, self.fns, self.items = ops, dict(ERRORS), {}, []
        self.fn, self.top, self.blocks = None, {}, []
        self.scopes = [self.top]

    def header(self, t, kind):
        name, r = t.get("NAME"), t.get("result")
        f = Fn(kind, name.text.rstrip("_"), name.at)
        f.params = [typed(p.get("type"), Param(p.names()[0], p.get("type").at)) for p in t.get("params").all("param")]
        if kind == "task" and r:
            no(r.at, "a task gives nothing back")
        if r:
            p = typed(r.get("type"), Param("", r.at))
            f.array, p.type = p.how == "array" and not p.odd, None if p.how == "array" and not p.odd else p.type     # it is a value like others
            p.odd = p.odd or p.loan and "a reference as a result"
            f.gives, f.states, f.none, f.never = p.type, p.pre, bool(r.get("?") or r.get("type").get("?")), words(r) == "noreturn"
            odd = "a `Transfer` as a result" if p.type and p.type[0] == "Transfer" else None
            f.odd = p.at, p.odd or ("a handle in an option" if p.type and f.none else odd)
            f.errors = list(dict.fromkeys(e for n in r.names() for e in self.errors.get(n, [n])))
        f.inside, f.pub, f.waits = bool(t.get("inside")), bool(t.get("pub")), ("end" if t.get("its") else "stop") if t.get("waits") else None
        return f

    # ---- names
    def find(self, text):
        return next((s[text] for s in reversed(self.scopes) if text in s), None)

    def look(self, t):
        x = self.find(t.text) or self.top.get(t.text) or no(t.at, "`%s` is not known" % t.text)
        if x.how != "data" and x is not self.find(t.text) and not x.fixed:                  # hardware and shared objects reach a body as parameters
            no(t.at, "`%s` is no parameter of `%s` (Q34018)" % (t.text, self.fn.name))
        return x

    def declare(self, x):
        if self.find(x.text):
            no(x.at, "`%s` is there already (R20203)" % x.text)
        self.scopes[-1][x.text] = x
        if x.kept and not x.lasting and self.blocks:
            self.blocks[-1].names.append(x)
        return x

    def constant(self, t):
        e = self.value(t.get("logic"))
        return e if e.kind == "data" and not e.parts else no(t.at, "a constant is due")

    # ---- expressions
    def value(self, t):
        """the value of an expression of any rule"""
        if t.rule == "expr" and t.kids[0].rule in ("match", "choice"):
            return getattr(self, t.kids[0].rule)(t.kids[0])
        if t.rule == "expr":
            e = self.value(t.get("within"))
            if t.get("await"):
                what = e.e if e.kind == "limit" else e               # an event, or a condition, which is looked at first
                wait = Node("wait", t.at, parts=[] if what.gives == ("event", "") else [plain(what)])
                e = Node("limit", t.at, e=wait) if e.kind == "limit" else wait
            if (t.get("try") or t.get("catch") or t.get("orelse")) and not can_fail(e):
                no(t.at, "`try`, `catch` or `orelse` at what cannot fail (Q25815)")
            if t.get("try"):
                e = Node("try", t.at, e=e, gives=e.gives)
            if t.get("catch") or t.get("orelse"):
                e = Node("handled", t.at, e=e, by=self.by(t.kids[-1]), gives=e.gives)
            return e
        if t.rule == "within":
            e = self.value(t.get("logic"))
            return Node("limit", t.at, e=e, gives=e.gives) if t.get("constant") and self.constant(t.get("constant")) else e
        if t.rule in ("logic", "sum"):
            first, *rest = [self.value(k) for k in t.kids if k.rule in ("sum", "one")]
            for b in rest:
                first = Node("either", t.at, a=plain(first), b=plain(b)) if t.rule == "logic" else data(t.at, plain(first), plain(b))
            return first
        k = t.kids[-1]                                               # `one`
        if k.rule == "path":
            return self.path(k)
        if k.rule == "one":
            return data(t.at, plain(self.value(k)))
        if t.get("expr"):
            return self.value(t.get("expr"))
        for m in HOLE.finditer(k.text if k.rule == "TEXT" else ""):  # what `{x}` in a text names is a value
            at = t.at[0], t.at[1] + m.start(1)
            x = self.look(Tree("NAME", at, text=m.group(1)))
            if x.how != "data":
                no(at, "`%s` in a text (Q25530)" % x.text)
        return data(t.at, *[plain(self.value(e)) for e in k.all("expr")])

    def by(self, t):
        """what stands behind `catch` or an arrow: a block, a jump or a value"""
        return self.block(t) if t.rule == "block" else self.jump(t) if t.rule == "jump" else plain(self.value(t))

    def path(self, t):
        name, steps = t.kids[0], t.kids[1:]
        shape = [k.rule for k in steps]
        if name.text == "board":
            return self.claim(t, steps)
        if shape == ["args"] and name.text == "panic":
            return Node("panic", t.at, parts=self.values(steps[0]))
        if shape == ["args"]:
            return self.call(name, steps[0])
        x = self.look(name)
        if shape == ["dot", "args"]:
            return self.operation(x, steps[0].names()[0], steps[1], t.at)
        if shape == ["index"]:
            return self.index(x, steps[0], t.at)
        if x.how == "data" and set(shape) <= {"dot"}:
            return Node("kept", t.at, name=x, ways=x.ways) if x.ways and not steps else data(t.at)
        if not steps:
            return Node("name", t.at, name=x, gives=x.type)
        return no(t.at, "`%s`" % words(t))

    def index(self, x, t, at):
        """`x[i]`, a value, or `x[a..b]`: where numbers say its length it is a copy, else it stands only in a call, behind a `&` (5.5)"""
        parts, part = self.inside(x, t)
        if not part:
            return data(at, *(parts + uses(x, at)))
        size = length(x, t) or no(t.at, "a part whose length no number says, without a `&` (Q20001)")
        return Node("copy", at, type=("memory", size + element(x.type[1])), parts=parts + uses(x, at))

    def inside(self, x, t):
        """what stands in the brackets behind x, and whether they name a part"""
        parts, part = [plain(self.value(k)) for k in t.all("logic")], bool(t.get("..") or t.get("..="))
        if x.how == "shared" or x.type and x.type[0] != "memory" or not x.type and part or not part and len(parts) != 1:
            no(t.at, "an index into `%s`" % x.text)
        return parts, part

    def claim(self, t, steps):
        """`board.flash.claim()`, `board.usart1.claim(..).split()`"""
        path, claim, more = words(t).partition(".claim(")
        kind = next((c for c in CLAIMS if re.fullmatch(r"board\." + c[0], path)), None)
        split = [k.rule for k in steps[-4:]] == ["dot", "args", "dot", "args"] and more.endswith(".split()")
        if not kind or not claim or not split and [k.rule for k in steps].count("args") != 1 or split and kind[1][0] != "Usart":
            no(t.at, "`%s`" % words(t))
        parts = self.values(next(k for k in steps if k.rule == "args"))
        gives = ("Store", more[:-1]) if path == "board.store" else kind[1]
        return Node("claim", t.at, path=path[6:], parts=parts, state=kind[2], gives=[("Usart", "Tx"), ("Usart", "Rx")] if split else gives)

    # ---- calls
    def values(self, args):
        return [no(a.at, "a loan here") if a.get("lent") else plain(self.value(a.get("expr"))) for a in args.all("arg")]

    def call(self, name, args):
        if name.text == "sleep":
            return Node("wait", name.at, parts=self.values(args))
        g = self.fns.get(name.text)
        if g is None or g.kind == "task":
            no(name.at, "`%s` is a task: a run line starts it" % name.text if g else "the header of `%s` is not here" % name.text)
        return self.arguments(Node("call", name.at, g=g, hands=[], parts=[], gives=g.gives), g.params, args)

    def arguments(self, c, params, args):
        """hands: [(the parameter, the name whose handle or memory it gets, the place of the argument)]; also: the same for values that are
        lent and for events, which have no state: they stand in a call once, like all others"""
        left = list(params)
        for a in args.all("arg"):
            p = next((p for p in left if p.text == a.names()[0]), None) if a.names() else left[0] if left else None
            left.remove(p or no(a.at, "an argument that no parameter takes (Q20327)"))
            self.argument(p, c, a, (a.get("lent") or a.get("expr")).at)
        return c if not left else no(args.at, "nothing is passed for `%s` (Q20327)" % left[0].text)

    def argument(self, p, c, a, at):
        lent = ("&mut" if a.get("lent").get("mut") else "&") if a.get("lent") else ""
        if c.kind == "begin" and p.type == ("Pin", "") and words(a).startswith("board."):
            c.parts.append(Node("claim", at, path=words(a)[6:], parts=[], state=None))          # `run blink(board.led)`: claimed where it is passed
            return
        if p.place:                                                  # a `&u8` or a `&mut u8`: the place of a value, or an element of memory
            t = a.get("path") if lent else a.get("expr")
            x = self.look(Tree("NAME", t.at, (), re.match(r"\w+", words(t)).group(0))) if re.match(r"[a-z]\w*", words(t)) else None
            if x and x.how == "data" and (re.fullmatch(r"\w+(\.\w+)*", words(t)) if lent else words(t) == x.text and getattr(x, "place", None)) \
                    and lent in ("", p.place.how):
                c.also = getattr(c, "also", []) + [(p.place, x, at)]
                return
            if not lent:
                no(at, "a place is lent with `&` or `&mut`")
        if lent and a.get("path").kids[1:]:                          # an element or a part of x: in the call it counts as x
            x, parts, size = self.piece(a.get("path"))
            p = p.place if size is None else p if p.type and p.type[0] == "memory" and element(p.type[1]) == element(x.type[1]) and (
                "[]" in p.type[1] or size and size in p.type[1]) else None
            if not p or p.how != lent:
                no(at, "another type is wanted here")
            c.parts += parts
            c.hands.append((p, x, at))
            return
        e = self.path(a.get("path")) if lent else self.value(a.get("expr"))
        if p.how in ("data", "array"):
            if lent:
                no(at, "`%s` wants no `%s`" % (p.text, lent))
            c.parts.append(array(e) if p.how == "array" else plain(e))
            return
        if e.kind != "name":
            no(at, "`%s` wants the name of a handle or of memory" % p.text)
        x = e.name
        reference = x.how in ("&", "&mut", "shared") or p.type == ("event", "")
        if (x.how == "shared") != (p.how == "shared") or lent != ("" if reference or p.how == "own" else p.how):
            no(at, "a place is lent with `&` or `&mut`, a reference is passed on as it is, a shared object as shared")
        want, have = p.type, x.type
        if want and have and want[0] == have[0] == "Transfer" and want[1] != have[1]:
            raise Found("Q25205", at, "the memory of `%s` is `%s`; here `%s` has to stand" % (x.text, have[1], want[1]))
        if p.how != "shared" and want and have and want[0] == have[0] == "memory":
            want, have = "[" + want[1].split("[")[1], "[" + have[1].split("[")[1]
            want = have if want[:2] == "[]" and want[2:] == have.split("]")[1] else want
        if want != have:
            no(at, "`%s` has another type than `%s` wants" % (x.text, p.text))
        if p.type == ("event", ""):
            c.also = getattr(c, "also", []) + [(p, x, at)]
        else:
            c.hands.append((p, x, at))

    def piece(self, t):
        """`x[i]` or `x[a..b]` behind a `&`: (x, what the brackets compute, the length of the part, None for an element)"""
        x, steps = self.look(t.kids[0]), t.kids[1:]
        if [k.rule for k in steps] != ["index"] or not x.type:
            no(t.at, "a loan of `%s`" % words(t))
        parts, part = self.inside(x, steps[0])
        return x, parts, length(x, steps[0]) if part else None

    def operation(self, x, word, args, at):
        """`x.word(..)`"""
        kept = x.kept and x.type[0]
        if x.type == ("event", "") and word in ("signal", "clear"):
            return data(at, *self.values(args))
        if kept == "DmaChannel" and word == "start":
            return self.start(x, args, at)
        g = self.ops.get((kept or "shared", word))
        if not g or kept and g.params[0].type[1] not in ("M", x.type[1]) or not kept and (x.type or x.how != "shared" and not x.open):
            no(at, "the operation `%s.%s`" % (x.text, word))
        if not kept:                                                 # a shared object or a queue, also inside its `lock`: data
            return self.arguments(Node("call", at, g=g, hands=[], parts=[]), g.params, args)
        c = self.arguments(Node("call", at, g=g, hands=[(g.params[0], x, at)], parts=[]), g.params[1:], args)
        back = [("DmaChannel", ""), ("memory", x.type[1]), None]
        c.gives = {"split": [("Usart", "Tx"), ("Usart", "Rx")], "finish": back, "cancel": back}.get(word)
        return c

    def start(self, ch, args, at):
        """`ch.start(to: buf, from: uart.rxd)`: one end is memory, the other a register"""
        c, memory, ends = Node("call", at, g=self.ops["DmaChannel", "start"], hands=[], parts=[]), [], args.all("arg")
        if sorted(a.names()[:1] for a in ends) != [["from"], ["to"]]:
            no(args.at, "`start` wants `to:` and `from:`")
        for a in ends:
            word, lent, here = a.names()[0], a.get("lent"), (a.get("lent") or a.get("expr")).at
            if lent:                                                 # `to: &mut raw`, a place of this body, or a part, `from: &out[..n]`
                x, parts, size = self.piece(a.get("path")) if a.get("path").kids[1:] else (self.look(a.get("path").kids[0]), [], "")
                whole = not a.get("path").kids[1:]
                if size is None or not x.type or x.type[0] != "memory" or x.how not in ("own", "array") + ("&", "&mut") * (not whole) \
                        or word == "to" and not lent.get("mut"):
                    no(here, "a loan at this end of `start`")
                c.parts += parts
                memory.append(("to" if lent.get("mut") else word, x, here, ("&mut " if lent.get("mut") else "&") * (x.how in ("own", "array")) + x.type[1]))
                continue
            port = re.fullmatch(r"(\w+)\.(rxd|txd)", words(a.get("expr")))
            x = port and self.look(Tree("NAME", here, (), port.group(1)))
            if x and x.kept and x.type[0] == "Usart" and (port.group(2), word) in (("rxd", "from"), ("txd", "to")) \
                    and x.type[1] in ("Both", port.group(2)[:2].title()):
                c.parts += uses(x, here)
                continue
            e = self.value(a.get("expr"))
            if e.kind != "name" or e.gives is None or e.gives[0] != "memory" or e.name.how in ("own", "array"):
                no(here, "no memory and no register that `%s:` takes" % word)
            memory.append((word, e.name, here, e.name.type[1]))
        if len(memory) != 1:
            no(at, "`start` wants memory at one end and a register at the other")
        word, x, here, type = memory[0]                              # type: of the memory as it is lent
        p = Param("memory", here, ("memory", ""), "&mut" if word == "to" else "&")
        p.taken = True
        c.hands, c.gives = [(c.g.params[0], ch, at), (p, x, here)], ("Transfer", type)
        return c

    # ---- statements
    def block(self, t, scope=None):
        """names: what is declared in it and can be gone; end: the place of its closing brace"""
        b = Node("block", t.at, body=[], names=[], end=t.kids[-1].at)
        self.scopes.append(scope or {})
        self.blocks.append(b)
        b.body = [self.statement(k) for k in (t.all("statement") if t.rule == "block" else [t])]
        self.scopes.pop()
        self.blocks.pop()
        return b

    def jump(self, t):
        s = Node(t.kids[0].rule, t.at, way="none" if t.get("none") else t.names()[0] if t.get("error") else "ok", e=None)
        if t.get("expr"):
            s.e = self.value(t.get("expr"))
            if self.fn.array:
                s.e = array(s.e)
            elif s.e.kind == "copy" or s.e.gives and s.e.gives[0] in ("memory", "event"):
                no(t.at, "`return` of `%s`" % words(t.get("expr")))
        return s

    def statement(self, t):
        k = t.kids[0]
        blocks = k.all("block")
        if k.rule == "static":
            if self.fn.kind == "fn" and not self.fn.inside:
                no(k.at, "a function keeps nothing from call to call")
            return Node("static", t.at, name=self.storage(k))
        if k.rule in ("jump", "let", "lock", "store"):
            return getattr(self, k.rule)(k)
        if k.rule == "for":
            return self.each(k)
        if k.rule == "drop":
            return Node("let", t.at, targets=[(None, t.at)], e=self.value(k.get("expr")))
        if k.rule == "if":
            other = k.get("if") if k.kids[-1].rule == "if" else None
            other = next((x for x in k.kids[1:] if x.rule == "if" and x.kids), None) if other else None
            return Node("if", t.at, c=plain(self.value(k.get("logic"))), a=self.block(blocks[0]),
                        b=self.block(Tree("statement", other.at, [other])) if other else self.block(blocks[1]) if blocks[1:] else None)
        if k.rule == "while":
            c = plain(self.value(k.get("logic"))) if k.get("while") else None
            s = Node("loop", t.at, once=None, c=c, ends=c is not None, bound=bool(k.get("bound") and self.constant(k.get("constant"))), arm=None)
            s.body = self.block(blocks[0])
            s.arm = self.block(blocks[1]) if blocks[1:] else None    # behind `orelse`
            return s
        if k.rule == "limit":
            self.constant(k.get("constant"))
            return Node("within", t.at, body=self.block(blocks[0]), late=self.block(blocks[1]) if blocks[1:] else None)
        if k.rule == "cleanup":
            return Node("cleanup", t.at, always=bool(k.get("defer")), body=self.block(blocks[0] if blocks else k.get("action")))
        e = self.match(k) if k.rule == "match" else self.value(k)
        return Node("do", t.at, e=e, end=t.kids[-1].at) if e.kind not in ("name", "copy") else no(t.at, "a name is no statement")

    def store(self, t):
        """`x = e;`, `x[i] = e;` and `x[a..b] = e;`: data only, a handle gets its name by a `let`"""
        x, steps = self.look(t.get("path").kids[0]), t.get("path").kids[1:]
        if [k.rule for k in steps] not in ([], ["index"]) or x.how == "shared" or (x.type[0] != "memory" if x.type else x.how != "data"):
            no(t.at, "a store into something else than data")
        value, parts = array(self.value(t.get("expr"))), self.inside(x, steps[0])[0] if steps else []
        return Node("do", t.at, e=data(t.at, value, *(parts + uses(x, t.at, True))))

    def each(self, t):
        """`for x in e { }`: memory is read again at the head of every round, a range or a copy once in front"""
        first, *rest = [self.value(k) for k in t.all("logic")]
        memory = not rest and first.kind == "name" and bool(first.gives) and first.gives[0] == "memory"
        once = None if memory else data(first.at, *[plain(e) for e in [first] + rest]) if rest else array(first)
        s = Node("loop", t.at, once=once, ends=True, bound=False, arm=None, c=data(first.at, *uses(first.name, first.at)) if memory else None)
        self.scopes.append({})
        if words(t.get("target")) != "_":
            self.declare(Name(words(t.get("target")), t.get("target").at))
        s.body = self.block(t.get("block"))
        self.scopes.pop()
        return s

    def let(self, t):
        targets, e, written = t.all("target"), self.value(t.get("expr")), None
        text, here, many = words(targets[0]), targets[0].at, bool(t.get("("))
        if t.get("type"):
            p = typed(t.get("type"), Param("", t.get("type").at))
            written = p.type if p.how == "array" else None
            if p.odd or p.type and not written:
                no(p.at, "a written type of a handle")
        if not many and (e.kind == "copy" or e.kind == "name" and e.name.how in ("own", "array") and e.name.type[0] == "memory"):
            written, e = written or (e.type if e.kind == "copy" else e.name.type), array(e)      # an array is copied
        if (written or words(t.get("expr")).startswith("[")) and not many:
            self.declare(Name(text, here, written or ("memory", "[]u8"), "array"))
            return Node("do", t.at, e=plain(e))
        gives = e.gives if isinstance(e.gives, list) else [e.gives]
        if len(gives) != len(targets) or t.get("var") and gives != [None] or e.kind == "name" and not e.name.kept:
            no(t.at, "the names do not fit what is given")
        s = Node("let", t.at, targets=[(self.target(words(x), x.at, g), x.at) for x, g in zip(targets, gives)], e=e)
        if gives == [None] and s.targets[0][0]:
            s.targets[0][0].ways = ways_of(e)
        return s

    def target(self, text, at, type):
        """the name that a `let` fills again, or a new one; None for `_`"""
        old = self.find(text)
        if text == "_" or old and old.kept and type:
            return old
        how = "data" if type is None else "own" if type[0] != "memory" else "&mut" if type[1].startswith("&mut") else "&"
        return self.declare(Name(text, at, type, how))

    def match(self, t):
        """arms: [([the ways out that it takes], a block, a jump or a value)]"""
        e = self.value(t.get("logic"))
        if e.gives is not None or e.kind in ("name", "copy"):
            no(t.at, "a handle is no value for a `match`")
        named = [[p.names()[0] if p.names() else p.kids[0].rule for p in arm.all("pattern")] for arm in t.all("arm")]
        plain_get = e.kind == "call" and e.g.name == "get" and any("constant" in who for who in named)     # `none` only where the object has an `age`
        s = Node("match", t.at, e=e, arms=[], outcome=can_fail(e) and not plain_get)
        for arm, who in zip(t.all("arm"), named):
            if not all(self.constant(c) for p in arm.all("pattern") for c in p.all("constant")) or s.outcome and "constant" in who:
                no(arm.at, "a pattern of an outcome is `ok`, `none`, `error.E`, `error(e)` or `_`")
            s.arms.append((who, self.branch(arm.kids[-1]) if arm.kids[-1].rule == "expr" else self.by(arm.kids[-1])))
        return s

    def branch(self, t):
        """the value of a branch of an `if` or a `match`"""
        e = self.value(t)
        if e.gives is not None or e.kind in ("name", "copy"):
            raise Found("Q20001", t.at, "a handle as the value of a branch")
        return e

    def choice(self, t):
        """`if c { a } else { b }` as a value"""
        def branch(k):
            if k.rule == "choice":
                return self.choice(k)
            return self.jump(k.get("jump")) if k.get("jump") else self.branch(k.get("expr"))
        first, *rest = [k for k in t.kids if k.rule in ("branch", "choice")]
        return Node("choice", t.at, c=plain(self.value(t.get("logic"))), a=branch(first), b=branch(rest[0]))

    def lock(self, t):
        """in its block the name of a shared object stands for what is shared, as a `&mut`; places: of the names behind `lock`"""
        shared = [next((s[n.text] for s in reversed(self.scopes) if n.text in s and s[n.text].how == "shared"), None)
                  or no(n.at, "`%s` is no shared object of this body" % n.text) for n in t.all("NAME")]
        if t.get("constant"):
            self.constant(t.get("constant"))
        inner = [Name(x.text, x.at, x.type, "data" if x.type is None else "array" if x.type[0] == "memory" else "&mut") for x in shared]
        for x in inner:
            x.open = True
        body = self.block(t.get("block"), {x.text: x for x in inner})
        return Node("lock", t.at, shared=shared, places=[n.at for n in t.all("NAME")], inner=inner, body=body)

    # ---- the file
    def program(self, t):
        """first the headers and the names of the file, for a use may stand above them; then the bodies; then the rest, from top to bottom"""
        items = [k.kids[0] for k in t.all("item")]
        for k in items:
            if k.rule == "error":
                self.errors[k.names()[0]] = [e for m in k.names()[1:] for e in self.errors.get(m, [m])]
        for k in items:
            if k.rule == "fn":
                f = self.header(k, "task" if k.get("task") else "fn")
                self.fns[f.name] = f if f.name not in self.fns else no(f.at, "`%s` is there already (R20203)" % f.name)
            if k.rule in ("event", "const", "layout", "shared"):
                self.storage(k)
        for k in items:
            if k.rule == "fn" and k.get("block"):
                self.fn, self.scopes = self.fns[k.get("NAME").text], [{}]
                for p in self.fn.params:
                    self.declare(p)
                self.fn.body = self.block(k.get("block"))
        self.fn, self.scopes = None, [self.top]
        does = {"let": self.first, "shared": self.claimed, "run": self.run, "arrow": self.run}
        self.items = [x for x in [does[k.rule](k) for k in items if k.rule in does] if x]
        return self

    def storage(self, t):
        """an event, a constant, a layout, a shared object, or a `static` of a body"""
        if t.rule == "event":
            return self.declare(Name(t.names()[0], t.at, ("event", ""), "own"))
        if t.rule == "layout":
            for p in [typed(f.get("type"), Param("", f.get("type").at)) for f in t.all("field")]:
                if p.odd or p.loan or p.how == "shared" or p.type and p.how != "array":
                    raise Found("Q20001", p.at, p.odd or "a handle in a `layout`")
            x = Name(t.names()[0], t.at)
            x.fixed = True
            return self.declare(x)
        p = typed(t.get("type"), Param(t.names()[0], t.get("type").at))
        if p.odd or p.type and (p.type[0] == "Transfer" or t.rule != "shared" and p.how != "array"):
            raise Found("Q20001", p.at, p.odd or "a handle in a `%s`" % t.kids[0].rule)
        for c in t.all("constant"):
            self.constant(c)
        p.fixed, p.lasting = t.rule == "const", t.rule == "static" and p.how == "array" and not t.get("retained")     # that one is there twice (15.6)
        p.how = "shared" if t.rule == "shared" else "own" if p.lasting else p.how
        return self.declare(p)

    def claimed(self, t):
        """`shared s: Flash[Locked] = board.flash.claim();`"""
        x, e = self.top[t.names()[0]], self.path(t.get("path")) if t.get("path") else None
        if x.type is None or x.type[0] == "memory":
            return e and no(t.at, "a constant is due")
        return Node("shared", t.at, name=x, e=e) if e and e.kind == "claim" and e.gives == x.type else no(t.at, "a shared handle begins with its claim")

    def run(self, t):
        """a run line, or an arrow that starts a task or a handler; what stands behind the brackets belongs to other pages"""
        name = t.all("NAME")[-1]
        g = self.fns.get(name.text)
        if g is None or (g.kind == "task") != bool(t.get("run")):
            no(name.at, "a run line starts a task, an arrow a function")
        g.started = True
        return self.arguments(Node("begin", name.at, g=g, hands=[], parts=[]), g.params, t.get("args"))

    def first(self, t):
        """a `let` outside of all bodies: a claim, its `split`, another name for a handle, or a number"""
        s = self.let(t)
        if s.e.kind in ("claim", "name") or s.e.kind == "call" and s.e.g.name == "split" or s.e.kind == "data" and not s.e.parts:
            return s
        return no(t.at, "a value that is worked out, outside of all bodies")


def operations():
    ops = {}
    for line in STD.strip().splitlines():
        kind, text = line.split(None, 1)
        f = Reader({}).header(tree(text).kids[0].kids[0], "op")
        ops[kind, f.name] = f
    return ops


OPS = operations()


def read(text):
    return Reader(OPS).program(tree(text))
