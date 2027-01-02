#!/usr/bin/env python3
"""Runs wrong versions of fmt.py: each has to be found by a text of fmt.txt, and the last column says whether fmt_attack.py sees it too.

Usage: python3 -I fmt_wrong.py [N]     N random texts for each version, 60 if not given
"""
import os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ('blanks round `..`', "if a in ('..', '..=') or l.rule == 'RANGE': return True", "if a in ('..', '..=') or l.rule == 'RANGE': return False"),
    ('a blank in front of the brackets of `use`', "if b == '{': return a == '.'", "if b == '{': return False"),
    ('a range stays on its two lines', "bare(start, on_one_line(start, text))", "bare(start, text)"),
    ('no blanks inside `{ }`', "return 'use' in (l.rule, r.rule)", "return True"),
    ('a blank behind a sign', "if l.rule == 'PREFIX': return a != '&mut'", "if l.rule == 'PREFIX': return False"),
    ('`[` of a list touches the word in front', "if b == '[': return r.rule in (", "if b == '[': return r.rule in ('list', 'name_list', 'on_entry', "),
    ('no blank in front of a bracket round a value', "r.rule not in ('primary', 'let', 'lock')", "r.rule not in ('let', 'lock')"),
    ('an indent of two blanks', "'    ' * indent", "'  ' * indent"),
    ('a line that goes on is not deeper', "indent = depth + bool(going_on)", "indent = depth"),
    ('two brackets of one line are two steps', "stack.append((indent, l))", "stack.append((indent + len([x for x in stack if x[0] == indent]), l))"),
    ('empty lines stay', "re.sub(r'\\n{3,}', '\\n\\n', '\\n'.join(out))", "'\\n'.join(out)"),
    ('the groups of four digits too', "if len(n) > 4", "if len(n) > 3"),
    ('hexadecimal digits keep their letters', "n[2:].upper()", "n[2:]"),
    ('a unit keeps its brackets', "rest = m[1] + m[2]", "pass"),
    ('`0[x1]` becomes `0x1`', "if m and not (re.match(r'e\\d', m[2]) or n == '0' and not m[1] and m[2][0] in 'xb')", "if m"),
    ('the last comma stays', "drop.add(leaves[i - 1])", "pass"),
    ('no comma is put in', "if same: add.add(leaves[i - 1])", "if same: pass"),
    ('brackets go where the value is the same', "return (name, *s)", "return (name, *s) if name != 'sum' or len(s) != 3 or not isinstance(s[2], tuple) or s[2][0] != 'sum' or s[1] != '+' else ('sum', ('sum', s[0], '+', s[2][1]), *s[2][2:])"),
    ('no bracket goes', "for o, c in brackets(tree)]", "for o, c in []]"),
    ('`Pin[Output]` stays', "for f in pins(tree)]", "for f in []]"),
    ('the blanks in front of a note are one', "max(1, free)", "1"),
    ('a tab in a note stays', "text.replace('\\r\\n', '\\n').replace('\\t', ' ')", "text.replace('\\r\\n', '\\n')"),
    ('blanks at the end of a line stay', "+ note[0].rstrip()\n        elif", "+ note[0]\n        elif"),
]


def main():
    n = sys.argv[1] if len(sys.argv) > 1 else '60'; source = open(os.path.join(HERE, 'fmt.py'), encoding='utf-8').read(); missed = 0
    with tempfile.TemporaryDirectory() as d:
        for k, (name, old, new) in enumerate(WRONG):
            if source.count(old) != 1: missed += 1; print('%s: the text to exchange is there %d times' % (name, source.count(old))); continue
            p = os.path.join(d, 'w%d.py' % k); open(p, 'w', encoding='utf-8').write(source.replace(old, new).replace("HERE = os.path.dirname(os.path.abspath(__file__))", 'HERE = %r' % HERE))
            run = lambda *a: subprocess.run([sys.executable, '-I', *a], capture_output=True, text=True).stdout
            m = re.search(r', (\d+) wrong', run(p, '--check', os.path.join(HERE, 'fmt.txt'))); by = m[1] if m else 'stops'
            m = re.search(r', (\d+) findings', run(os.path.join(HERE, 'fmt_attack.py'), n, '--seed', str(k), '--with', p)); also = m[1] if m else 'stops'
            missed += by == '0'; print('%-50s %5s texts   attack %s%s' % (name, by, also, '   MISSED' if by == '0' else ''), flush=True)
    print('%d wrong versions, %d missed' % (len(WRONG), missed)); return missed > 0


if __name__ == '__main__': sys.exit(main())
