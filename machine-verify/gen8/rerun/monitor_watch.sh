#!/bin/bash
# 全数再実行の定点監視: 15分ごとにサンプルを取り、TOTAL 出現（完走）か python 0 件（死亡疑い）で終了する。
LOG="$HOME/workspace/openfallout3/machine-verify/gen8/rerun/monitor-resume.log"
SSH="$HOME/workspace/horizon-pc-setup/ssh-pc.sh"
PS="powershell -NoProfile -Command \"Write-Output ('results_lines=' + (Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\results.jsonl' | Measure-Object -Line).Lines); Write-Output ('python_procs=' + (Get-Process python* -ErrorAction SilentlyContinue | Measure-Object).Count); if (Select-String -Path 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\run-pc3.log' -Pattern 'TOTAL' -Quiet) { Write-Output 'HAS_TOTAL=1' } else { Write-Output 'HAS_TOTAL=0' }; Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\run-pc3.log' -Tail 6\""
for i in $(seq 1 24); do
  TS=$(date '+%Y-%m-%d %H:%M:%S %Z')
  OUT=$("$SSH" "$PS" 2>&1 | grep -a -E 'results_lines=|python_procs=|HAS_TOTAL=|done |TOTAL' | tail -6)
  if [ -n "$OUT" ]; then
    echo "[$TS] watch $i" >> "$LOG"
    echo "$OUT" >> "$LOG"
    if echo "$OUT" | grep -q 'HAS_TOTAL=1'; then
      echo "WATCH_DONE total"
      echo "$OUT"
      exit 0
    fi
    if echo "$OUT" | grep -q 'python_procs=0'; then
      echo "WATCH_DONE procs_zero"
      echo "$OUT"
      exit 2
    fi
  else
    echo "[$TS] watch $i tunnel_down" >> "$LOG"
  fi
  sleep 900
done
echo "WATCH_EXHAUSTED"
exit 1
