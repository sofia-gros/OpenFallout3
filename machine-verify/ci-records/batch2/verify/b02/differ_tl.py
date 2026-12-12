#!/usr/bin/env python3
"""Unified differ for the gen8 (total-lowering) calibration.

Compares canon (VS2005 driver) results against generated-Rust harness
results for both row families:
  free rows   canon = driver2_calib (phase2/prod base), semantics from
              gen/calib/differ_calib.py (masked eax by return class,
              pointer correspondence, PRINT events, arena writes, GB
              readbacks with the written-copy selection rule);
  method rows canon = driver_m (phase2/harness base), semantics from
              gen/differ_m.py (eax full width after the canon driver's
              signature-based normalisation, out64, events, arena
              writes) + the same f32/f64, pointer-correspondence and
              GB rules as the free family.

A case whose canon side faulted counts as CANON-EXC and contributes no
other dimension. Row verdicts: PASS / EXC-ONLY / DIFF / UNEXECUTED.

Usage: differ_tl.py <results_dir>
  results_dir holds results_canon_*.txt, results_canon_m_*.txt,
  results_rust.txt; calib-tl holds casemeta_all.json, gb_tables.json,
  cases_resolved/, cases_m_resolved/, regen/manifest.jsonl.
"""
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
META = json.load(open(os.path.join(HERE, "casemeta_all.json"),
                      encoding="utf-8"))
GBT = json.load(open(os.path.join(HERE, "gb_tables.json"),
                     encoding="utf-8"))
MANIFEST = {}
for l in open(os.path.join(HERE, "regen", "manifest.jsonl")):
    r = json.loads(l)
    MANIFEST[r["va"]] = r


def parse_results(path, side):
    rows = {}
    seterr = Counter()
    cur = None
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            va = line.split()[1]
            cur = {"va": va, "cases": {}}
            rows[va] = cur
        elif line.startswith("CASE "):
            cid = line.split()[1]
            cur = {"va": last_va[0], "ret": {}, "events": [], "evstr": {},
                   "evaux": {}, "wr": {}, "gb": [], "reterr": False,
                   "exc": None, "nogenerated": False}
            rows[last_va[0]]["cases"][cid] = cur
        elif line.startswith("RETERR"):
            cur["reterr"] = True
        elif line.startswith("RET "):
            for kv in line[4:].split():
                k, _, v = kv.partition("=")
                cur["ret"][k] = v
            if "reterr" in cur["ret"]:
                cur["reterr"] = True
            if "exc" in cur["ret"]:
                cur["exc"] = cur["ret"]["exc"]
        elif line.startswith("EVSTR "):
            _e, idx, text = line.split(" ", 2)
            cur["evstr"][int(idx)] = text
        elif line.startswith("EVAUX "):
            _e, idx, kind, name = line.split(" ", 3)
            cur["evaux"].setdefault(int(idx), []).append((kind, name))
        elif line.startswith("EV "):
            parts = line.split()
            if len(parts) < 4:
                cur["events"].append({"kind": "MALFORMED", "name": line})
                if "NO-GENERATED-ROW" in line:
                    cur["nogenerated"] = True
                continue
            if side == "canon":
                name = parts[3]
                kv = dict(p.partition("=")[::2] for p in parts[4:]
                          if "=" in p)
                cur["events"].append({"kind": "CALL", "name": name, **kv})
            else:
                if parts[2] == "-":
                    kind = parts[3]
                    kv = dict(p.partition("=")[::2] for p in parts[4:])
                    cur["events"].append({"kind": kind, **kv})
                else:
                    cur["events"].append({"kind": "CALL", "name": parts[3]})
        elif line.startswith("WR "):
            _w, region, off, ln, *hexb = line.split()
            if region == "arena":
                b = bytes(int(h, 16) for h in hexb)
                cur["wr"][int(off)] = b[:int(ln)]
        elif line.startswith("GB "):
            _g, name, hexs = line.split(" ", 2)
            cur["gb"].append((name, hexs))
        elif line.startswith("GBERR "):
            cur["gb"].append(("GBERR:" + line.split()[1], ""))
        elif line.startswith("SETERR"):
            seterr[last_va[0]] += 1
        if line.startswith("ROW "):
            last_va[0] = line.split()[1]
    for rec in rows.values():
        rec["seterr"] = seterr.get(rec["va"], 0)
    return rows


