#!/usr/bin/env python3
"""Extract per-row failing entities from the run2 decl-only reasons."""
import json
import os
import re

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    out = []
    with open(os.path.join(BASE, "gen2", "out", "coverage_run2.jsonl")) as f:
        for line in f:
            r = json.loads(line)
            if r.get("bucket") != "宣言のみ・本体なし":
                continue
            reason = r["reason"]
            rec = {"va": r["va"], "unit": r["unit"], "gt": r.get("gt"),
                   "reason": reason}
            if reason.startswith("declaration only: "):
                rec["stage"] = "ENTRY"
                rest = reason[len("declaration only: "):]
                m = re.match(r"(.*)::(.*)$", rest)
                rec["ent_owner"] = m.group(1) if m else None
                rec["ent_name"] = m.group(2) if m else rest
            elif reason.startswith("method declaration only: "):
                rec["stage"] = "METHOD"
                rest = reason[len("method declaration only: "):]
                rec["depth"] = rest.endswith(" (extern depth)")
                if rec["depth"]:
                    rest = rest[:-len(" (extern depth)")]
                m = re.match(r"(.*)::(.*)$", rest)
                rec["ent_owner"] = m.group(1) if m else None
                rec["ent_name"] = m.group(2) if m else rest
            elif reason.startswith("init of base "):
                rec["stage"] = "CTOR"
                m = re.match(r"init of base (.*): ctor declaration only",
                             reason)
                rec["ent_owner"] = m.group(1) if m else None
                rec["ent_name"] = rec["ent_owner"]
            elif "ctor declaration only" in reason:
                rec["stage"] = "CTOR-UNKNOWN"
                rec["ent_owner"] = None
                rec["ent_name"] = None
            else:
                rec["stage"] = "OTHER"
                rec["ent_owner"] = None
                rec["ent_name"] = None
            nm = rec.get("ent_name") or ""
            mfun = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", nm)
            rec["ent_va"] = mfun.group(1).lower() if mfun else None
            rec["ent_is_fun"] = bool(mfun)
            out.append(rec)
    with open(os.path.join(HERE, "out", "entities.jsonl"), "w") as f:
        for rec in out:
            f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    import collections
    print("rows:", len(out))
    print(collections.Counter(r["stage"] for r in out))
    print("method FUN_:", sum(1 for r in out
                              if r["stage"] == "METHOD" and r["ent_is_fun"]))
    print("method real:", sum(1 for r in out
                              if r["stage"] == "METHOD"
                              and not r["ent_is_fun"]))
    print("method depth:", sum(1 for r in out if r.get("depth")))
    ents = collections.Counter(
        (r["stage"], r.get("ent_owner"), r.get("ent_name")) for r in out)
    print("distinct entities:", len(ents))


if __name__ == "__main__":
    main()
