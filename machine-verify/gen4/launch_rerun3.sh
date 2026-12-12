#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/gen4
nohup python3 rerun_still.py resolve_rerun3.jsonl > out/rerun3.log 2>&1 &
echo launched-rerun3
