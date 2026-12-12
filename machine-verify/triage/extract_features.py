#!/usr/bin/env python3
"""Triage feature extraction: per-row syntactic features for all 17,396 rows.

Sources (data only; the generator itself is never executed):
- gen2/out/coverage_remaining.jsonl : population, unit, gen2 bucket/reason/ok
- dataset.tsv                        : canon_symbol (mangled), canon_trace (SIG + trace)
- f3_decomp canon sources            : definition line + body text per row
Output: triage/features.jsonl
"""
import json, csv, re, os, sys, collections

MV = os.path.expanduser('~/workspace/openfallout3/machine-verify')
CANON = os.path.expanduser('~/workspace/openfallout3/f3_decomp')
OUT = os.path.join(MV, 'triage', 'features.jsonl')

pop = [json.loads(l) for l in open(os.path.join(MV, 'gen2/out/coverage_remaining.jsonl'))]
popvas = {r['va'] for r in pop}

ds = {}
with open(os.path.join(MV, 'dataset.tsv')) as f:
    for r in csv.DictReader(f, delimiter='\t'):
        if r['va'] in popvas:
            ds[r['va']] = (r.get('canon_symbol') or '', r.get('canon_trace') or '')

# ---------- canon body extraction ----------
unit_cache = {}

def unit_text(unit):
    if unit not in unit_cache:
        p = os.path.join(CANON, unit)
        try:
            unit_cache[unit] = open(p, encoding='utf-8', errors='replace').read()
        except OSError:
            unit_cache[unit] = None
    return unit_cache[unit]

def brace_body(text, open_idx):
    """text[open_idx] == '{' -> (body, end_idx)"""
    depth = 0
    i = open_idx
    n = len(text)
    while i < n:
        c = text[i]
        if c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return text[open_idx + 1:i], i
        i += 1
    return None, n

def find_def(text, tokens):
    """Find a function definition for any token; return (sig_text, body) or None.
    sig_text = text from the start of the definition statement to '{' (exclusive)."""
    for tok in tokens:
        start = 0
        while True:
            idx = text.find(tok, start)
            if idx < 0:
                break
            # must be followed (after optional qualifiers) by '('
            m = re.match(r'[\w:~\*&\s]*?\(', text[idx + len(tok):idx + len(tok) + 200])
            if m:
                # scan to matching ')' of the parameter list
                pstart = idx + len(tok) + m.end() - 1
                depth = 0
                j = pstart
                while j < len(text):
                    if text[j] == '(':
                        depth += 1
                    elif text[j] == ')':
                        depth -= 1
                        if depth == 0:
                            break
                    j += 1
                # after ')' expect optional qualifiers then '{' (definition) not ';' (declaration)
                k = j + 1
                seg = text[k:k + 60]
                m2 = re.match(r'[\w\s:]*?\{', seg)
                if m2 and ';' not in seg[:m2.end()]:
                    # statement start: walk back to previous ';' or '}' or newline-start of decl
                    s = idx
                    # include return type: scan back to last ';' '}' or '{' before idx
                    b = max(text.rfind(';', 0, idx), text.rfind('}', 0, idx), text.rfind('{', 0, idx))
                    sig = text[b + 1:idx + len(tok) + (j - (idx + len(tok))) + 1].strip()
                    body, _ = brace_body(text, k + m2.end() - 1)
                    if body is not None:
                        return sig, body
            start = idx + len(tok)
    return None

# ---------- signature parsing ----------
def parse_sig(sig):
    """Return dict(kind, ret, params) from a C++ definition signature text."""
    sig = ' '.join(sig.split())
    # find the parameter list: last '(' ... matching ')'
    lp = sig.rfind('(')
    if lp < 0:
        return None
    head = sig[:lp].strip()
    params = sig[lp + 1:sig.rfind(')')].strip()
    # head = "<ret> <qualified name>" ; name may carry trailing * & (part of ret for our purposes)
    m = re.match(r'^(.*?)([\w:~]+)$', head)
    if not m:
        return None
    ret, qname = m.group(1).strip(), m.group(2)
    if '::' in qname:
        cls, name = qname.rsplit('::', 1)
        if name == cls:
            kind = 'ctor'
        elif name == '~' + cls:
            kind = 'dtor'
        else:
            kind = 'method'
    else:
        cls, name, kind = None, qname, 'free'
    return {'kind': kind, 'ret': ret, 'qname': qname, 'cls': cls, 'name': name, 'params': params}

