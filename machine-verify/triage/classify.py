#!/usr/bin/env python3
"""Difficulty classification for all 17,396 rows (triage lane).

Principle: difficulty is a property of the ROW (its syntax + the calibration
fidelity evidence for its constructs), not of any one tool's failure history.
gen2/gen7 failure buckets are used only where they name a construct of the
row itself (virtual dispatch, indirect call, ctor ambiguity); locate-stage
failures of older tools are NOT treated as row difficulty.

Rules, first match wins:
  S 特殊  : S1 va='-' (no attribution) / S2 no signature and no body extractable
  難      : H1 pointer/ref return (calib ptr-return match 14/36)
            H2 allocation (new/delete in body; calib allocation match 0/10)
            H3 ctor/dtor (calib: ctor unjudgeable, dtor 0/2)
            H4 pointer manipulation (reinterpret_cast in body; calib ptr-arith 23/42)
            H6 indirect call / ambiguous resolution (gen2 construct buckets)
  中      : M1 method (non-accessor) / M2 pointer or ref parameter
            M3 float/double types (x87 nuance; calib FP construct 47/58)
            M4 large body (> 6000 chars)
            M5 virtual dispatch only (gen5 vtable model exists and the rerun
               prefix generates these at 31.1%; fidelity at scale is unmeasured,
               so this subclass carries a watch flag inside 中, not the 難 track)
  易      : E1 free function, value/void return, no ptr param, no constructs above
            E2 accessor-like method (value/void return, no ptr param,
               body <= 400 chars, <= 4 calls, no constructs above)
"""
import json, os, collections

MV = os.path.expanduser('~/workspace/openfallout3/machine-verify')
feats = [json.loads(l) for l in open(os.path.join(MV, 'triage/features.jsonl'))]

HARD_BUCKETS = {'関数ポインタ/間接呼出', 'ctor多重定義の曖昧さ'}
VIRTUAL_BUCKET = '仮想呼出(ディスパッチ未対応)'

def classify(f):
    if f['va'] == '-':
        return 'S', 'S1_no_va'
    if f['kind'] == 'unknown' and not f.get('body_chars'):
        return 'S', 'S2_no_body'
    # hard
    if f['ret_class'] in ('ptr', 'ref'):
        return '難', 'H1_ptr_return'
    if f['kind'] in ('ctor', 'dtor'):
        return '難', 'H3_ctor_dtor'
    if f.get('has_new') or f.get('has_delete'):
        return '難', 'H2_alloc'
    if f.get('has_reinterpret'):
        return '難', 'H4_ptr_manip'
    if f.get('gen2_bucket') in HARD_BUCKETS:
        return '難', 'H6_indirect_ambig'
    # medium
    if f.get('has_vtbl_call') or f.get('gen2_bucket') == VIRTUAL_BUCKET:
        return '中', 'M5_virtual'
    if f.get('param_ptr') or f.get('param_ref'):
        return '中', 'M2_ptr_param'
    if f.get('has_float_type'):
        return '中', 'M3_fp'
    if (f.get('body_chars') or 0) > 6000:
        return '中', 'M4_large'
    if f['kind'] == 'method':
        # accessor-like methods fall through to easy
        if (f['ret_class'] in ('value', 'void')
                and (f.get('body_chars') or 99999) <= 400
                and (f.get('n_calls') or 999) <= 4):
            return '易', 'E2_accessor'
        return '中', 'M1_method'
    if f['kind'] == 'free' and f['ret_class'] in ('value', 'void'):
        return '易', 'E1_free'
    # unknown kind but body exists and nothing hard tripped: medium by default
    return '中', 'M0_unclassified_body'

out = []
for f in feats:
    cls, why = classify(f)
    out.append({'va': f['va'], 'unit': f['unit'], 'cls': cls, 'why': why,
                'kind': f['kind'], 'ret_class': f['ret_class']})
with open(os.path.join(MV, 'triage/classes.jsonl'), 'w') as fo:
    for o in out:
        fo.write(json.dumps(o, ensure_ascii=False) + '\n')

print('class counts:', collections.Counter(o['cls'] for o in out))
print('subclass counts:')
for k, v in sorted(collections.Counter(o['why'] for o in out).items()):
    print(f'  {k:22s} {v}')
