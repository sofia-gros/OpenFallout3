#!/usr/bin/env python3
"""Layer2 identity resolver for the generator's extern-struct conflict.

Determination rule (SAME) - all conditions required:
  1. Layout compatibility, strict form: the (field-name, type-repr)
     fields shared by both views concentrate on a single offset delta
     with zero anomalies and >=2 shared fields.
  2. Independent identity evidence: the two views share >=1 method
     name that is globally specific - it appears as a body method
     under <=3 distinct struct names in the typedb census.
  3. No hard contradiction: no field name declared in both views with
     different types at the same offset (after delta alignment).
  4. Size consistency: sizes are equal, or differ exactly by the
     delta (base-prefix view).

Anything else abstains (the generator keeps its current behaviour).
Verdicts are cached per (name, sigA, sigB) - identical view pairs
resolve identically across rows (anchor propagation across rows) -
and every consultation is appended to the log named by env
LAYER2_LOG (default ./layer2_decisions.jsonl in cwd).
"""
import collections
import json
import os

_SPEC = None
_CACHE = {}


def _specificity():
    global _SPEC
    if _SPEC is None:
        path = os.environ.get(
            "LAYER2_SPEC",
            os.path.expanduser(
                "~/workspace/openfallout3/machine-verify/layer2/"
                "method_specificity.json"))
        try:
            _SPEC = json.load(open(path))
        except Exception:
            _SPEC = {}
    return _SPEC


def _log(rec):
    path = os.environ.get("LAYER2_LOG", "layer2_decisions.jsonl")
    try:
        with open(path, "a") as f:
            f.write(json.dumps(rec) + "\n")
    except Exception:
        pass


def _sig(st):
    return (st.get("size"), st.get("align"), tuple(sorted(
        (f, repr(st["fields"][f]), st["offsets"][f])
        for f in st.get("fields", {}))))


def _method_names(st):
    m = st.get("methods") or {}
    try:
        return set(m.keys())
    except Exception:
        return set()


def decide(sname, cur, st2):
    """Return True only for a determination-grade SAME verdict."""
    key = (sname, _sig(cur), _sig(st2))
    if key in _CACHE:
        return _CACHE[key]
    verdict = False
    feats = {}
    try:
        verdict, feats = _decide(sname, cur, st2)
    except Exception as e:  # noqa: BLE001 - abstain on any surprise
        feats = {"error": "%s: %s" % (type(e).__name__, e)}
    _CACHE[key] = verdict
    _log({"struct": sname, "same": verdict, "feats": feats})
    return verdict


def _decide(sname, cur, st2):
    spec = _specificity()
    fa, fb = cur.get("fields", {}), st2.get("fields", {})
    oa, ob = cur.get("offsets", {}), st2.get("offsets", {})
    shared = [f for f in fa if f in fb and repr(fa[f]) == repr(fb[f])]
    feats = {"shared_fields": len(shared)}
    if len(shared) < 2:
        return False, feats
    deltas = collections.Counter(oa[f] - ob[f] for f in shared)
    if len(deltas) != 1:
        feats["deltas"] = dict(deltas)
        return False, feats
    (delta, _), = deltas.items()
    feats["delta"] = delta
    # hard contradiction: same name, different type, same aligned offset
    for f in fa:
        if f in fb and repr(fa[f]) != repr(fb[f]) \
                and oa.get(f) == ob.get(f, -10**9) + delta:
            feats["contradiction"] = f
            return False, feats
    # size consistency
    sa, sb = cur.get("size"), st2.get("size")
    feats["sizes"] = [sa, sb]
    if sa is not None and sb is not None \
            and not (sa == sb or abs(sa - sb) == abs(delta)):
        return False, feats
    # independent evidence: specific shared method name
    shared_m = _method_names(cur) & _method_names(st2)
    spec_m = [m for m in shared_m if spec.get(m, 99) <= 3]
    feats["shared_methods"] = sorted(shared_m)[:8]
    feats["specific_methods"] = sorted(spec_m)[:8]
    if not spec_m:
        return False, feats
    return True, feats
