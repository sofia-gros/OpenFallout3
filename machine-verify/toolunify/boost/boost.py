#!/usr/bin/env python3
"""Stage 2 of the unified tool: declaration completion ("boost").

Most Cpp2Rust conversion failures are units whose translation unit is
not self-contained: the code accesses members of types that are only
forward-declared in the unit, while the full definition lives in
another unit of the canon. boost closes that gap with the project's
own declaration assets:

  diagnose   run Cpp2Rust on the unit, collect the incomplete /
             unknown type names from clang's diagnostics;
  complete   for each missing type, take the fullest definition in
             the canon tree (defindex.json over gen7/prod/canon2 --
             the same multi-view material gen8's struct_consensus
             arbitrates on its side) and put it in a completion
             header;
  reconvert  re-run Cpp2Rust with the header force-included, then
             run gen7's global shim unchanged (shim.apply_shim) and
             attribute the unit's rows with gen7's own criterion
             (fn range error-free in the shim-applied output).

Boosted rows are attributed as engine "cpp2rust+boost" -- distinct
from plain cpp2rust rows, and like them NOT covered by the gen8
calibration.

Usage: boost.py <unit> <rows.jsonl>   (rows of that unit to attribute)
Prints a JSON summary; appends to boost/results.jsonl.
"""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
TU = os.path.dirname(HERE)
BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
G7P = os.path.join(BASE, "gen7", "prod")
CANON2 = os.path.join(G7P, "canon2")
sys.path.insert(0, G7P)
import prodcfg as C  # noqa: E402
import shim as S  # noqa: E402
import attr as A  # noqa: E402

HDR_DIR = os.path.join(HERE, "hdr")
RS_DIR = os.path.join(HERE, "rs")
RSS_DIR = os.path.join(HERE, "rs_shim")
RESULTS = os.path.join(HERE, "results.jsonl")
for d in (HDR_DIR, RS_DIR, RSS_DIR):
    os.makedirs(d, exist_ok=True)

_defindex = None


def defindex():
    global _defindex
    if _defindex is None:
        _defindex = json.load(open(os.path.join(HERE, "defindex.json")))
    return _defindex


def _block_lines(site):
    path = os.path.join(CANON2, site["file"])
    lines = open(path, encoding="utf-8", errors="replace").read() \
        .splitlines()
    return lines[site["start"] - 1:site["end"]]


def _strip_comments(line, state):
    out = []
    i, n = 0, len(line)
    while i < n:
        if state.get("block"):
            j = line.find("*/", i)
            if j < 0:
                return "".join(out)
            state["block"] = False
            i = j + 2
            continue
        if line.startswith("//", i):
            break
        if line.startswith("/*", i):
            state["block"] = True
            i += 2
            continue
        if line[i] == '"':
            i += 1
            while i < n:
                if line[i] == "\\":
                    i += 2
                    continue
                if line[i] == '"':
                    i += 1
                    break
                i += 1
            out.append('""')
            continue
        out.append(line[i])
        i += 1
    return "".join(out)


