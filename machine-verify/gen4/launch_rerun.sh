#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/gen4
nohup python3 rerun_still.py > out/rerun.log 2>&1 &
nohup python3 build_global_index.py > out/build_index2.log 2>&1 &
echo launched-rerun-and-index-rebuild
