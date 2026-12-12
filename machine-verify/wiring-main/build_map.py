#!/usr/bin/env python3
"""Build the fo3_main spine wiring map: for each spine VA, locate the part.

Sources (all measured artefacts of prior lanes):
- wiring/data/canon_functions.tsv      canon census (name/decode/signature)
- wiring/data/insertion_report.tsv     main-tree port impls extracted (821 VA)
- wiring/auto/adapter_report.tsv       adapter classification for those 821
- gen8 rerun vmrun results.jsonl       generated modules (stage == ok)
- ci-build tree fo3_generated mods     generated modules that compile (131)
- fo3_spine/src/entry.rs               which spine calls are commented out
"""
import csv, json, os, re, sys

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
OUT = os.path.join(BASE, "wiring-main", "wiring-map.tsv")

INIT = [0x00aa5e70, 0x00aa5d90, 0x00aa5dc0, 0x00aa5df0, 0x00aa5e20, 0x006e4c30, 0x004766a0, 0x007f92a0, 0x007f9140, 0x0089f850, 0x00ab5c60, 0x00476920, 0x00bfc3f0, 0x00b458d0, 0x004340c0, 0x00aa65e0, 0x00404eb0, 0x00432f70, 0x00829290, 0x006ecb50, 0x00539ff0, 0x004302c0, 0x00491390, 0x0043b7a0, 0x0048fee0, 0x0048fb40, 0x00bce1f0, 0x006e4be0, 0x00bccee0, 0x00bce5f0, 0x00bc8140, 0x00bc7cc0, 0x006e4e40, 0x006e9720, 0x00617ca0, 0x006e4240, 0x004a0370, 0x006eb130, 0x006eb0c0, 0x006e4170, 0x006e9ba0, 0x0061ab60, 0x0058ee80, 0x006e49d0, 0x005cc010, 0x006e5720, 0x006e2570, 0x007facb0, 0x006eb1a0, 0x00724a80, 0x005f1140, 0x0044f4b0, 0x00609220, 0x005e9ad0, 0x005e31d0, 0x00491a90, 0x00435fb0, 0x00772750, 0x0078cf20, 0x0043bbe0, 0x006e7db0, 0x006e80e0, 0x0061abe0, 0x00c24b70, 0x00bc8600, 0x0043cd60, 0x00619c40, 0x007f9d50, 0x007fb230, 0x00aa4b30]
FRAME = 0x006edbe0
SHUTDOWN = [0x0061aef0, 0x0061cfd0, 0x00af0de0, 0x0084c0d0, 0x00431ba0, 0x007241b0, 0x006e2360, 0x0048f980, 0x0048f9b0, 0x00619140, 0x006e4010, 0x00491e00, 0x0069d7d0, 0x006c3990, 0x006beb00, 0x0046b710, 0x0056a290, 0x0056ca20, 0x005e9ad0, 0x005e9a60, 0x006e4fd0, 0x0044f4b0, 0x00609300, 0x0058ef20, 0x007a91b0, 0x00bce1f0, 0x0059b5f0, 0x004c0cc0, 0x00405170, 0x006bd950, 0x00bccee0, 0x00491390, 0x00539fa0, 0x006e8670, 0x006e8740, 0x005cc090, 0x00829880, 0x00b458f0, 0x0048fb40, 0x004340e0, 0x00ab5ca0, 0x004792a0, 0x00bfc650, 0x0089f910, 0x006ef370, 0x006a0250, 0x006ef260]
ENTRY = 0x006ee300
WNDPROC = 0x006e5130
QUIT_CHECK = 0x005dc960  # inside entry 0x005dc8d0; no independent census entry

def h(v): return "%08x" % v

# canon census
canon = {}
with open(os.path.join(BASE, "wiring/data/canon_functions.tsv")) as f:
    for row in csv.DictReader(f, delimiter="\t"):
        canon[row["va"]] = row

