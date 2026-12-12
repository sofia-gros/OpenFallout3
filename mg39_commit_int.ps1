Set-Location A:\Project\openfo3-integrate
git add crates/fo3_physics crates/fo3_gamebryo_core crates/fo3_render
git commit -m "integrate FAST-02 lineage verified rows (22 rows: RA-65 PASS 19 + RA-72 PASS 2 + fixes; 008fb4e0 held no-home)"
git log --oneline -1
git status --porcelain
