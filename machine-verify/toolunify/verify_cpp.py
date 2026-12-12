#!/usr/bin/env python3
"""Re-verify the unified tool's Cpp2Rust-sourced rows: for every row
the tool marked engine=cpp2rust, re-run gen7's own rustc check on the
shim-applied unit output and confirm the function's line range is
error-free (gen7's attribution criterion, re-executed here so the
claim does not rest on the recorded table alone).

Usage: verify_cpp.py <unified_results.jsonl> [more.jsonl ...]
Writes verify_cpp_results.jsonl next to this script.
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
sys.path.insert(0, os.path.join(BASE, "gen7", "prod"))
import attr as A  # noqa: E402
import cpp2rust_index as CI  # noqa: E402


def main():
    rows = []
    for path in sys.argv[1:]:
        for l in open(path):
            r = json.loads(l)
            if r.get("engine") == "cpp2rust":
                rows.append(r)
    print("cpp2rust rows to verify:", len(rows))
    out = open(os.path.join(HERE, "verify_cpp_results.jsonl"), "w")
    by_file = {}
    for r in rows:
        by_file.setdefault(r["cpp_rs"], []).append(r)
    nok = 0
    for rs, rs_rows in sorted(by_file.items()):
        path, _kind = CI.unit_output_path(rs)
        text = open(path, encoding="utf-8", errors="replace").read()
        ranges = {f["name"]: f for f in A.fn_ranges(text)}
        errs = A.rustc_errors(path)
        err_lines = {e["line"] for e in errs}
        for r in rs_rows:
            f = ranges.get(r["cpp_fn"])
            rec = {"va": r["va"], "fn": r["cpp_fn"], "rs": rs}
            if f is None:
                rec["verified"] = False
                rec["note"] = "fn not found by fn_ranges"
            else:
                bad = [ln for ln in sorted(err_lines)
                       if f["start"] <= ln <= f["end"]]
                rec["verified"] = not bad
                rec["range"] = [f["start"], f["end"]]
                rec["errors_in_range"] = bad[:10]
                rec["file_total_errors"] = len(errs)
            nok += 1 if rec["verified"] else 0
            out.write(json.dumps(rec) + "\n")
            print(r["va"], r["cpp_fn"], "verified"
                  if rec["verified"] else "FAILED", flush=True)
    out.close()
    print("verified %d/%d" % (nok, len(rows)))


if __name__ == "__main__":
    main()
