#!/usr/bin/env python3
"""Generate gen_rows.rs (F/Q pilot rows) and gen_s.rs (S pilot rows)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen
from extract import Image

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(GEN_DIR, "genharness", "src")

FQ_ROWS = [
    ("src/f3staging/f3blk_00580000_o2.cpp", "00581a30"),
    ("src/f3staging/f3blk_00580000_o2.cpp", "00582720"),
    ("src/f3staging/f3blk_00500000_o2.cpp", "0050f530"),
    ("src/f3staging/f3blk_00500000_o2.cpp", "00512b00"),
    ("src/f3staging/f3blk_00500000_o2.cpp", "005122d0"),
    ("src/f3staging/f3blk_00500000_o2.cpp", "00512110"),
]
S_ROWS = [
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00caa980"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca8040"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca7050"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00caab00"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00cac840"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca7b60"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca4950"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca65d0"),
    ("src/f3staging/f3blk_00ca0000_o2.cpp", "00ca3870"),
    ("src/f3twins/f004_0.cpp", "00ceaea0"),
    ("src/f3twins/f004_0.cpp", "00ceaff0"),
    ("src/f3twins/f004_0.cpp", "00ce6a60"),
    ("src/f3twins/f004_0.cpp", "00c85df0"),
    ("src/f3twins/f004_0.cpp", "00c8c9c0"),
    ("src/f3twins/f004_0.cpp", "00cf2170"),
    ("src/f3twins/f004_0.cpp", "00ce4fc0"),
    ("src/f3twins/f004_0.cpp", "00c8efa0"),
    ("src/f3twins/f004_0.cpp", "00c9da50"),
]


def main():
    img = Image()
    # ---- F/Q rows
    chunks = ["//! Generated reference implementations (F/Q pilot rows).",
              "//! Produced by machine-verify/gen from f3_decomp canon sources.",
              "use crate::env::*;", ""]
    dispatch = ["pub fn run_row(va: &str, io: &mut Io, out: &mut String) -> bool {",
                "    match va {"]
    for unit, va in FQ_ROWS:
        text, em = gen.transpile_row(unit, va, img)
        info, fname = gen.get_block_for_row(unit, va)
        adapter = gen.emit_adapter(va, info, fname, em)
        chunks.append(text)
        chunks.append(adapter)
        dispatch.append("        \"%s\" => { run_%s(io, out); true }" % (va, va))
        print("FQ", va, "generated")
    dispatch.append("        _ => false,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    open(os.path.join(SRC, "gen_rows.rs"), "w").write("\n".join(chunks) + "\n")

    # ---- S rows
    chunks = ["//! Generated reference implementations (S pilot rows).",
              "//! Produced by machine-verify/gen from f3_decomp canon sources.",
              "use crate::senv::*;", ""]
    dispatch = ["pub fn run_generated(va: &str, env: &mut SEnv) -> Option<&'static str> {",
                "    match va {"]
    for unit, va in S_ROWS:
        kind, p = gen.try_s_template(unit, va, img)
        chunks.append(gen.emit_s_rust(va, kind, p))
        dispatch.append("        \"%s\" => { gen_init_%s(env); Some(%s) }"
                        % (va, va, gen.emit.rust_str_literal(p["name"])))
        print("S", va, kind, "generated")
    dispatch.append("        _ => None,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    open(os.path.join(SRC, "gen_s.rs"), "w").write("\n".join(chunks) + "\n")
    print("wrote gen_rows.rs / gen_s.rs")


if __name__ == "__main__":
    main()
