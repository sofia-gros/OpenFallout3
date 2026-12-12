#!/usr/bin/env python3
"""Extract the entry (WinMain) structure from the canon F3 body.

Source: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp, function FUN_006ee300
(// @f3 0x006ee300). Outputs data/entry_sequence.tsv with every call in the
body in source order, classified by phase:
  pre_loop / pump / per_frame / post_loop, plus the brace depth at the call.
Also prints the loop landmarks and the globals-object method calls.
"""
import re, csv, sys

SRC = "/home/hatch/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp"
OUT = "/home/hatch/workspace/openfallout3/machine-verify/wiring/data/entry_sequence.tsv"
FUNC = "FUN_006ee300"

lines = open(SRC, encoding='utf-8', errors='replace').read().split('\n')

# locate definition
def_idx = None
for i, ln in enumerate(lines):
    if re.search(r'\b' + FUNC + r'\s*\(', ln) and ('__stdcall' in ln or '__cdecl' in ln or ln.strip().startswith(('int', 'void', 'bool'))):
        def_idx = i
        break
assert def_idx is not None, "definition not found"

def strip_code(s):
    s = re.sub(r'"(?:\\.|[^"\\])*"', '""', s)
    s = re.sub(r"'(?:\\.|[^'\\])'", "''", s)
    s = re.sub(r'//.*', '', s)
    return s

# brace-count to find body span (first '{' at/after def line)
depth = 0
start = None
end = None
for i in range(def_idx, len(lines)):
    code = strip_code(lines[i])
    for ch in code:
        if ch == '{':
            if start is None:
                start = i
            depth += 1
        elif ch == '}':
            depth -= 1
            if start is not None and depth == 0:
                end = i
                break
    if end is not None:
        break
print(f"body lines {start+1}..{end+1} ({end-start+1} lines)")

# find loop landmarks within body
loop_line = None
pump_line = None
for i in range(start, end + 1):
    if 'PeekMessageA' in lines[i] and pump_line is None and ('while' in lines[i] or 'if' in lines[i]):
        pump_line = i
    if re.search(r'while\s*\(\s*(true|1)\s*\)|for\s*\(\s*;;\s*\)', lines[i]) and loop_line is None:
        loop_line = i
print(f"loop_line={loop_line+1 if loop_line is not None else '?'} pump_line={pump_line+1 if pump_line is not None else '?'}")

# brace depth at each line (depth of the line's start, body '{' = depth 1)
depths = []
d = 0
for i in range(start, end + 1):
    depths.append(d)
    code = strip_code(lines[i])
    d += code.count('{') - code.count('}')

# loop end: the line whose start depth is (while-line depth + 1) and that closes it
loop_end = None
if loop_line is not None:
    ld = depths[loop_line - start]
    for i in range(loop_line + 1, end + 1):
        code = strip_code(lines[i]).strip()
        if depths[i - start] == ld + 1 and code.startswith('}'):
            loop_end = i
            break
print(f"loop_end={loop_end+1 if loop_end else '?'}")

CALL_RE = re.compile(r'(?:->|\.|::|\b)([A-Za-z_][A-Za-z0-9_]*)\s*\(')
KEYWORDS = {'if', 'while', 'for', 'switch', 'return', 'sizeof', 'catch', 'operator'}
rows = []
order = 0
for i in range(start, end + 1):
    code = strip_code(lines[i])
    for m in CALL_RE.finditer(code):
        name = m.group(1)
        if name in KEYWORDS or name == FUNC:
            continue
        if loop_line is None or i < loop_line:
            phase = 'pre_loop'
        elif loop_end is not None and i > loop_end:
            phase = 'post_loop'
        elif pump_line is not None and abs(i - pump_line) <= 6:
            phase = 'pump'
        else:
            phase = 'per_frame'
        va = ''
        mm = re.fullmatch(r'FUN_([0-9a-f]{8})', name)
        if mm:
            va = mm.group(1)
        rows.append({'order': order, 'line': i + 1, 'depth': depths[i - start],
                     'phase': phase, 'callee': name, 'callee_va': va})
        order += 1

with open(OUT, 'w', newline='') as fh:
    w = csv.DictWriter(fh, fieldnames=['order', 'line', 'depth', 'phase', 'callee', 'callee_va'], delimiter='\t')
    w.writeheader()
    w.writerows(rows)

from collections import Counter
print("calls total:", len(rows), Counter(r['phase'] for r in rows))
print("distinct FUN_ callees:", len({r['callee'] for r in rows if r['callee_va']}))
# per-frame method calls on objects (->FUN_) in per_frame phase, by frequency
pf = Counter(r['callee'] for r in rows if r['phase'] == 'per_frame')
print("per_frame top:", pf.most_common(12))
