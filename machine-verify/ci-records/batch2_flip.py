#!/usr/bin/env python3
"""Batch2 flip: reflect ci-records batch2 differ verdicts (PASS 207 +
EXC-ONLY 12 = 219 targets) into the Step-2 ledger. Reflection only;
no new proofs are issued.

Location rules (both precedented):
  - direct: ledger row with col0 == va and canon_file == unit
    (batch1 flip).
  - symbol-va: ledger row keyed by an index VA whose canon_symbol
    embeds the judged VA as FUN_<va>, with canon_file == unit
    (proofjudge VA-17 pattern; those rows are re-keyed to the symbol
    VA as part of the flip, cf. rollup G349:174 repair).
Rows already 合格 and rows classified 現代化層 are NOT flipped
(proofmass precedent for the modernization layer).

Usage:
  python3 batch2_flip.py locate   # dry run: classify all 219 targets
  python3 batch2_flip.py apply    # backup + flip + audit/manifest
"""
import collections, glob, json, os, shutil, sys

BASE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(BASE, '..', '..'))
CHUNKS = os.path.join(ROOT, 'audit', 'chunks')
VERIFY = os.path.join(BASE, 'batch2', 'verify')
BACKUP = os.path.join(BASE, 'batch2-flip-backup')
STATUS = os.path.join(ROOT, 'STEP2-STATUS.md')

RUNS = {  # stage-2 (record-producing) GitHub Actions runs, per BATCH2-REPORT §2
    'b01': 48719398540, 'b02': 48719415188, 'b03': 48719433249,
    'b04': 48719450479, 'b05': 48719466751, 'b06': 48719483720,
}

def load_targets():
    out = []
    for b in sorted(RUNS):
        with open(os.path.join(VERIFY, b, 'verdicts_tl.jsonl'), encoding='utf-8') as fh:
            for ln in fh:
                r = json.loads(ln)
                if r['verdict'] in ('PASS', 'EXC-ONLY'):
                    r['batch'] = b
                    out.append(r)
    return out

def load_ledger():
    files, rows = {}, []
    for path in sorted(glob.glob(os.path.join(CHUNKS, 'ledger-*.tsv'))):
        name = os.path.basename(path)
        with open(path, encoding='utf-8') as fh:
            lines = fh.read().splitlines()
        files[name] = lines
        for i, ln in enumerate(lines):
            if i == 0 and ln.startswith('va\t'):
                continue
            cols = ln.split('\t')
            if len(cols) < 5:
                continue
            rows.append((name, i + 1, cols))
    return files, rows

def classify(targets, rows):
    by_key = collections.defaultdict(list)    # (va, file) -> rows
    by_sym = collections.defaultdict(list)    # (file, symbol-va) -> rows
    for name, line, cols in rows:
        by_key[(cols[0], cols[2])].append((name, line, cols))
        sym = cols[1]
        if 'FUN_' in sym:
            tok = sym.split('FUN_', 1)[1][:8]
            if len(tok) == 8 and all(c in '0123456789abcdef' for c in tok):
                by_sym[(cols[2], tok)].append((name, line, cols))
    flip, already, modern, problems = [], [], [], []
    for t in targets:
        hits = by_key.get((t['va'], t['unit']), [])
        if len(hits) == 1:
            name, line, cols = hits[0]
            if cols[4] == '合格':
                already.append((t, name, line, cols, 'direct'))
            elif cols[4] == '現代化層':
                modern.append((t, name, line, cols, 'direct'))
            elif cols[4] == t['gt']:
                flip.append((t, name, line, cols, 'direct'))
            else:
                problems.append((t['va'], f"direct hit verdict {cols[4]!r}"))
            continue
        if len(hits) > 1:
            problems.append((t['va'], f'{len(hits)} direct hits'))
            continue
        hits = [h for h in by_sym.get((t['unit'], t['va']), [])
                if h[2][4] == t['gt']]
        if len(hits) == 1:
            name, line, cols = hits[0]
            flip.append((t, name, line, cols, 'symbol-va'))
        else:
            problems.append((t['va'], f'{len(hits)} symbol-va hits'))
    return flip, already, modern, problems

