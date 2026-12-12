#!/usr/bin/env python3
"""Generate the exe skeleton crate from the extracted canon structure.

Inputs (data/): canon_functions.tsv, canon_edges.tsv, entry_sequence.tsv,
and optionally data/insertions/ (per-VA implementation bodies from the judged
main tree, produced by tools/extract_insertions.py).

Output: skeleton/ -- a standalone Rust crate:
  src/lib.rs            module tree mirroring the canon source tree
  src/<canon path>.rs   one module per canon source file, one slot per function
  src/unwired.rs        placeholder body
  src/wiring.rs         packed call-edge table + entry spine tables
  src/entry.rs          the WinMain spine (init order -> frame loop -> shutdown)
  src/main.rs           process entry
Slot bodies are stubs unless an insertion exists for that VA.
Canon addresses appear only as hex literals/comments; no decompiler
identifiers (FUN_/DAT_/Cls_ names) are emitted anywhere.
"""
import csv, os, re, struct, sys, collections

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
SKEL = sys.argv[1] if len(sys.argv) > 1 else f"{BASE}/skeleton"
KEYWORDS = {'as','break','const','continue','crate','else','enum','extern','false','fn','for','if','impl','in','let','loop','match','mod','move','mut','pub','ref','return','self','Self','static','struct','super','trait','true','type','unsafe','use','where','while','async','await','dyn','abstract','become','box','do','final','macro','override','priv','typeof','unsized','virtual','yield','try'}

def sanitize(comp):
    c = re.sub(r'[^A-Za-z0-9_]', '_', comp)
    if not c:
        c = 'm'
    if c[0].isdigit():
        c = 'm_' + c
    if c in KEYWORDS:
        c += '_'
    return c

def module_path(source):
    # src/fallout/misc/main.cpp -> ['fallout','misc','main']
    p = source
    if p.startswith('src/'):
        p = p[4:]
    p = re.sub(r'\.(cpp|c|h|hpp|inl)$', '', p)
    return [sanitize(c) for c in p.split('/')]

def zero_of(ty):
    return {'bool': 'false', 'f32': '0.0', 'f64': '0.0'}.get(ty, '0')

