#!/usr/bin/env python3
"""Stage 3: function identity table keyed by VA.

Sources: f3_decomp/build/units.json (address, mangled symbol, size,
reproduce-unit) decoded with wiring-ffi's sigdecode (full MSVC
signature decode), plus gen8's xindex (VA -> units where the
decompiled body text actually lives).

Output: functions.jsonl + functions_stats.json
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(MV, "wiring-ffi"))
sys.path.insert(0, os.path.join(MV, "gen8"))
import sigdecode  # noqa: E402
from demangle import demangle_lite  # noqa: E402


def owner_of(sym, kind, d):
    """Owner class name for member-kind symbols. sigdecode does not
    return the scope chain for ordinary methods, so combine it with
    gen8's demangle_lite (scopes innermost-first) and a raw fallback."""
    if kind in ("ctor", "dtor"):
        return d.get("name")
    lite = demangle_lite(sym)
    if lite and lite.get("scopes"):
        return lite["scopes"][0]
    parts = sym[1:].split("@")
    if len(parts) >= 2 and parts[1] and not parts[1][0].isdigit():
        return parts[1]
    return None

CANON = os.path.expanduser("~/workspace/openfallout3/f3_decomp")


def main():
    units = json.load(open(os.path.join(CANON, "build", "units.json")))
    xindex = json.load(open(os.path.join(MV, "gen8", "out", "xindex.json")))
    va_index = xindex.get("va", {})
    stats = {"total": 0, "decode_ok": 0, "decode_fail": 0,
             "kinds": {}, "owner_determined": 0, "owner_split": 0,
             "cc_determined": 0, "def_unit_known": 0,
             "repro_unit_differs_from_def": 0}
    out = open(os.path.join(HERE, "functions.jsonl"), "w")
    for un in units["units"]:
        unit = un["source"]
        for fn in un["functions"]:
            stats["total"] += 1
            va = fn["address"][2:].lower().zfill(8)
            rec = {"va": va, "symbol": fn["symbol"], "unit": unit,
                   "size": fn.get("size")}
            du = va_index.get(va)
            if du:
                rec["def_units"] = du
                stats["def_unit_known"] += 1
                if unit not in du:
                    stats["repro_unit_differs_from_def"] += 1
            try:
                d = sigdecode.decode_function(fn["symbol"])
            except Exception as e:  # noqa: BLE001
                stats["decode_fail"] += 1
                rec["decode_error"] = str(e)
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
                continue
            stats["decode_ok"] += 1
            stats["kinds"][d["kind"]] = stats["kinds"].get(d["kind"], 0) + 1
            rec["kind"] = d["kind"]
            rec["name"] = d["name"]
            lite = demangle_lite(fn["symbol"])
            rec["scopes"] = lite["scopes"] if lite else (d.get("scopes") or [])
            if d["kind"] in ("method", "ctor", "dtor", "operator"):
                ow = owner_of(fn["symbol"], d["kind"], d)
                if ow:
                    rec["owner"] = ow
                    stats["owner_determined"] += 1
            rec["cc"] = d.get("conv_name")
            if d.get("conv_name"):
                stats["cc_determined"] += 1
            rec["static"] = bool(d.get("is_static"))
            rec["const"] = bool(d.get("is_const"))
            rec["ret"] = repr(d.get("ret"))
            rec["params"] = [repr(p) for p in d.get("params") or []]
            rec["varargs"] = bool(d.get("varargs"))
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    stats["owner_rate"] = stats["owner_determined"] / max(
        1, sum(v for k, v in stats["kinds"].items()
               if k in ("method", "ctor", "dtor", "operator")))
    with open(os.path.join(HERE, "functions_stats.json"), "w") as f:
        json.dump(stats, f, indent=1)
    print(json.dumps(stats, indent=1))


if __name__ == "__main__":
    main()
