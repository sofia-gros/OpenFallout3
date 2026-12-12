#!/bin/bash
# Final oracle measurement with the frozen round-2 table.
# Watchdog: rerun each sample until its out file has all rows.
cd ~/workspace/openfallout3/machine-verify/oracle || exit 1
export ORACLE=1
export TYPEDB_WIRE=1
export ORACLE_LOG=$PWD/final_log.jsonl
PY=./host/venv/bin/python
run_sample() {
  rows=$1; out=$2; want=$3
  for i in 1 2 3 4 5 6; do
    $PY run_measure.py "$rows" "$out" 600 2 >> final_run.log 2>&1
    n=$(wc -l < "$out" 2>/dev/null || echo 0)
    if [ "$n" -ge "$want" ]; then break; fi
    echo "retry $rows ($n/$want)" >> final_run.log
    sleep 5
  done
}
run_sample rows_subset42.jsonl fin_subset42.jsonl 42
run_sample rows_struct26.jsonl fin_struct26.jsonl 26
run_sample rows_decl24.jsonl fin_decl24.jsonl 24
echo ALLDONE >> final_run.log
