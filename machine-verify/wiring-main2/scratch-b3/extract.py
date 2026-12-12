import re, os, sys
base = os.path.expanduser("~/workspace/openfallout3/f3_decomp/src")
vas = "00405170 00431ba0 004340e0 0046b710 0048f9b0 004c0cc0 00539fa0 0056a290 0056ca20 005e9a60 00609300 00619140 0061aef0 0061cfd0 006a0250 006bd950 006beb00 006c3990 006e4fd0 006ef260 006ef370 007241b0 007a91b0 00829880 0084c0d0 0089f910 00ab5ca0 00af0de0 00b458f0".split()
# index files per block prefix
out = open(os.path.expanduser("~/workspace/openfallout3/machine-verify/wiring-main2/scratch-b3/bodies.txt"), "w")
for va in vas:
    blk = va[:4]
    cands = []
    for root, _, files in os.walk(base):
        for f in files:
            if f.startswith("f3blk_" + blk) and f.endswith(".cpp"):
                cands.append(os.path.join(root, f))
    found = None
    for path in sorted(cands):
        text = open(path, errors="replace").read()
        # definition: FUN_va( ... ) \n{ or { on same region; search occurrences
        for m in re.finditer(r"FUN_" + va + r"\s*\(", text):
            # find opening brace after m
            b = text.find("{", m.start())
            if b < 0: continue
            # ensure it's a definition (brace before any ';' )
            semi = text.find(";", m.start())
            if 0 <= semi < b: continue
            depth = 0; i = b
            while i < len(text):
                if text[i] == "{": depth += 1
                elif text[i] == "}":
                    depth -= 1
                    if depth == 0: break
                i += 1
            # include signature start: back to line start / previous decl start
            start = text.rfind("\n", 0, m.start()) + 1
            # extend back over return-type lines: previous non-empty lines that are part of decl
            found = (path, text[start:i+1])
            break
        if found: break
    out.write("="*20 + " VA " + va + " FILE " + (os.path.basename(found[0]) if found else "NOTFOUND") + "\n")
    out.write((found[1] if found else "") + "\n")
out.close()
print("done")
