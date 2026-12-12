import sys

BASE = r"A:\Project\openfo3-int4"
MODES = {
    r"crates\fo3_esm\src\lib.rs": ["tokens", "tokens"],
    r"crates\fo3_esm\src\types.rs": ["lines"],
    r"crates\fo3_esm\src\reader.rs": ["tokens", "tokens"],
    r"crates\fo3_esm\src\master.rs": ["lines", "lines", "lines", "lines", "lines"],
}


def token_union(head, other):
    def toks(ls):
        text = "\n".join(ls)
        return [t.strip() for t in text.split(",") if t.strip()]

    ht, ot = toks(head), toks(other)
    seen = set(ht)
    merged = ht + [t for t in ot if t not in seen]
    first = head[0]
    indent = first[: len(first) - len(first.lstrip())]
    lines = []
    cur = indent
    for t in merged:
        piece = t + ", "
        if len(cur) + len(piece) > 100 and cur.strip():
            lines.append(cur.rstrip())
            cur = indent + piece
        else:
            cur += piece
    if cur.strip():
        lines.append(cur.rstrip())
    return lines


def resolve(rel, modes):
    path = BASE + "\\" + rel
    raw = open(path, "rb").read().decode("utf-8")
    eol = "\r\n" if "\r\n" in raw else "\n"
    lines = raw.split(eol)
    out = []
    i = 0
    hunk = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("<<<<<<<"):
            head = []
            i += 1
            while not lines[i].startswith("======="):
                head.append(lines[i])
                i += 1
            i += 1  # skip =======
            other = []
            while not lines[i].startswith(">>>>>>>"):
                other.append(lines[i])
                i += 1
            i += 1  # skip >>>>>>>
            mode = modes[hunk]
            hunk += 1
            if mode == "lines":
                out.extend(head)
                out.extend(other)
            else:
                out.extend(token_union(head, other))
        else:
            out.append(line)
            i += 1
    assert hunk == len(modes), (rel, hunk, len(modes))
    text = eol.join(out)
    assert "<<<<<<<" not in text and ">>>>>>>" not in text, rel
    open(path, "wb").write(text.encode("utf-8"))
    print(f"resolved {rel}: {hunk} hunks, eol={'CRLF' if eol == chr(13)+chr(10) else 'LF'}")


for rel, modes in MODES.items():
    resolve(rel, modes)
print("ALL RESOLVED")
