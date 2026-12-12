import subprocess, sys, hashlib, difflib

REPO = r"A:\Project\openfo3-int6"
PATH = r"crates/fo3_gamebryo_core/src/extra_data.rs"
FULL = REPO + "\\" + PATH.replace("/", "\\")
MODE = sys.argv[1] if len(sys.argv) > 1 else "check"

raw = open(FULL, "rb").read()
text = raw.decode("utf-8")
lines = text.splitlines()

starts = [i for i, l in enumerate(lines) if l.startswith("<<<<<<<")]
seps = [i for i, l in enumerate(lines) if l == "======="]
ends = [i for i, l in enumerate(lines) if l.startswith(">>>>>>>")]
assert len(starts) == 1 and len(seps) == 1 and len(ends) == 1, (starts, seps, ends)
s, m, e = starts[0], seps[0], ends[0]
cfg_i = s - 1
assert lines[cfg_i] == "#[cfg(test)]", lines[cfg_i]
prefix = lines[:cfg_i]
cfg = lines[cfg_i]
head_block = lines[s + 1 : m]
inc_block = lines[m + 1 : e]
suffix = lines[e + 1 :]
print("markers(1-based):", s + 1, m + 1, e + 1, "total:", len(lines))
print("head_block lines:", len(head_block), "first:", head_block[0])
print("inc_block lines:", len(inc_block), "first:", inc_block[0])
print("suffix:", suffix)
assert head_block[0].startswith("mod bespoke8a_get_or_create_tests")
assert inc_block[0].startswith("mod bespoke8d1a_tests")
assert suffix == ["    }", "}"], suffix
assert prefix[-2:] == ["}", ""], prefix[-3:]
print("prefix sha256:", hashlib.sha256("\n".join(prefix).encode()).hexdigest())

def git_show(ref):
    out = subprocess.run(
        ["git", "-C", REPO, "show", f"{ref}:{PATH}"],
        capture_output=True, check=True,
    ).stdout.decode("utf-8")
    return out.splitlines()

def tail_from_mod(vlines, modname):
    idx = [i for i, l in enumerate(vlines) if l.startswith(f"mod {modname}")]
    assert len(idx) == 1, (modname, idx)
    i = idx[0]
    assert vlines[i - 1] == "#[cfg(test)]"
    return vlines[i - 1 :], vlines[: i - 1]

head_ver = git_show("HEAD")
inc_ver = git_show("refs/int32/w70")
head_tail, head_prefix = tail_from_mod(head_ver, "bespoke8a_get_or_create_tests")
inc_tail, inc_prefix = tail_from_mod(inc_ver, "bespoke8d1a_tests")
print("HEAD tail == [cfg]+head_block+suffix:", head_tail == [cfg] + head_block + suffix, "head_tail lines:", len(head_tail))
print("INC  tail == [cfg]+inc_block+suffix :", inc_tail == [cfg] + inc_block + suffix, "inc_tail lines:", len(inc_tail))
assert head_tail == [cfg] + head_block + suffix
assert inc_tail == [cfg] + inc_block + suffix

# Production-region diffs: merged prefix vs each side's prefix must be exactly
# the OTHER side's production changes (no test-module content involved).
def diffstat(a, b):
    d = list(difflib.unified_diff(a, b, lineterm=""))
    adds = sum(1 for l in d if l.startswith("+") and not l.startswith("+++"))
    dels = sum(1 for l in d if l.startswith("-") and not l.startswith("---"))
    hunks = sum(1 for l in d if l.startswith("@@"))
    return adds, dels, hunks

print("prefix vs HEAD prefix (expect incoming production only): +/++/hunks =", diffstat(head_prefix, prefix))
print("prefix vs INC  prefix (expect HEAD production only)    : +/++/hunks =", diffstat(inc_prefix, prefix))
d1 = list(difflib.unified_diff(inc_prefix, prefix, lineterm=""))
print("inc_prefix->prefix diff sample:")
for l in d1[:80]:
    print("   ", l[:120])

resolved = prefix + [cfg] + head_block + suffix + [""] + [cfg] + inc_block + suffix
print("resolved total lines:", len(resolved))
for modname in [
    "add_link_position_tests",
    "bespoke_get_or_create_tests",
    "bespoke7_get_or_create_tests",
    "bespoke8a_get_or_create_tests",
    "bespoke8d1a_tests",
]:
    n = sum(1 for l in resolved if l.startswith(f"mod {modname}"))
    print(f"module {modname}: {n}")
    assert n == 1, modname
assert not any(l.startswith("<<<<<<<") or l.startswith(">>>>>>>") or l == "=======" for l in resolved)
# Order check: bespoke8a module before bespoke8d1a module
ia = [i for i, l in enumerate(resolved) if l.startswith("mod bespoke8a")][0]
ib = [i for i, l in enumerate(resolved) if l.startswith("mod bespoke8d1a")][0]
assert ia < ib
print("order: bespoke8a @", ia + 1, " bespoke8d1a @", ib + 1)
# Proof equivalents: resolved minus one side's module == merged prefix + other side's module
minus_head = prefix + [""] + [cfg] + inc_block + suffix
minus_inc = prefix + [cfg] + head_block + suffix
rh = resolved[: len(prefix)] + resolved[len(prefix) + len([cfg] + head_block + suffix) :]
assert rh == minus_head, "resolved minus head module mismatch"
ri = resolved[: len(prefix) + len([cfg] + head_block + suffix)]
assert ri == minus_inc, "resolved minus inc module mismatch"
assert resolved[len(prefix) + len([cfg] + head_block + suffix) :] == [""] + [cfg] + inc_block + suffix
print("minus-head-module and minus-inc-module decompositions: OK")

if MODE == "write":
    out = ("\r\n".join(resolved) + "\r\n").encode("utf-8")
    open(FULL, "wb").write(out)
    print("WROTE resolved file bytes:", len(out))
else:
    print("CHECK ONLY - no write")
