#!/usr/bin/env python3
"""Build the OpenFallout3 function inventory (scaffold, 2026-12-04).

Organization (owner rule): BY CANON SOURCE FILE. The unit is the
f3_decomp unit (build/units.json) — file -> its functions with their
states -> file state. Outputs:
  FUNCTION-INVENTORY.tsv       one row per Ghidra function (49,356),
                               sorted by canon file, then VA
  FUNCTION-INVENTORY-BY-FILE.tsv  one row per canon file (all units
                               in units.json) + a pseudo-file row for
                               Ghidra functions with no unit binding

State mapping (owner standard, plan amendment #3 — triage is a
starting map only):
  triage (iii-filed)            -> divergence-open
  triage (i) VERIFIED-owned     -> implemented-not-body-verified
  triage (ii) NOT-IN-PLAY       -> not-yet-read
  partA-categorized, subsystem with a port counterpart
                                -> implemented-not-body-verified
  partA-categorized, subsystem in {eh_stub, memory_alloc, network_winsock}
                                -> not-yet-read (no port counterpart exists)
  implemented-and-body-matched  -> none at scaffold time (no per-VA
                                   ledger of completed body comparisons)

File state: 'complete' iff no f3-only VAs remain and every inventory
row is body-matched; 'has-open-divergence' iff >=1 divergence-open
row; 'not-started' iff every row is not-yet-read (or there are no
rows yet); else 'partial'.
"""
import csv, json
from collections import Counter

BASE = '/home/hatch/workspace/openfallout3'
NO_COUNTERPART = {'eh_stub', 'memory_alloc', 'network_winsock'}
UNBOUND = '(no f3 unit binding - Ghidra-only)'

def load(path, key='entry'):
    with open(path, newline='') as f:
        return {r[key]: r for r in csv.DictReader(f, delimiter='\t')}

funcs = load(f'{BASE}/exports/functions.tsv')
clusters = load(f'{BASE}/exports/func_clusters.tsv')
verdicts = load(f'{BASE}/phase12a/member_verdicts.tsv')
bridge = load(f'{BASE}/phase12a/bridge.tsv')

# Canon binding: VA -> (canon_file, symbol) from f3_decomp units.json
units = json.load(open(f'{BASE}/f3_decomp/build/units.json'))['units']
canon = {}          # va -> (source, symbol)
unit_funcs = {}     # source -> [va]
for u in units:
    src = u['source']
    unit_funcs.setdefault(src, [])
    for fn in u['functions']:
        va = fn['address'][2:].lower().zfill(8)
        canon[va] = (src, fn['symbol'])
        unit_funcs[src].append(va)

# Cross-check bridge.tsv against units.json bindings
disagree = sum(1 for va, br in bridge.items()
               if va in canon and canon[va][0] != br['unit_source'])
bridge_only = sum(1 for va in bridge if va not in canon)

rows = []
counts = Counter()
cross = Counter()
for va, fn in funcs.items():
    cl = clusters.get(va, {})
    mv = verdicts.get(va)
    subsystem = cl.get('subsystem', '')
    if mv:
        v = mv['verdict']
        state = {'iii-filed': 'divergence-open',
                 'i': 'implemented-not-body-verified',
                 'ii': 'not-yet-read'}[v]
        src_set, owner, evidence, verdict = 'triage', mv.get('owner', ''), mv.get('evidence', ''), v
    else:
        verdict, owner, src_set = '', '', 'partA'
        evidence = f"partA categorized: subsystem {subsystem}, tier {cl.get('tier','')}"
        if subsystem in NO_COUNTERPART:
            state = 'not-yet-read'
            evidence += '; no port counterpart exists (compiler/runtime class)'
        else:
            state = 'implemented-not-body-verified'
    counts[state] += 1
    cross[(src_set, state)] += 1
    c = canon.get(va)
    rows.append({
        'va': va,
        'canon_file': c[0] if c else UNBOUND,
        'name': c[1] if c else fn['name'],
        'ghidra_name': fn['name'],
        'subsystem': subsystem,
        'tier': cl.get('tier', ''),
        'body_size': fn['body_size'],
        'is_thunk': fn['is_thunk'],
        'source_set': src_set,
        'triage_verdict': verdict,
        'owner': owner,
        'state': state,
        'evidence': evidence,
    })

rows.sort(key=lambda r: (r['canon_file'] == UNBOUND, r['canon_file'], r['va']))
fields = ['va', 'canon_file', 'name', 'ghidra_name', 'subsystem', 'tier',
          'body_size', 'is_thunk', 'source_set', 'triage_verdict', 'owner',
          'state', 'evidence']
with open(f'{BASE}/FUNCTION-INVENTORY.tsv', 'w', newline='') as f:
    w = csv.DictWriter(f, fieldnames=fields, delimiter='\t')
    w.writeheader()
    w.writerows(rows)

# ---- By-file rollup over ALL canon units + the unbound pseudo-file ----
by_file = {}
for r in rows:
    by_file.setdefault(r['canon_file'], []).append(r)

def file_state(rs, f3_only):
    states = [r['state'] for r in rs]
    if rs and f3_only == 0 and all(s == 'implemented-and-body-matched' for s in states):
        return 'complete'
    if any(s == 'divergence-open' for s in states):
        return 'has-open-divergence'
    if all(s == 'not-yet-read' for s in states):
        return 'not-started'
    return 'partial'

frows = []
all_files = sorted(set(unit_funcs) | set(by_file))
for cf in all_files:
    rs = by_file.get(cf, [])
    ufuncs = unit_funcs.get(cf, [])
    f3_only = len([v for v in ufuncs if v not in funcs]) if cf != UNBOUND else 0
    sc = Counter(r['state'] for r in rs)
    owners = sorted({o.strip() for r in rs for o in r['owner'].split(';')
                     if o.strip()})
    frows.append({
        'canon_file': cf,
        'unit_functions': len(ufuncs),
        'inventory_rows': len(rs),
        'f3_only_vas_pending': f3_only,
        'n_body_matched': sc.get('implemented-and-body-matched', 0),
        'n_implemented_not_body_verified': sc.get('implemented-not-body-verified', 0),
        'n_divergence_open': sc.get('divergence-open', 0),
        'n_not_yet_read': sc.get('not-yet-read', 0),
        'file_state': file_state(rs, f3_only),
        'owner_phases': ';'.join(owners),
        'port_files': '',  # recorded per canon file by the body-match pass
    })

ffields = ['canon_file', 'unit_functions', 'inventory_rows',
           'f3_only_vas_pending', 'n_body_matched',
           'n_implemented_not_body_verified', 'n_divergence_open',
           'n_not_yet_read', 'file_state', 'owner_phases', 'port_files']
with open(f'{BASE}/FUNCTION-INVENTORY-BY-FILE.tsv', 'w', newline='') as f:
    w = csv.DictWriter(f, fieldnames=ffields, delimiter='\t')
    w.writeheader()
    w.writerows(frows)

print('function rows:', len(rows))
print('per-state:', dict(counts))
print('cross (source_set, state):', dict(cross))
print('rows with canon binding:', sum(1 for r in rows if r['canon_file'] != UNBOUND))
print('canon files (units):', len(unit_funcs), '| rollup rows:', len(frows))
print('file states:', dict(Counter(r['file_state'] for r in frows)))
print('f3-only VAs (unit functions with no Ghidra row):',
      sum(r['f3_only_vas_pending'] for r in frows))
print('bridge vs units.json: file disagreements:', disagree,
      '| bridge VAs not in units.json:', bridge_only)
