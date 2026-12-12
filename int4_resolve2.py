import sys

BASE = r"A:\Project\openfo3-int4"
MODES = {
    r"crates\fo3_esm\src\lib.rs": ["tokens"],
    r"crates\fo3_esm\src\master.rs": ["lines", "lines", "lines"],
    r"crates\fo3_esm\src\reader.rs": ["tokens", "tokens"],
    r"crates\fo3_esm\src\records\cell.rs": ["cell_imports", "lines", "lines", "lines"],
    r"crates\fo3_esm\src\records\mod.rs": ["mod_exports"],
}


def toks_of(lines):
    text = "\n".join(lines)
    return [t.strip() for t in text.split(",") if t.strip()]


def wrap_tokens(tokens, indent, width=100):
    lines = []
    cur = indent
    for t in tokens:
        piece = t + ", "
        if len(cur) + len(piece) > width and cur.strip():
            lines.append(cur.rstrip())
            cur = indent + piece
        else:
            cur += piece
    if cur.strip():
        lines.append(cur.rstrip())
    return lines


def token_union(head, other):
    ht, ot = toks_of(head), toks_of(other)
    seen = set(ht)
    merged = ht + [t for t in ot if t not in seen]
    first = head[0]
    indent = first[: len(first) - len(first.lstrip())]
    return wrap_tokens(merged, indent)


def cell_imports(head, other):
    # head[0] = "use crate::records::lgtm::LgtmRecord;"
    # head[1] = "use crate::types::{", head[2:] = token lines
    # other[0] = "use crate::types::{", other[1:] = token lines
    assert "lgtm" in head[0], head[0]
    ht = toks_of(head[2:])
    ot = toks_of(other[1:])
    seen = set(ht)
    merged = ht + [t for t in ot if t not in seen]
    return [head[0], head[1]] + wrap_tokens(merged, "    ")


def mod_exports(head, other):
    extra = [l for l in other if "image_space" in l]
    assert len(extra) == 1, other
    return head + extra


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
            i += 1
            other = []
            while not lines[i].startswith(">>>>>>>"):
                other.append(lines[i])
                i += 1
            i += 1
            mode = modes[hunk]
            hunk += 1
            if mode == "lines":
                out.extend(head)
                out.extend(other)
            elif mode == "tokens":
                out.extend(token_union(head, other))
            elif mode == "cell_imports":
                out.extend(cell_imports(head, other))
            elif mode == "mod_exports":
                out.extend(mod_exports(head, other))
            else:
                raise ValueError(mode)
        else:
            out.append(line)
            i += 1
    assert hunk == len(modes), (rel, hunk, len(modes))
    text = eol.join(out)
    assert "<<<<<<<" not in text and ">>>>>>>" not in text, rel
    open(path, "wb").write(text.encode("utf-8"))
    print(f"resolved {rel}: {hunk} hunks")


for rel, modes in MODES.items():
    resolve(rel, modes)
print("ALL RESOLVED")
