#!/usr/bin/env python3
"""Authoritative ledger census for OpenFallout3 Step-2 (see CENSUS-REPORT.md).

RULE (the one authoritative counting rule, decided 2026-12-11):
  - Universe: every data row of audit/chunks/ledger-*.tsv (header line
    excluded; rows with fewer than 5 tab-separated columns are malformed
    and reported separately, never silently counted).
  - Unit of account: the ledger ROW. VA is NOT a unique key in this
    ledger by design: data rows carry VA '-' (7 distinct work items),
    and a small number of VAs legitimately appear on more than one row
    (per-file records, plus known mis-keyed rows tracked as defects).
    Never deduplicate by VA.
  - A row counts toward exactly the verdict string in column 5
    (index 4), matched exactly. No normalization, no alias merging:
    the literal label 'PASS' (element-standard spelling) is reported
    as its own line and is NOT folded into 合格.

Usage: python3 census.py [--chunks DIR]
Prints the full verdict distribution plus the headline figures:
PASS （合格）, remaining （関数がない未実装 + 関数あるが中身が違う）,
バグ修正済み.
"""
import argparse, collections, glob, os, sys

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--chunks', default=os.path.join(
        os.path.dirname(os.path.abspath(__file__)),
        '..', '..', 'audit', 'chunks'))
    args = ap.parse_args()
    chunks = os.path.normpath(args.chunks)

    verdicts = collections.Counter()
    malformed = []
    files = sorted(glob.glob(os.path.join(chunks, 'ledger-*.tsv')))
    for path in files:
        with open(path, encoding='utf-8') as fh:
            lines = fh.read().splitlines()
        for i, ln in enumerate(lines):
            if i == 0 and ln.startswith('va\t'):
                continue
            if not ln.strip():
                continue
            cols = ln.split('\t')
            if len(cols) < 5:
                malformed.append((os.path.basename(path), i + 1))
                continue
            verdicts[cols[4]] += 1

    total = sum(verdicts.values())
    print(f'chunk files: {len(files)}')
    print(f'counted rows: {total}')
    print(f'malformed rows (<5 cols, excluded): {len(malformed)}')
    print('verdict distribution:')
    for v, c in verdicts.most_common():
        print(f'  {c:6d}  {v}')
    pas = verdicts['合格']
    remaining = verdicts['関数がない未実装'] + verdicts['関数あるが中身が違う']
    print('--- headline (authoritative rule) ---')
    print(f'PASS （合格）: {pas}')
    print(f'残り （未実装 {verdicts["関数がない未実装"]} + 中身が違う '
          f'{verdicts["関数あるが中身が違う"]}): {remaining}')
    print(f'バグ修正済み: {verdicts["バグ修正済み"]}')
    return 0

if __name__ == '__main__':
    sys.exit(main())