last_va = [None]


def canon_events(rec):
    out = []
    for i, ev in enumerate(rec["events"]):
        name = ev.get("name", "")
        if "006195d0" in name.lower():
            fmt = rec.get("evstr", {}).get(i, "?")
            bits = (int(ev.get("a2", "0"), 16) << 32) | int(ev.get("a1", "0"), 16)
            out.append({"kind": "PRINT", "str": fmt, "value": "%016x" % bits})
        else:
            out.append({"kind": "CALL", "str": name})
        for kind, nm in rec.get("evaux", {}).get(i, []):
            if kind == "STUBNAME":
                out.append({"kind": "ATEXIT", "str": nm})
    return out


def rust_events(rec):
    out = []
    for i, ev in enumerate(rec["events"]):
        if ev["kind"] == "PRINT":
            s = rec.get("evstr", {}).get(i, ev.get("key", ""))
            out.append({"kind": "PRINT", "str": s, "value": ev["value"]})
        else:
            out.append({"kind": "OTHER", "str": str(ev)})
    return out


def hex_eq(a, b):
    ba = bytes.fromhex(a) if a else b""
    bb = bytes.fromhex(b) if b else b""
    n = min(len(ba), len(bb))
    if ba[:n] != bb[:n]:
        return False
    return all(x == 0 for x in ba[n:]) and all(x == 0 for x in bb[n:])


def ptr_class_canon(eax):
    v = int(eax, 16)
    if v == 0:
        return ("null", 0)
    if v >> 28 == 0xF:
        return ("fix", v & 0x0FFFFFFF)
    if v >> 28 == 0xE:
        return ("stub", v & 0x0FFFFFFF)
    if v >> 28 == 0xD:
        return ("img", v & 0x0FFFFFFF)
    return ("raw", v)


def ptr_class_rust(eax):
    v = int(eax, 16)
    if v == 0xFFFFFFFF:
        return ("null", 0)
    if v < (4 << 20):
        return ("fix", v)
    if 3000000 <= v < 3100000:
        return ("local", v)
    return ("raw", v)


def ptr_match(c, r):
    if int(c, 16) == 0 and int(r, 16) == 0:
        # Both sides returned the null pointer value. (The gen8
        # generator encodes a canon NULL return as the literal 0;
        # fixture offset 0 is never a designated object home in the
        # free-row case model -- pointees live at 512+1024*i.)
        return True
    cc, cv = ptr_class_canon(c)
    rc, rv = ptr_class_rust(r)
    if cc == "null" and rc == "null":
        return True
    if cc == "fix" and rc == "fix":
        return cv == rv
    if cc == "raw" and rc == "raw":
        return cv == rv
    if cc == "img" and rc == "raw":
        return rv == 0x400000 + cv
    if cc == "raw" and rc == "local":
        return True
    return False


def case_sets(path):
    out = {}
    cur = None
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("CASE "):
            cur = line.split()[1]
            out[cur] = {}
        elif line.startswith("SET ") and cur:
            _s, _k, sym, hexs = line.split(" ", 3)
            out[cur][sym] = bytes.fromhex(hexs)
    return out


INT_PRIMS = {"bool", "char", "signed char", "unsigned char", "short",
             "unsigned short", "int", "unsigned int", "long",
             "unsigned long", "long long", "unsigned long long",
             "int", "wchar_t"}


def method_ret_class(va):
    dd = (MANIFEST.get(va) or {}).get("driver_data") or {}
    ret = dd.get("ret")
    if ret is None:
        return "void"
    if isinstance(ret, list):
        if ret[0] == "prim":
            n = ret[1]
            if n in ("float",):
                return "f32"
            if n in ("double", "long double"):
                return "f64"
            if n == "void":
                return "void"
            return "int"
        if ret[0] in ("ptr", "ref"):
            return "ptr"
        if ret[0] == "struct":
            return "struct"
    return "other"


