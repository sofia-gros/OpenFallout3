import re
import subprocess
import sys
from collections import Counter

REPO = r'A:\Project\openfo3-int6'
REL = 'crates/fo3_combat/src/ai_process.rs'
OURS = '2a18c2c73d9da3e295929fd2cba4975e0dfc3c51'
THEIRS = '7cf4d1ebcb17a4e60336390aa4382ad137bb7b93'


def git_show(rev):
    out = subprocess.run(
        ['git', '-C', REPO, 'show', rev + ':' + REL],
        capture_output=True, text=True)
    if out.returncode != 0:
        print('git show failed', rev, out.stderr)
        sys.exit(2)
    return out.stdout


def fn_names(text):
    return Counter(re.findall(r'\bfn\s+([A-Za-z0-9_]+)', text))


def test_names(text):
    return Counter(re.findall(r'#\[test\][^}]*?\bfn\s+([A-Za-z0-9_]+)', text, re.S))


base_rev = subprocess.run(
    ['git', '-C', REPO, 'merge-base', OURS, THEIRS],
    capture_output=True, text=True).stdout.strip()
print('merge-base:', base_rev)

base = fn_names(git_show(base_rev))
ours = fn_names(git_show(OURS))
theirs = fn_names(git_show(THEIRS))
with open(REPO + '\\' + REL.replace('/', '\\'), encoding='utf-8') as f:
    merged_text = f.read()
merged = fn_names(merged_text)

expected = ours + theirs - base
print('fn multiset merged == ours+theirs-base :', merged == expected)
if merged != expected:
    print('missing:', list((expected - merged).elements()))
    print('extra:', list((merged - expected).elements()))

bt = test_names(git_show(base_rev))
ot = test_names(git_show(OURS))
tt = test_names(git_show(THEIRS))
mt = test_names(merged_text)
expected_t = ot + tt - bt
print('test multiset merged == ours+theirs-base :', mt == expected_t)
if mt != expected_t:
    print('missing tests:', list((expected_t - mt).elements()))
    print('extra tests:', list((mt - expected_t).elements()))
print('counts: base fns=%d ours=%d theirs=%d merged=%d | tests ours=%d theirs=%d merged=%d'
      % (sum(base.values()), sum(ours.values()), sum(theirs.values()),
         sum(merged.values()), sum(ot.values()), sum(tt.values()),
         sum(mt.values())))

# ACC-1R additions must be present
for name in ('actor_', ):
    pass
print('has 0x13c offset marker:', '0x13c' in merged_text or '0x13C' in merged_text)
print('has 0xb0/0xb4 markers:', ('0xb0' in merged_text), ('0xb4' in merged_text))
