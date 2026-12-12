"""Fixture builder for the gate tests: writes a tiny spec tree into a temp dir."""
import os
import subprocess
import sys
import tempfile

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

CODES_MD = """# Diagnostic code index

## Contents

- [quartzite](#quartzite) (2 codes)
- [regolith](#regolith) (1 codes)

## quartzite

| code and slug | meaning | tier | defining section | conformance case |
|---|---|---|---|---|
| `Q00001 alpha_bad` | alpha \\| beta | v0 | [a.md](a.md) | `conformance/quartzite/Q00001_alpha_bad/` |
| `Q00002 beta_bad` | beta | v0.5 | [a.md](a.md) | `conformance/quartzite/Q00002_beta_bad/;conformance/galena/Q00002_beta_bad/` |

## regolith

| code and slug | meaning | tier | defining section | conformance case |
|---|---|---|---|---|
| `R10101 lexical_invalid` | lex | v0 | [a.md](a.md#top) | `conformance/lithos/R10101_lexical_invalid/` |

## Retired, dropped and vacant numbers

| number | former slug | status | successor or note |
|---|---|---|---|
| `Q00003` | `old_one` | retired | retired -> `Q00001 alpha_bad` |
| `C53105` | `-` | vacant | never assigned |
"""


def write(root, rel, text):
    p = os.path.join(root, *rel.split('/'))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    return p


def make_spec(extra=None, codes=CODES_MD):
    d = tempfile.mkdtemp(prefix='specfx_')
    write(d, 'CODES.md', codes)
    write(d, 'a.md', '# Top\n\nSee `Q00001 alpha_bad`, `Q00002 beta_bad` and `R10101` `lexical_invalid`.\n')
    for k, v in (extra or {}).items():
        write(d, k, v)
    return d


def run(script, *args):
    p = subprocess.run([sys.executable, '-I', os.path.join(TOOLS, script)] + list(args),
                       capture_output=True, text=True, encoding='utf-8')
    return p.returncode, p.stdout + p.stderr
