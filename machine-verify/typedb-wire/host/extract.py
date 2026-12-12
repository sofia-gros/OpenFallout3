#!/usr/bin/env python3
"""Foundation: Fallout3.exe image reader + f3_decomp canon block extractor.

PATCHED (extract-fix lane, 2026-12-10): VA->byte mapping now honours the PE
zero-fill tail. Bytes at a section-relative offset >= SizeOfRawData (but
within VirtualSize) are zero in the loaded image; the previous reader mapped
them to file offsets past the section's raw data and returned unrelated
bytes (the cause of the 6 f4 identity mismatches in S-REPLACE).
"""
import re
import struct

EXE_PATH = "/home/hatch/workspace/openfallout3/playercam-work/Fallout3.exe"
CANON_ROOT = "/home/hatch/workspace/openfallout3/f3_decomp"


class Image:
    def __init__(self, path=EXE_PATH):
        self.data = open(path, "rb").read()
        assert self.data[:2] == b"MZ"
        pe = struct.unpack_from("<I", self.data, 0x3C)[0]
        assert self.data[pe:pe + 4] == b"PE\0\0"
        nsec = struct.unpack_from("<H", self.data, pe + 6)[0]
        opt = struct.unpack_from("<H", self.data, pe + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe + 24 + 28)[0]
        self.sections = []
        off = pe + 24 + opt
        for i in range(nsec):
            name, vsize, vaddr, rawsize, rawoff = struct.unpack_from(
                "<8sIIII", self.data, off + 40 * i)[:5]
            self.sections.append((name.rstrip(b"\0").decode(), vaddr, vsize, rawoff, rawsize))

    def _locate(self, rva):
        """Return (section_tuple, offset_within_section) or (None, None)."""
        for s in self.sections:
            _name, vaddr, vsize, _rawoff, rawsize = s
            if vaddr <= rva < vaddr + max(vsize, rawsize):
                return s, rva - vaddr
        return None, None

    def va_to_off(self, va):
        """File offset for a VA that is backed by raw section data.

        Raises KeyError for VAs in a section's zero-fill tail (no file
        offset exists) and for VAs outside every section.
        """
        rva = va - self.image_base
        s, within = self._locate(rva)
        if s is None:
            raise KeyError("VA %08x not in any section" % va)
        _name, _vaddr, _vsize, rawoff, rawsize = s
        if within >= rawsize:
            raise KeyError("VA %08x in zero-fill tail (no file bytes)" % va)
        return rawoff + within

    def read(self, va, n):
        out = bytearray(n)
        for i in range(n):
            cur = va + i
            s, within = self._locate(cur - self.image_base)
            if s is None:
                raise KeyError("VA %08x not in any section" % cur)
            _name, _vaddr, _vsize, rawoff, rawsize = s
            if within < rawsize:
                out[i] = self.data[rawoff + within]
            # else: zero-fill tail -> byte stays 0
        return bytes(out)

    def u32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def u8(self, va):
        return self.read(va, 1)[0]

    def f32bits(self, va):
        return self.u32(va)

    def cstr(self, va, maxlen=512):
        buf = self.read(va, maxlen)
        end = buf.find(b"\0")
        if end < 0:
            end = maxlen
        return buf[:end].decode("utf-8", errors="replace")


def extract_block(unit_path, va_hex):
    """Extract the canon source block for function FUN_<va_hex> from a unit file.

    Returns (block_text, func_def_text) or (None, reason).
    The block includes the enclosing namespace's declarations when present.
    """
    src = open(unit_path, encoding="utf-8", errors="replace").read()
    fname = "FUN_" + va_hex.lower()
    # find definition: name '(' ... ')' (const)? '{' with no ';' before '{'
    defs = []
    for m in re.finditer(re.escape(fname) + r"\s*\(", src):
        i = m.start()
        # scan forward to first '{' or ';'
        j = i
        depth = 0
        while j < len(src):
            c = src[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            elif c == ";" and depth == 0:
                break
            elif c == "{" and depth == 0:
                defs.append((i, j))
                break
            j += 1
    if not defs:
        return None, "no definition found"
    if len(defs) > 1:
        return None, "multiple definitions (%d)" % len(defs)
    dstart, brace = defs[0]
    # end of function definition: matching brace
    depth = 0
    j = brace
    while j < len(src):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                break
        j += 1
    fend = j + 1
    func_text = src[dstart:fend]
    # statement start: back to beginning of the declaration line(s) — walk back
    # over the return type: find start of line, then include preceding lines
    # that are part of the signature (rarely wrapped).
    line_start = src.rfind("\n", 0, dstart) + 1
    # enclosing namespace f3m_<va> ?
    ns = None
    for m in re.finditer(r"namespace\s+f3m_" + va_hex.lower() + r"\s*\{", src):
        if m.start() < dstart:
            ns = m
    if ns is not None and (dstart - ns.start()) < 20000:
        # block = from just above namespace (attached externs / @f3 comment)
        bstart = ns.start()
        # walk back over attached non-blank lines (extern decls, comments)
        pos = bstart
        while True:
            prev_nl = src.rfind("\n", 0, pos - 1)
            prev_line = src[prev_nl + 1:pos].rstrip("\n")
            if prev_line.strip() == "" :
                break
            if re.match(r"\s*(extern|//|/\*|\*|struct|class|union|typedef|__declspec)", prev_line) or prev_line.rstrip().endswith(";"):
                # only attach if it is a declaration/comment line, not code
                if "{" in prev_line or "}" in prev_line:
                    break
                pos = prev_nl + 1
            else:
                break
        bstart = pos
        # block end: matching brace of namespace
        depth = 0
        j = src.index("{", ns.start())
        while j < len(src):
            if src[j] == "{":
                depth += 1
            elif src[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        bend = j + 1
        return src[bstart:bend], func_text
    # top-level function: block = the definition plus file-scope declarations
    # are resolved separately by the caller (whole-file decl scan).
    return src[line_start:fend], func_text


if __name__ == "__main__":
    img = Image()
    print("image_base=%08x sections=%s" % (img.image_base, [s[0] for s in img.sections]))
    import json
    rows = json.load(open("/home/hatch/workspace/openfallout3/machine-verify/phase2/harness/s_rows.json"))
    ok = bad = 0
    for r in rows:
        if r["unit"] == "ca":
            ova = int(r["setting_va"].replace("DAT_", ""), 16)
            vtbl = img.u32(ova)
            val = img.u32(ova + 4)
            nptr = img.u32(ova + 8)
            name = img.cstr(nptr)
            good = (vtbl == int(r["exe_vtbl"], 16) and val == int(r["exe_value"], 16)
                    and name == r["exe_name"])
            print("ca %s vtbl=%08x val=%08x name=%r %s" % (r["va"], vtbl, val, name, "OK" if good else "MISMATCH vs " + str(r)))
            ok += good
            bad += not good
        elif r["unit"] == "f4":
            name = img.cstr(int(r["name_dat"].replace("DAT_", ""), 16))
            val = img.u32(int(r["value_dat"].replace("DAT_", ""), 16))
            good = name == r["exe_name"] and val == int(r["exe_value"], 16)
            print("f4 %s val=%08x name=%r %s" % (r["va"], val, name, "OK" if good else "MISMATCH"))
            ok += good
            bad += not good
    print("exe extraction check: ok=%d bad=%d" % (ok, bad))
