#!/bin/bash
# 約28分待ってから進捗サンプルを1回取る（トンネル不通時は5分間隔で最大6回再試行）。
SSH="$HOME/workspace/horizon-pc-setup/ssh-pc.sh"
sleep 1700
for i in $(seq 1 6); do
  OUT=$("$SSH" "powershell -NoProfile -Command \"Write-Output ('results_lines=' + (Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\results.jsonl' | Measure-Object -Line).Lines); Write-Output ('python_procs=' + (Get-Process python* -ErrorAction SilentlyContinue | Measure-Object).Count); if (Select-String -Path 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\run-pc3.log' -Pattern 'TOTAL' -Quiet) { Write-Output 'HAS_TOTAL=1' } else { Write-Output 'HAS_TOTAL=0' }; Write-Output ('boot=' + (Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('yyyy-MM-dd HH:mm:ss')); Get-Content 'A:\Project\openfo3-gen8\machine-verify\gen8\out\full\run-pc3.log' -Tail 3\"" 2>&1)
  if echo "$OUT" | grep -q 'results_lines='; then
    echo "CHUNK_SAMPLE attempt=$i"
    echo "$OUT"
    exit 0
  fi
  sleep 300
done
echo "CHUNK_SAMPLE tunnel_down_all_attempts"
exit 1
