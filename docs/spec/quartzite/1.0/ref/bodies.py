"""Reads the statements of quartzite bodies for facts.py. Python 3, standard library only. It reads what is written, and judges nothing.
A body is a part: the line of its `{` and a list of statements. Lines count from 0. A statement is its first line, its sort and what belongs to it:
  simple  text                          an assignment, a declaration, a call, `return`, `break`, `continue`, `panic(..)`
  call    text, part, end               a call with `catch { .. }` behind it; end: the line of the last `}`
  if      test, part, part or None, end
  loop    test or None, part, the part behind `orelse` or None, end
  for     name, what it goes through, part, end
  match   what is looked at, [(pattern, part)], end
  lock    names, part, end
  within  part, the part behind `catch` or None, end
  defer   part, end                     also `errdefer`"""
import re


class Source:
    def __init__(self, text):
        self.rows = [re.match(r"(.*?)\s*(//.*)?$", x) for x in text.split("\n")]
        self.s, self.i = "\n".join(m[1] for m in self.rows) + "\n", 0

    def line(self):
        return self.s.count("\n", 0, self.i)

    def see(self, pattern):
        """takes what the pattern fits, and the blanks before it"""
        m = re.compile(r"\s*(?:%s)" % pattern).match(self.s, self.i)
        if m: self.i = m.end()
        return m

    def upto(self, stop):
        """the text up to a sign that stands outside all brackets"""
        start, deep = self.i, 0
        while deep or self.s[self.i] not in stop:
            deep += (self.s[self.i] in "([{") - (self.s[self.i] in ")]}")
            self.i += 1
        self.i += 1
        return re.sub(r"\s+", " ", self.s[start:self.i - 1].strip())

    def functions(self):
        """each function or task: its line, name, parameters, result, and its body"""
        while self.see(r"(?:fn|task) (?=\w+\()"):
            at, name = self.line(), self.upto("(")
            head = self.upto(")"), self.upto("{")[3:]
            self.i -= 1
            yield (at, name, *head, self.part()[0])
        if self.s[self.i:].strip(): raise SyntaxError("line %d cannot be read" % (self.line() + 1))

    def part(self):
        """the line of a `{` and the statements up to its `}`; then the line of that `}`"""
        if not self.see(r"\{"): raise SyntaxError("line %d: `{` expected" % (self.line() + 1))
        at, out = self.line(), []
        while not self.see(r"\}"): out.append(self.statement())
        return (at, out), self.line()

    def behind(self, word):
        return self.part() if self.see(word + r"\b") else (None, self.line())

    def statement(self):
        self.see(r"(?=\S)")
        line, m = self.line(), self.see(r"(if|match|while|loop|for|lock|within|defer|errdefer)\b")
        if not m: return self.simple(line, ";")
        w = m[1]
        if w in ("defer", "errdefer"):
            if self.see(r"(?=\{)"): return (line, "defer", *self.part())
            return line, "defer", (line, [self.simple(line, ";")]), line
        head = self.upto("{")
        if w == "match":
            arms = []
            while not self.see(r"\}"): arms.append(self.arm())
            return line, "match", head, arms, self.line()
        self.i -= 1
        part, end = self.part()
        if w == "lock": return line, "lock", re.findall(r"\w+", head), part, end
        if w == "for": return (line, "for", *head.split(" in "), part, end)
        if w in ("while", "loop"): return (line, "loop", head.split(" bound ")[0] if w == "while" else None, part, *self.behind("orelse"))
        if w == "within": return (line, "within", part, *self.behind("catch"))
        if not self.see(r"else\b"): return line, "if", head, part, None, end
        if not self.see(r"(?=if\b)"): return (line, "if", head, part, *self.part())
        at, no = self.line(), self.statement()
        return line, "if", head, part, (at, [no]), no[-1]

    def arm(self):
        self.see(r"(?=\S)")
        to = self.s.index("=>", self.i)
        pattern, self.i = self.s[self.i:to].strip(), to + 2
        if self.see(r"(?=\{)"): part = self.part()[0]
        else:
            part = self.line(), [self.simple(self.line(), ",}")]
            self.i -= self.s[self.i - 1] == "}"
        self.see(",")
        return pattern, part

    def simple(self, line, stop):
        start, text = self.i, self.upto(stop)
        m = re.match(r"\s*(\w+\([^{}]*\)) catch(?= \{[^}]*;)", self.s[start:self.i])
        if not m: return line, "simple", text
        self.i = start + m.end()
        part, end = self.part()
        self.see(";")
        return line, "call", m[1], part, end
