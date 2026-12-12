#!/usr/bin/env python3
"""Calibration differ: canon (driver2_calib) vs generated Rust
(genharness) for the 287 regenerated general rows.

Comparison dimensions per case (pilot semantics, extended):
  RET f32/f64 bit-exact; RET out64 bit-exact (prim-pointee readback,
  and the struct-return row); RET eax by return class (u32 full /
  u16 low / u8 low / ptr correspondence / void,f32,f64,struct skip);
  canon exception = diff; event sequence (PRINT value bits + format
  string equality per adjudication; other stub calls and atexit
  registrations are events the generated side must also produce);
  fixture (arena) write runs byte-exact; GB global readbacks with the
  multi-copy written-copy selection rule.
Outputs verdicts.jsonl (per row) + prints the aggregate.
Usage: differ_calib.py <results_dir>   (canon results + results_rust.txt
+ cases_resolved/ are read from the calib tree / results_dir)
"""
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
META = json.load(open(os.path.join(HERE, "casemeta.json"), encoding="utf-8"))
GBT = json.load(open(os.path.join(HERE, "gb_tables.json")))

STRUCT_OUT64_MASK = {"00475140": 0x0000FFFFFFFFFFFF}

COMPILE_EXCLUDED = {
    "0047ca30": "E0384", "0056fd20": "E0384", "00a6cd00": "E0384",
    "00ba11a0": "E0384", "00ba2d60": "E0384", "00cb9d50": "E0384",
    "00c1c2f0": "E0605", "00c24e90": "E0605", "00c31710": "E0605",
    "00c32e00": "E0605",
}


def parse_results(path, side):
    """-> {case_id: record}; record: ret{}, exc, events[], wr{}, gb[],
    reterr, seterr (per row, attached later), va"""
    rows = {}
    cur = None
    va = None
    seterr_by_row = Counter()
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            va = line.split()[1]
        elif line.startswith("CASE "):
            m = re.match(r"CASE (\S+) target=(\S+) cw=(\S+)", line)
            cur = {"id": m.group(1), "target": m.group(2), "va": va,
                   "events": [], "wr": {}, "ret": {}, "exc": None,
                   "gb": [], "reterr": False, "evstr": {}, "evaux": {}}
            rows[cur["id"]] = cur
        elif cur is None:
            continue
        elif line.startswith("RETERR"):
            cur["reterr"] = True
        elif line.startswith("RET "):
            for kv in line[4:].split():
                k, _, v = kv.partition("=")
                cur["ret"][k] = v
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
            seterr_by_row[va] += 1
    for rec in rows.values():
        rec["seterr"] = seterr_by_row.get(rec["va"], 0)
    return rows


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
    """Byte equality with zero-tail equivalence (length differences
    are cell-allocation artifacts; extra bytes must be zero)."""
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
    cc, cv = ptr_class_canon(c)
    rc, rv = ptr_class_rust(r)
    if cc == "null" and rc == "null":
        return True
    if cc == "fix" and rc == "fix":
        return cv == rv
    if cc == "raw" and rc == "raw":
        return cv == rv
    if cc == "img" and rc == "raw":
        return rv == 0x400000 + cv  # rust VA vs canon RVA
    if cc == "raw" and rc == "local":
        return True  # canon stack address vs rust local-region offset
    return False


def case_sets(path):
    """case_id -> {sym: bytes} from a resolved case file."""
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


