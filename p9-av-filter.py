import json, re

base = '/home/hatch/workspace/openfallout3/phase0/'
idx = json.load(open(base + 'phase0_scda_index.json'))
scda = open(base + 'phase0_scda_blobs.bin', 'rb').read()
sctx = open(base + 'phase0_sctx_blobs.bin', 'rb').read()

AV = re.compile(rb'\b(getav|setav|modav|damageav|restoreav|getactorvalue|setactorvalue|modactorvalue)\b', re.I)

new_idx = []
new_scda = bytearray()
new_sctx = bytearray()
for e in idx:
    if e.get('sctx_off') is None or e.get('sctx_len') is None:
        continue
    text = sctx[e['sctx_off']:e['sctx_off'] + e['sctx_len']]
    if not AV.search(text):
        continue
    blob = scda[e['off']:e['off'] + e['len']]
    ne = dict(e)
    ne['off'] = len(new_scda)
    ne['len'] = len(blob)
    ne['sctx_off'] = len(new_sctx)
    ne['sctx_len'] = len(text)
    new_scda += blob
    new_sctx += text
    new_idx.append(ne)

json.dump(new_idx, open('/home/hatch/workspace/openfallout3/p9-av-index.json', 'w'))
open('/home/hatch/workspace/openfallout3/p9-av-scda.bin', 'wb').write(new_scda)
open('/home/hatch/workspace/openfallout3/p9-av-sctx.bin', 'wb').write(new_sctx)
print(f'kept {len(new_idx)} of {len(idx)} scripts; scda {len(new_scda)} B, sctx {len(new_sctx)} B')