def _parse_block(lines):
    """Split a class/struct definition block into (header, members).
    Members are (access, key, decl_text); method bodies are reduced
    to declarations. Nested type definitions are returned separately
    in `nested` (not merged)."""
    state = {}
    clean = [_strip_comments(l, state) for l in lines]
    # header: everything up to the line containing the opening brace
    hi = next(i for i, l in enumerate(clean) if "{" in l)
    header = " ".join(l.strip() for l in clean[:hi + 1])
    header = header[:header.index("{")].strip()
    body = clean[hi + 1:]
    # drop the closing '};' (last non-empty line)
    while body and not body[-1].strip():
        body.pop()
    if body and body[-1].strip().startswith("}"):
        body.pop()
    members = []
    nested = []
    access = "public" if header.startswith("class") else "public"
    if header.startswith("class"):
        access = "private"
    chunk = []
    chunk_access = access
    depth = 0

    def flush(text, acc):
        t = " ".join(x.strip() for x in text).strip()
        if not t:
            return
        if re.match(r"(class|struct|enum|union)\s+\w+\s*(\{|;)", t) or \
                re.match(r"(class|struct|enum|union)\s+\w+\s*:", t):
            nested.append(t[:60])
            return
        # method with body: cut at the first depth-0 '{'
        if "{" in t:
            t = t[:t.index("{")].rstrip() + ";"
        if not t.endswith(";"):
            t += ";"
        m = re.search(r"operator\s*\S+\s*\(", t)
        if m:
            key = "op:" + m.group(0)
        elif "(" in t:
            m2 = re.search(r"(~?[A-Za-z_][\w]*)\s*\(", t)
            key = "m:" + (m2.group(1) if m2 else t[:40])
        elif t.startswith("typedef"):
            m3 = re.search(r"([A-Za-z_][\w]*)\s*(;|\[)", t[::-1])
            m3 = re.search(r"([A-Za-z_][\w]*)\s*(?:\[[^\]]*\])?\s*;$", t)
            key = "t:" + (m3.group(1) if m3 else t[:40])
        else:
            m4 = re.search(r"([A-Za-z_][\w]*)\s*(?:\[[^\]]*\])?"
                           r"\s*(=[^;]*)?;$", t)
            key = "f:" + (m4.group(1) if m4 else t[:40])
        members.append((acc, key, t))

    for ln in body:
        s = ln.strip()
        ma = re.fullmatch(r"(public|protected|private)\s*:", s)
        if ma and depth == 0 and not chunk:
            access = ma.group(1)
            continue
        chunk.append(ln)
        depth += ln.count("{") - ln.count("}")
        if depth <= 0 and (";" in ln or "}" in ln):
            flush(chunk, chunk_access if False else access)
            chunk = []
            chunk_access = access
    if chunk:
        flush(chunk, access)
    return header, members, nested


SOURCE_FILTER = None  # optional set of canon2 relpaths to prefer

# Names that are MSVC CRT typedefs, absent from the canon tree and
# (as measured) missing from gen7's stub headers: the completion for
# these is the typedef itself, not a class definition.
CRT_TYPEDEFS = {
    "errno_t": "typedef int errno_t;",
}


def merged_definition(name):
    """Synthesize one complete definition of `name` from all its
    canon views: the fullest view supplies the header (bases) and the
    leading member order; other views contribute members the fullest
    view lacks. This mirrors what gen8's struct_consensus arbitrates
    on the declaration side -- no single decompiled view is complete.
    Returns (text, source_note, n_views) or None."""
    sites = defindex().get(name)
    if not sites:
        return None
    if SOURCE_FILTER is not None:
        pref = [s for s in sites if s["file"] in SOURCE_FILTER]
        if pref:
            sites = pref
    sites = sorted(sites, key=lambda s: -s["lines"])
    first = sites[0]
    flines = _block_lines(first)
    # enums: take the fullest block verbatim
    if flines and flines[0].strip().startswith("enum"):
        return ("\n".join(flines) + "\n",
                "%s:%d (enum, fullest of %d)"
                % (first["file"], first["start"], len(sites)),
                len(sites))
    header, members, _n = _parse_block(flines)
    seen = {k for _a, k, _t in members}
    order = list(members)
    for site in sites[1:]:
        try:
            _h, ms, _n2 = _parse_block(_block_lines(site))
        except Exception:
            continue
        for acc, key, t in ms:
            if key not in seen:
                seen.add(key)
                order.append((acc, key, t))
    out = [header, "{"]
    cur = None
    for acc, _k, t in order:
        if acc != cur:
            out.append("  %s:" % acc)
            cur = acc
        out.append("    " + t)
    out.append("};")
    return ("\n".join(out) + "\n",
            "%s:%d (merged %d views)"
            % (first["file"], first["start"], len(sites)),
            len(sites))


ERR_PATTERNS = [
    re.compile(r"member access into incomplete type '([^']+)'"),
    re.compile(r"incomplete type '([^']+)' named in nested name"),
    re.compile(r"variable has incomplete type '([^']+)'"),
    re.compile(r"field has incomplete type '([^']+)'"),
    re.compile(r"invalid use of incomplete type '([^']+)'"),
    re.compile(r"unknown type name '([^']+)'"),
    re.compile(r"no type named '[^']+' in '([^']+)'"),
    re.compile(r"allocation of incomplete type '([^']+)'"),
    re.compile(r"arithmetic on a pointer to an incomplete type "
               r"'([^']+)'"),
    re.compile(r"cannot initialize return object of type '[^']+' "
               r"with an rvalue of type '([^']+)'"),
    re.compile(r"base class '([^']+)' has incomplete type"),
    re.compile(r"'([^']+)' is not a direct or virtual base"),
]


