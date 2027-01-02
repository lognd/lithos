#!/usr/bin/env python3
"""The commonest mistake on every program there is: each `;` is taken away, one at a time, and the rest has to be refused.

Usage: python3 -I grammar_semicolons.py      exit 1 when a text is still accepted that does not stand in KNOWN

The texts are the blocks of all pages and the source files beside them. A `;` in a note or a text is left alone.
"""
import glob, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g
ROOT = os.path.join(HERE, '..', '..')
START = {'quartzite': ('program', 'block'), 'qz': ('program',), 'cuprite': ('board', 'part_file'), 'cup': ('board',), 'cupp': ('part_file',), 'qzp': ('fact_file',), 'qzf': ('fact_file',)}
KNOWN = {}                  # (file, the line without its `;`): why it is right without it


def texts():
    for f in sorted(glob.glob(os.path.join(ROOT, '*', '*.md'))):
        for m in re.finditer(r'(?ms)^( *)```(quartzite|cuprite|cupp|qzp|qzf)\n(.*?)^\1```', open(f, encoding='utf-8').read()): yield os.path.basename(f), m[2], m[3]
    for f in sorted(x for e in ('qz', 'cup', 'cupp', 'qzp', 'qzf') for x in glob.glob(os.path.join(ROOT, '**', '*.' + e), recursive=True)): yield os.path.basename(f), f.rsplit('.', 1)[1], open(f, encoding='utf-8').read()


def main():
    p = g.Parser(g.load(open(os.path.join(HERE, '..', '02_grammar.md'), encoding='utf-8').read())); programs = signs = bad = known = 0
    def read(start, text):
        text = '{' + text + '}' if start == 'block' else text; end, _ = p.reads(start, text)
        return end is not None and g.TRIVIA.match(text, end).end() == len(text)
    for name, tag, text in texts():
        start = next((s for s in START[tag] if read(s, text)), None); programs += 1
        if not start: bad += 1; print(name, 'is not read'); continue
        kept = [m.span() for m in re.finditer(r'"(?:[^"\\\n]|\\.)*"|//[^\n]*', text)]
        for m in re.finditer(';', text):
            if any(a <= m.start() < b for a, b in kept): continue
            signs += 1
            if read(start, text[:m.start()] + text[m.end():]):
                line = text[text.rfind('\n', 0, m.start()) + 1:m.start()].strip()
                if (name, line) in KNOWN: known += 1
                else: bad += 1; print('%s: accepted without the `;` behind: %s' % (name, line))
    print('%d programs, %d semicolons taken away; %d known ones are accepted; %d faults' % (programs, signs, known, bad))
    return bad > 0


if __name__ == '__main__': sys.exit(main())
