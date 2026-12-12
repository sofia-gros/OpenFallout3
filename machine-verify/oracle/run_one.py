#!/usr/bin/env python3
"""Single-row e2e attempt against the typedb-wire snapshot.

Usage: run_one.py <va> <unit>
Prints one JSON line: the e2e.attempt result.
TYPEDB_WIRE=1 in the environment enables the typedb hooks.
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
HOST = os.path.join(HERE, "host")
WORK = os.path.join(HOST, "work")
sys.path.insert(0, HOST)
sys.path.insert(0, WORK)
os.chdir(WORK)
os.environ["GEN2_FORCE_CFG"] = "1"

import e2e  # noqa: E402

e2e._worker_init("cfg")
va, unit = sys.argv[1], sys.argv[2]
os.environ["ORACLE_ROW_VA"] = va
res = e2e.attempt({"va": va, "unit": unit})
print(json.dumps(res, ensure_ascii=False), flush=True)
