#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/gen4
nohup python3 resolve_run.py 0 2 out/resolve_s0.jsonl > out/resolve_s0.log 2>&1 &
nohup python3 resolve_run.py 1 2 out/resolve_s1.jsonl > out/resolve_s1.log 2>&1 &
echo launched
