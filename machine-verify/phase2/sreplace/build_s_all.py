#!/usr/bin/env python3
"""Generate gen_s.rs for ALL S-family census rows (ca 1,305 + f4 422).

Uses a private copy of the pilot-era generator (gen_src/, copied unchanged
from machine-verify/gen) so the running method-expansion lane in gen/ is
not disturbed. Emits:
  genharness_s/src/gen_s.rs   - generated implementations + dispatch
  gen_log.tsv                 - per-row generation outcome
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "gen_src"))
import gen  # noqa: E402
from emit import GenFail  # noqa: E402
from extract import Image  # noqa: E402

CENSUS = os.path.join(HERE, "..", "s_family_census.tsv")
OUT_RS = os.path.join(HERE, "genharness_s", "src", "gen_s.rs")
LOG = os.path.join(HERE, "gen_log.tsv")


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
    n_ok = 0
    for r in rows:
        va0x = r["va"]                # 0x00ca0030
        va = va0x[2:].lower()         # 00ca0030
        unit = r["canon_file"]
        fam = r["category"]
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
    print("generated ok:", n_ok, "fail:", len(log) - n_ok)
    for row in log:
        if row[2] != "ok":
            print("FAIL", row)


if __name__ == "__main__":
    main()
