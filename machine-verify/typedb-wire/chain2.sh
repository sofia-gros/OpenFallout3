#!/bin/bash
# Finisher lane sequence (2026-12-11): subset resume -> regress ->
# struct -> decl sample, all with TYPEDB_WIRE=1, 600s/row, par 2.
# Each run_measure.py invocation is resumable by VA.
cd ~/workspace/openfallout3/machine-verify/typedb-wire
export TYPEDB_WIRE=1
./host/venv/bin/python run_measure.py rows_subset.jsonl subset_on.jsonl 600 2 >> seq.log 2>&1
./host/venv/bin/python run_measure.py rows_regress.jsonl regress_on.jsonl 600 2 >> seq.log 2>&1
./host/venv/bin/python run_measure.py rows_struct.jsonl struct_on.jsonl 600 2 >> seq.log 2>&1
./host/venv/bin/python run_measure.py rows_decl_sample.jsonl decl_on.jsonl 600 2 >> seq.log 2>&1
echo SEQ-DONE >> seq.log
