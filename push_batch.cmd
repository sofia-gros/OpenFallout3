@echo off
cd /d A:\Project\openfo3-integrate
git push origin main > A:\Project\push_batch.log 2>&1
git ls-remote origin refs/heads/main >> A:\Project\push_batch.log 2>&1
