#!/usr/bin/env python3
"""Join parsed port functions with the audit ledger (current chunks).
Produces summary.json + TSVs for ANNOTATION-CENSUS.md. Read-only wrt ledger.
"""
import os, re, json, glob, collections

BASE = os.path.expanduser('~/workspace/openfallout3/machine-verify/phase1/census_work')
ROOT = os.path.expanduser('~/workspace/openfallout3')
OUT = os.path.join(BASE, 'out')
os.makedirs(OUT, exist_ok=True)

REMAIN = {'関数がない未実装', '関数あるが中身が違う', 'データ差異'}

# ---------- ledger ----------
rows = []  # (va, verdict, canon_file, chunkfile)
for path in sorted(glob.glob(os.path.join(ROOT, 'audit/chunks/ledger-*.tsv'))):
    with open(path, encoding='utf-8') as f:
        f.readline()
        for line in f:
            p = line.rstrip('\n').split('\t')
            if len(p) < 5:
                continue
            va = p[0].lower()
            if va.startswith('0x'):
                va = va[2:]
            rows.append((va, p[4], p[2], os.path.basename(path)))
va_rows = collections.defaultdict(list)
for r in rows:
    va_rows[r[0]].append(r)
all_vas = set(va_rows)
rem_rows = [r for r in rows if r[1] in REMAIN]
rem_vas = {r[0] for r in rem_rows}
print('ledger rows', len(rows), 'remaining rows', len(rem_rows), 'remaining unique VAs', len(rem_vas))

# ---------- port functions ----------
occ = []
with open(os.path.join(BASE, 'functions.jsonl'), encoding='utf-8') as f:
    for line in f:
        occ.append(json.loads(line))

def claims_of(o):
    """Claim rule: distinct VAs in preceding block; if exactly 1 -> claim it.
    If >=2 -> claim only those on block line 0. Returns set of claimed VAs."""
    vas = {a['va'] for a in o['anns']}
    if len(vas) <= 1:
        return vas
    top = {a['va'] for a in o['anns'] if a['bline'] == 0}
    return top

# distinct function key
def fkey(o):
    return (o['name'], o['body_hash'] if o['body_hash'] else 'DECL')

fninfo = {}  # key -> dict
for o in occ:
    k = fkey(o)
    d = fninfo.setdefault(k, {'name': o['name'], 'occ': 0, 'claims_prod': set(),
                              'claims_test': set(), 'name_va8': set(), 'name_short': set(),
                              'kinds': set(), 'paths': set(), 'n_ann_occ': 0})
    d['occ'] += 1
    d['paths'].add(o['path'])
    cl = claims_of(o)
    if cl:
        d['n_ann_occ'] += 1
        for a in o['anns']:
            if a['va'] in cl:
                d['kinds'].add((a['kind'], a['src'], a['lead']))
    if o['is_test']:
        d['claims_test'] |= cl
    else:
        d['claims_prod'] |= cl
    if o['name_va8']:
        d['name_va8'].add(o['name_va8'])
    if o['name_va_short']:
        d['name_short'].add(o['name_va_short'])

distinct = list(fninfo.values())
print('fn occurrences (distinct files):', len(occ))
print('distinct functions (name+body):', len(distinct))

# candidates per VA
cand_comment = collections.defaultdict(set)   # va -> set of fkey (production)
cand_name = collections.defaultdict(set)
cand_test = collections.defaultdict(set)
for k, d in fninfo.items():
    for va in d['claims_prod']:
        cand_comment[va].add(k)
    for va in d['name_va8']:
        cand_name[va].add(k)
    for va in d['claims_test']:
        cand_test[va].add(k)

# file-level mentions
mentions = set()
fileinfo = []
with open(os.path.join(BASE, 'fileinfo.jsonl'), encoding='utf-8') as f:
    for line in f:
        fi = json.loads(line)
        fileinfo.append(fi)
        mentions.update(fi['mentions'])

def classify(va):
    cc = cand_comment.get(va, set())
    cn = cand_name.get(va, set())
    allc = cc | cn
    if len(allc) == 1:
        src = []
        if cc: src.append('comment')
        if cn: src.append('name')
        return ('UNIQUE', 1, '+'.join(src))
    if len(allc) >= 2:
        return ('AMBIG_MULTI_FN', len(allc), '')
    if cand_test.get(va):
        return ('TEST_ONLY', 0, '')
    if va in mentions:
        return ('MENTION_ONLY', 0, '')
    return ('NONE', 0, '')

