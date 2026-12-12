#!/bin/bash
# scp to/from Gros's Windows PC via the Tailscale tunnel proxy.
# Usage: scp-pc.sh <src...> <dst>   (full option set inline, per standing rule)
exec scp \
  -o "ProxyCommand=python3 $HOME/workspace/horizon-pc-setup/proxy_connect.py %h %p" \
  -o BatchMode=yes \
  -o ConnectTimeout=30 \
  -o UserKnownHostsFile="$HOME/.ssh/known_hosts" \
  -i "$HOME/.ssh/id_ed25519" \
  "$@"
