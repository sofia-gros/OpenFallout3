#!/usr/bin/env python3
"""Stage 4: global fixed-point type resolution + identity classification.

Reads defs_parsed.jsonl (standalone parse of every distinct struct
definition) and defs_text.jsonl (the texts). Dependency-blocked
definitions are retried with the growing global seed of resolved
layouts until fixpoint. Each name is then classified:

  resolved_unique  all laid definitions agree on one layout
  resolved_merged  definitions are byte-compatible partial views,
                   merged to the unique maximal layout (gen.py rules)
  split            >=2 mutually incompatible layouts = same-name
                   different types; one identity per cluster
  decl_only        only method-only declaration views exist
  unresolved       parse_error / dep_blocked / absent / template_multi

Confidence: resolved_unique with every definition examined = 확정;
with unexamined definitions left, or any rule-based merge = inferred;
split identities have determined layouts but the name mapping itself
stays unresolved (unit-scoped evidence recorded per cluster).

Outputs: types.jsonl (identities), names.jsonl (per-name summary),
resolve_stats.json.
"""
import hashlib
import json
import os
import re
import signal
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.join(os.path.dirname(HERE), "gen8")
sys.path.insert(0, GEN8)

import decl  # noqa: E402
import gen  # noqa: E402  (reuse _layout_byte_compatible / superset rules)

CONF_DET = "確定"
CONF_INF = "推定"
CONF_UNR = "未解決"


def detype(x):
    if isinstance(x, list):
        return tuple(detype(e) for e in x)
    return x


def decl_layout(name, lr):
    return {"name": name,
            "fields": {f[0]: detype(f[2]) for f in lr["fields"]},
            "offsets": {f[0]: f[1] for f in lr["fields"]},
            "size": lr["size"], "extent": lr["extent"],
            "align": lr["align"], "methods": {}, "ctors": [],
            "has_bitfield": lr["has_bitfield"],
            "has_vtable": lr["has_vtable"], "bases": list(lr["bases"]),
            "base_offsets": dict(lr["base_offsets"]),
            "own_fields": list(lr["own_fields"])}


def template_prefix(tparams):
    if tparams is None:
        return ""
    parts = [p.strip() for p in tparams.split(",")]
    pnames = []
    for p in parts:
        mm = re.match(r"(?:class|typename)\s+([A-Za-z_]\w*)$", p)
        if not mm:
            return None
        pnames.append(mm.group(1))
    if len(pnames) != 1:
        return None
    return "struct %s { void* _dummy; };\n" % pnames[0]


class _ParseTimeout(Exception):
    pass


def _alarm_handler(signum, frame):
    raise _ParseTimeout()


signal.signal(signal.SIGALRM, _alarm_handler)
PARSE_TIMEOUT_SECS = 10
parse_timeouts = [0]


def parse_with_seed(rec_text, tparams, name, seed):
    prefix = template_prefix(tparams)
    if prefix is None:
        return None
    signal.setitimer(signal.ITIMER_REAL, PARSE_TIMEOUT_SECS)
    try:
        info = decl.parse_block(prefix + rec_text, seed_structs=seed)
    except _ParseTimeout:
        parse_timeouts[0] += 1
        return None
    except Exception:  # noqa: BLE001
        return None
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
    st = info.structs.get(name)
    if st is None or st.get("unresolved"):
        return None
    return st


def layout_record(st):
    fields = []
    for fname in st["fields"]:
        fields.append([fname, st["offsets"].get(fname),
                       [x for x in st["fields"][fname]]])
    # serialize type tuples to nested lists via repr-safe conversion
    def jt(t):
        if isinstance(t, tuple):
            return [jt(x) for x in t]
        return t
    fields = [[fn, off, jt(st["fields"][fn])]
              for fn, off, _ in fields]
    return {"size": st["size"], "align": st["align"],
            "extent": st.get("extent", st["size"]),
            "has_vtable": st["has_vtable"],
            "has_bitfield": st["has_bitfield"],
            "bases": list(st["bases"]),
            "base_offsets": st["base_offsets"],
            "own_fields": list(st["own_fields"]), "fields": fields}


