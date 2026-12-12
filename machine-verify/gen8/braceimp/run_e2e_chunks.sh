#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/gen8/braceimp
for i in 0 1 2 3 4; do
  echo "=== chunk $i $(date +%H:%M:%S) ==="
  ../venv/bin/python -u shadow/work/e2e.py cfg data/e2e_chunk$i.jsonl data/e2e_out_c$i.jsonl 2>&1 | tail -2
done
echo ALL-DONE
