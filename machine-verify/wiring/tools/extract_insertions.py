#!/usr/bin/env python3
"""Find judged implementations in the integrated main tree and prepare insertions.

Census: doc-comment annotations of the form `/// 0xXXXXXXXX:` (and the
in-text variants used by the port) attached to the following Rust fn, plus
fn-name VA suffixes. A VA is insertable when exactly one main-tree fn claims
it and the ledger verdict for the VA is PASS.
Outputs:
  data/insertions/<va>.rs     the fn, renamed to slot_<va>, verbatim otherwise
  data/insertion_report.tsv   per-VA signature-consistency classification
  data/insertion_summary.txt
Signature check compares the canon decoded signature (data/canon_functions.tsv)
with the Rust fn signature at coarse granularity (arity after this-adjustment;
int types exact; floats by class; pointers/refs/named types as 'ptr').
"""
import csv, os, re, collections, glob

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
MAIN = f"{BASE}/main-tree/crates"
OUT_DIR = f"{BASE}/data/insertions"

ANN_HEAD = re.compile(r'///\s*0x([0-9a-f]{8})\s*:')
FN_RE = re.compile(r'(pub\s+)?(unsafe\s+)?(extern\s+"[^"]*"\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(\()')

def strip_rust(s):
    """Blank comments and string/char literals, preserving length and newlines."""
    out = list(s)
    i, n = 0, len(s)
    while i < n:
        if s.startswith('//', i):
            j = s.find('\n', i)
            j = n if j < 0 else j
            for k in range(i, j):
                out[k] = ' '
            i = j
        elif s.startswith('/*', i):
            d = 0
            j = i
            while j < n:
                if s.startswith('/*', j):
                    d += 1
                    j += 2
                elif s.startswith('*/', j):
                    d -= 1
                    j += 2
                    if d == 0:
                        break
                else:
                    j += 1
            for k in range(i, min(j, n)):
                if out[k] != '\n':
                    out[k] = ' '
            i = j
        elif s[i] == 'r' and i + 1 < n and (s[i+1] == '"' or s[i+1] == '#'):
            # raw string r###"..."###
            j = i + 1
            hashes = 0
            while j < n and s[j] == '#':
                hashes += 1
                j += 1
            if j < n and s[j] == '"':
                end = '"' + '#' * hashes
                k = s.find(end, j + 1)
                k = n if k < 0 else k + len(end)
                for t in range(i, k):
                    if out[t] != '\n':
                        out[t] = ' '
                i = k
            else:
                i += 1
        elif s[i] == '"':
            j = i + 1
            while j < n:
                if s[j] == '\\':
                    j += 2
                    continue
                if s[j] == '"':
                    j += 1
                    break
                j += 1
            for k in range(i, min(j, n)):
                if out[k] != '\n':
                    out[k] = ' '
            i = j
        elif s[i] == "'" and i + 1 < n and (s[i+1] == '\\' or (i + 2 < n and s[i+2] == "'")):
            j = i + 1
            if s[j] == '\\':
                j += 2
            else:
                j += 1
            if j < n and s[j] == "'":
                j += 1
            for k in range(i, min(j, n)):
                out[k] = ' '
            i = j
        else:
            i += 1
    return ''.join(out)

def fn_span(text, sig_start):
    """From the 'fn' keyword position, find the body span (sig..matching close brace)."""
    code = strip_rust(text)
    i = code.find('{', sig_start)
    if i < 0:
        return None
    d = 0
    for j in range(i, len(code)):
        if code[j] == '{':
            d += 1
        elif code[j] == '}':
            d -= 1
            if d == 0:
                return (sig_start, j + 1)
    return None

def parse_rust_sig(sig_text):
    """sig_text: from 'fn' to the '{' of the body. Returns (params[list of type strings], ret)."""
    m = re.search(r'\((.*)\)\s*(?:->\s*(.+?))?\s*$', sig_text.strip(), flags=re.S)
    if not m:
        return None
    params_raw = m.group(1).strip()
    ret = (m.group(2) or '()').strip()
    params = []
    if params_raw:
        depth = 0
        cur = ''
        parts = []
        for ch in params_raw:
            if ch in '(<[':
                depth += 1
            elif ch in ')>]':
                depth -= 1
            if ch == ',' and depth == 0:
                parts.append(cur)
                cur = ''
            else:
                cur += ch
        if cur.strip():
            parts.append(cur)
        for p in parts:
            p = p.strip()
            if ':' in p:
                params.append(p.split(':', 1)[1].strip())
            else:
                params.append(p)  # self forms
    return params, ret

def coarse_rust(ty):
    t = ty.strip()
    if t == '()':
        return '()'
    if t in ('self', '&self', '&mut self', 'mut self', 'Self') or t.endswith('self'):
        return 'SELF'
    if t in ('f32', 'f64'):
        return 'float'
    if t == 'bool':
        return 'bool'
    if t in ('i8', 'u8', 'i16', 'u16', 'i32', 'u32', 'i64', 'u64', 'isize', 'usize'):
        return t
    return 'ptr'

def coarse_canon(ty):
    if ty in ('f32', 'f64'):
        return 'float'
    if ty == 'bool':
        return 'bool'
    if ty == 'usize':
        return 'ptr'
    return ty

# ---- ledger PASS set ---------------------------------------------------------
pass_vas = set()
for path in glob.glob("/home/hatch/workspace/openfallout3/audit/chunks/*.tsv"):
    with open(path, encoding='utf-8') as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            if row.get('verdict') == '合格':
                pass_vas.add(row['va'].replace('0x', '').lower())

