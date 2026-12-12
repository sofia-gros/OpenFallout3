#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/oracle || exit 1
export ORACLE=1
export TYPEDB_WIRE=1
export ORACLE_LOG=$PWD/official_log.jsonl
./host/venv/bin/python run_measure.py rows_decl24.jsonl off_decl24.jsonl 600 2 >> official_run.log 2>&1
echo DECKDONE >> official_run.log
