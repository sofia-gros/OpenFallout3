#!/usr/bin/env python3
"""Assemble the calibration Rust crate (calib/crate) from the frozen
snapshot's genharness + the regenerated row outputs.

Patches vs the snapshot crate:
  - env.rs: Arg gains a `d: u64` field (f64 case tokens); gb_hex helper.
  - main.rs: parse `f64:<hex>` case tokens.
  - gen_rows.rs: all 287 rows; each generated adapter gets a GB dump
    snippet (per-global readback) inserted before `io.fixture = ...`.
  - two hand-written adapters replace the generated ones:
    005b4fe0 (double param/return; emit_adapter's double reads are
    broken) and 00475140 (struct-by-value return modeled as a fixture
    offset; readback via out64).
"""
import json
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SNAP_HARNESS = os.path.join(HERE, "gsnap_gen2", "genharness")
REG = os.path.join(HERE, "regen_gen2")
CRATE = os.path.join(HERE, "crate")
SRC = os.path.join(CRATE, "src")

CUSTOM_ADAPTERS = {
    "005b4fe0": """pub fn run_005b4fe0(io: &mut Io, out: &mut String) {
    let mut env = Env::new();
    env.fixture = io.fixture.clone();
    env.next_local = LOCAL_REGION;
    let a0: f64 = f64::from_bits(io.args[0].d);
    let a1: f32 = f32::from_bits(io.args[1].u);
    let __r = g005b4fe0_fn_0(&mut env, a0, a1);
    out.push_str(&format!("RET eax=00000000 edx=00000000 f64={:016x}\\n", __r.to_bits()));
    io.fixture = env.fixture;
    for (i, (fmt, bits)) in env.prints.iter().enumerate() {
        out.push_str(&format!("EV {} - PRINT key=PRINT value={:016x}\\n", i, bits));
        out.push_str(&format!("EVSTR {} {}\\n", i, fmt));
    }
}
""",
    "00475140": """pub fn run_00475140(io: &mut Io, out: &mut String) {
    let mut env = Env::new();
    env.fixture = io.fixture.clone();
    env.cells.push(io.sets.get("DAT_00f4c704").cloned().unwrap_or_default());
    env.cells.push(io.sets.get("DAT_00f4c6ec").cloned().unwrap_or_default());
    env.next_local = LOCAL_REGION;
    let a0: u16 = io.args[0].u as u16;
    let __r = g00475140_fn_0(&mut env, a0);
    let __v = read_u64(&env.fixture, __r as usize);
    out.push_str(&format!("RET eax=00000000 edx=00000000 out64={:016x}\\n", __v));
    out.push_str(&format!("GB DAT_00f4c704 {}\\n", gb_hex(&env.cells[0], 4)));
    out.push_str(&format!("GB DAT_00f4c6ec {}\\n", gb_hex(&env.cells[1], 48)));
    io.fixture = env.fixture;
    for (i, (fmt, bits)) in env.prints.iter().enumerate() {
        out.push_str(&format!("EV {} - PRINT key=PRINT value={:016x}\\n", i, bits));
        out.push_str(&format!("EVSTR {} {}\\n", i, fmt));
    }
}
""",
}


# Rows whose generated Rust does not compile under the frozen
# snapshot's emitter output (measured with cargo on the PC, 2026-12-10):
#   E0384: body assigns to a parameter the emitter declared immutable
#   E0605: `Str::Global(..) as u32` — returning a pointer to a string
#          global is emitted as an invalid cast
# These rows are excluded from the crate (canon cases RETERR on the
# Rust side) and recorded as generator defects in the report.
EXCLUDE_COMPILE = {
    "0047ca30": "E0384", "0056fd20": "E0384", "00a6cd00": "E0384",
    "00ba11a0": "E0384", "00ba2d60": "E0384", "00cb9d50": "E0384",
    "00c1c2f0": "E0605", "00c24e90": "E0605", "00c31710": "E0605",
    "00c32e00": "E0605",
}


def main():
    analysis = {r["va"]: r for r in
                (json.loads(l) for l in open(os.path.join(HERE, "analysis.jsonl")))}
    meta = json.load(open(os.path.join(HERE, "casemeta.json")))
    if os.path.exists(CRATE):
        shutil.rmtree(CRATE)
    shutil.copytree(SNAP_HARNESS, CRATE)

    # ---- env.rs patches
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

    # ---- main.rs patches
    main_path = os.path.join(SRC, "main.rs")
    m = open(main_path).read()
    m = m.replace("""                if let Some(v) = t.strip_prefix("f32:") {""",
                  """                if let Some(v) = t.strip_prefix("f64:") {
                    a.kind = "f64".into();
                    a.d = u64::from_str_radix(v, 16).unwrap_or(0);
                    a.u = a.d as u32;
                } else if let Some(v) = t.strip_prefix("f32:") {""")
    open(main_path, "w").write(m)

    # ---- gen_rows.rs
    chunks = ["//! Generated reference implementations (calibration rows).",
              "//! Produced by machine-verify/gen (frozen snapshot gsnap_gen2).",
              "use crate::env::*;", ""]
    dispatch = ["pub fn run_row(va: &str, io: &mut Io, out: &mut String) -> bool {",
                "    match va {"]
    n_gb_fail = 0
    for va in sorted(analysis):
        if va in EXCLUDE_COMPILE:
            continue
        text = open(os.path.join(REG, va + ".rs")).read()
        chunks.append(text)
        if va in CUSTOM_ADAPTERS:
            chunks.append(CUSTOM_ADAPTERS[va])
        else:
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
        if va not in EXCLUDE_COMPILE:
            dispatch.append("        \"%s\" => { run_%s(io, out); true }" % (va, va))
    dispatch.append("        _ => false,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    open(os.path.join(SRC, "gen_rows.rs"), "w").write("\n".join(chunks) + "\n")
    print("crate assembled: rows=%d gb_anchor_fail=%d" % (len(analysis), n_gb_fail))


if __name__ == "__main__":
    main()
