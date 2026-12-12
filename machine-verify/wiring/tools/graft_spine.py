#!/usr/bin/env python3
"""Spine graft generator: wiring tables + entry spine as a tree transform.

Modes:
  --emit DIR    Generate a standalone workspace containing the graft
                product: crates/fo3_spine (wiring tables from the UNION
                call graph, dispatch layer, entry spine, generated
                adapters) and crates/fo3_main (bin entry). Used to
                validate the generated code on its own.
  --apply TREE  Copy the generated crates into TREE/crates/ and register
                them in TREE's workspace Cargo.toml members. This is a
                pure file transformation of the target tree; it is the
                F-production step that grafts the spine onto a copy of
                the main tree. (Guard: refuses to apply to the reference
                clone at wiring/main-tree.)

Dispatch design: entry.rs calls dispatch::slot_<va> functions that carry
the decoded canon signature. A dispatch body forwards to the generated
adapter when one exists for that VA (signature-exact; see
tools/gen_adapters.py), and to the unwired placeholder otherwise. The
spine therefore runs the canon init/frame/shutdown order today, with
implementations lighting up VA by VA as adapters and implementations
arrive, without regenerating the spine's shape.

Canon addresses appear only as hex literals/comments; no decompiler
identifiers are emitted.
"""
import csv, os, re, shutil, struct, sys, collections

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
REF_TREE = os.path.realpath(f"{BASE}/main-tree")

