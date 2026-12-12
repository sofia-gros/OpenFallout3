#!/usr/bin/env python3
"""Case generation for the 287 regenerated general rows.

Emits, per used_unit, a case file with placeholder SET names (the decl
base name); resolve_sets.py later rewrites them per unit against the
unit's stubmap. Also emits casemeta.json for the driver generator and
the differ.

Case plan per row (all at game CW 007f, fill 00):
  - 1 base case (neutral defaults)
  - axis cases: sweep each scalar arg over its pool
  - 20 seeded random combos
  - global variants: for up to 4 used scalar globals, zero/random SETs
Pointer args point into the fixture at per-arg home offsets, preloaded
by SETFIX patterns derived from the pointee type.
"""
import hashlib
import json
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.expanduser("~/workspace/openfallout3/machine-verify/gen/calib/gsnap_gen2"))
import extract  # noqa: E402

REG = os.path.join(HERE, "regen")
OUT = os.path.join(HERE, "cases")
os.makedirs(OUT, exist_ok=True)

img = extract.Image()

F32_POOL = [0x00000000, 0x80000000, 0x3F800000, 0xBF800000, 0x40000000,
            0x3F000000, 0x42C80000, 0xC2C80000, 0x3DCCCCCD, 0x4B000000,
            0x7F7FFFFF, 0x00800000, 0x00000001, 0x7F800000, 0x7FC00000]
F64_POOL = [0x0000000000000000, 0x8000000000000000, 0x3FF0000000000000,
            0xBFF0000000000000, 0x4000000000000000, 0x3FE0000000000000,
            0x4059000000000000, 0xC059000000000000, 0x3FB999999999999A,
            0x7FEFFFFFFFFFFFFF, 0x0010000000000000, 0x0000000000000001,
            0x7FF0000000000000, 0x7FF8000000000000]
I32_POOL = [0, 1, -1, 2, -2, 3, 7, 10, 100, -100, 255, 256, 4096, 65535,
            2147483647, -2147483648]
U16_POOL = [0, 1, 2, 127, 255, 256, 1000, 32767, 32768, 65535]

PRIM_SIZE = {"float": 4, "double": 8, "int": 4, "unsigned int": 4,
             "long": 4, "unsigned long": 4, "bool": 1, "char": 1,
             "signed char": 1, "unsigned char": 1, "short": 2,
             "unsigned short": 2}
GB_SIZE = {"scalar": None, "chararray": 48, "string": 48, "array": 48,
           "struct": 96}


def prand_bytes(seed, n):
    out = b""
    ctr = 0
    while len(out) < n:
        out += hashlib.sha256(("%s:%d" % (seed, ctr)).encode()).digest()
        ctr += 1
    return out[:n]


def global_size(g):
    if g["kind"] == "scalar":
        if g["ty"].endswith("*"):
            return 4
        return PRIM_SIZE.get(g["ty"], 8)
    return GB_SIZE.get(g["kind"], 48)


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


