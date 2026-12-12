#!/usr/bin/env python3
"""S-batch differ for GENERATED implementations.

Same dimensions as the pilot's differ_s.py, except cleanup_shape_match is
computed from the generated port's actual events (a per-init ATEXIT event
whose cleanup removed the registration) instead of being fixed False for
the old draft's known batch model.

Usage: differ_gen_s.py <canon_dir> <gen_results_dir>
Reads results_canon_sca.txt / results_canon_sf4.txt from <canon_dir> and
results_gen_sca.txt / results_gen_sf4.txt from <gen_results_dir>.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def parse(path):
    cases = {}
    cur = None
    row_va = None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            row_va = line.split()[1]
        elif line.startswith("CASE "):
            cur = {"va": row_va, "ev": [], "evstr": {}, "evaux": {},
                   "obj": None, "time": None}
            cases[row_va] = cur
        elif cur is not None and line.startswith("EV "):
            m = re.match(r"EV (\d+) (\S+) (.*)", line)
            if m:
                cur["ev"].append((int(m.group(1)), m.group(2), m.group(3)))
            else:
                m2 = re.match(r"EV (\d+) (\S+)$", line)
                if m2:
                    cur["ev"].append((int(m2.group(1)), m2.group(2), ""))
        elif cur is not None and line.startswith("EVSTR "):
            m = re.match(r"EVSTR (\d+) (.*)", line)
            if m:
                cur["evstr"][int(m.group(1))] = m.group(2)
        elif cur is not None and line.startswith("EVAUX "):
            m = re.match(r"EVAUX (\d+) (\S+) (.*)", line)
            if m:
                cur["evaux"].setdefault(int(m.group(1)), {})[m.group(2)] = m.group(3)
        elif cur is not None and line.startswith("OBJ "):
            m = re.match(r"OBJ vtbl=([0-9a-f]+) value=([0-9a-f]+) name=(.*)", line)
            if m:
                cur["obj"] = {"vtbl": m.group(1), "value": m.group(2), "name": m.group(3)}
        elif cur is not None and line.startswith("TIME "):
            m = re.search(r"call_ns=(\d+) case_ns=(\d+)", line)
            if m:
                cur["time"] = (int(m.group(1)), int(m.group(2)))
    return cases


def canon_ca_events(c):
    kinds = []
    for _i, _fid, rest in c["ev"]:
        name = rest.split(" ")[0]
        if "00403080" in name:
            kinds.append("ENSURE")
        elif name.startswith("harness_vtbl_"):
            kinds.append("REGISTER(vtbl slot %s)" % name.rsplit("_", 1)[1])
        elif name == "_atexit":
            kinds.append("ATEXIT")
        else:
            kinds.append("OTHER:" + name)
    return kinds


def main():
    canon_dir, gen_dir = sys.argv[1], sys.argv[2]
    rows = {r["va"]: r for r in json.load(open(os.path.join(
        os.path.dirname(os.path.abspath(__file__)), "..", "phase2", "harness", "s_rows.json")))}
    canon = {}
    canon.update(parse(os.path.join(canon_dir, "results_canon_sca.txt")))
    canon.update(parse(os.path.join(canon_dir, "results_canon_sf4.txt")))
    port = {}
    port.update(parse(os.path.join(gen_dir, "results_gen_sca.txt")))
    port.update(parse(os.path.join(gen_dir, "results_gen_sf4.txt")))

    verdicts = []
    for va, r in rows.items():
        if r["unit"] == "ce":
            continue
        c = canon.get(va)
        p = port.get(va)
        dims = {}
        if c is None:
            verdicts.append((va, r["unit"], "CANON-NOT-EXECUTED", dims))
            continue
        if p is None:
            verdicts.append((va, r["unit"], "PORT-MISSING", dims))
            continue
        if r["unit"] == "ca":
            dims["identity"] = (c["obj"] and p["obj"] and
                                c["obj"]["name"] == p["obj"]["name"] and
                                c["obj"]["value"] == p["obj"]["value"])
            dims["vtbl"] = c["obj"]["vtbl"] == p["obj"]["vtbl"]
            kinds = canon_ca_events(c)
            dims["canon_event_shape"] = kinds == ["ENSURE", "REGISTER(vtbl slot 1)", "ATEXIT"]
            stub = ""
            for idx, aux in c["evaux"].items():
                if "STUBNAME" in aux:
                    stub = aux["STUBNAME"]
            dims["cleanup_fn"] = r["cleanup"].split("@@")[0].lstrip("?") in stub
            dims["port_cleanup_removed"] = any(
                kind == "ATEXIT" and "removed=true" in rest
                for _i, kind, rest in p["ev"])
        elif r["unit"] == "f4":
            reg = None
            for i, _fid, rest in c["ev"]:
                nm = rest.split(" ")[0]
                if "00430ff0" in nm or "00575370" in nm:
                    m = re.search(r"a1=([0-9a-f]+)", rest)
                    reg = (c["evstr"].get(i), m.group(1) if m else None)
            preg = None
            for _i, kind, rest in p["ev"]:
                if kind != "REGISTER":
                    continue
                m = re.match(r"name=(\S+) value=([0-9a-f]+)", rest)
                if m:
                    preg = (m.group(1), m.group(2))
            dims["identity"] = reg is not None and reg == preg
            dims["canon_atexit"] = any(
                rest.split(" ")[0] == "_atexit" for _i, _f, rest in c["ev"])
            dims["cleanup_shape_match"] = any(
                kind == "ATEXIT" and "removed=true" in rest
                for _i, kind, rest in p["ev"])
        full = all(v is True for v in dims.values())
        verdicts.append((va, r["unit"], "FULL-MATCH" if full else "DIFF", dims))

    for va, unit, verdict, dims in verdicts:
        print("%s %-3s %-19s %s" % (va, unit, verdict,
              " ".join("%s=%s" % kv for kv in dims.items())))
    n_full = sum(1 for v in verdicts if v[2] == "FULL-MATCH")
    print("rows=%d full-match=%d diff=%d not-executed=%d" % (
        len(verdicts), n_full,
        sum(1 for v in verdicts if v[2] == "DIFF"),
        sum(1 for v in verdicts if v[2] == "CANON-NOT-EXECUTED")))


if __name__ == "__main__":
    main()
