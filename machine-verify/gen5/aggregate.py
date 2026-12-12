#!/usr/bin/env python3
"""Aggregate all gen5 measurement files into per-shape results.

Priority on duplicate VAs: m_fnv2 (final code) > m_* (final code
except fnv intrinsics) > patched.jsonl (intermediate code).
A row counts as 'unblocked' when it still fails but its new failure
re-classifies to a different shape than the original blocking shape
(the original call/identifier/dispatch obstacle is gone; the row now
fails on a downstream shape owned by another lane)."""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import classify  # noqa: E402

BASE = os.path.dirname(os.path.abspath(__file__))


def load(path, store):
    if not os.path.exists(path):
        return
    for line in open(path):
        r = json.loads(line)
        store[r["va"]] = r


def main():
    # population per shape
    pop = {}
    for line in open(classify.SRC):
        r = json.loads(line)
        if not r["ok"] and r["bucket"] in classify.MY:
            shape, detail = classify.shape_of(r)
            pop.setdefault(shape, []).append(r["va"])
    measured = {}
    load(os.path.join(BASE, "patched.jsonl"), measured)
    for f in ("m_lib.jsonl", "m_declonly.jsonl", "m_keyword.jsonl",
              "m_methodon.jsonl", "m_unknown.jsonl", "m_notfree.jsonl",
              "m_namedother.jsonl", "m_fieldlike.jsonl", "m_virtual.jsonl"):
        load(os.path.join(BASE, f), measured)
    load(os.path.join(BASE, "m_fnv2.jsonl"), measured)
    # shape lookup for measured rows (recompute from old reason)
    out = {}
    for shape, vas in sorted(pop.items()):
        rows = [measured[v] for v in vas if v in measured]
        ok = [r for r in rows if r["ok"]]
        unblocked = []
        for r in rows:
            if r["ok"]:
                continue
            reason = r.get("reason", "")
            if r["old_bucket"].startswith("仮想呼出"):
                # still blocked only if the failure is still the
                # virtual dispatch itself
                if "virtual" not in reason:
                    unblocked.append(r)
                continue
            if r["old_bucket"] == "未解決識別子":
                if not reason.startswith("unknown identifier"):
                    unblocked.append(r)
                continue
            if r["old_bucket"] == "未モデルメソッド呼出":
                if "method call on" not in reason:
                    unblocked.append(r)
                continue
            pseudo2 = {"bucket": r["old_bucket"], "reason": reason}
            new_shape, _d = classify.shape_of(pseudo2)
            if new_shape != shape:
                unblocked.append(r)
        out[shape] = {"pop": len(vas), "measured": len(rows),
                      "ok": len(ok), "unblocked": len(unblocked)}
        print("%-28s pop %4d  measured %4d  ok %4d  unblocked %4d"
              % (shape, len(vas), len(rows), len(ok), len(unblocked)))
    tot_pop = sum(v["pop"] for v in out.values())
    tot_m = sum(v["measured"] for v in out.values())
    tot_ok = sum(v["ok"] for v in out.values())
    tot_u = sum(v["unblocked"] for v in out.values())
    print("TOTAL pop %d measured %d ok %d unblocked %d"
          % (tot_pop, tot_m, tot_ok, tot_u))
    with open(os.path.join(BASE, "aggregate.json"), "w") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
