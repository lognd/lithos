#!/usr/bin/env python3
"""Build and self-check the drawing fixtures of `H52501 characteristics_uncited` and `H52502 characteristics_stale` (hematite cards, section 2).
usage: python3 -I build_dwg_fixtures.py <workspace dir> <brk hash> <pin hash> <brk new hash>
Writes <ws>/dwg/DWG-0001.pdf (rev A: both parts' current hashes) and <ws>/dwg/DWG-0001-B.pdf (rev B: brk's new hash), then
checks with pdf_text.py that each file contains exactly the hashes the cases expect and that DWG-0001.pdf does not contain the new
hash. The hashes are what `view characteristics(brk)` / `(pin)` print for the case sources (`sha256:` and 64 hex digits each); the fixture bytes depend only on them."""
import os, sys
sys.dont_write_bytecode = True   # leave no __pycache__ beside the fixtures
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_dwg_pdf, pdf_text
ws, h_brk, h_pin, h_new = sys.argv[1:5]
os.makedirs(os.path.join(ws, 'dwg'), exist_ok=True)
a = os.path.join(ws, 'dwg', 'DWG-0001.pdf'); b = os.path.join(ws, 'dwg', 'DWG-0001-B.pdf')
open(a, 'wb').write(make_dwg_pdf.build(['DWG-0001 rev A', 'brk characteristics A:' + h_brk, 'pin characteristics A:' + h_pin]))
open(b, 'wb').write(make_dwg_pdf.build(['DWG-0001 rev B', 'brk characteristics B:' + h_new, 'pin characteristics A:' + h_pin]))
ta = pdf_text.text_layer(open(a, 'rb').read()); tb = pdf_text.text_layer(open(b, 'rb').read())
ok = pdf_text.has_token
assert ok(ta, 'A:' + h_brk) and ok(ta, 'A:' + h_pin.upper()) and not ok(ta, 'A:' + h_new) and not ok(ta, 'AA:' + h_brk), 'DWG-0001.pdf text layer'
assert ok('rev A  A:' + h_brk, 'A:' + h_brk) and not ok('rev A  A:' + h_brk, 'AA:' + h_brk) and not ok('AA:' + h_brk, 'A:' + h_brk), 'token boundary'
assert ok(tb, 'B:' + h_new) and ok(tb, 'A:' + h_pin), 'DWG-0001-B.pdf text layer'
print('ok', a, b)
