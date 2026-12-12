import subprocess, sys

ROOT = r"A:\Project\openfo3-s2-w75"
W07 = "f4b9ca72e9fe28465d50e4f7f8b89add4bd14ce8"

def git_show(spec):
    out = subprocess.run(["git", "-C", ROOT, "show", spec],
                         capture_output=True, check=True).stdout
    return out.decode("utf-8")

def read(path):
    with open(path, "r", encoding="utf-8", newline="") as f:
        return f.read()

def write(path, text):
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)

# ---------- 1. fo3_combat/src/lib.rs conflict resolution ----------
p = ROOT + r"\crates\fo3_combat\src\lib.rs"
lines = read(p).split("\n")
drop_exact = {
    "pub use hit::{gun_spread_deg, vats_hit_chance, Posture, VatsChanceInput};",
    "pub use rng::{CombatRng, ScriptedRng, XorShiftRng};",
}
out = []
for ln in lines:
    s = ln.rstrip("\r")
    if s.startswith("<<<<<<<") or s.startswith("=======") or s.startswith(">>>>>>>"):
        continue
    if s in drop_exact:
        continue
    out.append(ln)
text = "\n".join(out)
assert "<<<<<<<" not in text and ">>>>>>>" not in text
assert "pub use hit::{gun_spread_deg, vats_hit_chance, Posture, VatsChanceInput, VatsTarget, VatsWeapon};" in text
assert "pub use rng::{CombatRng, GlobalRng, ScriptedRng};" in text
assert "XorShiftRng" not in text, "combat lib.rs must not reference XorShiftRng after drop branch"
write(p, text)
print("combat lib.rs resolved: hit=HEAD line, rng=GlobalRng line, XorShiftRng export DROPPED")

# ---------- 2. fo3_ui/src/lib.rs export union ----------
p = ROOT + r"\crates\fo3_ui\src\lib.rs"
text = read(p)
old = "pub use rng::{GlobalRng, ScriptedRng, UiRng};"
new = "pub use rng::{GlobalRng, ScriptedRng, UiRng, XorShiftRng};"
assert text.count(old) == 1, text.count(old)
write(p, text.replace(old, new))
print("ui lib.rs resolved: rng re-export union now includes GlobalRng + XorShiftRng")

# ---------- 3. fo3_ui/src/rng.rs restore XorShiftRng alongside GlobalRng ----------
pre = git_show("HEAD:crates/fo3_ui/src/rng.rs").split("\n")
start = next(i for i, l in enumerate(pre) if l.startswith("/// xorshift64"))
impl_i = next(i for i, l in enumerate(pre) if l.startswith("impl UiRng for XorShiftRng"))
end = next(i for i in range(impl_i, len(pre)) if pre[i] == "}")
block = pre[start:end + 1]
assert any("pub struct XorShiftRng" in l for l in block)
print("extracted XorShiftRng block from HEAD (ccd46fd): %d lines" % len(block))

p = ROOT + r"\crates\fo3_ui\src\rng.rs"
cur = read(p).split("\n")
assert not any("XorShiftRng" in l for l in cur), "merged ui rng.rs should not yet contain XorShiftRng"
si = next(i for i, l in enumerate(cur) if l.startswith("pub struct ScriptedRng"))
ins = si
while ins > 0 and (cur[ins - 1].startswith("///") or cur[ins - 1].startswith("#[")):
    ins -= 1
merged = cur[:ins] + block + [""] + cur[ins:]
write(p, "\n".join(merged))

# verify: removing the inserted block reproduces w07 byte-identically (modulo final newline handling)
w07 = git_show(W07 + ":crates/fo3_ui/src/rng.rs")
recon = "\n".join(merged[:ins] + merged[ins + len(block) + 1:])
assert recon == w07, "ui rng.rs minus restored block != w07"
print("ui rng.rs: GlobalRng code byte-identical to w07 (verified by block-removal reconstruction)")

# ---------- 4. combat rng.rs untouched by this script: assert == w07 ----------
c = read(ROOT + r"\crates\fo3_combat\src\rng.rs")
assert c == git_show(W07 + ":crates/fo3_combat/src/rng.rs")
print("combat rng.rs: byte-identical to w07 (untouched)")
print("ALL RESOLUTIONS OK")