def main():
    mode = sys.argv[1]
    targets = load_targets()
    assert len(targets) == 219, len(targets)
    files, rows = load_ledger()
    flip, already, modern, problems = classify(targets, rows)
    cnt = lambda lst: collections.Counter(t['verdict'] for t, *_ in lst)
    print(f'targets 219 = flip {len(flip)} {dict(cnt(flip))} '
          f'(direct {sum(1 for *_, v in flip if v == "direct")}, '
          f'symbol-va {sum(1 for *_, v in flip if v == "symbol-va")})')
    print(f'  already-pass {len(already)} {dict(cnt(already))}: '
          f'{[t["va"] for t, *_ in already]}')
    print(f'  modernization-skip {len(modern)} {dict(cnt(modern))}: '
          f'{[t["va"] for t, *_ in modern]}')
    print(f'  problems {len(problems)}: {problems}')
    if problems or len(flip) + len(already) + len(modern) != 219:
        sys.exit(1)
    if mode == 'locate':
        return

    # --- apply ---
    os.makedirs(BACKUP, exist_ok=True)
    for name in sorted({n for _, n, _, _, _ in flip}):
        shutil.copy2(os.path.join(CHUNKS, name), os.path.join(BACKUP, name))
    shutil.copy2(STATUS, os.path.join(BACKUP, 'STEP2-STATUS.md'))

    audit, manifest = [], []
    by_file = collections.defaultdict(list)
    for t, name, line, cols, via in flip:
        by_file[name].append((line, t, cols, via))
    for name, items in by_file.items():
        lines = files[name]
        for line, t, cols, via in items:
            old_diff = cols[7] if len(cols) > 7 else ''
            run = RUNS[t['batch']]
            head = (f'EXECUTION-MATCH PROVEN 2026-12-11 (ci-records batch2 flip '
                    f'lane; canon records from GitHub Actions run {run}): ')
            tail = ' This supersedes the earlier no-port-counterpart audit text for this row.'
            if t['verdict'] == 'PASS':
                new_diff = (head + f"PASS: all {t['n_cases']} cases equal on every "
                            f'compared dimension (return/out64/events/arena writes/'
                            f'GB readbacks).' + tail)
            else:
                new_diff = (head + f'EXC-ONLY: all comparable cases equal on every '
                            f"compared dimension ({t['n_cases']} cases, "
                            f"{t['n_canon_exc']} canon-exception cases excluded: the "
                            f'original faults there and has no defined result, outside '
                            f'the match target).' + tail)
            new_cols = list(cols)
            while len(new_cols) < 8:
                new_cols.append('')
            old_key = new_cols[0]
            key_repaired = (via == 'symbol-va')
            if key_repaired:
                new_cols[0] = t['va']
            new_cols[4] = '合格'
            new_cols[7] = new_diff
            lines[line - 1] = '\t'.join(new_cols)
            audit.append({
                'va': t['va'], 'file': name, 'line': line,
                'old_key': old_key, 'new_key': t['va'] if key_repaired else old_key,
                'key_repaired': key_repaired,
                'old_verdict': t['gt'], 'new_verdict': '合格',
                'symbol': cols[1],
                'differ_evidence': {
                    'verdict': t['verdict'], 'n_cases': t['n_cases'],
                    'n_canon_exc': t['n_canon_exc'], 'diff_dims': t['diff_dims'],
                    'kind': t['kind'],
                    'source': (f'machine-verify/ci-records/batch2/verify/{t["batch"]}/'
                               f'verdicts_tl.jsonl (differ_tl.py over CI-produced canon '
                               f'records, GitHub Actions run {run}, 2026-12-11)'),
                },
            })
            manifest.append({
                'sample_va': t['va'], 'ledger_va': old_key, 'via': via,
                'key_repaired': key_repaired,
                'differ': t['verdict'], 'n_cases': t['n_cases'],
                'n_canon_exc': t['n_canon_exc'], 'chunk': name, 'line': line,
                'unit': t['unit'], 'old_difference': old_diff,
                'new_verdict': '合格', 'evidence_run': run, 'batch': t['batch'],
            })
        with open(os.path.join(CHUNKS, name), 'w', encoding='utf-8') as fh:
            fh.write('\n'.join(lines) + '\n')

    audit.sort(key=lambda a: (a['file'], a['line']))
    manifest.sort(key=lambda m: (m['chunk'], m['line']))
    with open(os.path.join(BASE, 'batch2_flip_audit.json'), 'w', encoding='utf-8') as fh:
        json.dump(audit, fh, ensure_ascii=False, indent=1)
    with open(os.path.join(BASE, 'batch2_flip_manifest.json'), 'w', encoding='utf-8') as fh:
        json.dump(manifest, fh, ensure_ascii=False, indent=1)
    # non-flipped targets, for the report
    extra = {
        'already_pass': [{'va': t['va'], 'differ': t['verdict'], 'chunk': n,
                          'line': l, 'unit': t['unit']} for t, n, l, _, _ in already],
        'modernization_skip': [{'va': t['va'], 'differ': t['verdict'], 'chunk': n,
                                'line': l, 'unit': t['unit']} for t, n, l, _, _ in modern],
    }
    with open(os.path.join(BASE, 'batch2_flip_skipped.json'), 'w', encoding='utf-8') as fh:
        json.dump(extra, fh, ensure_ascii=False, indent=1)
    print(f'flipped {len(audit)} rows; audit+manifest+skipped written; backup in {BACKUP}')

if __name__ == '__main__':
    main()