def sig_of(entry):
    return {"ret": repr(entry["ret"]),
            "params": [repr(p[0]) for p in entry["params"]],
            "cc": entry.get("cc"), "virtual": bool(entry.get("virtual")),
            "static": bool(entry.get("static")),
            "body": entry.get("body_toks") is not None}


def layout_sig(lr):
    return repr((lr["size"], lr["align"], tuple(sorted(
        (f[0], repr(f[2]), -1 if f[1] is None else f[1])
        for f in lr["fields"]))))


def main():
    texts = {}
    for l in open(os.path.join(HERE, "defs_text.jsonl")):
        r = json.loads(l)
        texts[(r["name"], r["hash"])] = r
    all_names = set()
    defs = defaultdict(dict)  # name -> hash -> parsed rec
    for l in open(os.path.join(HERE, "defs_parsed.jsonl")):
        r = json.loads(l)
        defs[r["name"]][r["hash"]] = r
        all_names.add(r["name"])
    print("names", len(defs), flush=True)

    # dependency token sets for pending defs (over-approx: id tokens
    # of the definition text intersected with the global name set)
    dep_cache = {}

    def deps_of(name, h):
        key = (name, h)
        if key not in dep_cache:
            txt = texts[key]["text"]
            toks = set()
            try:
                for t in decl.lex(txt):
                    if t.kind == "id":
                        toks.add(t.text)
            except Exception:  # noqa: BLE001
                pass
            dep_cache[key] = (toks & all_names) - {name}
        return dep_cache[key]

    # per-name laid groups: sig -> [hashes]; representative layout rec
    def groups_of(name):
        groups = defaultdict(list)
        for h, r in defs[name].items():
            if r["status"] == "laid" and not r.get("no_fields"):
                groups[r["sig"]].append(h)
        return groups

    def rep_of(name, sig):
        hs = groups_of(name)[sig]
        best = None
        for h in hs:
            r = defs[name][h]
            score = sum(len(v) for v in r.get("methods", {}).values()) \
                + len(r.get("ctors", []))
            if best is None or score > best[0]:
                best = (score, r)
        return best[1]

    seedable = {}   # name -> serialized layout (representative)
    seed_decl = {}  # name -> decl-format layout

    def try_seedable(name):
        """Recompute whether name currently yields a seed layout."""
        groups = groups_of(name)
        if len(groups) == 1:
            sig = next(iter(groups))
            lr = rep_of(name, sig)["layout"]
            return lr
        if len(groups) >= 2:
            # superset merge test with current seed
            dgroups = {}
            for sig in groups:
                lr = rep_of(name, sig)["layout"]
                dgroups[sig] = [decl_layout(name, lr)]
            merged = gen._consensus_superset(dgroups, seed_decl)
            if merged is not None:
                # _consensus_superset returns the unique maximal
                # group's own layout: find the rep with same size and
                # the same (field, offset) set.
                mkeys = {(fn, merged["offsets"][fn])
                         for fn in merged["fields"]}
                for sig in groups:
                    lr = rep_of(name, sig)["layout"]
                    if lr["size"] == merged["size"] and \
                            {(f[0], f[1]) for f in lr["fields"]} == mkeys:
                        return lr
                return None
        return None

    def refresh_seed(name):
        lr = try_seedable(name)
        if lr is not None:
            seedable[name] = lr
            seed_decl[name] = decl_layout(name, lr)
            return True
        return False

    for name in sorted(defs):
        refresh_seed(name)
    print("initial seedable", len(seedable), flush=True)

    pending = [(n, h) for n in defs for h, r in defs[n].items()
               if r["status"] == "unresolved"]
    print("pending defs", len(pending), flush=True)

    def retry(name, h):
        r = defs[name][h]
        trec = texts[(name, h)]
        deps = deps_of(name, h)
        seed = {d: seed_decl[d] for d in deps if d in seed_decl}
        st = parse_with_seed(trec["text"], trec["tparams"], name, seed)
        if st is None:
            return False
        lr = layout_record(st)
        r["status"] = "laid"
        r["layout"] = lr
        r["sig"] = layout_sig(lr)
        r["no_fields"] = len(st["fields"]) == 0
        r["methods"] = {m: [sig_of(e)] for m, e in st["methods"].items()}
        r["ctors"] = [sig_of(e) for e in st["ctors"]]
        r["seed_deps"] = sorted(seed)
        r.pop("errors", None)
        return True

    # trigger-driven fixpoint
    dirty = set(seedable)
    rounds = 0
    while dirty and rounds < 60:
        rounds += 1
        nxt = set()
        cand = [(n, h) for (n, h) in pending
                if defs[n][h]["status"] == "unresolved"
                and deps_of(n, h) & dirty]
        print("round", rounds, "candidates", len(cand), flush=True)
        for i, (n, h) in enumerate(cand):
            if retry(n, h):
                if n not in seedable and refresh_seed(n):
                    nxt.add(n)
            if (i + 1) % 2000 == 0:
                print("  round", rounds, "progress", i + 1, "/",
                      len(cand), "seedable", len(seedable),
                      "timeouts", parse_timeouts[0], flush=True)
        dirty = nxt
        print("round", rounds, "done seedable", len(seedable),
              "timeouts", parse_timeouts[0], flush=True)
    # final sweep over everything still pending
    swept = 0
    rest = [(n, h) for (n, h) in pending
            if defs[n][h]["status"] == "unresolved"]
    print("final sweep over", len(rest), flush=True)
    for i, (n, h) in enumerate(rest):
        if retry(n, h):
            swept += 1
            refresh_seed(n)
        if (i + 1) % 2000 == 0:
            print("  sweep progress", i + 1, "/", len(rest),
                  "timeouts", parse_timeouts[0], flush=True)
    print("final sweep laid", swept, "seedable", len(seedable),
          "timeouts", parse_timeouts[0], flush=True)

    # ---- verification phase: a name seeded early can turn out to be
    # split once a dep-blocked definition of it lays out differently.
    # Recompute the seedable set from final groups; any seed layout
    # that changed invalidates retry-laid definitions that consumed
    # it, so re-parse those against the final seed until stable.
    changed = set()
    for n in list(seedable):
        lr = try_seedable(n)
        if lr is None or layout_sig(lr) != layout_sig(seedable[n]):
            changed.add(n)
            if lr is None:
                seedable.pop(n, None)
                seed_decl.pop(n, None)
            else:
                seedable[n] = lr
                seed_decl[n] = decl_layout(n, lr)
    print("seed layouts changed in verification:", len(changed),
          flush=True)
    for _round in range(5):
        if not changed:
            break
        nxt = set()
        for n in defs:
            for h, r in defs[n].items():
                if r["status"] == "laid" and r.get("seed_deps") \
                        and set(r["seed_deps"]) & changed:
                    old_sig = r["sig"]
                    if retry(n, h):
                        if r["sig"] != old_sig:
                            nxt.add(n)
                    else:
                        # no longer lays out under the final seed:
                        # revert to unresolved rather than keep a
                        # layout computed against a wrong seed
                        r["status"] = "unresolved"
                        for k in ("layout", "sig", "methods", "ctors",
                                  "seed_deps"):
                            r.pop(k, None)
                        nxt.add(n)
        # refresh seeds for affected names
        for n in nxt:
            lr = try_seedable(n)
            if lr is None:
                seedable.pop(n, None)
                seed_decl.pop(n, None)
            else:
                seedable[n] = lr
                seed_decl[n] = decl_layout(n, lr)
        changed = nxt
        print("verify round", _round, "changed", len(changed), flush=True)

    # ---------------- classification + identity emission ----------
    stats = {"names": 0, "status": defaultdict(int),
             "confidence": defaultdict(int), "identities": 0,
             "unresolved_reasons": defaultdict(int),
             "defs_total": 0, "defs_laid": 0, "defs_unexamined": 0}
    types_out = open(os.path.join(HERE, "types.jsonl"), "w")
    names_out = open(os.path.join(HERE, "names.jsonl"), "w")

    def emit_identity(name, iid, status, conf, lr, def_recs, extra=None):
        methods = {}
        ctors = []
        units = sorted({r["unit"] for r in def_recs})
        for r in def_recs:
            for m, sigs in (r.get("methods") or {}).items():
                slot = methods.setdefault(m, {"sigs": [], "units": set(),
                                              "body": False})
                for s in sigs:
                    key = (s["ret"], tuple(s["params"]), s["cc"],
                           s["virtual"], s["static"])
                    if key not in {(x["ret"], tuple(x["params"]), x["cc"],
                                    x["virtual"], x["static"])
                                   for x in slot["sigs"]}:
                        slot["sigs"].append(s)
                    slot["body"] = slot["body"] or s["body"]
                slot["units"].add(r["unit"])
            for c in (r.get("ctors") or []):
                ctors.append(c)
        rec = {"id": iid, "name": name, "status": status,
               "confidence": conf, "layout": lr, "units": units,
               "def_hashes": sorted(r["hash"] for r in def_recs),
               "methods": {m: {"sigs": v["sigs"],
                               "units": sorted(v["units"]),
                               "body": v["body"]}
                           for m, v in methods.items()},
               "n_ctors": len(ctors)}
        if extra:
            rec.update(extra)
        types_out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        stats["identities"] += 1
        return rec

    for name in sorted(defs):
        stats["names"] += 1
        dmap = defs[name]
        stats["defs_total"] += len(dmap)
        laid = [r for r in dmap.values() if r["status"] == "laid"]
        stats["defs_laid"] += len(laid)
        unexamined = [r for r in dmap.values()
                      if r["status"] in ("unresolved", "parse_exception",
                                         "absent", "template_skip")]
        stats["defs_unexamined"] += len(unexamined)
        groups = groups_of(name)
        nrec = {"name": name, "n_defs": len(dmap), "n_laid": len(laid),
                "n_unexamined": len(unexamined),
                "units": sorted({r["unit"] for r in dmap.values()})}
        if len(groups) == 1:
            sig = next(iter(groups))
            lr = rep_of(name, sig)["layout"]
            status = "resolved_unique"
            conf = CONF_DET if not unexamined else CONF_INF
            emit_identity(name, name, status, conf, lr, laid)
            nrec.update(status=status, confidence=conf,
                        identity_ids=[name])
        elif len(groups) >= 2:
            # cluster groups: merge byte-compatible partial views
            sigs = sorted(groups, key=lambda s: -rep_of(name, s)["layout"]["size"])
            clusters = []  # [{max_lr, sigs:[...]}]
            for sig in sigs:
                lr = rep_of(name, sig)["layout"]
                dl = decl_layout(name, lr)
                placed = False
                for cl in clusters:
                    cmax = decl_layout(name, cl["max_lr"])
                    if gen._layout_byte_compatible(dl, cmax, seed_decl):
                        cl["sigs"].append(sig)
                        placed = True
                        break
                    if gen._layout_byte_compatible(cmax, dl, seed_decl):
                        # candidate new max: all members must fit
                        ok = True
                        for s2 in cl["sigs"]:
                            l2 = decl_layout(name, rep_of(name, s2)["layout"])
                            if not gen._layout_byte_compatible(l2, dl,
                                                               seed_decl):
                                ok = False
                                break
                        if ok:
                            cl["sigs"].append(sig)
                            cl["max_lr"] = lr
                            placed = True
                            break
                if not placed:
                    clusters.append({"max_lr": lr, "sigs": [sig]})
            if len(clusters) == 1:
                status = "resolved_merged"
                conf = CONF_INF
                emit_identity(name, name, status, conf,
                              clusters[0]["max_lr"], laid)
                nrec.update(status=status, confidence=conf,
                            identity_ids=[name])
            else:
                status = "split"
                ids = []
                # no-fields declaration views: attribute by unit overlap
                nofield = [r for r in laid if r.get("no_fields")]
                for ci, cl in enumerate(clusters):
                    sigset = set(cl["sigs"])
                    crec = [r for r in laid
                            if not r.get("no_fields") and r["sig"] in sigset]
                    cunits = {r["unit"] for r in crec}
                    extra_recs = [r for r in nofield
                                  if r["unit"] in cunits]
                    h = hashlib.sha1(
                        repr(sorted(sigset)).encode()).hexdigest()[:8]
                    iid = "%s#%s" % (name, h)
                    ids.append(iid)
                    emit_identity(name, iid, "split", CONF_DET,
                                  cl["max_lr"], crec + extra_recs,
                                  {"cluster_units": sorted(cunits)})
                nrec.update(status=status, confidence=CONF_UNR,
                            identity_ids=ids)
        else:
            # no field-carrying layout at all
            statuses = {r["status"] for r in dmap.values()}
            if statuses == {"template_skip"}:
                reason = "template_multi"
            elif all(r["status"] == "absent" for r in dmap.values()):
                reason = "absent"
            elif laid and all(
                    r.get("no_fields") for r in laid) and all(
                    r["status"] in ("laid", "template_skip")
                    for r in dmap.values()):
                # every definition is a method-only declaration view
                # (or an unparseable template): no layout exists
                # anywhere in the canon texts for this name
                reason = "decl_only"
            else:
                blockers = set()
                for h, r in dmap.items():
                    if r["status"] == "unresolved":
                        blockers |= {d for d in deps_of(name, h)
                                     if d not in seedable}
                if blockers:
                    reason = "dep_blocked"
                    nrec["blockers"] = sorted(blockers)[:10]
                else:
                    reason = "parse_error"
                    errs = []
                    for r in dmap.values():
                        errs += r.get("errors") or []
                    if errs:
                        nrec["sample_errors"] = errs[:3]
            status = "unresolved"
            stats["unresolved_reasons"][reason] += 1
            nrec.update(status=status, confidence=CONF_UNR,
                        unresolved_reason=reason, identity_ids=[])
            if reason == "decl_only":
                # no layout anywhere, but the declaration views carry
                # method tables: emit a layout-less identity so method
                # ownership has something to attach to
                emit_identity(name, name, "decl_only", CONF_UNR, None,
                              laid)
                nrec["identity_ids"] = [name]
            if reason == "decl_only":
                nrec["status"] = "decl_only"
                stats["status"]["decl_only"] += 1
            else:
                stats["status"]["unresolved"] += 1
            names_out.write(json.dumps(nrec, ensure_ascii=False) + "\n")
            stats["confidence"][CONF_UNR] += 1
            continue
        stats["status"][nrec["status"]] += 1
        stats["confidence"][nrec["confidence"]] += 1
        names_out.write(json.dumps(nrec, ensure_ascii=False) + "\n")

    types_out.close()
    names_out.close()
    stats["status"] = dict(stats["status"])
    stats["confidence"] = dict(stats["confidence"])
    stats["unresolved_reasons"] = dict(stats["unresolved_reasons"])
    stats["parse_timeouts"] = parse_timeouts[0]
    with open(os.path.join(HERE, "resolve_stats.json"), "w") as f:
        json.dump(stats, f, indent=1, ensure_ascii=False)
    print(json.dumps(stats, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
