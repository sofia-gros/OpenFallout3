#!/usr/bin/env python3
"""Generated-text fingerprints for the extract.py fix diff check.

For every generation-success row in a coverage JSONL, regenerate the
row's Rust text with the generator code currently on disk and record
its SHA-256. Run once before applying the extract fix and once after;
rows whose hash changes (or that stop generating) are the rows the
fix affects.

Usage: extract_diff_check.py <coverage.jsonl> <out.json>
"""
import hashlib
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402
import coverage  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402


def gen_text(unit_rel, va_hex, img):
    try:
        kind, params = gen.try_s_template(unit_rel, va_hex, img)
        return gen.emit_s_rust(va_hex, kind, params)
    except Exception:
        pass
    text, _em, _tinfo = gen.transpile_target(unit_rel, va_hex, img)
    return text


def main():
    src, out_path = sys.argv[1], sys.argv[2]
    rows = [json.loads(l) for l in open(src, encoding="utf-8")]
    ok_rows = [r for r in rows if r.get("ok")]
    img = coverage.img
    result = {}
    t0 = time.perf_counter()
    for i, r in enumerate(ok_rows):
        key = "%s|%s" % (r["va"], r["unit"])
        try:
            text = gen_text(r["unit"], r["va"], img)
            result[key] = hashlib.sha256(text.encode()).hexdigest()[:16]
        except Exception as e:  # noqa: BLE001
            result[key] = "REGEN_FAIL %s: %s" % (type(e).__name__, e)
        if (i + 1) % 200 == 0:
            print("%d/%d elapsed=%.0fs" % (i + 1, len(ok_rows),
                                           time.perf_counter() - t0),
                  flush=True)
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(result, f, ensure_ascii=False, indent=1)
    fails = sum(1 for v in result.values() if v.startswith("REGEN_FAIL"))
    print("rows=%d regen_fail=%d wall=%.0fs -> %s"
          % (len(result), fails, time.perf_counter() - t0, out_path))


if __name__ == "__main__":
    main()
