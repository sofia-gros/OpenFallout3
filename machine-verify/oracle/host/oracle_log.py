"""Oracle-experiment query logging (oracle copy only).

When ORACLE_LOG is set, appends one JSON line per correspondence
query disposition so the lane can see every decl<->def / identity
question the pipeline asked while measuring a row, not just the
fatal one.  ORACLE_ROW_VA (set by run_one.py) identifies the row.
"""
import json
import os


def log(kind, **kw):
    path = os.environ.get("ORACLE_LOG")
    if not path:
        return
    try:
        kw["row"] = os.environ.get("ORACLE_ROW_VA")
        kw["kind"] = kind
        with open(path, "a") as f:
            f.write(json.dumps(kw, ensure_ascii=False) + "\n")
    except Exception:
        pass