# weak short-suffix candidates for NONE rows
short_index = collections.defaultdict(set)  # suffix -> set of fkey (production)
for k, d in fninfo.items():
    for s in d['name_short']:
        short_index[s].add(k)

status_rows = []
for va, verdict, cfile, chunk in rem_rows:
    st, ncand, src = classify(va)
    weak = 0
    if st == 'NONE':
        for sfx, ks in short_index.items():
            pass
    status_rows.append({'va': va, 'verdict': verdict, 'canon_file': cfile,
                        'chunk': chunk, 'status': st, 'n_cand': ncand, 'src': src})
# weak-name check for NONE vas (suffix match against ledger va)
none_vas = {r['va'] for r in status_rows if r['status'] == 'NONE'}
weak_map = {}
for va in none_vas:
    hits = set()
    for sfx, ks in short_index.items():
        if va.endswith(sfx) and len(sfx) >= 4:
            # require the fn's file context not contradicting: accept any
            hits |= ks
    if hits:
        weak_map[va] = len(hits)

stat = collections.Counter(r['status'] for r in status_rows)
stat_va = {}
for va in rem_vas:
    st, ncand, src = classify(va)
    stat_va[va] = (st, ncand, src)
stat_va_counter = collections.Counter(v[0] for v in stat_va.values())

summary = {
    'ledger_rows_total': len(rows),
    'remaining_rows': len(rem_rows),
    'remaining_unique_vas': len(rem_vas),
    'fn_occurrences_distinct_files': len(occ),
    'distinct_functions': len(distinct),
    'row_status': dict(stat),
    'va_status': dict(stat_va_counter),
    'weak_name_none_vas': len(weak_map),
    'weak_name_unique_vas': sum(1 for v in weak_map.values() if v == 1),
}
print(json.dumps(summary, ensure_ascii=False, indent=1))

# distinct function annotation stats
n_claim = sum(1 for d in distinct if d['claims_prod'])
n_claim_test = sum(1 for d in distinct if d['claims_test'])
n_name8 = sum(1 for d in distinct if d['name_va8'])
n_any = sum(1 for d in distinct if d['claims_prod'] or d['name_va8'])
n_multi_claim = sum(1 for d in distinct if len(d['claims_prod']) >= 2)
summary.update({
    'distinct_with_comment_claim_prod': n_claim,
    'distinct_with_comment_claim_test_only': sum(1 for d in distinct if not d['claims_prod'] and d['claims_test']),
    'distinct_with_name_va8': n_name8,
    'distinct_with_any_annotation': n_any,
    'distinct_multi_claim': n_multi_claim,
    'distinct_no_annotation': len(distinct) - n_any,
})
kinds_counter = collections.Counter()
for d in distinct:
    for kd in d['kinds']:
        kinds_counter[kd] += 1
summary['claim_kinds'] = {str(k): v for k, v in kinds_counter.most_common()}

with open(os.path.join(OUT, 'summary.json'), 'w', encoding='utf-8') as f:
    json.dump(summary, f, ensure_ascii=False, indent=1)

# per-row status TSV
with open(os.path.join(OUT, 'row_status.tsv'), 'w', encoding='utf-8') as f:
    f.write('va\tverdict\tcanon_file\tstatus\tn_cand\tsrc\tchunk\n')
    for r in sorted(status_rows, key=lambda x: (x['status'], x['va'])):
        f.write(f"{r['va']}\t{r['verdict']}\t{r['canon_file']}\t{r['status']}\t{r['n_cand']}\t{r['src']}\t{r['chunk']}\n")

# breakdown by canon_file for remaining rows
by_file = collections.defaultdict(lambda: collections.Counter())
for r in status_rows:
    by_file[r['canon_file']][r['status']] += 1
    by_file[r['canon_file']]['TOTAL'] += 1