def missing_types(stderr):
    out = []
    for pat in ERR_PATTERNS:
        for m in pat.finditer(stderr):
            name = m.group(1).split("::")[-1].strip()
            if name and name not in out and \
                    re.fullmatch(r"[A-Za-z_][\w]*", name):
                out.append(name)
    return out


def rs_name(unit):
    return unit.removeprefix("src/").replace("/", "_") + ".unsafe.rs"


def run_cpp2rust(unit, header, out_rs, timeout):
    src = os.path.join(CANON2, unit)
    unitdir = os.path.dirname(src)
    flags = ["--target=i686-pc-windows-msvc", "-fms-extensions",
             "-fms-compatibility", "-fms-compatibility-version=14.0",
             "-fdelayed-template-parsing", "-Wno-address-of-temporary",
             "-ferror-limit=200", "-w",
             "-I" + C.STUBS3, "-I" + CANON2 + "/include",
             "-I" + unitdir,
             "-I" + C.LLVM23 + "/usr/lib/llvm-23/lib/clang/23/include"]
    if header:
        flags += ["-I" + HDR_DIR, "-include", os.path.basename(header)]
    cmd = [C.BIN, "--file=" + src, "-o=" + out_rs,
           "--model=unsafe"] + ["--cxxflags=" + f for f in flags]
    try:
        p = subprocess.run(cmd, capture_output=True, text=True,
                           timeout=timeout, cwd=CANON2, env=C.env())
        tail = (p.stderr or "") + (p.stdout or "")
    except subprocess.TimeoutExpired:
        return False, "TIMEOUT"
    ok = os.path.exists(out_rs) and os.path.getsize(out_rs) > 0
    return ok, tail


