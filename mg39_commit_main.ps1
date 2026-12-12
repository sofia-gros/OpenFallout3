Set-Location A:\Project\openfo3-integrate
git add crates/fo3_physics crates/fo3_gamebryo_core crates/fo3_render
git commit -m "merge to main: FAST-02 lineage verified rows (22 rows: RA-65 PASS 20 + RA-72 PASS 2; 008fb4e0 held no-home)"
git log --oneline -1
git checkout integrate
git commit --amend -m "integrate FAST-02 lineage verified rows (22 rows: RA-65 PASS 20 + RA-72 PASS 2; 008fb4e0 held no-home)"
git log --oneline -1
git log --oneline -1 main
git status --porcelain
git rev-list --count origin/main..main
