#!/bin/bash
# 全数再実行の監視（トンネル復旧待ち＋進捗サンプル取得）。成功したらサンプルを標準出力へ出して終了する。
LOG="$HOME/workspace/openfallout3/machine-verify/gen8/rerun/monitor-resume.log"
SSH="$HOME/workspace/horizon-pc-setup/ssh-pc.sh"
for i in $(seq 1 36); do
  TS=$(date '+%Y-%m-%d %H:%M:%S %Z')
  OUT=$("$SSH" "powershell -NoProfile -Command \"Write-Output ('results_lines=' + (Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\results.jsonl' | Measure-Object -Line).Lines); Write-Output ('python_procs=' + (Get-Process python* -ErrorAction SilentlyContinue | Measure-Object).Count); Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\run-pc3.log' -Tail 3\"" 2>&1)
  if echo "$OUT" | grep -q 'results_lines='; then
    echo "[$TS] attempt $i OK" >> "$LOG"
    echo "$OUT" >> "$LOG"
    echo "MONITOR_SUCCESS attempt=$i"
    echo "$OUT"
    exit 0
  fi
  echo "[$TS] attempt $i tunnel_down" >> "$LOG"
  sleep 300
done
echo "MONITOR_EXHAUSTED"
exit 1
