#!/usr/bin/env python3
"""Assemble the calibration Rust crate (calib-tl/crate) from the frozen
genharness + the regenerated gen8 sample rows (free + method).

Adapted from gen/calib/assemble.py:
  - env.rs: Arg gains a `d: u64` field (f64 case tokens); gb_hex helper.
  - main.rs: parse `f64:<hex>` case tokens.
  - gen_rows.rs: all regen-ok rows with a generated adapter; each
    adapter gets a GB dump snippet (per-global readback) inserted
    before `io.fixture = ...`.
  - Module texts are split into top-level fn blocks; a fn name defined
    identically by several rows is emitted once. A fn name with two
    different bodies is an assembly conflict: the later row is dropped
    from the crate and recorded (it will judge as unexecuted).
"""
import json
import os
import re
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
SNAP_HARNESS = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen5/genharness")
REG = os.path.join(HERE, "regen")
CRATE = os.path.join(HERE, "crate")
SRC = os.path.join(CRATE, "src")

FN_SPLIT = re.compile(r"(?m)^pub fn ")


def split_fns(text):
    """Split module text into (prelude, {fn_name: block})."""
    parts = FN_SPLIT.split(text)
    prelude = parts[0]
    fns = {}
    for p in parts[1:]:
        block = "pub fn " + p
        m = re.match(r"pub fn ([A-Za-z0-9_]+)", block)
        if m:
            fns[m.group(1)] = block
    return prelude, fns


def main():
    analysis = {}
    for l in open(os.path.join(HERE, "analysis.jsonl")):
        r = json.loads(l)
        analysis[r["va"]] = r
    meta = json.load(open(os.path.join(HERE, "casemeta_all.json")))
    if os.path.exists(CRATE):
        shutil.rmtree(CRATE)
    shutil.copytree(SNAP_HARNESS, CRATE)

    env_path = os.path.join(SRC, "env.rs")
    env = open(env_path).read()
    env = env.replace("""pub struct Arg {
    pub kind: String,
    pub u: u32,
    pub i: i32,
}""", """pub struct Arg {
    pub kind: String,
    pub u: u32,
    pub i: i32,
    pub d: u64,
}""")
    env += """
pub fn gb_hex(bytes: &[u8], n: usize) -> String {
    let mut s = String::with_capacity(n * 2);
    for i in 0..n {
        let b = bytes.get(i).copied().unwrap_or(0);
        s.push_str(&format!("{:02x}", b));
    }
    s
}
"""
    open(env_path, "w").write(env)

    main_path = os.path.join(SRC, "main.rs")
    m = open(main_path).read()
    m = m.replace("""                if let Some(v) = t.strip_prefix("f32:") {""",
                  """                if let Some(v) = t.strip_prefix("f64:") {
                    a.kind = "f64".into();
                    a.d = u64::from_str_radix(v, 16).unwrap_or(0);
                    a.u = a.d as u32;
                } else if let Some(v) = t.strip_prefix("f32:") {""")
    open(main_path, "w").write(m)

    chunks = ["//! Generated reference implementations (gen8 calibration rows).",
              "//! Produced by machine-verify/gen8 (bundle code, PC full run).",
              "use crate::env::*;", ""]
    dispatch = ["pub fn run_row(va: &str, io: &mut Io, out: &mut String) -> bool {",
                "    match va {"]
    emitted = {}   # fn name -> block
    conflicts = {}
    included = []
    n_gb_fail = 0
    excl_path = os.path.join(HERE, "excluded_compile.json")
    excluded = {}
    if os.path.exists(excl_path):
        excluded = json.load(open(excl_path))
    for va in sorted(analysis):
        if va in excluded:
            continue  # generator defect: emitted code does not compile
        if va not in meta:
            continue  # row excluded upstream (screen / driver gates)
        if not analysis[va]["adapter_ok"]:
            continue
        text = open(os.path.join(REG, va + ".rs")).read()
        _pre, fns = split_fns(text)
        row_conflict = None
        for name, block in fns.items():
            if name in emitted and emitted[name] != block:
                row_conflict = name
                break
        if row_conflict:
            conflicts[va] = row_conflict
            continue
        for name, block in fns.items():
            if name not in emitted:
                emitted[name] = block
                chunks.append(block)
        adapter = open(os.path.join(REG, va + ".adapter.rs")).read()
        sizes = {g["name"]: g["size"] for g in meta[va]["used_globals"]}
        gb_lines = []
        for g in analysis[va]["used_globals"]:
            gb_lines.append(
                '    out.push_str(&format!("GB %s {}\\n", gb_hex(&env.cells[%d], %d)));'
                % (g["name"], g["idx"], sizes[g["name"]]))
        anchor = "    io.fixture = env.fixture;"
        if gb_lines and anchor in adapter:
            adapter = adapter.replace(anchor, "\n".join(gb_lines) +
                                      "\n" + anchor, 1)
        elif gb_lines:
            n_gb_fail += 1
            print("WARN no anchor for GB patch:", va)
        chunks.append(adapter)
        dispatch.append("        \"%s\" => { run_%s(io, out); true }" % (va, va))
        included.append(va)
    dispatch.append("        _ => false,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    open(os.path.join(SRC, "gen_rows.rs"), "w").write("\n".join(chunks) + "\n")
    json.dump({"included": included, "conflicts": conflicts},
              open(os.path.join(HERE, "crate_rows.json"), "w"), indent=1)
    print("crate assembled: rows=%d fns=%d conflicts=%d gb_anchor_fail=%d"
          % (len(included), len(emitted), len(conflicts), n_gb_fail))


if __name__ == "__main__":
    main()