# main-tree insertions
ins = {}
with open(os.path.join(BASE, "wiring/data/insertion_report.tsv")) as f:
    for row in csv.DictReader(f, delimiter="\t"):
        ins[row["va"]] = row

# adapter classification
adp = {}
with open(os.path.join(BASE, "wiring/auto/adapter_report.tsv")) as f:
    for row in csv.DictReader(f, delimiter="\t"):
        adp[row["va"]] = row

# generated modules (full rerun, stage ok)
gen_ok = set()
with open(os.path.join(BASE, "gen8/rerun/vmrun/gen8/out/full/results.jsonl")) as f:
    for line in f:
        r = json.loads(line)
        if r.get("stage") == "ok":
            gen_ok.add(r["va"])

# generated modules that compile in the ci tree
ci_mods = set()
mods_dir = os.path.join(BASE, "ci-build/tree/crates/fo3_generated/src/mods")
for fn in os.listdir(mods_dir):
    m = re.match(r"m_([0-9a-f]{8})\.rs$", fn)
    if m:
        ci_mods.add(m.group(1))

# entry.rs commented-out (signature undecided) VAs
entry_src = open(os.path.join(BASE, "ci-build/tree/crates/fo3_spine/src/entry.rs")).read()
commented = set(re.findall(r"not wired in spine: canon 0x([0-9a-f]{8})", entry_src))

rows = []
def emit(phase, idx, va):
    k = h(va)
    c = canon.get(k, {})
    i = ins.get(k)
    a = adp.get(k)
    if i:
        part = "main"
        detail = "%s::%s" % (i["file"], i["fn"])
        aclass = a["class"] if a else i["class"]
        generatable = a["generatable"] if a else "?"
    elif k in gen_ok:
        part = "generated"
        detail = "gen8 module (Env harness form)" + ("; compiles in ci tree" if k in ci_mods else "")
        aclass = ""
        generatable = ""
    else:
        part = "missing"
        detail = ""
        aclass = ""
        generatable = ""
    rows.append({
        "phase": phase, "idx": idx, "va": k,
        "canon_name": c.get("proper_name") or c.get("src_name", ""),
        "canon_src": c.get("source", ""),
        "decode_ok": c.get("decode_ok", ""),
        "kind": c.get("kind", ""), "conv": c.get("conv", ""),
        "ret": c.get("ret", ""), "params": c.get("params", ""),
        "spine_call": "commented" if k in commented else "called",
        "part": part, "part_detail": detail,
        "adapter_class": aclass, "adapter_generatable": generatable,
        "port_sig": a["port_sig"] if a else "",
        "canon_sig": a["canon_sig"] if a else "",
    })

for i, va in enumerate(INIT): emit("init", i, va)
emit("frame", 0, FRAME)
for i, va in enumerate(SHUTDOWN): emit("shutdown", i, va)
emit("entry", 0, ENTRY)
emit("wndproc", 0, WNDPROC)
emit("quit_check", 0, QUIT_CHECK)

cols = ["phase", "idx", "va", "canon_name", "canon_src", "decode_ok", "kind", "conv",
        "ret", "params", "spine_call", "part", "part_detail", "adapter_class",
        "adapter_generatable", "port_sig", "canon_sig"]
with open(OUT, "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=cols, delimiter="\t")
    w.writeheader()
    for r in rows: w.writerow(r)

import collections
print("spine rows:", len(rows))
print("by part:", collections.Counter(r["part"] for r in rows))
spine = [r for r in rows if r["phase"] in ("init", "frame", "shutdown")]
print("spine-only by part:", collections.Counter(r["part"] for r in spine))
print("main-impl spine VAs:")
for r in spine:
    if r["part"] == "main":
        print(" ", r["phase"], r["va"], r["canon_name"], "|", r["part_detail"], "|", r["adapter_class"], "| gen:", r["adapter_generatable"])
print("generated spine VAs:")
for r in spine:
    if r["part"] == "generated":
        print(" ", r["phase"], r["va"], r["canon_name"], "|", r["part_detail"])
print("wrote", OUT)