def compare_case(c, r, meta, gbtab, sets):
    diffs = []
    if c["reterr"]:
        return ["UNEXECUTED-canon-reterr"]
    if r is None:
        return ["UNEXECUTED-rust-missing"]
    if r["reterr"]:
        return ["UNEXECUTED-rust-reterr"]
    if c.get("exc"):
        # The canon call faulted: no return state exists to compare.
        return ["CANON-EXC %s" % c["exc"]]
    rc = meta["ret_class"]
    for field in ("f32", "f64"):
        if field in c["ret"] or field in r["ret"]:
            if c["ret"].get(field) != r["ret"].get(field):
                diffs.append("RET-%s canon=%s rust=%s" %
                             (field, c["ret"].get(field), r["ret"].get(field)))
    if rc == "struct" or meta["out64_args"]:
        cv, rv = c["ret"].get("out64"), r["ret"].get("out64")
        if rc == "struct" and cv is not None and rv is not None:
            # Only field bytes are value semantics; struct padding is
            # indeterminate in the compiled canon (00475140: decl is
            # {u32 @0, u16 @4} in an 8-byte struct -> bytes 6-7 pad).
            mask = STRUCT_OUT64_MASK.get(c["va"], 0xFFFFFFFFFFFFFFFF)
            if int(cv, 16) & mask != int(rv, 16) & mask:
                diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
        elif cv != rv:
            diffs.append("RET-out64 canon=%s rust=%s" % (cv, rv))
    if rc in ("u32", "u16", "u8"):
        mask = {"u32": 0xFFFFFFFF, "u16": 0xFFFF, "u8": 0xFF}[rc]
        ca = int(c["ret"].get("eax", "0"), 16) & mask
        ra = int(r["ret"].get("eax", "0"), 16) & mask
        if ca != ra:
            diffs.append("RET-eax canon=%08x rust=%08x" % (ca, ra))
    elif rc == "ptr":
        if not ptr_match(c["ret"].get("eax", "0"), r["ret"].get("eax", "0")):
            diffs.append("RET-ptr canon=%s(%s) rust=%s(%s)" %
                         (c["ret"].get("eax"), ptr_class_canon(c["ret"].get("eax", "0")),
                          r["ret"].get("eax"), ptr_class_rust(r["ret"].get("eax", "0"))))
    ce, re_ = canon_events(c), rust_events(r)
    if len(ce) != len(re_):
        diffs.append("EV-count canon=%d rust=%d" % (len(ce), len(re_)))
    else:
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
    if c["wr"] != r["wr"]:
        ck, rk = set(c["wr"]), set(r["wr"])
        diffs.append("WR-arena canon-runs=%s rust-runs=%s" %
                     (sorted(ck)[:6], sorted(rk)[:6]))
        for off in sorted(ck & rk):
            if c["wr"][off] != r["wr"][off]:
                diffs.append("WR-bytes off=%d canon=%s rust=%s" %
                             (off, c["wr"][off].hex(), r["wr"][off].hex()))
                break
    # GB readbacks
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
    return diffs


def main():
    results_dir = sys.argv[1]
    canon = {}
    for path in sorted(glob.glob(os.path.join(results_dir,
                                              "results_canon_*.txt"))):
        canon.update(parse_results(path, "canon"))
    rust = parse_results(os.path.join(results_dir, "results_rust.txt"),
                         "rust")
    sets = {}
    for path in sorted(glob.glob(os.path.join(HERE, "cases_resolved",
                                              "*.cases.txt"))):
        sets.update(case_sets(path))
    verdicts = {}
    for va, meta in META.items():
        ncases = meta["n_cases"]
        row_diffs = Counter()
        case_details = {}
        nunexec = 0
        for ci in range(ncases):
            cid = "%s_%d" % (va, ci)
            c = canon.get(cid)
            if c is None:
                nunexec += 1
                case_details[cid] = ["UNEXECUTED-canon-missing"]
                continue
            d = compare_case(c, rust.get(cid), meta, GBT.get(va, []),
                             sets.get(cid, {}))
            if d and d[0].startswith("UNEXECUTED"):
                nunexec += 1
            for x in d:
                row_diffs[x.split(" ")[0]] += 1
            if d:
                case_details[cid] = d
        if va in COMPILE_EXCLUDED:
            verdict = "UNEXECUTED-rust-compile-" + COMPILE_EXCLUDED[va]
        elif nunexec == ncases:
            verdict = "UNEXECUTED"
        elif row_diffs:
            verdict = "DIFF"
        else:
            verdict = "PASS"
        verdicts[va] = {"va": va, "unit": meta["unit"], "gt": meta["gt"],
                        "verdict": verdict, "n_cases": ncases,
                        "n_unexecuted": nunexec,
                        "diff_dims": dict(row_diffs),
                        "constructs": meta["constructs"],
                        "ret_class": meta["ret_class"],
                        "cases": case_details}
    with open(os.path.join(HERE, "verdicts.jsonl"), "w") as f:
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
