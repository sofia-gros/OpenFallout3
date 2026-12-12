#!/usr/bin/env python3
"""Judge GENERATED S-family implementations against canon execution.

Inputs:
  canon/out_sweep_ca.txt, canon/out_sweep_f4.txt   (driver2 canon execution,
                                                    production sweep run)
  results/results_gen_sweep_ca.txt, _f4.txt        (generated Rust harness)
  ../s_family_census.tsv                           (row universe + ledger gt)
  ../prod/sweep_manifest_{ca,f4}.tsv               (exe statics cross-check)
  gen_log.tsv                                      (generation outcomes)

Dimensions (per the 2026-12-10 adjudications):
  executed - both sides ran (canon: case present, no exception;
             generated: case present, registration observed)
  shape    - event sequence shape agrees
             ca: ENSURE -> REGISTER -> ATEXIT (exactly one atexit)
             f4: REGISTRAR -> ATEXIT (exactly one atexit)
  identity - ca: canon OBJ name/value == generated OBJ name/value
             f4: canon registrar (EVSTR name, a1 value) == generated
                 REGISTER name/value
  vtbl     - ca only: canon OBJ vtbl == generated OBJ vtbl
             (correspondence: the generated side emits the adapter token
              for the corresponding Setting class vtable)
  cleanup  - canon registered a per-initializer atexit (target observed
             in EVAUX STUBNAME) AND the generated cleanup removed exactly
             its own registration (ATEXIT removed=true)

For the 6 ca rows whose canon OBJ was unobserved in the sweep (cell
ambiguity), canon identity/vtbl are taken from the recovered exe statics
(recover7: cell identified from the canon source body; see report).
Row 0x00cb8d10 has no generated implementation -> unexecuted.

Output: sreplace_verdicts.tsv
"""
import csv
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# recovered canon statics for sweep-unobserved rows (recover7.py output,
# cell identified from the canon source thunk body, statics read from the
# original exe image; cross-confirmed by the canon runtime traces)
RECOVERED = {
    "0x00ca6b70": ("fDispTargetFactionRankBase", "3f800000", "00db3a94"),
    "0x00cab040": ("fCombatDetectionDialogueIdleMaxElapsedTime", "41200000", "00db3a94"),
    "0x00cb9cd0": ("fFatigueCastBase", "41700000", "00db3a94"),
    "0x00cbedd0": ("fFatigueCastBase", "41700000", "00db3a94"),
    "0x00cbaf90": ("iPCStartSpellSkillLevel", "0000001e", "00db3a94"),
    "0x00cbb050": ("iPCStartSpellSkillLevel", "0000001e", "00db3a94"),
}

REGISTRARS = ("00430ff0", "00575370", "0043b950", "004913e0")


def parse_canon(path):
    cases = {}
    cur = None
    row_va = None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            row_va = "0x" + line.split()[1].lower()
        elif line.startswith("CASE "):
            cur = {"va": row_va, "ev": [], "evstr": {}, "evaux": {},
                   "obj": None, "exc": False}
            cases[row_va] = cur
        elif cur is not None and line.startswith("RET "):
            if "exc=" in line and not line.rstrip().endswith("exc=00000000"):
                cur["exc"] = True
        elif cur is not None and line.startswith("EV "):
            m = re.match(r"EV (\d+) (\S+) (\S+)(.*)", line)
            if m:
                cur["ev"].append((int(m.group(1)), m.group(3), m.group(4)))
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
                cur["obj"] = {"vtbl": m.group(1), "value": m.group(2),
                              "name": m.group(3)}
    return cases


def parse_gen(path):
    cases = {}
    cur = None
    row_va = None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("ROW "):
            row_va = "0x" + line.split()[1].lower()
        elif line.startswith("CASE "):
            cur = {"va": row_va, "ev": [], "obj": None}
            cases[row_va] = cur
        elif cur is not None and line.startswith("EV "):
            m = re.match(r"EV (\d+) (\S+)(?: (.*))?$", line)
            if m:
                cur["ev"].append((int(m.group(1)), m.group(2), m.group(3) or ""))
        elif cur is not None and line.startswith("OBJ "):
            m = re.match(r"OBJ vtbl=([0-9a-f]+) value=([0-9a-f]+) name=(.*)", line)
            if m:
                cur["obj"] = {"vtbl": m.group(1), "value": m.group(2),
                              "name": m.group(3)}
    return cases


def canon_ca_kinds(c):
    kinds = []
    for _i, name, _rest in c["ev"]:
        base = name.split("@")[0].lstrip("?")
        if "00403080" in name:
            kinds.append("ENSURE")
        elif name.startswith("harness_vtbl_"):
            kinds.append("REGISTER")
        elif base == "_atexit":
            kinds.append("ATEXIT")
        else:
            kinds.append("OTHER:" + name)
    return kinds