def pattern_for(pointee, seed, n=768):
    if pointee == "float":
        unit = b"".join(struct.pack("<I", v) for v in F32_POOL)
    elif pointee == "double":
        unit = b"".join(struct.pack("<Q", v) for v in F64_POOL)
    elif pointee in ("int", "long", "unsigned int", "unsigned long"):
        unit = b"".join(struct.pack("<i", v) for v in I32_POOL)
    elif pointee == "unsigned short":
        unit = b"".join(struct.pack("<H", v) for v in U16_POOL)
    elif pointee in ("char", "unsigned char", "signed char"):
        unit = bytes(range(256))
    elif pointee == "bool":
        unit = bytes([0, 1] * 8)
    else:
        unit = prand_bytes(seed, 256)
    out = (unit * (n // len(unit) + 1))[:n]
    return out


def arg_pool(a):
    k = a["kind"]
    if k == "f32":
        return ["f32:%08x" % v for v in F32_POOL]
    if k == "f64":
        return ["f64:%016x" % v for v in F64_POOL]
    if k == "u16":
        return ["u16:%d" % v for v in U16_POOL]
    if k == "bool":
        return ["i32:0", "i32:1"]
    if k == "i32":
        return ["i32:%d" % v for v in I32_POOL]
    return []


def arg_default(a, idx):
    k = a["kind"]
    if k == "f32":
        return "f32:3f800000"
    if k == "f64":
        return "f64:3ff0000000000000"
    if k == "u16":
        return "u16:1"
    if k == "bool":
        return "i32:1"
    if k == "i32":
        return "i32:1"
    if k == "ptr":
        return "ptr:%d" % (512 + 1024 * idx)
    return "i32:0"


def rng_choice(seed, items):
    h = int(hashlib.sha256(seed.encode()).hexdigest()[:8], 16)
    return items[h % len(items)]


def main():
    analysis = [json.loads(l) for l in open(os.path.join(HERE, "analysis.jsonl"))]
    meta = {}
    per_unit = {}
    total_cases = 0
    for r in analysis:
        if r.get("kind") != "free":
            continue
        va = r["va"]
        adapter = ""
        apath = os.path.join(REG, va + ".adapter.rs")
        if os.path.exists(apath):
            adapter = open(apath).read()
        out64_args = [int(m.group(1)) for m in
                      re.finditer(r"read_u64\(&env\.fixture, a(\d+) as usize\)", adapter)]
        args = r["args"]
        # per-arg home offsets + setfix
        setfix = []
        for i, a in enumerate(args):
            if a["kind"] == "ptr":
                home = 512 + 1024 * i
                pat = pattern_for(a.get("pointee", ""), "%s:%d" % (va, i))
                setfix.append((home, pat))
        # base SET bytes per used global
        gset = []
        for g in r["used_globals"]:
            size = global_size(g)
            content = exe_bytes(global_va(g["name"]), size)
            gset.append((g, size, content))
        defaults = [arg_default(a, i) for i, a in enumerate(args)]
        cases = []  # (tokens, set_overrides{idx: bytes})
        cases.append((list(defaults), {}))
        # axis
        axis = []
        for i, a in enumerate(args):
            pool = arg_pool(a)
            for tok in pool:
                if tok == defaults[i]:
                    continue
                t = list(defaults)
                t[i] = tok
                axis.append((t, {}))
            if a["kind"] == "ptr":
                home = 512 + 1024 * i
                for tok in ("null", "ptr:%d" % (home + 256)):
                    t = list(defaults)
                    t[i] = tok
                    axis.append((t, {}))
        if len(axis) > 64:
            step = len(axis) / 64.0
            axis = [axis[int(j * step)] for j in range(64)]
        cases.extend(axis)
        # random combos
        for j in range(20):
            t = []
            for i, a in enumerate(args):
                pool = arg_pool(a)
                if a["kind"] == "ptr":
                    home = 512 + 1024 * i
                    t.append(rng_choice("%s:r%d:%d" % (va, j, i),
                                        ["null", "ptr:%d" % home,
                                         "ptr:%d" % home, "ptr:%d" % (home + 256)]))
                elif pool:
                    t.append(rng_choice("%s:r%d:%d" % (va, j, i), pool))
                else:
                    t.append(defaults[i])
            cases.append((t, {}))
        # global variants
        scalars = [(k, g) for k, (g, _s, _c) in enumerate(gset)
                   if g["kind"] == "scalar"][:4]
        for k, g in scalars:
            size = gset[k][1]
            cases.append((list(defaults), {k: bytes(size)}))
            cases.append((list(defaults),
                          {k: prand_bytes("%s:gv:%s" % (va, g["name"]), size)}))
        # dedupe identical cases (0-arg rows produce repeated randoms)
        seen = set()
        uniq = []
        for toks, ov in cases:
            key = (tuple(toks), tuple(sorted(ov.items())))
            if key not in seen:
                seen.add(key)
                uniq.append((toks, ov))
        cases = uniq
        # emit
        lines = ["ROW %s %s" % (va, r["gt"])]
        for ci, (toks, overrides) in enumerate(cases):
            cid = "%s_%d" % (va, ci)
            lines.append("CASE %s %s 007f 00%s" %
                         (cid, va, "".join(" " + t for t in toks)))
            for k, (g, size, content) in enumerate(gset):
                b = overrides.get(k, content)
                lines.append("SET D %s %s" % (g["name"], b.hex()))
            for off, pat in setfix:
                lines.append("SETFIX %d %s" % (off, pat.hex()))
            lines.append("RUN")
        per_unit.setdefault(r["unit"], []).extend(lines)
        total_cases += len(cases)
        meta[va] = {
            "unit": r["unit"], "gt": r["gt"], "ret": r["ret"],
            "ret_class": r["ret_class"], "args": args,
            "param_types": r["param_types"], "out64_args": out64_args,
            "used_globals": [{"name": g["name"], "ty": g["ty"],
                              "kind": g["kind"], "size": global_size(g)}
                             for g in r["used_globals"]],
            "constructs": r["constructs"], "n_cases": len(cases),
            "adapter_ok": r["adapter_ok"],
        }
    for unit, lines in per_unit.items():
        key = re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")
        with open(os.path.join(OUT, key + ".cases.txt"), "w") as f:
            f.write("\n".join(lines) + "\n")
    json.dump(meta, open(os.path.join(HERE, "casemeta.json"), "w"),
              ensure_ascii=False, indent=1)
    print("rows=%d units=%d cases=%d" % (len(meta), len(per_unit), total_cases))


if __name__ == "__main__":
    main()
