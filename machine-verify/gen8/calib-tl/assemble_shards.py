#!/usr/bin/env python3
"""Assemble the calibration Rust harness as a sharded workspace.

Same row collection as assemble_tl.py (fn dedupe, GB adapter patch,
compile exclusions), but the generated rows are partitioned across
K lib crates (shard0..shardK-1) over a shared harness_core crate, so
no single rustc invocation has to swallow the whole ~300-fn crate
(the monolithic build was SIGKILLed under VM memory pressure).

Layout (calib-tl/crate2/):
  Cargo.toml     workspace
  core/          harness_core: env.rs (patched) + senv.rs
  shardK/        lib: fn blocks + adapters + run_row for its rows
  app/           genharness binary: main.rs (patched), gen_s.rs,
                 gen_rows.rs delegating to the shards
"""
import json
import os
import re
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
SNAP_HARNESS = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen5/genharness")
REG = os.path.join(HERE, "regen")
ROOT = os.path.join(HERE, "crate2")
K = 6

FN_SPLIT = re.compile(r"(?m)^pub fn ")


def split_fns(text):
    parts = FN_SPLIT.split(text)
    prelude = parts[0]
    fns = {}
    for p in parts[1:]:
        block = "pub fn " + p
        m = re.match(r"pub fn ([A-Za-z0-9_]+)", block)
        if m:
            fns[m.group(1)] = block
    return prelude, fns


def patched_env():
    env = open(os.path.join(SNAP_HARNESS, "src", "env.rs")).read()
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
    return env


