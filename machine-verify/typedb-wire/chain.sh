#!/bin/bash
# Wait for the subset ON run to finish (42 lines), then run the class
# samples and the regression set with TYPEDB_WIRE=1, sequentially.
cd ~/workspace/openfallout3/machine-verify/typedb-wire
while [ "$(wc -l < subset_on.jsonl 2>/dev/null || echo 0)" -lt 42 ]; do
  sleep 30
done
export TYPEDB_WIRE=1
./host/venv/bin/python run_measure.py rows_struct.jsonl struct_on.jsonl 600 2 >> chain.log 2>&1
./host/venv/bin/python run_measure.py rows_decl_sample.jsonl decl_on.jsonl 600 2 >> chain.log 2>&1
./host/venv/bin/python run_measure.py rows_regress.jsonl regress_on.jsonl 600 2 >> chain.log 2>&1
echo CHAIN-DONE >> chain.log
