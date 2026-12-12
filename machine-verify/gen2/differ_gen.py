#!/usr/bin/env python3
"""F/Q differ for GENERATED implementations.

Identical comparison semantics to the pilot's differ.py (return values,
PRINT value bits, PRINT string equality, arena write diff). The only
difference is transport: the generated port carries the real format string
(which contains spaces) on an EVSTR line, resolved here the same way the
canon side's EVSTR is resolved. The pilot differ's space-split parsing
assumed space-free descriptive keys.
"""
import json
import re
import sys
from collections import defaultdict


def parse(path):
    rows = {}
    cur = None
    va = None
    truth = None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            _r, va, truth = line.split()
        elif line.startswith("CASE "):
            m = re.match(r"CASE (\S+) target=(\S+) cw=(\S+)", line)
            cur = {"id": m.group(1), "target": m.group(2), "cw": m.group(3),
                   "va": va, "truth": truth, "events": [], "wr": {},
                   "wr_regions": {}, "ret": {}, "exc": None}
            rows[cur["id"]] = cur
        elif line.startswith("RET "):
            for kv in line[4:].split():
                k, _, v = kv.partition("=")
                cur["ret"][k] = v
            if "exc" in cur["ret"]:
                cur["exc"] = cur["ret"]["exc"]
        elif line.startswith("EVSTR "):
            _e, idx, text = line.split(" ", 2)
            cur.setdefault("evstr", {})[int(idx)] = text
        elif line.startswith("EV "):
            parts = line.split()
            if parts[2] == "-":
                kind = parts[3]
                kv = dict(p.partition("=")[::2] for p in parts[4:])
                cur["events"].append({"kind": kind, **kv})
            else:
                name = parts[3]
                kv = dict(p.partition("=")[::2] for p in parts[4:] if "=" in p)
                cur["events"].append({"kind": "CALL", "name": name, **kv})
        elif line.startswith("WR "):
            _w, region, off, ln, *hexb = line.split()
            if region == "arena":
                b = bytes(int(h, 16) for h in hexb)
                cur["wr"][int(off)] = b[: int(ln)]
        elif line.startswith("WRSUM "):
            _w, region, total, runs = line.split()
            cur["wr_regions"][region] = int(total)
        elif line.startswith("TIME "):
            m = re.search(r"call_ns=(\d+) case_ns=(\d+)", line)
            cur["call_ns"] = int(m.group(1))
            cur["case_ns"] = int(m.group(2))
    return rows


def canon_events(rec):
    out = []
    for i, ev in enumerate(rec["events"]):
        name = ev.get("name", "")
        if "006195d0" in name.lower():
            fmt = rec.get("evstr", {}).get(i, "?")
            bits = (int(ev["a2"], 16) << 32) | int(ev["a1"], 16)
            out.append({"kind": "PRINT", "str": fmt, "value": "%016x" % bits})
        else:
            out.append({"kind": "CALL", "str": name})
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


def compare_case(c, r):
    diffs = []
    for field in ("f32", "out64"):
        if field in c["ret"] or field in r["ret"]:
            if c["ret"].get(field) != r["ret"].get(field):
                diffs.append("RET-%s canon=%s rust=%s" % (field, c["ret"].get(field), r["ret"].get(field)))
    if c["target"].startswith("Q"):
        ca = int(c["ret"].get("eax", "0"), 16) & 0xFF
        ra = int(r["ret"].get("eax", "0"), 16) & 0xFF
        if ca != ra:
            diffs.append("RET-al canon=%02x rust=%02x" % (ca, ra))
    if c.get("exc"):
        diffs.append("CANON-EXC %s" % c["exc"])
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
        diffs.append("WR-arena canon-runs=%s rust-runs=%s" % (sorted(ck), sorted(rk)))
        for off in sorted(ck & rk):
            if c["wr"][off] != r["wr"][off]:
                diffs.append("WR-bytes off=%d canon=%s rust=%s" % (off, c["wr"][off].hex(), r["wr"][off].hex()))
    return diffs


def main():
    pairs = [(sys.argv[i], sys.argv[i + 1]) for i in range(1, len(sys.argv), 2)]
    all_rows = {}
    gamecw = {}
    for cpath, rpath in pairs:
        canon, rust = parse(cpath), parse(rpath)
        for cid, c in canon.items():
            r = rust.get(cid)
            if r is None:
                print("MISSING rust case", cid)
                continue
            diffs = compare_case(c, r)
            va = c["va"]
            row = all_rows.setdefault(va, {"truth": c["truth"], "cases": 0, "match": 0, "diffs": []})
            grow = gamecw.setdefault(va, {"cases": 0, "match": 0})
            row["cases"] += 1
            if c["cw"] == "007f":
                grow["cases"] += 1
            if diffs:
                row["diffs"].extend("%s: %s" % (cid, d) for d in diffs)
            else:
                row["match"] += 1
                if c["cw"] == "007f":
                    grow["match"] += 1
    print(json.dumps({"rows": all_rows, "game_cw_007f": gamecw}, indent=1))


if __name__ == "__main__":
    main()