def load_canon():
    funcs = {}
    with open(f"{BASE}/data/canon_functions.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            funcs[row["va"]] = row
    return funcs

def spine_vas(funcs):
    seq = []
    with open(f"{BASE}/data/entry_sequence.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            seq.append(row)
    def grab(phase):
        seen = []
        for r in seq:
            va = r["callee_va"]
            if r["phase"] == phase and va and va in funcs and va not in seen:
                seen.append(va)
        return seen
    return grab("pre_loop"), grab("post_loop")

def generatable_vas():
    path = f"{BASE}/auto/adapter_report.tsv"
    out = set()
    if os.path.exists(path):
        with open(path) as fh:
            for row in csv.DictReader(fh, delimiter="\t"):
                if row["generatable"] == "1":
                    out.add(row["va"])
    return out

def zero_of(ty):
    return {"bool": "false", "f32": "0.0", "f64": "0.0"}.get(ty, "0")

def slot_sig(row):
    """(params_str, ret, args_str) for the canon slot signature."""
    plist = row["params"].split(",") if row["params"] else []
    ps, args = [], []
    if row["kind"] == "instance":
        ps.append("this: usize")
        args.append("0")
    for i, t in enumerate(plist):
        ps.append(f"a{i}: {t}")
        args.append(zero_of(t))
    return ", ".join(ps), (row["ret"] or "()"), ", ".join(args)

def gen_spine_crate(root, funcs, init_vas, post_vas, gen_vas):
    src = os.path.join(root, "crates", "fo3_spine", "src")
    os.makedirs(src, exist_ok=True)
    open(os.path.join(root, "crates", "fo3_spine", "Cargo.toml"), "w").write(
        "[package]\nname = \"fo3_spine\"\nversion = \"0.0.0\"\nedition = \"2021\"\n")

    # wiring.rs: union-graph packed edges + spine tables
    edges = set()
    with open(f"{BASE}/data/canon_edges_union.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            edges.add((int(row["caller"], 16), int(row["callee"], 16)))
    edges = sorted(edges)
    blob = b"".join(struct.pack("<II", a, b) for a, b in edges)
    open(os.path.join(src, "call_edges.bin"), "wb").write(blob)
    with open(os.path.join(src, "wiring.rs"), "w") as fh:
        fh.write("//! Generated wiring tables (union call graph).\n")
        fh.write(f"/// Call edges (caller, callee) as packed little-endian u32 pairs: {len(edges)} edges.\n")
        fh.write("pub static CALL_EDGES_PACKED: &[u8] = include_bytes!(\"call_edges.bin\");\n\n")
        fh.write("pub fn call_edges() -> impl Iterator<Item = (u32, u32)> {\n")
        fh.write("    CALL_EDGES_PACKED.chunks_exact(8).map(|c| (\n")
        fh.write("        u32::from_le_bytes([c[0], c[1], c[2], c[3]]),\n")
        fh.write("        u32::from_le_bytes([c[4], c[5], c[6], c[7]]),\n")
        fh.write("    ))\n}\n\n")
        fh.write("/// Canon entry function (WinMain): 0x006ee300.\n")
        fh.write("pub const ENTRY_VA: u32 = 0x006ee300;\n")
        fh.write("/// Per-frame function on the globals object: 0x006edbe0.\n")
        fh.write("pub const FRAME_VA: u32 = 0x006edbe0;\n")
        fh.write("/// Window procedure: 0x006e5130.\n")
        fh.write("pub const WNDPROC_VA: u32 = 0x006e5130;\n\n")
        fh.write(f"/// Pre-loop initialization calls in canon order ({len(init_vas)} distinct).\n")
        fh.write("pub static INIT_SEQUENCE: &[u32] = &[" +
                 ", ".join(f"0x{v}" for v in init_vas) + "];\n\n")
        fh.write(f"/// Post-loop shutdown calls in canon order ({len(post_vas)} distinct).\n")
        fh.write("pub static SHUTDOWN_SEQUENCE: &[u32] = &[" +
                 ", ".join(f"0x{v}" for v in post_vas) + "];\n")

    open(os.path.join(src, "unwired.rs"), "w").write(
        "//! Placeholder body for canon slots whose judged implementation has\n"
        "//! not been connected yet. Panics if actually called.\n"
        "pub fn unwired<T>() -> T {\n"
        "    panic!(\"unwired canon slot\")\n"
        "}\n")

    # adapters + impls: copied from gen_adapters output, inner attributes
    # stripped (they are only valid at a crate root; lib.rs carries them).
    for name in ("adapters.rs", "impls.rs"):
        p = f"{BASE}/auto/adapters/{name}"
        text = open(p).read() if os.path.exists(p) else ""
        text = "\n".join(l for l in text.splitlines() if not l.startswith("#!["))
        open(os.path.join(src, name), "w").write(text + "\n")

    # dispatch.rs
    frame_va = "006edbe0"
    spine_all = list(dict.fromkeys(init_vas + post_vas + [frame_va]))
    dl = ["//! Dispatch layer: one function per spine VA with the decoded",
          "//! canon signature. Bodies forward to the generated adapter when",
          "//! one exists, and to the unwired placeholder otherwise.",
          "#![allow(dead_code)]", ""]
    if any(va in gen_vas for va in dict.fromkeys(init_vas + post_vas + ["006edbe0"])):
        dl.insert(4, "use crate::adapters;")
    n_adapt = 0
    for va in spine_all:
        row = funcs.get(va)
        dl.append(f"/// canon 0x{va}")
        if row is None or row["decode_ok"] != "1":
            dl.append(f"pub fn slot_{va}() {{ panic!(\"unwired canon slot (signature undecided)\") }}")
        else:
            ps, ret, _args = slot_sig(row)
            dl.append(f"pub fn slot_{va}({ps}) -> {ret} {{")
            if va in gen_vas:
                plist = row["params"].split(",") if row["params"] else []
                call_args = (["this"] if row["kind"] == "instance" else []) + \
                            [f"a{i}" for i in range(len(plist))]
                dl.append(f"    adapters::adapt_{va}({', '.join(call_args)})")
                n_adapt += 1
            else:
                dl.append("    crate::unwired::unwired()")
            dl.append("}")
        dl.append("")
    open(os.path.join(src, "dispatch.rs"), "w").write("\n".join(dl))

    # entry.rs
    def call_expr(va):
        row = funcs.get(va)
        if row is None or row["decode_ok"] != "1":
            return None
        _ps, _ret, args = slot_sig(row)
        return f"crate::dispatch::slot_{va}({args})"
    el = ["//! Entry spine, generated from the canon entry function (canon 0x006ee300).",
          "//! Initialization calls run in canon order, then the frame loop,",
          "//! then the shutdown calls in canon order, all through the dispatch layer.",
          "",
          "pub fn run() -> i32 {"]
    n_wired = n_commented = 0
    for va in init_vas:
        e = call_expr(va)
        if e:
            el.append(f"    let _ = {e};"); n_wired += 1
        else:
            el.append(f"    // not wired in spine: canon 0x{va} (signature undecided)")
            n_commented += 1
    el.append("    loop {")
    el.append(f"        let _ = {call_expr(frame_va)};")
    el.append("        // canon quit check: call to 0x005dc960 on the globals object.")
    el.append("        // That address has no independent function entry in the exe census")
    el.append("        // (it lies inside entry 0x005dc8d0), so the loop cannot wire it yet.")
    el.append("        if quit_requested() { break; }")
    el.append("    }")
    for va in post_vas:
        e = call_expr(va)
        if e:
            el.append(f"    let _ = {e};"); n_wired += 1
        else:
            el.append(f"    // not wired in spine: canon 0x{va} (signature undecided)")
            n_commented += 1
    el += ["    0", "}", "",
           "fn quit_requested() -> bool {",
           "    crate::unwired::unwired()",
           "}"]
    open(os.path.join(src, "entry.rs"), "w").write("\n".join(el) + "\n")

    open(os.path.join(src, "lib.rs"), "w").write(
        "//! Grafted wiring spine: canon wiring tables, dispatch, entry spine.\n"
        "#![allow(dead_code, unused_variables, non_snake_case)]\n"
        "pub mod adapters;\n"
        "pub mod dispatch;\n"
        "pub mod entry;\n"
        "pub mod impls;\n"
        "pub mod unwired;\n"
        "pub mod wiring;\n")
    return {"edges": len(edges), "spine_vas": len(spine_all),
            "spine_adapter_backed": n_adapt,
            "entry_wired": n_wired, "entry_commented": n_commented}

def gen_main_crate(root):
    src = os.path.join(root, "crates", "fo3_main", "src")
    os.makedirs(src, exist_ok=True)
    open(os.path.join(root, "crates", "fo3_main", "Cargo.toml"), "w").write(
        "[package]\nname = \"fo3_main\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n"
        "[dependencies]\nfo3_spine = { path = \"../fo3_spine\" }\n")
    open(os.path.join(src, "main.rs"), "w").write(
        "fn main() {\n    std::process::exit(fo3_spine::entry::run());\n}\n")

def emit(root):
    funcs = load_canon()
    init_vas, post_vas = spine_vas(funcs)
    gen_vas = generatable_vas()
    os.makedirs(root, exist_ok=True)
    stats = gen_spine_crate(root, funcs, init_vas, post_vas, gen_vas)
    gen_main_crate(root)
    open(os.path.join(root, "Cargo.toml"), "w").write(
        "[workspace]\nresolver = \"2\"\nmembers = [\n"
        "    \"crates/fo3_spine\",\n    \"crates/fo3_main\",\n]\n")
    print(f"emitted workspace at {root}: {stats}")
    return stats

def apply_tree(tree):
    tree_real = os.path.realpath(tree)
    if tree_real == REF_TREE:
        raise SystemExit("refusing to apply to the reference clone (wiring/main-tree)")
    tmp = f"{BASE}/auto/_graft_tmp"
    if os.path.exists(tmp):
        shutil.rmtree(tmp)
    emit(tmp)
    for crate in ("fo3_spine", "fo3_main"):
        dst = os.path.join(tree, "crates", crate)
        if os.path.exists(dst):
            shutil.rmtree(dst)
        shutil.copytree(os.path.join(tmp, "crates", crate), dst)
    cargo = open(os.path.join(tree, "Cargo.toml")).read()
    if "crates/fo3_spine" not in cargo:
        m = re.search(r"members\s*=\s*\[", cargo)
        if not m:
            raise SystemExit("workspace Cargo.toml has no members array")
        insert_at = m.end()
        cargo = (cargo[:insert_at] +
                 "\n    \"crates/fo3_spine\",\n    \"crates/fo3_main\"," +
                 cargo[insert_at:])
        open(os.path.join(tree, "Cargo.toml"), "w").write(cargo)
    shutil.rmtree(tmp)
    print(f"applied graft to {tree}: crates/fo3_spine + crates/fo3_main added, members registered")

if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--emit":
        emit(sys.argv[2])
    elif len(sys.argv) >= 3 and sys.argv[1] == "--apply":
        apply_tree(sys.argv[2])
    else:
        print(__doc__)
        sys.exit(2)
