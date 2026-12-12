import os, hashlib, sys
ROOT = os.path.expanduser('~/workspace/openfallout3/vm-drafts')
OUT = os.path.expanduser('~/workspace/openfallout3/machine-verify/phase1/census_work/files.tsv')
n = 0
with open(OUT, 'w', encoding='utf-8') as out:
    out.write('tree\trelpath\thash\tsize\n')
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in ('.git', 'target')]
        for fn in filenames:
            if not fn.endswith('.rs'):
                continue
            p = os.path.join(dirpath, fn)
            rel = os.path.relpath(p, ROOT)
            tree = rel.split(os.sep)[0]
            try:
                h = hashlib.sha256()
                sz = 0
                with open(p, 'rb') as f:
                    while True:
                        b = f.read(1 << 20)
                        if not b:
                            break
                        h.update(b); sz += len(b)
            except OSError as e:
                print('ERR', p, e, file=sys.stderr); continue
            out.write(f'{tree}\t{rel}\t{h.hexdigest()}\t{sz}\n')
            n += 1
            if n % 20000 == 0:
                print('scanned', n, flush=True)
print('done', n)
