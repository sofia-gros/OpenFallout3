#!/bin/bash
# Official oracle measurement: ORACLE=1 + TYPEDB_WIRE=1, 600s/row, par 2.
cd ~/workspace/openfallout3/machine-verify/oracle || exit 1
export ORACLE=1
export TYPEDB_WIRE=1
export ORACLE_LOG=$PWD/official_log.jsonl
PY=./host/venv/bin/python
$PY run_measure.py rows_subset42.jsonl off_subset42.jsonl 600 2 >> official_run.log 2>&1
$PY run_measure.py rows_struct26.jsonl off_struct26.jsonl 600 2 >> official_run.log 2>&1
$PY run_measure.py rows_decl24.jsonl off_decl24.jsonl 600 2 >> official_run.log 2>&1
echo ALLDONE >> official_run.log