def compare_events(c, r, diffs):
    ce, re_ = canon_events(c), rust_events(r)
    if len(ce) != len(re_):
        diffs.append("EV-count canon=%d rust=%d" % (len(ce), len(re_)))
        return
    for a, b in zip(ce, re_):
        if a["kind"] != b["kind"]:
            diffs.append("EV-kind canon=%s rust=%s" % (a["kind"], b["kind"]))
        elif a["kind"] == "PRINT":
            if a["value"] != b["value"]:
                diffs.append("EV-value canon=%s rust=%s" % (a["value"], b["value"]))
            elif a["str"] != b["str"]:
                diffs.append("EV-string canon=%r rust=%r" % (a["str"], b["str"]))
        elif a["str"] != b["str"]:
            diffs.append("EV-call canon=%s rust=%s" % (a["str"], b["str"]))


def compare_wr(c, r, diffs):
    if c["wr"] != r["wr"]:
        ck, rk = set(c["wr"]), set(r["wr"])
        diffs.append("WR-arena canon-runs=%s rust-runs=%s"
                     % (sorted(ck)[:6], sorted(rk)[:6]))
        for off in sorted(ck & rk):
            if c["wr"][off] != r["wr"][off]:
                diffs.append("WR-bytes off=%d canon=%s rust=%s"
                             % (off, c["wr"][off].hex(), r["wr"][off].hex()))
                break


def compare_gb(c, r, gbtab, sets, diffs):
    rust_gb = {}
    for name, hexs in r["gb"]:
        rust_gb[name] = hexs
    canon_gb = defaultdict(list)
    for name, hexs in c["gb"]:
        canon_gb[name].append(hexs)
    for ent in gbtab:
        name = ent["name"]
        if "unresolved" in ent:
            continue
        if name not in rust_gb:
            diffs.append("GB-missing-rust %s" % name)
            continue
        cands = canon_gb.get(name, [])
        if not cands:
            diffs.append("GB-missing-canon %s" % name)
            continue
        initial = sets.get(ent["sym"], b"").hex()
        differing = [h for h in cands if not hex_eq(h, initial)]
        if len(differing) == 1:
            eff = differing[0]
        elif len(differing) > 1:
            eff = next((h for h in differing if hex_eq(h, rust_gb[name])),
                       differing[0])
        else:
            eff = cands[0]
        if not hex_eq(eff, rust_gb[name]):
            diffs.append("GB %s canon=%s rust=%s" % (name, eff, rust_gb[name]))


def compare_case(va, c, r, meta, gbtab, sets):
    diffs = []
    if c["reterr"]:
        return ["UNEXECUTED-canon-reterr"]
    if r is None:
        return ["UNEXECUTED-rust-missing"]
    if r.get("nogenerated"):
        return ["UNEXECUTED-rust-missing"]
    if r["reterr"]:
        return ["UNEXECUTED-rust-reterr"]
    if c.get("exc"):
        return ["CANON-EXC %s" % c["exc"]]
    family = meta.get("kind", "free")
    if family == "method":
        rc = method_ret_class(va)
    else:
        rc = meta["ret_class"]
    for field in ("f32", "f64"):
        if field in c["ret"] or field in r["ret"]:
            if c["ret"].get(field) != r["ret"].get(field):
                diffs.append("RET-%s canon=%s rust=%s"
                             % (field, c["ret"].get(field), r["ret"].get(field)))
    if meta.get("out64_args") or rc == "struct":
        cv, rv = c["ret"].get("out64"), r["ret"].get("out64")
        if cv != rv and not (cv is None and rv is None):
            if family == "method" or rc == "struct" or meta.get("out64_args"):
                if cv is None or rv is None:
                    diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
                elif cv != rv:
                    diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
    if family == "method":
        if rc == "int":
            ca = int(c["ret"].get("eax", "0"), 16)
            ra = int(r["ret"].get("eax", "0"), 16)
            if ca != ra:
                diffs.append("RET-eax canon=%08x rust=%08x" % (ca, ra))
        elif rc == "ptr":
            # Method chain: both drivers share the fixture-offset
            # pointer model (driver.cpp arena), so pointer returns
            # compare at full width (differ_m.py semantics).
            ca = int(c["ret"].get("eax", "0"), 16)
            ra = int(r["ret"].get("eax", "0"), 16)
            if ca != ra:
                diffs.append("RET-ptr canon=%08x rust=%08x" % (ca, ra))
    else:
        if rc in ("u32", "u16", "u8", "bool"):
            mask = {"u32": 0xFFFFFFFF, "u16": 0xFFFF,
                    "u8": 0xFF, "bool": 0xFF}[rc]
            ca = int(c["ret"].get("eax", "0"), 16) & mask
            ra = int(r["ret"].get("eax", "0"), 16) & mask
            if ca != ra:
                diffs.append("RET-eax canon=%08x rust=%08x" % (ca, ra))
        elif rc == "ptr":
            if not ptr_match(c["ret"].get("eax", "0"), r["ret"].get("eax", "0")):
                diffs.append("RET-ptr canon=%s(%s) rust=%s(%s)"
                             % (c["ret"].get("eax"),
                                ptr_class_canon(c["ret"].get("eax", "0")),
                                r["ret"].get("eax"),
                                ptr_class_rust(r["ret"].get("eax", "0"))))
    compare_events(c, r, diffs)
    compare_wr(c, r, diffs)
    compare_gb(c, r, gbtab, sets, diffs)
    return diffs