with open(os.path.join(OUT, 'by_canon_file.tsv'), 'w', encoding='utf-8') as f:
    f.write('canon_file\ttotal\tunique\tambig\ttest_only\tmention_only\tnone\n')
    for cf, c in sorted(by_file.items(), key=lambda kv: -kv[1]['TOTAL']):
        f.write(f"{cf}\t{c['TOTAL']}\t{c['UNIQUE']}\t{c['AMBIG_MULTI_FN']}\t{c['TEST_ONLY']}\t{c['MENTION_ONLY']}\t{c['NONE']}\n")

# subsystem: f3blk block or top dir
def subsystem(cf):
    m = re.search(r'f3blk_([0-9a-fA-F]{6})', cf)
    if m:
        return 'f3blk_' + m.group(1).lower() + 'xx'
    parts = cf.split('/')
    if len(parts) >= 2:
        return '/'.join(parts[:2])
    return cf
by_sub = collections.defaultdict(lambda: collections.Counter())
for r in status_rows:
    by_sub[subsystem(r['canon_file'])][r['status']] += 1
    by_sub[subsystem(r['canon_file'])]['TOTAL'] += 1
with open(os.path.join(OUT, 'by_subsystem.tsv'), 'w', encoding='utf-8') as f:
    f.write('subsystem\ttotal\tunique\tambig\ttest_only\tmention_only\tnone\n')
    for s, c in sorted(by_sub.items(), key=lambda kv: -kv[1]['TOTAL']):
        f.write(f"{s}\t{c['TOTAL']}\t{c['UNIQUE']}\t{c['AMBIG_MULTI_FN']}\t{c['TEST_ONLY']}\t{c['MENTION_ONLY']}\t{c['NONE']}\n")

# ambiguity details
with open(os.path.join(OUT, 'ambig_rows.tsv'), 'w', encoding='utf-8') as f:
    f.write('va\tverdict\tcanon_file\tn_cand\tcandidates\n')
    for va in sorted(rem_vas):
        allc = cand_comment.get(va, set()) | cand_name.get(va, set())
        if len(allc) >= 2:
            cands = ';'.join(f"{k[0]}@{sorted(fninfo[k]['paths'])[0]}" for k in sorted(allc))
            cf = va_rows[va][0][2]
            vd = va_rows[va][0][1]
            f.write(f'{va}\t{vd}\t{cf}\t{len(allc)}\t{cands}\n')
with open(os.path.join(OUT, 'multi_claim_fns.tsv'), 'w', encoding='utf-8') as f:
    f.write('fn\tclaims\tpaths\n')
    for k, d in sorted(fninfo.items()):
        if len(d['claims_prod']) >= 2:
            f.write(f"{d['name']}\t{','.join(sorted(d['claims_prod']))}\t{sorted(d['paths'])[0]}\n")

# per-tree stats (port side): fn occurrences per tree & annotated share
hash_fns = {}
for o in occ:
    hash_fns.setdefault(o['hash'], []).append(o)
tree_stat = collections.defaultdict(lambda: [0, 0, 0])  # files, fn occ, annotated fn occ
with open(os.path.join(BASE, 'files.tsv'), encoding='utf-8') as f:
    f.readline()
    for line in f:
        p = line.rstrip('\n').split('\t')
        if len(p) < 4:
            continue
        tree, h = p[0], p[2]
        ts = tree_stat[tree]
        ts[0] += 1
        for o in hash_fns.get(h, []):
            ts[1] += 1
            if claims_of(o) or o['name_va8']:
                ts[2] += 1
with open(os.path.join(OUT, 'by_tree.tsv'), 'w', encoding='utf-8') as f:
    f.write('tree\tfiles\tfn_occ\tannotated_fn_occ\trate\n')
    for t, (nf, nfn, na) in sorted(tree_stat.items(), key=lambda kv: -kv[1][1]):
        rate = (na / nfn) if nfn else 0
        f.write(f'{t}\t{nf}\t{nfn}\t{na}\t{rate:.3f}\n')
tot_fn_occ = sum(v[1] for v in tree_stat.values())
tot_ann_occ = sum(v[2] for v in tree_stat.values())
summary['all_trees_fn_occurrences'] = tot_fn_occ
summary['all_trees_annotated_occurrences'] = tot_ann_occ
with open(os.path.join(OUT, 'summary.json'), 'w', encoding='utf-8') as f:
    json.dump(summary, f, ensure_ascii=False, indent=1)
print('tree totals: fn occ', tot_fn_occ, 'annotated', tot_ann_occ)
print('written to', OUT)