def ret_class(ret):
    if ret is None:
        return 'unknown'
    r = ret.strip()
    if r == 'void':
        return 'void'
    if '*' in r:
        return 'ptr'
    if '&' in r:
        return 'ref'
    return 'value'

CAST_RE = re.compile(r'\b(static_cast|reinterpret_cast|const_cast|dynamic_cast)\s*<')
NEW_RE = re.compile(r'\bnew\s+[A-Za-z_(]')
DELETE_RE = re.compile(r'\bdelete\b')
GLOBAL_RE = re.compile(r'\b(g_[0-9a-fA-F]{6,}|DAT_[0-9a-fA-F]{6,})\b')
FLOAT_RE = re.compile(r'\b(float|double)\b')
VTBL_RE = re.compile(r'\(\s*\*\s*\(|->\s*vftable|vtable|__vftable')

def body_features(body):
    if body is None:
        return {}
    return {
        'body_chars': len(body),
        'has_new': bool(NEW_RE.search(body)),
        'has_delete': bool(DELETE_RE.search(body)),
        'n_casts': len(CAST_RE.findall(body)),
        'has_reinterpret': 'reinterpret_cast' in body,
        'uses_globals': bool(GLOBAL_RE.search(body)),
        'has_float_type': bool(FLOAT_RE.search(body)),
        'has_vtbl_call': bool(VTBL_RE.search(body)),
        'n_branches': len(re.findall(r'\b(if|for|while|switch)\b', body)),
        'n_calls': body.count('('),
    }

rows_out = []
stats = collections.Counter()
for r in pop:
    va, unit = r['va'], r['unit']
    f = {'va': va, 'unit': unit, 'gt': r.get('gt'),
         'gen2_bucket': r.get('bucket'), 'gen2_reason': r.get('reason'),
         'gen2_ok': bool(r.get('ok'))}
    sym, trace = ds.get(va, ('', ''))
    siginfo = None
    body = None
    if trace.startswith('SIG'):
        sigtext = trace[4:].split(' ; ')[0]
        siginfo = parse_sig(sigtext)
        f['feat_src'] = 'dataset_sig'
    if siginfo is None and va != '-':
        text = unit_text(unit)
        if text is not None:
            tokens = ['FUN_' + va]
            # also try qualified name hinted by gen2 reason "declaration only: X::Y"
            m = re.search(r':\s*([\w:]+::[\w~]+)\s*$', r.get('reason') or '')
            if m:
                tokens.append(m.group(1).split('::')[-1])
                tokens.insert(0, m.group(1))
            got = find_def(text, tokens)
            if got:
                sig, body = got
                siginfo = parse_sig(sig)
                f['feat_src'] = 'canon_def'
    if siginfo:
        f.update({'kind': siginfo['kind'], 'ret': siginfo['ret'],
                  'ret_class': ret_class(siginfo['ret']),
                  'param_ptr': ('*' in siginfo['params']),
                  'param_ref': ('&' in siginfo['params']),
                  'qname': siginfo['qname']})
        stats['sig_' + f.get('feat_src', '?')] += 1
    else:
        f.update({'kind': 'unknown', 'ret_class': 'unknown',
                  'param_ptr': None, 'param_ref': None})
        stats['sig_none'] += 1
    # body: prefer canon extraction when sig came from dataset too (construct flags)
    if body is None and va != '-' and siginfo is not None:
        text = unit_text(unit)
        if text is not None:
            name_tok = siginfo['qname'].split('::')[-1]
            got = find_def(text, [siginfo['qname'], name_tok, 'FUN_' + va])
            if got:
                body = got[1]
    bf = body_features(body)
    f.update(bf)
    if body is not None:
        stats['body_found'] += 1
    # trace-based construct fallback when no body
    if body is None and trace:
        f['trace_alloc'] = (' new ' in trace) or ('operator new' in trace)
        f['trace_reinterpret'] = 'reinterpret_cast' in trace
    rows_out.append(f)

with open(OUT, 'w') as fo:
    for f in rows_out:
        fo.write(json.dumps(f, ensure_ascii=False) + '\n')
print('rows:', len(rows_out))
print(stats)
print('kind:', collections.Counter(f['kind'] for f in rows_out))
print('ret_class:', collections.Counter(f['ret_class'] for f in rows_out))
