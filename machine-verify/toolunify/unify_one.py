#!/usr/bin/env python3
"""Unified tool, single row: own generator first (host snapshot of the
gen8 pipeline), Cpp2Rust fallback second.

Usage: unify_one.py <va> <unit>
Prints one JSON line. Generated modules are written to
toolunify/out/modules/<unit>/<va>.rs in the gen8 layout, with a shared
provenance header recording the engine and calibration status.
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
HOST = os.path.join(HERE, "host")
HWORK = os.path.join(HOST, "work")
sys.path.insert(0, HOST)
sys.path.insert(0, HWORK)
sys.path.insert(0, HERE)
os.chdir(HWORK)
os.environ["GEN2_FORCE_CFG"] = "1"

import e2e  # noqa: E402
import cpp2rust_index  # noqa: E402

MODULES = os.path.join(HERE, "out", "modules")

OWN_HEADER = (
    "// toolunify module\n"
    "// va: %s\n"
    "// unit: %s\n"
    "// engine: own-gen8\n"
    "// calibration: gen8 route -- the generated population of this "
    "route was\n"
    "//   calibrated in CALIB-TL (80.7%% of judged rows matched).\n")


def write_module(unit, va, text):
    d = os.path.join(MODULES, unit)
    os.makedirs(d, exist_ok=True)
    p = os.path.join(d, va + ".rs")
    with open(p, "w", encoding="utf-8") as f:
        f.write(text)
    return os.path.relpath(p, os.path.dirname(HERE))


def main():
    va, unit = sys.argv[1], sys.argv[2]
    e2e._worker_init("cfg")
    res = e2e.attempt({"va": va, "unit": unit}, keep_module=True)
    module = res.pop("module", None)
    res["own_stage"] = res["stage"]
    if res["stage"] == "ok" and module is not None:
        res["engine"] = "own"
        res["module_path"] = write_module(
            unit, va, OWN_HEADER % (va, unit) + module)
    else:
        text, info = cpp2rust_index.fallback(va)
        res.update(info)
        if text is not None:
            res["stage"] = "ok"
            res["engine"] = "cpp2rust"
            res["module_path"] = write_module(unit, va, text)
        else:
            res["engine"] = None
    print(json.dumps(res, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