def canon_f4_kinds(c):
    kinds = []
    for _i, name, _rest in c["ev"]:
        base = name.split("@")[0].lstrip("?")
        if any(r in name for r in REGISTRARS):
            kinds.append("REGISTRAR")
        elif base == "_atexit":
            kinds.append("ATEXIT")
        else:
            kinds.append("OTHER:" + name)
    return kinds


def canon_cleanup_name(c):
    for _idx, aux in c["evaux"].items():
        if "STUBNAME" in aux:
            return aux["STUBNAME"].split("@")[0].lstrip("?")
    return None


def main():
    census = {}
    with open(os.path.join(HERE, "..", "s_family_census.tsv")) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["category"] in ("ca", "f4"):
                census[r["va"]] = r
    genlog = {}
    with open(os.path.join(HERE, "gen_log.tsv")) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            genlog[r["va"]] = r
    draft = {}
    for fam in ("ca", "f4"):
        with open(os.path.join(HERE, "..", "sweep_verdicts_%s.tsv" % fam)) as f:
            for r in csv.DictReader(f, delimiter="\t"):
                draft[r["va"]] = r["verdict"]
    manifest = {}
    for fam in ("ca", "f4"):
        with open(os.path.join(HERE, "..", "prod",
                               "sweep_manifest_%s.tsv" % fam)) as f:
            for line in f:
                p = line.rstrip("\n").split("\t")
                if len(p) >= 8:
                    manifest[p[1]] = {"name": p[5], "value": p[6], "vtbl": p[7]}

    canon = {}
    canon.update(parse_canon(os.path.join(HERE, "canon", "out_sweep_ca.txt")))
    canon.update(parse_canon(os.path.join(HERE, "canon", "out_sweep_f4.txt")))
    gen = {}
    gen.update(parse_gen(os.path.join(HERE, "results", "results_gen_sweep_ca.txt")))
    gen.update(parse_gen(os.path.join(HERE, "results", "results_gen_sweep_f4.txt")))

    out = []
    for va in sorted(census):
        fam = census[va]["category"]
        gt = census[va]["verdict"]
        c = canon.get(va)
        g = gen.get(va)
        dims = {"executed": None, "shape": None, "identity": None,
                "vtbl": None, "cleanup": None}
        notes = []
        gen_ok = genlog.get(va, {}).get("gen") == "ok"
        if not gen_ok:
            out.append((va, fam, gt, draft.get(va, ""), "未実行", dims,
                        "生成失敗: " + genlog.get(va, {}).get("reason", "?")))
            continue
        if c is None:
            out.append((va, fam, gt, draft.get(va, ""), "未実行", dims,
                        "正典側ケースなし"))
            continue
        if g is None:
            out.append((va, fam, gt, draft.get(va, ""), "未実行", dims,
                        "生成側ケースなし"))
            continue
        gen_registered = any(k == "REGISTER" for _i, k, _r in g["ev"])
        dims["executed"] = (not c["exc"]) and gen_registered and \
            not any(k in ("NO-GENERATED-ROW", "NOT-REGISTERED")
                    for _i, k, _r in g["ev"])
        # ---- shape + cleanup (canon event sequence)
        if fam == "ca":
            kinds = canon_ca_kinds(c)
            gkinds = [k for _i, k, _r in g["ev"]]
            dims["shape"] = kinds == ["ENSURE", "REGISTER", "ATEXIT"] and \
                gkinds == ["ENSURE", "REGISTER", "ATEXIT"]
        else:
            kinds = canon_f4_kinds(c)
            gkinds = [k for _i, k, _r in g["ev"]]
            dims["shape"] = kinds == ["REGISTRAR", "ATEXIT"] and \
                gkinds == ["REGISTER", "ATEXIT"]
        cname = canon_cleanup_name(c)
        gen_removed = any(k == "ATEXIT" and "removed=true" in r
                          for _i, k, r in g["ev"])
        dims["cleanup"] = (kinds.count("ATEXIT") == 1 and cname is not None
                           and gen_removed)
        if cname:
            notes.append("canon-cleanup=" + cname)
        # ---- identity (+ vtbl for ca)
        if fam == "ca":
            obj_live = c["obj"] is not None and not (
                c["obj"]["vtbl"] == "00000000" and c["obj"]["value"] == "00000000"
                and c["obj"]["name"] == "")
            if va in RECOVERED:
                c_id = (RECOVERED[va][0], RECOVERED[va][1])
                c_vtbl = RECOVERED[va][2]
                notes.append("canon identity/vtbl recovered from exe statics "
                             "(source-named cell)")
                if obj_live and (c["obj"]["name"], c["obj"]["value"],
                                 c["obj"]["vtbl"]) != \
                        (RECOVERED[va][0], RECOVERED[va][1], RECOVERED[va][2]):
                    notes.append("WARN canon-OBJ != recovered statics")
            elif obj_live:
                c_id = (c["obj"]["name"], c["obj"]["value"])
                c_vtbl = c["obj"]["vtbl"]
                man = manifest.get(va)
                if man and (man["name"], man["value"], man["vtbl"]) != \
                        (c["obj"]["name"], c["obj"]["value"], c["obj"]["vtbl"]):
                    notes.append("WARN canon-OBJ != manifest statics")
            else:
                c_id = None
                c_vtbl = None
            if c_id is not None and g["obj"] is not None:
                dims["identity"] = c_id == (g["obj"]["name"], g["obj"]["value"])
                dims["vtbl"] = c_vtbl == g["obj"]["vtbl"]
        else:
            # canon identity = exe statics (manifest), cross-checked against
            # the executed trace: registrar a1 must equal the static value,
            # and EVSTR (emitted only by some registrars) must equal the
            # static name. Registrars FUN_0043b950 / FUN_004913e0 pass the
            # name by pointer and produce no EVSTR.
            trace_val = None
            trace_name = None
            for i, name, rest in c["ev"]:
                if any(r in name for r in REGISTRARS):
                    m = re.search(r"a1=([0-9a-f]+)", rest)
                    trace_val = m.group(1) if m else None
                    trace_name = c["evstr"].get(i)
            man = manifest.get(va)
            preg0 = None
            for _i, k, r in g["ev"]:
                if k == "REGISTER":
                    m0 = re.match(r"name=(\S+) value=([0-9a-f]+)", r)
                    if m0:
                        preg0 = (m0.group(1), m0.group(2))
            if man:
                c_id = (man["name"], man["value"])
                if trace_val is not None and trace_val != man["value"]:
                    notes.append("WARN canon-trace value != manifest statics")
                    if preg0 is not None and trace_val == preg0[1]:
                        notes.append(
                            "canon-trace value == generated value: both read "
                            "the value cell via the same VA mapping; the cell "
                            "lies in .data's zero-initialized tail (vsz>rawsz) "
                            "and the real exe file content is 00000000, which "
                            "is adopted as canon (binary wins)")
                if trace_name is not None and trace_name != man["name"]:
                    notes.append("WARN canon-trace name != manifest statics")
            elif trace_name is not None or trace_val is not None:
                c_id = (trace_name, trace_val)
            else:
                c_id = None
            preg = None
            for _i, k, r in g["ev"]:
                if k == "REGISTER":
                    m = re.match(r"name=(\S+) value=([0-9a-f]+)", r)
                    if m:
                        preg = (m.group(1), m.group(2))
            if c_id is not None and preg is not None:
                dims["identity"] = c_id == preg
            dims["vtbl"] = None  # not applicable for f4 (no OBJ readback)
        # ---- verdict (applicable dims only; f4 has no vtbl dim)
        appl_keys = ["executed", "shape", "identity", "cleanup"] + \
                    (["vtbl"] if fam == "ca" else [])
        applicable = [dims[k] for k in appl_keys]
        if dims["executed"] is not True:
            verdict = "未実行"
            notes.append("実行次元が未成立")
        elif any(v is None for v in applicable):
            verdict = "未実行"
            notes.append("未観測次元あり: " + ",".join(
                k for k in appl_keys if dims[k] is None))
        elif all(v is True for v in applicable):
            verdict = "一致"
        else:
            verdict = "不一致"
        out.append((va, fam, gt, draft.get(va, ""), verdict, dims,
                    "; ".join(notes)))

    with open(os.path.join(HERE, "sreplace_verdicts.tsv"), "w") as f:
        f.write("va\tfamily\tledger_gt\tdraft_verdict\tverdict\t"
                "executed\tshape\tidentity\tvtbl\tcleanup\tnotes\n")
        for va, fam, gt, dv, verdict, dims, notes in out:
            def b(v):
                return "" if v is None else ("True" if v else "False")
            f.write("\t".join([va, fam, gt, dv, verdict, b(dims["executed"]),
                               b(dims["shape"]), b(dims["identity"]),
                               b(dims["vtbl"]), b(dims["cleanup"]), notes]) + "\n")
    from collections import Counter
    print("total", len(out))
    print(Counter(v for _a, _b, _c, _d, v, _e, _f in out))
    print("by family/verdict:",
          Counter((fam, v) for _a, fam, _c, _d, v, _e, _f in out))
    fails = [(va, dims, notes) for va, _fa, _g, _d, v, dims, notes in out
             if v == "不一致"]
    for va, dims, notes in fails[:20]:
        print("DIFF", va, dims, notes)
    unex = [(va, notes) for va, _fa, _g, _d, v, _dims, notes in out
            if v == "未実行"]
    for va, notes in unex[:20]:
        print("UNEX", va, notes)


if __name__ == "__main__":
    main()
