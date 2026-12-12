#!/bin/bash
cd /home/hatch/workspace/openfallout3/machine-verify/oracle
export ORACLE_LOG=$PWD/disc_log.jsonl
for i in $(seq 1 40); do
  ./host/venv/bin/python run_measure.py rows_union.jsonl disc_out.jsonl 300 2 >> disc_run.log 2>&1
  n=$(wc -l < disc_out.jsonl)
  echo "chain iter $i rows_done=$n $(date +%H:%M:%S)" >> chain_disc.log
  if [ "$n" -ge 89 ]; then break; fi
  sleep 5
done
echo DONE >> chain_disc.log
