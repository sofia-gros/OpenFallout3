import json, os, sys, time
G8 = '/home/hatch/workspace/openfallout3/machine-verify/gen8'
sys.path.insert(0, G8)
sys.path.insert(0, os.path.join(G8, 'work'))
import e2e
e2e._worker_init('cfg')
row = {'va': '006ee300', 'unit': 'src/f3staging/f3blk_006e0000_o2.cpp'}
t = time.time()
r = e2e.attempt(row, keep_module=True)
print('elapsed %.1fs' % (time.time() - t))
mod = r.pop('module', None)
print(json.dumps(r, ensure_ascii=False, indent=1)[:1200])
if mod:
    p = '/home/hatch/workspace/openfallout3/machine-verify/wiring-entry/gen8_attempt_006ee300.rs'
    open(p, 'w').write(mod)
    print('module bytes:', len(mod), '->', p)