def main():
    funcs = []
    with open(f"{BASE}/data/canon_functions.tsv") as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            funcs.append(row)
    by_source = collections.defaultdict(list)
    va_row = {}
    for row in funcs:
        by_source[row['source']].append(row)
        va_row[row['va']] = row

    # insertions: va -> (rust_source_of_fn, sig_params, sig_ret)
    insertions = {}
    ins_dir = f"{BASE}/data/insertions"
    if os.path.isdir(ins_dir) and not os.environ.get('GEN_NO_INSERTIONS'):
        for name in os.listdir(ins_dir):
            if name.endswith('.rs'):
                va = name[:-3]
                insertions[va] = open(os.path.join(ins_dir, name)).read()

    os.makedirs(f"{SKEL}/src", exist_ok=True)
    # module tree bookkeeping: dir tuple -> {'files': {stem: source}, 'dirs': set()}
    tree = collections.defaultdict(lambda: {'files': {}, 'dirs': set()})
    modpath_of_source = {}
    used = {}
    for source in sorted(by_source):
        comps = module_path(source)
        key = tuple(comps)
        if key in used and used[key] != source:
            import zlib
            comps[-1] = comps[-1] + '_' + str(zlib.crc32(source.encode()) % 9973)
            key = tuple(comps)
        used[key] = source
        modpath_of_source[source] = comps
        for i in range(len(comps) - 1):
            tree[tuple(comps[:i])]['dirs'].add(comps[i])
        tree[tuple(comps[:-1])]['files'][comps[-1]] = source

    def write_mod_rs(dirkey):
        node = tree[dirkey]
        lines = []
        for d in sorted(node['dirs']):
            lines.append(f"pub mod {d};")
        for stem in sorted(node['files']):
            lines.append(f"pub mod {stem};")
        path = os.path.join(f"{SKEL}/src", *dirkey, "mod.rs") if dirkey else f"{SKEL}/src/lib.rs"
        os.makedirs(os.path.dirname(path), exist_ok=True)
        header = "" if dirkey else "// Generated skeleton crate root. Module tree mirrors the canon source tree.\n#![allow(dead_code, unused_variables, non_snake_case)]\npub mod entry;\npub mod unwired;\npub mod wiring;\n"
        open(path, 'w').write(header + "\n".join(lines) + "\n")

    for dirkey in list(tree.keys()):
        write_mod_rs(dirkey)

    # module files with slots
    n_slots = 0
    n_inserted = 0
    for source, rows in sorted(by_source.items()):
        comps = modpath_of_source[source]
        path = os.path.join(f"{SKEL}/src", *comps) + ".rs"
        os.makedirs(os.path.dirname(path), exist_ok=True)
        out = [f"// Generated skeleton module.",
               f"// Canon source file: {source}",
               f"// Each slot is the insertion point for the harness-judged implementation",
               f"// of one canon function. Canon addresses are given as hex literals.",
               ""]
        for row in sorted(rows, key=lambda r: r['va']):
            va = row['va']
            n_slots += 1
            doc = [f"/// canon 0x{va} size={row['size']}"]
            if row['kind']:
                doc.append(f"kind={row['kind']}")
            if row['conv']:
                doc.append(f"conv={row['conv']}")
            if row['proper_name']:
                doc.append(f"name={row['proper_name']}")
            if row['decode_ok'] != '1':
                doc.append("sig=UNDECODED")
            out.append(" ".join(doc))
            if va in insertions:
                out.append(insertions[va].rstrip())
                n_inserted += 1
                out.append("")
                continue
            params = []
            if row['decode_ok'] == '1':
                plist = row['params'].split(',') if row['params'] else []
                start = 0
                if row['kind'] == 'instance':
                    params.append("this: usize")
                    start = 0
                for i, t in enumerate(plist):
                    params.append(f"a{i}: {t}")
                ret = row['ret'] or '()'
            else:
                ret = '()'
            out.append(f"pub fn slot_{va}({', '.join(params)}) -> {ret} {{")
            out.append("    crate::unwired::unwired()")
            out.append("}")
            out.append("")
        open(path, 'w').write("\n".join(out))

    # unwired.rs
    open(f"{SKEL}/src/unwired.rs", 'w').write(
        "//! Placeholder body for canon slots whose judged implementation has\n"
        "//! not been inserted yet. Panics if actually called.\n"
        "pub fn unwired<T>() -> T {\n"
        "    panic!(\"unwired canon slot\")\n"
        "}\n")

    # wiring.rs: packed edges + entry tables
    edges = []
    with open(f"{BASE}/data/canon_edges.tsv") as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            edges.append((int(row['caller'], 16), int(row['callee'], 16)))
    edges.sort()
    blob = b''.join(struct.pack('<II', a, b) for a, b in edges)
    open(f"{SKEL}/src/call_edges.bin", 'wb').write(blob)

    seq = []
    with open(f"{BASE}/data/entry_sequence.tsv") as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            seq.append(row)
    def spine(phase):
        seen = []
        for r in seq:
            if r['phase'] == phase and r['callee_va'] and r['callee_va'] in va_row and r['callee_va'] not in seen:
                seen.append(r['callee_va'])
        return seen
    init_vas = spine('pre_loop')
    post_vas = spine('post_loop')
    frame_va = '006edbe0'
    with open(f"{SKEL}/src/wiring.rs", 'w') as fh:
        fh.write("//! Generated wiring tables.\n")
        fh.write(f"/// Declared call edges (caller, callee) as packed little-endian u32 pairs: {len(edges)} edges.\n")
        fh.write("pub static CALL_EDGES_PACKED: &[u8] = include_bytes!(\"call_edges.bin\");\n\n")
        fh.write("pub fn call_edges() -> impl Iterator<Item = (u32, u32)> {\n")
        fh.write("    CALL_EDGES_PACKED.chunks_exact(8).map(|c| (\n")
        fh.write("        u32::from_le_bytes([c[0], c[1], c[2], c[3]]),\n")
        fh.write("        u32::from_le_bytes([c[4], c[5], c[6], c[7]]),\n")
        fh.write("    ))\n}\n\n")
        fh.write(f"/// Canon entry function (WinMain): 0x006ee300.\n")
        fh.write("pub const ENTRY_VA: u32 = 0x006ee300;\n")
        fh.write(f"/// Per-frame function on the globals object: 0x{frame_va}.\n")
        fh.write(f"pub const FRAME_VA: u32 = 0x{frame_va};\n")
        fh.write(f"/// Window procedure: 0x006e5130.\n")
        fh.write("pub const WNDPROC_VA: u32 = 0x006e5130;\n\n")
        fh.write(f"/// Pre-loop initialization calls in canon order ({len(init_vas)} distinct).\n")
        fh.write("pub static INIT_SEQUENCE: &[u32] = &[" + ", ".join(f"0x{v}" for v in init_vas) + "];\n\n")
        fh.write(f"/// Post-loop shutdown calls in canon order ({len(post_vas)} distinct).\n")
        fh.write("pub static SHUTDOWN_SEQUENCE: &[u32] = &[" + ", ".join(f"0x{v}" for v in post_vas) + "];\n")

    # entry.rs: the spine as real calls where the signature is known
    def call_expr(va):
        row = va_row.get(va)
        if row is None or row['decode_ok'] != '1':
            return None
        comps = modpath_of_source[row['source']]
        plist = row['params'].split(',') if row['params'] else []
        args = []
        if row['kind'] == 'instance':
            args.append("0")
        args += [zero_of(t) for t in plist]
        return f"crate::{ '::'.join(comps) }::slot_{va}({', '.join(args)})"

    elines = ["//! Entry spine, generated from the canon entry function (canon 0x006ee300).",
              "//! Initialization calls run in canon order, then the frame loop,",
              "//! then the shutdown calls in canon order. Calls whose slot signature",
              "//! is not yet decoded are listed as comments and counted in the report.",
              "",
              "pub fn run() -> i32 {"]
    n_wired = 0
    n_commented = 0
    for va in init_vas:
        e = call_expr(va)
        if e:
            elines.append(f"    let _ = {e};")
            n_wired += 1
        else:
            elines.append(f"    // not wired in spine: canon 0x{va} (signature undecided)")
            n_commented += 1
    elines.append("    loop {")
    fe = call_expr(frame_va)
    elines.append(f"        let _ = {fe};")
    elines.append("        // canon quit check: call to 0x005dc960 on the globals object.")
    elines.append("        // That address has no independent function entry in the exe census")
    elines.append("        // (it lies inside entry 0x005dc8d0), so the loop cannot wire it yet.")
    elines.append("        if quit_requested() { break; }")
    elines.append("    }")
    for va in post_vas:
        e = call_expr(va)
        if e:
            elines.append(f"    let _ = {e};")
            n_wired += 1
        else:
            elines.append(f"    // not wired in spine: canon 0x{va} (signature undecided)")
            n_commented += 1
    elines.append("    0")
    elines.append("}")
    elines.append("")
    elines.append("fn quit_requested() -> bool {")
    elines.append("    crate::unwired::unwired()")
    elines.append("}")
    open(f"{SKEL}/src/entry.rs", 'w').write("\n".join(elines) + "\n")

    open(f"{SKEL}/src/main.rs", 'w').write(
        "fn main() {\n    std::process::exit(fo3_exe::entry::run());\n}\n")
    open(f"{SKEL}/Cargo.toml", 'w').write(
        "[package]\nname = \"fo3_exe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n")
    print(f"slots: {n_slots}  inserted: {n_inserted}  edges packed: {len(edges)}")
    print(f"spine: init {len(init_vas)} (wired {n_wired} total incl. shutdown), commented {n_commented}")
    print(f"init distinct {len(init_vas)}, shutdown distinct {len(post_vas)}")

if __name__ == '__main__':
    main()