# ---- canon decoded signatures -------------------------------------------------
canon = {}
with open(f"{BASE}/data/canon_functions.tsv") as fh:
    for row in csv.DictReader(fh, delimiter='\t'):
        canon[row['va']] = row

# ---- census of main tree -------------------------------------------------------
claims = collections.defaultdict(list)  # va -> [(file, fn_name, span)]
for path in glob.glob(f"{MAIN}/**/*.rs", recursive=True):
    text = open(path, encoding='utf-8', errors='replace').read()
    lines = text.split('\n')
    offsets = [0]
    for ln in lines:
        offsets.append(offsets[-1] + len(ln) + 1)
    pending_va = None
    for li, ln in enumerate(lines):
        m = ANN_HEAD.search(ln)
        if m:
            pending_va = m.group(1)
            continue
        fm = FN_RE.search(ln)
        if fm and pending_va:
            span = fn_span(text, offsets[li] + fm.start())
            if span:
                claims[pending_va].append((path, fm.group(4), span))
            pending_va = None
        elif ln.strip() and not ln.strip().startswith('///'):
            pending_va = None

# ---- additional claim source: fn names carrying a full 8-hex VA -------------
for path in glob.glob(f"{MAIN}/**/*.rs", recursive=True):
    text = open(path, encoding='utf-8', errors='replace').read()
    for m in FN_RE.finditer(text):
        fn_name = m.group(4)
        hm = re.search(r'([0-9a-f]{8})$', fn_name)
        if hm and not fn_name.startswith('slot_'):
            va = hm.group(1)
            span = fn_span(text, m.start())
            if span:
                claims[va].append((path, fn_name, span))

# ---- additional claim source: ledger port_location free text ------------------
loc_re = re.compile(r'(fo3_[a-z_]+/src/[A-Za-z0-9_./-]+\.rs)\s+([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*)')
va_loc = {}
for path in glob.glob("/home/hatch/workspace/openfallout3/audit/chunks/*.tsv"):
    with open(path, encoding='utf-8') as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            if row.get('verdict') == '合格':
                va_loc[row['va'].replace('0x', '').lower()] = row.get('port_location', '')
for va, loc in va_loc.items():
    if va in claims:
        continue
    m = loc_re.search(loc or '')
    if not m:
        continue
    rel, sym = m.group(1), m.group(2)
    target = os.path.join(MAIN, rel)
    if not os.path.exists(target):
        continue
    text = open(target, encoding='utf-8', errors='replace').read()
    last = sym.split('::')[-1]
    hits = []
    for fm in FN_RE.finditer(text):
        if fm.group(4) == last:
            span = fn_span(text, fm.start())
            if span:
                hits.append((target, last, span))
    if len(hits) == 1:
        claims[va].append(hits[0])

os.makedirs(OUT_DIR, exist_ok=True)
for _f in glob.glob(f"{OUT_DIR}/*.rs"):
    os.remove(_f)
report = []
summary = collections.Counter()
for va, lst in sorted(claims.items()):
    if len(lst) != 1:
        summary['ambiguous_claims'] += 1
        continue
    if va not in pass_vas:
        summary['claimed_not_pass'] += 1
        continue
    path, fn_name, span = lst[0]
    text = open(path, encoding='utf-8', errors='replace').read()
    body = text[span[0]:span[1]]
    # signature text: from fn start to first '{'
    sig_end = body.find('{')
    parsed = parse_rust_sig(body[:sig_end])
    crow = canon.get(va)
    cls = 'NO_CANON_DECODE'
    if parsed and crow and crow['decode_ok'] == '1':
        rparams, rret = parsed
        cparams = [coarse_canon(t) for t in (crow['params'].split(',') if crow['params'] else [])]
        rcoarse = [coarse_rust(t) for t in rparams]
        has_self = bool(rcoarse and rcoarse[0] == 'SELF')
        if has_self:
            rcoarse = rcoarse[1:]
        if crow['kind'] == 'instance' and not has_self and rcoarse and rcoarse[0] == 'ptr':
            rcoarse = rcoarse[1:]  # explicit this pointer
        if len(rcoarse) != len(cparams):
            cls = 'ARITY-DIFF'
        elif rcoarse != cparams:
            cls = 'TYPE-DIFF'
        elif coarse_rust(rret) != coarse_canon(crow['ret']):
            cls = 'RET-DIFF'
        else:
            cls = 'MATCH'
    summary[cls] += 1
    renamed = re.sub(r'fn\s+' + re.escape(fn_name) + r'\s*\(', f'fn slot_{va}(', body, count=1)
    open(f"{OUT_DIR}/{va}.rs", 'w').write(renamed + "\n")
    report.append({'va': va, 'class': cls, 'file': os.path.relpath(path, MAIN), 'fn': fn_name})

with open(f"{BASE}/data/insertion_report.tsv", 'w', newline='') as fh:
    w = csv.DictWriter(fh, fieldnames=['va', 'class', 'file', 'fn'], delimiter='\t')
    w.writeheader()
    w.writerows(report)
lines = [f"main-tree annotated VAs (any): {len(claims)}",
         f"ledger PASS VAs: {len(pass_vas)}",
         f"insertable (unique claim + PASS): {len(report)}"]
for k, v in sorted(summary.items()):
    lines.append(f"{k}: {v}")
open(f"{BASE}/data/insertion_summary.txt", 'w').write("\n".join(lines) + "\n")
print("\n".join(lines))
