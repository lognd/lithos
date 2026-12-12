#!/usr/bin/env python3
"""Build a minimal drawing-document fixture PDF for the hematite `H52501 characteristics_uncited` / `H52502 characteristics_stale` cases (HEMATITE_SPEC 10.4, drawing: .. cites).
usage: python3 -I make_dwg_pdf.py <out.pdf> --title DWG-0001 --rev A [--line "<text>"].. [--deflate] [--no-text]
Writes one A4 page whose text layer holds the title block line and every --line (put each part's `<rev>:<cites>` token on a line, as
`view characteristics` prints it). Standard library only; the bytes are deterministic (no dates, no ids), so a fixture rebuilt from
the same arguments has the same sha256. --deflate compresses the content stream (FlateDecode); --no-text draws the lines as filled
boxes only, a stand-in for a scanned document with no text layer (the case that fails the text test, note `cites not found in`)."""
import sys, zlib

def esc(s):
    if any(ord(c) > 126 or ord(c) < 32 for c in s): raise SystemExit('ASCII text only: %r' % s)
    return s.replace('\\', '\\\\').replace('(', '\\(').replace(')', '\\)')

def build(lines, deflate=False, text=True):
    y = 800; ops = []
    for ln in lines:
        if text: ops.append('BT /F1 10 Tf 40 %d Td (%s) Tj ET' % (y, esc(ln)))
        else: ops.append('40 %d %d 8 re f' % (y, 6 * len(ln)))
        y -= 16
    content = ('\n'.join(ops) + '\n').encode('ascii')
    sdict = b'/Length %d' % (len(content) if not deflate else 0)
    if deflate:
        content = zlib.compress(content, 9); sdict = b'/Length %d /Filter /FlateDecode' % len(content)
    objs = [b'<< /Type /Catalog /Pages 2 0 R >>',
            b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
            b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>',
            b'<< ' + sdict + b' >>\nstream\n' + content + b'\nendstream',
            b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>']
    out = bytearray(b'%PDF-1.4\n%\xe2\xe3\xcf\xd3\n'); offs = []
    for i, o in enumerate(objs, 1):
        offs.append(len(out)); out += b'%d 0 obj\n' % i + o + b'\nendobj\n'
    x = len(out)
    out += b'xref\n0 %d\n0000000000 65535 f \n' % (len(objs) + 1)
    for o in offs: out += b'%010d 00000 n \n' % o
    out += b'trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n' % (len(objs) + 1, x)
    return bytes(out)

def main(a):
    if len(a) < 1 or a[0].startswith('-'): raise SystemExit(__doc__)
    out = a[0]; title = rev = None; lines = []; deflate = '--deflate' in a; text = '--no-text' not in a; i = 1
    while i < len(a):
        if a[i] == '--title': title = a[i + 1]; i += 2
        elif a[i] == '--rev': rev = a[i + 1]; i += 2
        elif a[i] == '--line': lines.append(a[i + 1]); i += 2
        elif a[i] in ('--deflate', '--no-text'): i += 1
        else: raise SystemExit('unknown argument %r' % a[i])
    if not title or not rev: raise SystemExit('--title and --rev are required')
    open(out, 'wb').write(build(['%s rev %s' % (title, rev)] + lines, deflate, text))

if __name__ == '__main__': main(sys.argv[1:])