def boost_unit(unit, target_rows, max_rounds=4):
    t0 = time.time()
    src = os.path.join(CANON2, unit)
    size = os.path.getsize(src) if os.path.exists(src) else 0
    timeout = 900 if size > 1_000_000 else 300
    header = os.path.join(HDR_DIR, rs_name(unit) + ".h")
    added = {}
    unresolvable = []
    member_missing = []
    rounds = []
    out_rs = os.path.join(RS_DIR, rs_name(unit))
    if os.path.exists(out_rs):
        os.unlink(out_rs)
    ok = False
    err = ""
    for rnd in range(max_rounds + 1):
        ok, err = run_cpp2rust(
            unit, header if (added or unresolvable) else None,
            out_rs, timeout)
        miss = missing_types(err)
        for m in re.finditer(r"no member named '(\w+)' in '(\w+)'",
                             err):
            pair = (m.group(2), m.group(1))
            if pair not in member_missing:
                member_missing.append(pair)
        rounds.append({"round": rnd, "ok": ok,
                       "missing": miss[:40], "n_missing": len(miss)})
        if ok or rnd == max_rounds:
            break
        new = 0
        new_unres = 0
        for name in miss:
            if name in added or name in unresolvable:
                continue
            got = merged_definition(name)
            if got is None:
                unresolvable.append(name)
                new_unres += 1
                continue
            added[name] = got
            new += 1
        if not new and not new_unres:
            break
        with open(header, "w", encoding="utf-8") as f:
            f.write("// toolunify completion header for %s\n" % unit)
            f.write("// definitions merged from all canon views per "
                    "type;\n// forward declarations first so header "
                    "blocks can cross-reference\n")
            for name in sorted(added):
                kind = added[name][0].split(None, 1)[0]
                if kind in ("class", "struct"):
                    f.write("%s %s;\n" % (kind, name))
            for name in sorted(unresolvable):
                if name in CRT_TYPEDEFS:
                    f.write(CRT_TYPEDEFS[name] + "\n")
                else:
                    f.write("class %s;\n" % name)
            for name, (text, srcpos, _nv) in sorted(added.items()):
                f.write("// ---- %s from %s ----\n%s"
                        % (name, srcpos, text))
    res = {"unit": unit, "size": size, "convert_ok": ok,
           "rounds": rounds, "added": sorted(added),
           "unresolvable": unresolvable,
           "member_missing": ["%s::%s" % p for p in member_missing],
           "secs": round(time.time() - t0, 1)}
    if not ok:
        res["err_tail"] = err[-400:]
        return res
    # shim (gen7 machinery, own output paths) + attribution
    idx = json.load(open(os.path.join(G7P, "full", "harvest.json")))
    dat_global = json.load(open(os.path.join(G7P, "full",
                                             "dat_global.json")))
    import run_full as RF
    va2rs = RF.build_va2rs()
    cpp_text = open(src, encoding="utf-8", errors="replace").read()
    unit_dat = S.dat_types_for_unit(cpp_text)
    work = os.path.join(RSS_DIR, rs_name(unit))
    shim_ok, errs, stats = S.apply_shim(
        out_rs, work, unit_dat, dat_global, idx, va2rs,
        max_rounds=4, cpp_text=cpp_text)
    err_lines = {e["line"] for e in errs}
    res["shim_ok"] = shim_ok
    res["shim_items"] = stats["items"]
    text = open(work, encoding="utf-8", errors="replace").read()
    fns = A.fn_ranges(text)
    # symbol candidates for method rows, gen7's way
    sym = {}
    import csv
    for r in csv.DictReader(open(os.path.join(BASE, "dataset.tsv")),
                             delimiter="\t"):
        sym[r["va"].lower()] = r["canon_symbol"]
    want = {r["va"].lower(): sym.get(r["va"].lower())
            for r in target_rows}
    dems = A.demangle([s for s in want.values() if s])
    rows_out = []
    for r in target_rows:
        va = r["va"].lower()
        cands = []
        s = want.get(va)
        if s:
            base = A.rust_base(A.qualified_name(dems.get(s, "")))
            if base:
                cands = [f for f in fns if f["name"] == base or
                         re.fullmatch(re.escape(base) + r"_\d+",
                                      f["name"])]
        if not cands:
            cands = [f for f in fns if f["name"] == "FUN_" + va or
                     re.fullmatch(r"FUN_" + va + r"_\d+", f["name"])]
        rec = {"va": r["va"]}
        if not cands:
            rec.update(stage="locate",
                       reason="function not in boosted output")
        else:
            clean = [f for f in cands
                     if not any(f["start"] <= ln <= f["end"]
                                for ln in err_lines)]
            if len(clean) == 1:
                rec.update(stage="ok", fn=clean[0]["name"],
                           reason="fn range error-free (boost+shim)")
            elif len(clean) > 1:
                rec.update(stage="verify",
                           reason="%d error-free candidates"
                                  % len(clean))
            else:
                rec.update(stage="emit",
                           reason="rustc errors in fn range")
        rows_out.append(rec)
    res["rows"] = rows_out
    res["secs"] = round(time.time() - t0, 1)
    return res


def main():
    unit = sys.argv[1]
    rows = [json.loads(l) for l in open(sys.argv[2])]
    rows = [r for r in rows if r["unit"] == unit]
    if os.environ.get("BOOST_SIBLINGS"):
        # restrict definition sources to the unit's sibling files
        # (same directory, same stem family): the variant units were
        # split from one original TU, so sibling views agree with
        # the unit's own expectations far more often than arbitrary
        # canon views do.
        global SOURCE_FILTER
        d = os.path.join(CANON2, os.path.dirname(unit))
        stem = os.path.basename(unit).split("_o2")[0] \
            .split("_variant")[0].split(".")[0]
        sibs = set()
        for f in os.listdir(d):
            if f.startswith(stem) and f.endswith((".cpp", ".h")):
                sibs.add(os.path.relpath(os.path.join(d, f), CANON2))
        SOURCE_FILTER = sibs
        print("siblings:", sorted(sibs), flush=True)
    res = boost_unit(unit, rows)
    with open(RESULTS, "a") as f:
        f.write(json.dumps(res, ensure_ascii=False) + "\n")
    print(json.dumps({k: v for k, v in res.items() if k != "rows"},
                     ensure_ascii=False))
    for r in res.get("rows", []):
        print("ROW", r["va"], r["stage"], r.get("reason", ""))


if __name__ == "__main__":
    main()
