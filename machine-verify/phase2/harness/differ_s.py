#!/usr/bin/env python3
"""S-batch differ: compares canon driver results vs Rust port results for
the 19 static-initializer rows, dimension by dimension.

Dimensions:
- identity: setting name + default value bits agree
- vtbl (ca only): the setting object's class vtable VA agrees
- event shape: canon call sequence vs port event model
- cleanup: canon per-init atexit(cleanup fn) vs port cleanup registration

A row is FULL-MATCH only if every compared dimension agrees.
"""
import json
import re
import sys

rows = {r["va"]: r for r in json.load(open("s_rows.json"))}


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
    canon = {}
    canon.update(parse("results_canon_sca.txt"))
    canon.update(parse("results_canon_sf4.txt"))
    port = {}
    port.update(parse("results_port_sca.txt"))
    port.update(parse("results_port_sce.txt"))
    port.update(parse("results_port_sf4.txt"))

    verdicts = []
    for va, r in rows.items():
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
            dims["event_shape"] = kinds == ["ENSURE", "REGISTER(vtbl slot 1)", "ATEXIT"]
            # cleanup identity: canon atexit target stub name ends with cleanup fn
            stub = ""
            for idx, aux in c["evaux"].items():
                if "STUBNAME" in aux:
                    stub = aux["STUBNAME"]
            dims["cleanup_fn"] = r["cleanup"].split("@@")[0].lstrip("?") in stub
            dims["port_cleanup_removed"] = any(
                kind == "ATEXIT" and "removed=true" in rest
                for _i, kind, rest in p["ev"])
        elif r["unit"] == "f4":
            # canon: regfn event carries EVSTR (name) and a1 = value bits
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
            dims["port_cleanup"] = "batch" if any(
                kind == "CLEANUPMODEL" and "batch" in rest
                for _i, kind, rest in p["ev"]) else "per-init"
            dims["cleanup_shape_match"] = False  # canon per-init atexit vs port batch model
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
    # timing medians
    import statistics
    for label, src in (("canon", canon), ("port", port)):
        calls = [c["time"][0] for c in src.values() if c["time"]]
        cases = [c["time"][1] for c in src.values() if c["time"]]
        if calls:
            print("%s call_ns median=%d case_ns median=%d n=%d" % (
                label, statistics.median(calls), statistics.median(cases), len(calls)))


if __name__ == "__main__":
    main()
