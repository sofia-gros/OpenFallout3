import re
import sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

TOOLS = r"A:\Project\openfo3-re\tools"
R4 = TOOLS + r"\diff-harness-r4"

# --- 1. Cargo.toml repoint
ct = R4 + r"\Cargo.toml"
t = open(ct, encoding="utf-8").read()
assert "openfo3-p10c" in t
t = t.replace("openfo3-p10c", "openfo3-int4").replace(
    "(Phase 10c copy)", "(Integration Round 4 copy)"
)
open(ct, "w", encoding="utf-8", newline="").write(t)
print("Cargo.toml repointed to openfo3-int4")

# --- 2. main.rs: imports + typed_parse arms
mp = R4 + r"\src\main.rs"
raw = open(mp, "rb").read().decode("utf-8")
eol = "\r\n" if "\r\n" in raw else "\n"
lines = raw.split(eol)

ADD_IMPORTS = [
    "SpellRecord", "MagicEffectRecord", "EnchantmentRecord", "EffectShaderRecord",
    "IngredientRecord", "WthrRecord", "ClmtRecord", "WatrRecord", "PwatRecord",
    "RegnRecord", "LgtmRecord", "GrasRecord", "TreeRecord",
]
# locate the use fo3_esm::{ ... }; block
start = next(i for i, l in enumerate(lines) if l.startswith("use fo3_esm::{"))
end = next(i for i in range(start, len(lines)) if lines[i].strip() == "};")
block = lines[start + 1 : end]
toks = [x.strip() for x in "\n".join(block).split(",") if x.strip()]
for name in ADD_IMPORTS:
    assert name not in toks, name
    toks.append(name)
# rewrap at width 100, indent 4
wrapped = []
cur = "    "
for tk in toks:
    piece = tk + ", "
    if len(cur) + len(piece) > 100 and cur.strip():
        wrapped.append(cur.rstrip())
        cur = "    " + piece
    else:
        cur += piece
if cur.strip():
    wrapped.append(cur.rstrip())
lines = lines[: start + 1] + wrapped + lines[end:]
print(f"imports: {len(toks)} names")

# typed_parse arms from p10a / p10b, verbatim
def arm_lines(harness, sigs):
    p = TOOLS + rf"\{harness}\src\main.rs"
    ls = open(p, encoding="utf-8", errors="replace").read().split("\n")
    out = []
    for s in sigs:
        hit = [l for l in ls if l.strip().startswith(f'"{s}" =>')]
        assert len(hit) == 1, (harness, s, hit)
        out.append(hit[0].rstrip("\r"))
    return out

arms = arm_lines("diff-harness-p10a", ["SPEL", "MGEF", "ENCH", "EFSH", "INGR"])
arms += arm_lines(
    "diff-harness-p10b",
    ["WTHR", "CLMT", "WATR", "PWAT", "REGN", "LGTM", "GRAS", "TREE"],
)
idx = next(i for i, l in enumerate(lines) if l.strip() == "_ => return Ok(false),")
lines = lines[:idx] + arms + lines[idx:]
open(mp, "wb").write(eol.join(lines).encode("utf-8"))
print(f"typed_parse: inserted {len(arms)} arms")

# --- 3. consumed_table.rs union of p10a + p10b + p10c
ARM_RE = re.compile(r'^\s*"([A-Z0-9_]{4})" => &\[([^\]]*)\],?\s*$')
ITEM_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')


def parse_table(harness):
    p = TOOLS + rf"\{harness}\src\consumed_table.rs"
    order = []
    table = {}
    for l in open(p, encoding="utf-8", errors="replace").read().split("\n"):
        m = ARM_RE.match(l)
        if m:
            sig = m.group(1)
            items = ITEM_RE.findall(m.group(2))
            if sig not in table:
                order.append(sig)
                table[sig] = []
            for it in items:
                if it not in table[sig]:
                    table[sig].append(it)
    return order, table


order = []
table = {}
for h in ["diff-harness-p10c", "diff-harness-p10a", "diff-harness-p10b"]:
    o, t = parse_table(h)
    for sig in o:
        if sig not in table:
            order.append(sig)
            table[sig] = []
        for it in t[sig]:
            if it not in table[sig]:
                table[sig].append(it)

src = open(TOOLS + r"\diff-harness-p10c\src\consumed_table.rs", encoding="utf-8").read()
head = src.split("Some(match rec {")[0]
out = [head + "Some(match rec {"]
for sig in order:
    items = ", ".join(f'"{it}"' for it in table[sig])
    out.append(f'        "{sig}" => &[{items}],')
out.append("        _ => return None,")
out.append("    })")
out.append("}")
text = "\n".join(out) + "\n"
text = text.replace(
    "// Generated for the Phase 4 tree; NAVM entry updated with EDID per Phase 5.",
    "// Integration Round 4 copy: per-signature union of the p10a + p10b + p10c tables.",
)
open(R4 + r"\src\consumed_table.rs", "w", encoding="utf-8", newline="").write(text)
print(f"consumed_table: {len(order)} signatures unioned")
for sig in ["SPEL", "MGEF", "ENCH", "EFSH", "INGR", "WTHR", "CLMT", "WATR", "PWAT",
            "REGN", "LGTM", "GRAS", "TREE", "IMGS", "IMAD", "CELL", "ALCH"]:
    print(f"  {sig}: {len(table.get(sig, []))} subs -> {table.get(sig)}")
print("HARNESS R4 SOURCE READY")
