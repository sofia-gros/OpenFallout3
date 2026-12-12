import gzip, shutil, os

pairs = [
    ('p9-av-idx.gz', 'p9-av-index.json'),
    ('p9-av-scda.gz', 'p9-av-scda.bin'),
    ('p9-av-sctx.gz', 'p9-av-sctx.bin'),
]
base = r'A:\Project\openfo3-re\staging'
for src, dst in pairs:
    sp = os.path.join(base, src)
    dp = os.path.join(base, dst)
    try:
        with gzip.open(sp, 'rb') as f_in, open(dp, 'wb') as f_out:
            shutil.copyfileobj(f_in, f_out)
        print(dst, os.path.getsize(dp))
    except Exception as e:
        print(dst, 'ERROR', e)
