import gzip, shutil, os

src = r'A:\Project\openfo3-re\staging\p9-av-sctx2.gz'
dst = r'A:\Project\openfo3-re\staging\p9-av-sctx.bin'
with gzip.open(src, 'rb') as f_in, open(dst, 'wb') as f_out:
    shutil.copyfileobj(f_in, f_out)
print(dst, os.path.getsize(dst))
