#!/usr/bin/env python3
"""Regenerate gen_s.rs for ALL S-family census rows using the PATCHED
extractor (gen_src_patched/ = sreplace/gen_src + fixed extract.py).
Mirrors phase2/sreplace/build_s_all.py exactly, only paths differ.
Also logs every VA read through Image per row, for the zero-tail
dependence census (task 3).
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "gen_src_patched"))
import gen  # noqa: E402
from emit import GenFail  # noqa: E402
import extract  # noqa: E402
from extract import Image  # noqa: E402

CENSUS = os.path.join(HERE, "..", "..", "phase2", "s_family_census.tsv")
OUT_RS = os.path.join(HERE, "regen", "gen_s.rs")
LOG = os.path.join(HERE, "regen", "gen_log.tsv")
READS = os.path.join(HERE, "regen", "reads.tsv")


def main():
    rows = []
    with open(CENSUS) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["category"] in ("ca", "f4"):
                rows.append(r)
    print("census rows:", len(rows))
    img = Image()
    chunks = ["//! Generated reference implementations (S family, full census).",
              "//! Produced by machine-verify/gen (pilot-era copy in sreplace/gen_src)",
              "//! from f3_decomp canon sources.",
              "use crate::senv::*;", ""]
    dispatch = ["pub fn run_generated(va: &str, env: &mut SEnv) -> Option<&'static str> {",
                "    match va {"]
    log = []
    reads_log = []
    n_ok = 0

    cur = {"va": None}
    orig_read = extract.Image.read

    def spy(self, va, n):
        if cur["va"] is not None:
            reads_log.append((cur["va"], va, n))
        return orig_read(self, va, n)

    extract.Image.read = spy
    try:
        for r in rows:
            va0x = r["va"]
            va = va0x[2:].lower()
            unit = r["canon_file"]
            fam = r["category"]
            cur["va"] = va0x
            try:
                kind, p = gen.try_s_template(unit, va, img)
                chunks.append(gen.emit_s_rust(va, kind, p))
                dispatch.append("        \"%s\" => { gen_init_%s(env); Some(%s) }"
                                % (va, va, gen.emit.rust_str_literal(p["name"])))
                log.append((va0x, fam, "ok", kind, ""))
                n_ok += 1
            except GenFail as e:
                log.append((va0x, fam, "fail", "", "GenFail: %s" % e))
            except Exception as e:  # noqa: BLE001
                log.append((va0x, fam, "fail", "", "EXC %s: %s" % (type(e).__name__, e)))
    finally:
        extract.Image.read = orig_read
    dispatch.append("        _ => None,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    os.makedirs(os.path.dirname(OUT_RS), exist_ok=True)
    open(OUT_RS, "w").write("\n".join(chunks) + "\n")
    with open(LOG, "w") as f:
        f.write("va\tfamily\tgen\tkind\treason\n")
        for row in log:
            f.write("\t".join(row) + "\n")
    with open(READS, "w") as f:
        f.write("row_va\tread_va\tlen\n")
        for rv, va, n in reads_log:
            f.write("%s\t%08x\t%d\n" % (rv, va, n))
    print("generated ok:", n_ok, "fail:", len(log) - n_ok)
    for row in log:
        if row[2] != "ok":
            print("FAIL", row)


if __name__ == "__main__":
    main()
