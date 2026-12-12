#!/usr/bin/env python3
"""Extract the text layer of a PDF as HEMATITE_SPEC 10.4 defines it for single-byte fonts only (no /ToUnicode, no form XObjects; the fixtures' reference, not the normative extractor; no OCR), the check the
`H52502 characteristics_stale` `cites` test makes. Standard library only; reads uncompressed and FlateDecode streams and the Tj, TJ, ' and " operators with
literal and hex strings (enough for make_dwg_pdf.py fixtures and simple single-byte-font documents; not a general PDF reader).
usage: python3 -I pdf_text.py <file.pdf> [--contains <string>]
Prints the text; with --contains, runs the token search of HEMATITE_SPEC 10.4 (has_token) and exits 0 when found, 1 when not, printing
`cites not found in <file>` (and `no text layer` when the document has none)."""
import re, sys, zlib

def lit(b, i):
    out = bytearray(); depth = 1; i += 1
    while i < len(b):
        c = b[i]
        if c == 0x5c:
            n = b[i + 1:i + 2]; i += 2
            m = {b'n': 10, b'r': 13, b't': 9, b'b': 8, b'f': 12}.get(n)
            if m is not None: out.append(m)
            elif n.isdigit():
                d = n
                while len(d) < 3 and b[i:i + 1].isdigit(): d += b[i:i + 1]; i += 1
                out.append(int(d, 8) & 255)
            elif n in (b'\n', b'\r'): pass
            else: out += n
            continue
        if c == 0x28: depth += 1
        elif c == 0x29:
            depth -= 1
            if depth == 0: return bytes(out), i + 1
        out.append(c); i += 1
    return bytes(out), i

def strings(content):
    """Yield the shown strings of text-showing operators, in order."""
    i = 0; pending = []
    while i < len(content):
        c = content[i:i + 1]
        if c == b'(':
            s, i = lit(content, i); pending.append(s); continue
        if c == b'<' and content[i:i + 2] != b'<<':
            j = content.index(b'>', i); h = re.sub(rb'\s', b'', content[i + 1:j])
            if len(h) % 2: h += b'0'
            pending.append(bytes.fromhex(h.decode('ascii'))); i = j + 1; continue
        m = re.match(rb"(TJ|Tj|'|\")(?![A-Za-z])", content[i:])
        if m and pending:
            yield b''.join(pending); pending = []; i += len(m.group(1)); continue
        if re.match(rb'(ET|Td|TD|Tm|T\*)(?![A-Za-z])', content[i:]): pending = []
        i += 1

def text_layer(data):
    out = []
    for m in re.finditer(rb'\d+\s+\d+\s+obj\s*<<(.*?)>>\s*stream\r?\n', data, re.S):
        d = m.group(1); start = m.end(); end = data.index(b'endstream', start)
        raw = data[start:end].rstrip(b'\r\n')
        if b'/FlateDecode' in d:
            try: raw = zlib.decompress(raw)
            except zlib.error: continue
        elif b'/Filter' in d: continue
        for s in strings(raw): out.append(s.decode('latin-1'))
    return '\n'.join(out)

def has_token(text, token):
    """The token search of HEMATITE_SPEC 10.4: `<rev>:` as written, preceded by the start of the text, whitespace or a character that is
    neither a letter nor a digit; then `sha256:` and the hex digits, whitespace skipped, without regard to case."""
    token = re.sub(r'\s', '', token); cut = token.lower().rfind(':sha256:')
    if cut < 0: return False
    rev, tail = token[:cut + 1], token[cut + 1:]
    pat = r'(?<![^\W_])' + re.escape(rev) + r'\s*' + r'\s*'.join('(?i:%s)' % re.escape(c) for c in tail)
    return re.search(pat, text) is not None

def main(a):
    if not a: raise SystemExit(__doc__)
    t = text_layer(open(a[0], 'rb').read())
    if '--contains' not in a: print(t); return 0
    want = a[a.index('--contains') + 1]
    if has_token(t, want): return 0
    print('cites not found in %s%s' % (a[0], '' if t.strip() else ' (no text layer)')); return 1

if __name__ == '__main__': sys.exit(main(sys.argv[1:]))
