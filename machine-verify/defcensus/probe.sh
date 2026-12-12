#!/bin/bash
# Hand-validation probe: show every canon-text occurrence of a method
# name (word-boundary) with one line of context, so a human/agent can
# judge whether any occurrence is a definition.
# usage: probe.sh <name> [max_hits]
NAME="$1"
MAX="${2:-40}"
rg -n -w -m "$MAX" -C 0 -- "$NAME" \
  ~/workspace/openfallout3/f3_decomp/src \
  ~/workspace/openfallout3/f3_decomp/include 2>/dev/null | head -n "$MAX"