def main():
    analysis = {}
    for l in open(os.path.join(HERE, "analysis.jsonl")):
        r = json.loads(l)
        analysis[r["va"]] = r
    meta = json.load(open(os.path.join(HERE, "casemeta_all.json")))
    excluded = {}
    excl_path = os.path.join(HERE, "excluded_compile.json")
    if os.path.exists(excl_path):
        excluded = json.load(open(excl_path))

    # ---- collect rows (identical policy to assemble_tl, except the
    # fn dedupe is per-shard: a callee block must exist in every shard
    # whose rows call it, so blocks are only deduped within a shard) ----
    emitted_global = {}
    conflicts = {}
    row_chunks = {}   # va -> (fn blocks in order, adapter text)
    for va in sorted(analysis):
        if va in excluded or va not in meta:
            continue
        if not analysis[va]["adapter_ok"]:
            continue
        text = open(os.path.join(REG, va + ".rs")).read()
        _pre, fns = split_fns(text)
        row_conflict = None
        for name, block in fns.items():
            if name in emitted_global and emitted_global[name] != block:
                row_conflict = name
                break
        if row_conflict:
            conflicts[va] = row_conflict
            continue
        for name, block in fns.items():
            emitted_global.setdefault(name, block)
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
            print("WARN no anchor for GB patch:", va)
        row_chunks[va] = (list(fns.values()), adapter)
    included = sorted(row_chunks)

    # ---- partition into shards (balance by chunk count) ----
    shards = [[] for _ in range(K)]
    weights = [0] * K
    for va in included:
        w = len(row_chunks[va][0]) + 1
        k = min(range(K), key=lambda i: weights[i])
        shards[k].append(va)
        weights[k] += w

    if os.path.exists(ROOT):
        shutil.rmtree(ROOT)
    os.makedirs(ROOT)
    members = ["core", "app"] + ["shard%d" % k for k in range(K)]
    with open(os.path.join(ROOT, "Cargo.toml"), "w") as f:
        f.write("[workspace]\nresolver = \"2\"\nmembers = [%s]\n"
                % ", ".join('"%s"' % m for m in members))

    # core
    core = os.path.join(ROOT, "core", "src")
    os.makedirs(core)
    with open(os.path.join(ROOT, "core", "Cargo.toml"), "w") as f:
        f.write('[package]\nname = "harness_core"\nversion = "0.1.0"\n'
                'edition = "2021"\n')
    with open(os.path.join(core, "lib.rs"), "w") as f:
        f.write("pub mod env;\npub mod senv;\n")
    with open(os.path.join(core, "env.rs"), "w") as f:
        f.write(patched_env())
    shutil.copy(os.path.join(SNAP_HARNESS, "src", "senv.rs"),
                os.path.join(core, "senv.rs"))

    # shards
    for k in range(K):
        sdir = os.path.join(ROOT, "shard%d" % k, "src")
        os.makedirs(sdir)
        with open(os.path.join(ROOT, "shard%d" % k, "Cargo.toml"),
                  "w") as f:
            f.write('[package]\nname = "shard%d"\nversion = "0.1.0"\n'
                    'edition = "2021"\n\n[dependencies]\n'
                    'harness_core = { path = "../core" }\n' % k)
        chunks = ["//! Generated reference implementations (shard %d)." % k,
                  "use harness_core::env::*;", ""]
        dispatch = ["pub fn run_row(va: &str, io: &mut Io, "
                    "out: &mut String) -> bool {",
                    "    match va {"]
        shard_emitted = set()
        for va in shards[k]:
            blocks, adapter = row_chunks[va]
            for block in blocks:
                name = re.match(r"pub fn ([A-Za-z0-9_]+)", block).group(1)
                if name not in shard_emitted:
                    shard_emitted.add(name)
                    chunks.append(block)
            chunks.append(adapter)
            dispatch.append('        "%s" => { run_%s(io, out); true }'
                            % (va, va))
        dispatch += ["        _ => false,", "    }", "}"]
        chunks.append("\n".join(dispatch))
        with open(os.path.join(sdir, "lib.rs"), "w") as f:
            f.write("\n".join(chunks) + "\n")

    # app
    app = os.path.join(ROOT, "app", "src")
    os.makedirs(app)
    deps = "\n".join('shard%d = { path = "../shard%d" }' % (k, k)
                     for k in range(K))
    with open(os.path.join(ROOT, "app", "Cargo.toml"), "w") as f:
        f.write('[package]\nname = "genharness"\nversion = "0.1.0"\n'
                'edition = "2021"\n\n[dependencies]\n'
                'harness_core = { path = "../core" }\n%s\n' % deps)
    m = open(os.path.join(SNAP_HARNESS, "src", "main.rs")).read()
    m = m.replace("""                if let Some(v) = t.strip_prefix("f32:") {""",
                  """                if let Some(v) = t.strip_prefix("f64:") {
                    a.kind = "f64".into();
                    a.d = u64::from_str_radix(v, 16).unwrap_or(0);
                    a.u = a.d as u32;
                } else if let Some(v) = t.strip_prefix("f32:") {""")
    m = m.replace("mod env;\nmod gen_rows;\nmod gen_s;\nmod senv;",
                  "mod gen_rows;\nmod gen_s;")
    m = m.replace("use env::{Arg, Io};", "use harness_core::env::{Arg, Io};")
    m = m.replace("use senv::SEnv;", "use harness_core::senv::SEnv;")
    m = m.replace("senv::SettingObject", "harness_core::senv::SettingObject")
    with open(os.path.join(app, "main.rs"), "w") as f:
        f.write(m)
    gs = open(os.path.join(SNAP_HARNESS, "src", "gen_s.rs")).read()
    gs = gs.replace("use crate::senv::*;", "use harness_core::senv::*;")
    gs = gs.replace("use crate::env::*;", "use harness_core::env::*;")
    with open(os.path.join(app, "gen_s.rs"), "w") as f:
        f.write(gs)
    gr = ["pub fn run_row(va: &str, io: &mut harness_core::env::Io, "
          "out: &mut String) -> bool {"]
    for k in range(K):
        gr.append("    if shard%d::run_row(va, io, out) { return true; }" % k)
    gr.append("    false")
    gr.append("}")
    with open(os.path.join(app, "gen_rows.rs"), "w") as f:
        f.write("\n".join(gr) + "\n")

    json.dump({"included": included, "conflicts": conflicts,
               "shards": {("shard%d" % k): shards[k] for k in range(K)}},
              open(os.path.join(HERE, "crate_rows.json"), "w"), indent=1)
    print("sharded crate assembled: rows=%d fns=%d conflicts=%d shards=%s"
          % (len(included), len(emitted_global), len(conflicts),
             [len(s) for s in shards]))


if __name__ == "__main__":
    main()
