#!/usr/bin/env python3
"""Extract the canon call graph from f3_decomp sources (read-only).

Method: per source file, function definitions are located at brace depth 0 by
their source name (FUN_xxxxxxxx) or proper name; every call token inside a
definition span becomes an edge. FUN_ tokens in staging files are F3 VAs
directly; in named/twins files they are twin names resolved through
data/name_map.tsv (unique resolutions only). Proper-name calls resolve through
a unique proper-name index. Cross-checks against the binary-derived
exports/call_edges.tsv (Ghidra) and reports agreement.

Outputs: data/canon_edges.tsv (caller, callee, via), data/extract_calls_summary.txt
"""
import re, csv, collections, os, sys

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
DECOMP = "/home/hatch/workspace/openfallout3/f3_decomp"
GHIDRA_EDGES = "/home/hatch/workspace/openfallout3/exports/call_edges.tsv"

# ---- load census ------------------------------------------------------------
funcs = {}          # va -> row
by_source = collections.defaultdict(list)
name_map = {}       # FUN_ name -> va (unique only)
proper_index = collections.defaultdict(set)  # last component -> vas
with open(f"{BASE}/data/canon_functions.tsv") as fh:
    for row in csv.DictReader(fh, delimiter='\t'):
        va = int(row['va'], 16)
        funcs[va] = row
        by_source[row['source']].append(va)
        if row['proper_name']:
            last = row['proper_name'].split('::')[-1].lstrip('~')
            if last and not last.startswith('FUN_'):
                proper_index[last].add(va)
with open(f"{BASE}/data/name_map.tsv") as fh:
    for row in csv.DictReader(fh, delimiter='\t'):
        if row['candidates'] == '1':
            name_map[row['name']] = int(row['va'], 16)
proper_unique = {k: next(iter(v)) for k, v in proper_index.items() if len(v) == 1}

FUN_TOKEN = re.compile(r'FUN_([0-9a-f]{8})')
DEF_FUN = re.compile(r'(?<![\w:>.~-])(FUN_[0-9a-f]{8})\s*\(')
CALL_NAME = re.compile(r'(?:->|\.|::|\b)([A-Za-z_][A-Za-z0-9_]*)\s*\(')
KEYWORDS = {'if', 'while', 'for', 'switch', 'return', 'sizeof', 'catch', 'operator', 'delete', 'new'}

def strip_code(s):
    s = re.sub(r'"(?:\\.|[^"\\])*"', '""', s)
    s = re.sub(r"'(?:\\.|[^'\\])'", "''", s)
    s = re.sub(r'/\*.*?\*/', '', s, flags=re.S)
    s = re.sub(r'//[^\n]*', '', s)
    return s

def find_definitions(text, bound):
    """bound: {src_name: va} for FUN-named, {proper_last: va} handled separately.
    Returns list of (start_pos, end_pos, va) spans at brace depth 0."""
    code = strip_code(text)
    # candidate definition starts: FUN name at depth 0 followed by (...) {
    events = []
    for m in re.finditer(r'(FUN_[0-9a-f]{8})\s*\(', code):
        name = m.group(1)
        if name not in bound:
            continue
        # reject call contexts: obj.FUN_x( / ptr->FUN_x(
        if m.start() >= 1 and code[m.start()-1] == '.':
            continue
        if m.start() >= 2 and code[m.start()-2:m.start()] == '->':
            continue
        # find matching ')' then check next non-space char is '{'
        i = m.end() - 1  # at '('
        d = 0
        j = i
        while j < len(code):
            if code[j] == '(':
                d += 1
            elif code[j] == ')':
                d -= 1
                if d == 0:
                    break
            j += 1
        k = j + 1
        while k < len(code) and code[k] in ' \t\r\n':
            k += 1
        if k < len(code) and code[k] == '{':
            events.append((m.start(), bound[name]))
    events.sort()
    spans = []
    for idx, (pos, va) in enumerate(events):
        end = events[idx + 1][0] if idx + 1 < len(events) else len(code)
        spans.append((pos, end, va))
    return spans, code

edges = set()
edge_via = {}
defs_found = 0
defs_total = 0
unresolved_tokens = 0
files_done = 0
for source, vas in sorted(by_source.items()):
    path = os.path.join(DECOMP, source)
    if not os.path.exists(path):
        continue
    files_done += 1
    bound = {}
    for va in vas:
        sn = funcs[va]['src_name']
        if sn:
            bound[sn] = va
    defs_total += len(bound)
    if not bound:
        continue
    text = open(path, encoding='utf-8', errors='replace').read()
    # address-space of this file: if most bound functions are named by their own
    # VA, FUN_ tokens are F3 VAs; otherwise they are twin names (map-only).
    same = sum(1 for va in bound.values() if funcs[va]['src_name'] == f"FUN_{va:08x}")
    f3_space = same >= max(1, len(bound) // 2)
    spans, code = find_definitions(text, bound)
    found_vas = {va for _, _, va in spans}
    defs_found += len(spans)
    for start, end, caller in spans:
        body = code[start:end]
        for m in FUN_TOKEN.finditer(body):
            tok = 'FUN_' + m.group(1)
            if tok == funcs[caller]['src_name']:
                continue
            va_direct = int(m.group(1), 16)
            if f3_space and va_direct in funcs:
                callee, via = va_direct, 'fun_token_va'
            elif tok in name_map:
                callee, via = name_map[tok], 'fun_token_map'
            else:
                unresolved_tokens += 1
                continue
            if callee != caller:
                edges.add((caller, callee))
                edge_via.setdefault((caller, callee), via)
        for m in CALL_NAME.finditer(body):
            name = m.group(1)
            if name in KEYWORDS or name.startswith('FUN_'):
                continue
            if name in proper_unique:
                callee = proper_unique[name]
                if callee != caller:
                    edges.add((caller, callee))
                    edge_via.setdefault((caller, callee), 'proper_name')

with open(f"{BASE}/data/canon_edges.tsv", 'w', newline='') as fh:
    w = csv.writer(fh, delimiter='\t')
    w.writerow(['caller', 'callee', 'via'])
    for c, d in sorted(edges):
        w.writerow([f"{c:08x}", f"{d:08x}", edge_via[(c, d)]])

# ---- cross-check vs Ghidra binary edges -------------------------------------
ghidra = set()
with open(GHIDRA_EDGES) as fh:
    next(fh)
    for ln in fh:
        a, b = ln.rstrip('\n').split('\t')
        ca, cb = int(a, 16), int(b, 16)
        if ca in funcs and cb in funcs:
            ghidra.add((ca, cb))
both = edges & ghidra
summary = [
    f"files processed: {files_done}",
    f"FUN-named bound functions: {defs_total}",
    f"definitions located: {defs_found} ({defs_found/max(defs_total,1)*100:.1f}%)",
    f"unresolved FUN tokens in bodies: {unresolved_tokens}",
    f"source-extracted edges: {len(edges)}",
    f"ghidra edges (census-restricted): {len(ghidra)}",
    f"in both: {len(both)}",
    f"source only: {len(edges - ghidra)}",
    f"ghidra only: {len(ghidra - edges)}",
    f"callers with >=1 edge: {len({c for c,_ in edges})}",
]
open(f"{BASE}/data/extract_calls_summary.txt", 'w').write("\n".join(summary) + "\n")
print("\n".join(summary))
