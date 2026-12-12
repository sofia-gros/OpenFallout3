#!/usr/bin/env python3
"""Method-row driver + case generation for the gen8 calibration.

Consumes calib-tl/regen/manifest.jsonl (driver_data captured during
the bundle-code regeneration), analysis.jsonl (used globals) and
screen_m.jsonl (fixture-pointer screen). For each drivable method /
ctor / dtor row it emits, per unit:
  drivers_m/driver_m_<tag>.cpp   build_m.build_driver output + a
                                 calib_gb_m hook call after emit_diff
                                 (the GB table itself is patched in
                                 later by patch_gb.py, once the unit
                                 stubmap exists)
  cases_m/<tag>.cases.txt        build_m-style cases (3 this-object
                                 variants x 4 arg sets) + SET lines
                                 for used globals (exe-image bytes;
                                 zero/random variants for scalars)
  casemeta_m.json                casemeta entries (merged later)
  skipped_m.jsonl                every excluded row with its reason

Drivability gates replicate gen/build_m.py's check_row, except the
"binds globals" exclusion: globals are driven via SET + GB readback
(the same dimensions the free-row chain judges), so binding globals
is not a gate here.
"""
import hashlib
import json
import os
import random
import re
import struct
import sys
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.expanduser("~/workspace/openfallout3/machine-verify/gen"))
sys.path.insert(0, os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen/calib/gsnap_gen2"))
import extract as snap_extract  # noqa: E402
import build_m  # noqa: E402
from casegen_tl import global_size, prand_bytes  # noqa: E402
sys.path.insert(0, HERE)
import sym_dem  # noqa: E402

img = snap_extract.Image()
IDENT_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")
SCALAR_OK = build_m.SCALAR_OK


def tup(x):
    if isinstance(x, list):
        return tuple(tup(e) for e in x)
    return x


def type_ok(t, depth=0):
    if t is None:
        return True
    if t[0] == "prim":
        return t[1] in SCALAR_OK
    if t[0] in ("ptr", "ref"):
        if depth >= 1:
            return False
        inner = t[1]
        if inner[0] == "prim":
            return True
        if inner[0] == "struct":
            return bool(IDENT_RE.match(inner[1]))
        return False
    return False


def ret_ok(t):
    if t is None or t == ("prim", "void"):
        return True
    if t == ("prim", "double"):
        # f64 returns are judged on the RET f64 bit field, which both
        # drivers emit; build_m's pilot simply had no such rows.
        return True
    return type_ok(t)


def global_va(name):
    m = re.match(r"(?:DAT|FUN)_([0-9a-f]{8})", name)
    if m:
        return int(m.group(1), 16)
    m = re.search(r"_([0-9a-f]{8})(?:_|$)", name)
    if m:
        return int(m.group(1), 16)
    return None


def exe_bytes(va, n):
    if va is None:
        return bytes(n)
    try:
        data = img.read(va, n)
        if data is None:
            return bytes(n)
        return bytes(data[:n]).ljust(n, b"\x00")
    except Exception:
        return bytes(n)


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def screen_row(r, analysis_rec, screen_rec):
    """Returns (ti_shim, skip_reason)."""
    va = r["va"]
    if r.get("adapter") != "ok":
        return None, "adapter failed"
    dd = r.get("driver_data")
    if not dd:
        return None, "no driver data"
    dem = dd.get("dem")
    sym = dd.get("symbol")
    if sym:
        # Batch 3: the mangled symbol is the ground truth the linker
        # checks; demangle_lite dropped scope chains / virtual flags
        # for namespaced owners (batch-2 LNK2019 class).  Rebuild the
        # dem from the symbol whenever one is available.
        try:
            dem = sym_dem.dem_from_symbol(sym)
        except Exception:
            pass
    if dem is None:
        return None, "no mangled symbol (dem)"
    owner = dd["owner"]
    if not IDENT_RE.match(owner or ""):
        return None, "owner not a plain identifier"
    for sc in dem.get("scopes") or []:
        if not IDENT_RE.match(sc):
            return None, "scope not a plain identifier: %s" % sc
    st = dd.get("struct")
    if st is None or st.get("unresolved"):
        return None, "owner struct unresolved"
    if not (1 <= (st.get("size") or 0) <= 2048):
        return None, "owner size %s" % st.get("size")
    entry = {"params": [(tup(p[0]), p[1]) for p in dd["params"]],
             "ret": tup(dd["ret"]), "static": dd["static"]}
    if not ret_ok(entry["ret"]):
        return None, "return type %r" % (entry["ret"],)
    n_out = 0
    for pty, _pn in entry["params"]:
        if not type_ok(pty):
            return None, "param type %r" % (pty,)
        if pty[0] in ("ptr", "ref") and pty[1][0] == "prim":
            n_out += 1
    if n_out > 1:
        return None, "more than one out-param"
    # resolution consistency (build_m.check_row's gate)
    dname = dem.get("name")
    downer = None
    if dem.get("scopes"):
        downer = dem["scopes"][0]
    elif dem.get("first_comp"):
        downer = dem.get("first_comp")
    if dem.get("kind") in ("method", "ctor", "dtor") and dname \
            and dname != "FUN_" + va and dd["name"] != dname:
        return None, "resolution mismatch: symbol %s vs %s" % (dname, dd["name"])
    if downer and owner != downer:
        return None, "resolution mismatch: owner %s vs %s" % (downer, owner)
    if screen_rec is None:
        return None, "pointer-field screen missing"
    if screen_rec.get("screen") != "ok":
        return None, screen_rec.get("reason", "pointer-field screen")
    st_shim = {"size": st["size"], "unresolved": False,
               "fields": {k: tup(v) for k, v in st["fields"].items()},
               "offsets": dict(st["offsets"])}
    ti = {"va": va, "kind": dd["kind"], "owner": owner, "name": dd["name"],
          "entry": entry,
          "dem": {"kind": dem.get("kind"), "scopes": dem.get("scopes") or [],
                  "name": dem.get("name"),
                  "is_virtual": dem.get("is_virtual"),
                  "first_comp": dem.get("first_comp")},
          "symbol": dd.get("symbol"),
          "info": SimpleNamespace(structs={owner: st_shim})}
    return ti, None


GB_HOOK = """
// ---- calibration GB readback hook (patched table below) ----
// __CALIB_GB_TABLE__
static void calib_gb_m(CaseDef* c) {
    for (unsigned i = 0; i < sizeof(GB_TABLE_M)/sizeof(GB_TABLE_M[0]); i++) {
        if (strcmp(c->target, GB_TABLE_M[i].target)) continue;
        DataEnt* e = find_data(GB_TABLE_M[i].sym, GB_TABLE_M[i].tls);
        if (!e) { fprintf(g_out, "GBERR %s\\n", GB_TABLE_M[i].key); continue; }
        fprintf(g_out, "GB %s ", GB_TABLE_M[i].key);
        const unsigned char* p = (const unsigned char*)e->addr;
        for (int j = 0; j < GB_TABLE_M[i].size; j++)
            fprintf(g_out, "%02x", p[j]);
        fprintf(g_out, "\\n");
    }
}
"""


def build_cases_m(ti_list, analysis):
    """build_m.build_cases + SET lines for used globals."""
    lines = []
    for ti in ti_list:
        va = ti["va"]
        entry = ti["entry"]
        st = ti["info"].structs[ti["owner"]]
        arec = analysis[va]
        gset = []
        for g in arec["used_globals"]:
            size = global_size(g)
            gset.append((g, size, exe_bytes(global_va(g["name"]), size)))
        lines.append("ROW %s GEN" % va)
        cid = 0

        def emit_case(toks, variant, overrides):
            nonlocal cid
            cid += 1
            lines.append("CASE m%s_%02d M%s 007f 00 %s"
                         % (va, cid, va, " ".join(toks)))
            img_hex = build_m.obj_image(
                st, variant, random.Random(0xB00 + variant))
            if img_hex:
                lines.append("SETFIX 0 %s" % img_hex)
            pk = 0
            for pty, _pn in entry["params"]:
                if pty[0] in ("ptr", "ref"):
                    scr = bytes(random.Random(0xC00 + pk).getrandbits(8)
                                for _ in range(64))
                    lines.append("SETFIX %d %s"
                                 % (build_m.PTR_BASE + 256 * pk, scr.hex()))
                    pk += 1
            for k, (g, size, content) in enumerate(gset):
                b = overrides.get(k, content)
                lines.append("SET D %s %s" % (g["name"], b.hex()))
            lines.append("RUN")

        for variant in range(3):
            for aset in range(4):
                toks = build_m.arg_tokens(entry, aset)
                emit_case(toks, variant, {})
        scalars = [(k, g) for k, (g, _s, _c) in enumerate(gset)
                   if g["kind"] == "scalar"][:4]
        for k, g in scalars:
            size = gset[k][1]
            toks = build_m.arg_tokens(entry, 0)
            emit_case(toks, 0, {k: bytes(size)})
            emit_case(toks, 0,
                      {k: prand_bytes("%s:gv:%s" % (va, g["name"]), size)})
    return "\n".join(lines) + "\n"


def main():
    man = {}
    for l in open(os.path.join(HERE, "regen", "manifest.jsonl")):
        r = json.loads(l)
        if r["regen"] == "ok":
            man[r["va"]] = r
    analysis = {}
    for l in open(os.path.join(HERE, "analysis.jsonl")):
        r = json.loads(l)
        analysis[r["va"]] = r
    screen = {}
    sp = os.path.join(HERE, "screen_m.jsonl")
    if os.path.exists(sp):
        for l in open(sp):
            r = json.loads(l)
            screen[r["va"]] = r
    os.makedirs(os.path.join(HERE, "drivers_m"), exist_ok=True)
    os.makedirs(os.path.join(HERE, "cases_m"), exist_ok=True)
    by_unit = {}
    skipped = []
    target = None
    tf = os.path.join(HERE, "target_vas.txt")
    if os.path.exists(tf):
        target = {l.strip() for l in open(tf) if l.strip()}
    for va, r in sorted(man.items()):
        if r["kind"] == "free":
            continue
        if target is not None and va not in target:
            continue
        ti, why = screen_row(r, analysis.get(va), screen.get(va))
        if ti is None:
            skipped.append({"va": va, "unit": r["def_unit"], "why": why})
            continue
        by_unit.setdefault(r["def_unit"], []).append(ti)
    # owner-name collision inside one unit: keep first layout per owner
    meta_m = {}
    for unit, tis in sorted(by_unit.items()):
        owners = {}
        keep = []
        for ti in tis:
            st = ti["info"].structs[ti["owner"]]
            sig = (st["size"], tuple(sorted(st["offsets"].items())))
            if ti["owner"] in owners and owners[ti["owner"]] != sig:
                skipped.append({"va": ti["va"], "unit": unit,
                                "why": "owner layout collision"})
                continue
            owners[ti["owner"]] = sig
            keep.append(ti)
        if not keep:
            continue
        tag = tag_of(unit)
        drv = build_m.build_driver(keep)
        # insert the GB hook: function before main + call after emit_diff
        hook_fn = GB_HOOK
        drv = drv.replace("int main(int argc, char** argv) {",
                          hook_fn + "\nint main(int argc, char** argv) {", 1)
        drv = drv.replace("emit_diff(snapA, snapB);",
                          "emit_diff(snapA, snapB);\n            calib_gb_m(&cur);", 1)
        open(os.path.join(HERE, "drivers_m", "driver_m_%s.cpp" % tag),
             "w").write(drv)
        cases = build_cases_m(keep, analysis)
        open(os.path.join(HERE, "cases_m", tag + ".cases.txt"), "w").write(cases)
        for ti in keep:
            arec = analysis[ti["va"]]
            adapter = ""
            apath = os.path.join(HERE, "regen", ti["va"] + ".adapter.rs")
            if os.path.exists(apath):
                adapter = open(apath).read()
            out64_args = [int(m.group(1)) for m in re.finditer(
                r"read_u64\(&env\.fixture, a(\d+) as usize\)", adapter)]
            n_cases = cases.count("CASE m%s_" % ti["va"])
            meta_m[ti["va"]] = {
                "unit": unit, "gt": arec["gt"], "ret": arec["ret"],
                "ret_class": arec["ret_class"], "args": arec["args"],
                "param_types": arec["param_types"],
                "out64_args": out64_args,
                "used_globals": [{"name": g["name"], "ty": g["ty"],
                                  "kind": g["kind"],
                                  "size": global_size(g)}
                                 for g in arec["used_globals"]],
                "constructs": arec["constructs"], "n_cases": n_cases,
                "adapter_ok": True, "kind": "method",
            }
    json.dump(meta_m, open(os.path.join(HERE, "casemeta_m.json"), "w"),
              ensure_ascii=False, indent=1)
    with open(os.path.join(HERE, "skipped_m.jsonl"), "w") as f:
        for s in skipped:
            f.write(json.dumps(s, ensure_ascii=False) + "\n")
    print("method rows drivable:", sum(len(v) for v in by_unit.values()),
          "units:", len(by_unit), "skipped:", len(skipped))
    import collections
    print(collections.Counter(s["why"].split(":")[0] for s in skipped))


if __name__ == "__main__":
    main()