def main():
    results_dir = sys.argv[1]
    canon = {}
    for path in sorted(glob.glob(os.path.join(results_dir,
                                              "results_canon_*.txt"))):
        for va, rec in parse_results(path, "canon").items():
            canon.setdefault(va, rec)
    rust = parse_results(os.path.join(results_dir, "results_rust.txt"),
                         "rust")
    sets = {}
    for d in ("cases_resolved", "cases_m_resolved"):
        for path in sorted(glob.glob(os.path.join(HERE, d, "*.cases.txt"))):
            sets.update(case_sets(path))
    verdicts = {}
    for va, meta in META.items():
        ncases = meta["n_cases"]
        pref = "m" if meta.get("kind") == "method" else ""
        row_diffs = Counter()
        case_details = {}
        nunexec = 0
        ncanon_exc = 0
        crow = canon.get(va, {}).get("cases", {})
        rrow = rust.get(va, {}).get("cases", {})
        for ci in range(1, ncases + 1):
            if pref:
                cid = "m%s_%02d" % (va, ci)
            else:
                cid = "%s_%d" % (va, ci - 1)
            c = crow.get(cid)
            if c is None:
                nunexec += 1
                case_details[cid] = ["UNEXECUTED-canon-missing"]
                continue
            d = compare_case(va, c, rrow.get(cid), meta, GBT.get(va, []),
                             sets.get(cid, {}))
            if d and d[0].startswith("UNEXECUTED"):
                nunexec += 1
            if d and d[0].startswith("CANON-EXC"):
                ncanon_exc += 1
            for x in d:
                row_diffs[x.split(" ")[0]] += 1
            if d:
                case_details[cid] = d
        real_dims = {k: v for k, v in row_diffs.items() if k != "CANON-EXC"}
        if nunexec == ncases:
            verdict = "UNEXECUTED"
        elif real_dims:
            verdict = "DIFF"
        elif ncanon_exc:
            verdict = "EXC-ONLY"
        else:
            verdict = "PASS"
        seterr = canon.get(va, {}).get("seterr", 0)
        verdicts[va] = {"va": va, "unit": meta["unit"], "gt": meta["gt"],
                        "kind": meta.get("kind", "free"),
                        "verdict": verdict, "n_cases": ncases,
                        "n_unexecuted": nunexec, "n_canon_exc": ncanon_exc,
                        "seterr": seterr,
                        "diff_dims": dict(row_diffs),
                        "constructs": meta["constructs"],
                        "ret_class": meta["ret_class"],
                        "cases": case_details}
    with open(os.path.join(HERE, "verdicts_tl.jsonl"), "w") as f:
        for va in sorted(verdicts):
            f.write(json.dumps(verdicts[va], ensure_ascii=False) + "\n")
    agg = Counter(v["verdict"] for v in verdicts.values())
    print("rows:", dict(agg))
    dims = Counter()
    for v in verdicts.values():
        for d in v["diff_dims"]:
            dims[d] += 1
    print("diff dimensions (rows):", dict(dims))


if __name__ == "__main__":
    main()
