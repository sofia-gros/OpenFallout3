# S2-PRUNE-5 Status — COMPLETE

Started: 2026-12-06 05:37 JST
Scope: Prune cargo target dirs in A:\Project\openfo3-s2-w91 … w98 on PC, after git clean + HEAD verification.

## Disk before
- A: Free 86.648 GB (Used 1563.97 GB)
- C: Free 32.691 GB (Used 189.382 GB)

## Per-worktree verification (git rev-parse HEAD + git status --porcelain)
- w91: HEAD 6ffe97962a7d86905f4764a978a26fdf027a5db7 — MATCHES expected 6ffe979 — CLEAN (no porcelain output)
- w92: HEAD 83c95e9ee2dae5d97f978eba6fa0032d4151d62b — MATCHES expected 83c95e9 — CLEAN
- w93: HEAD b16892b11a7a82663e398776e1f408f6e8d2e88e — MATCHES expected b16892b — CLEAN
- w94: HEAD 36905dfb1f9c90d0d4381869347e4d5f590c6bce — MATCHES expected 36905df — CLEAN
- w95: HEAD 4a168615f208e638684d7141c035e9c54dbff711 — MATCHES expected 4a16861 — NO tracked changes; sole porcelain entry was `?? target-w95/` (the untracked target-* build cache itself, explicitly named in scope as deletable)
- w96: HEAD 017d71f112719e3d24727b529afe70a0895c2018 — MATCHES expected 017d71f — CLEAN
- w97: HEAD 056a8c4d1f97059f5eb8b14ec01d9d8e3bec4f97 — MATCHES expected 056a8c4 — NO tracked changes; sole porcelain entry was `?? target-n3e/` (untracked target-* build cache itself)
- w98: HEAD f0f226f23c32a69dfcb6bbaff8bf4af278d27c04 — MATCHES expected f0f226f — CLEAN

Note on w95/w97: treated as eligible because the only untracked item was the target-* directory slated for deletion; zero tracked modifications and zero other untracked files. Post-deletion git status for both is now fully clean (no porcelain output) with HEAD unchanged.

## Target dirs found (directly inside each worktree only, top-level listing verified)
- w91: none
- w92: none
- w93: none
- w94: none
- w95: target-w95 — 431,134,082 bytes (0.402 GiB)
- w96: none
- w97: target-n3e — 560,837,606 bytes (0.522 GiB)
- w98: none

## Deleted
- A:\Project\openfo3-s2-w95\target-w95 — 431,134,082 bytes — Remove-Item confirmed, exists_after=False
- A:\Project\openfo3-s2-w97\target-n3e — 560,837,606 bytes — Remove-Item confirmed, exists_after=False
- Total measured deleted: 991,971,688 bytes (0.924 GiB)
- Post-check: remaining target/target-* dirs in all 8 worktrees = 0 each.

## Disk after
- A: Free 87.555 GB (Used 1563.062 GB) — free increase +0.907 GB vs before (close to measured 0.924 GiB deleted; small delta from rounding/other activity)
- C: Free 32.692 GB (Used 189.381 GB) — essentially unchanged (+0.001 GB)

## Skipped
- None skipped. Six worktrees (w91–w94, w96, w98) simply had no target/target-* directories to delete.
- Nothing outside the two named target dirs was deleted. Protected trees (openfo3-int6, A:\tmp\r2-horizon, A:\tmp\hz-head, etc.) were not touched.
