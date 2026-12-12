#!/bin/bash
# usage: cleanup-c-ps.sh <ps-file>
# Encodes a PowerShell script as UTF-16LE base64 and runs it on Gros's PC via ssh-pc.sh (EncodedCommand avoids cmd quoting breakage).
set -euo pipefail
ENC=$(python3 -c "import base64,sys; print(base64.b64encode(open(sys.argv[1],'rb').read().decode('utf-8').encode('utf-16-le')).decode())" "$1")
exec ~/workspace/horizon-pc-setup/ssh-pc.sh "powershell -NoProfile -EncodedCommand $ENC"
