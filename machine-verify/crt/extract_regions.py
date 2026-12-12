#!/usr/bin/env python3
"""Extract the CRT __CI* code regions from Fallout3.exe.

Produces:
  crt_regions.json - manifest (per region: routine, kind, VA, size, sha256,
                     absolute memory references, external call/jump targets,
                     x87/SSE2 instruction census)
  crt_bytes.bin    - concatenated region bytes (order = manifest order)
  crt_bytes.rs     - generated Rust manifest referencing crt_bytes.bin
Extents: from region start to the next function_index.json start, trailing
0xCC (int3) padding trimmed. Two spans (support cluster, two-arg dispatcher)
use explicit ends because they contain several index starts inside.
"""
import json, hashlib, bisect, struct
import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
OUTDIR = "/home/hatch/workspace/openfallout3/machine-verify/crt"

# (routine, kind, start_va, explicit_end_va or None)
REGIONS = [
    ("sqrt",  "wrapper", 0x00BFF9A0, None),
    ("sqrt",  "x87_body", 0x00BFF9BD, None),
    ("asin",  "wrapper", 0x00C03200, None),
    ("asin",  "x87_body", 0x00C03258, None),
    ("asin",  "sse2_entry", 0x00C0F790, None),
    ("asin",  "sse2_core", 0x00C0F7AE, None),
    ("atan",  "wrapper", 0x00C03350, None),
    ("atan",  "x87_body", 0x00C033A8, None),
    ("atan",  "sse2_entry", 0x00C0FD10, None),
    ("atan",  "sse2_core", 0x00C0FD2E, None),
    ("atan2", "thunk", 0x00C0343A, None),
    ("fmod",  "thunk_body", 0x00C0345A, None),
    ("pow",   "wrapper", 0x00C03980, None),
    ("pow",   "x87_body", 0x00C039DD, None),
    ("pow",   "sse2_entry", 0x00C11740, None),
    ("pow",   "sse2_core", 0x00C11759, None),
    ("pow",   "helper_a", 0x00C1250B, None),
    ("pow",   "helper_b", 0x00C124A7, None),
    ("cos",   "wrapper", 0x00C04090, None),
    ("cos",   "x87_body", 0x00C040E8, None),
    ("cos",   "sse2_entry", 0x00C13100, None),
    ("cos",   "sse2_core", 0x00C1311E, None),
    ("sin",   "wrapper", 0x00C041C0, None),
    ("sin",   "x87_body", 0x00C04218, None),
    ("sin",   "sse2_entry", 0x00C132B0, None),
    ("sin",   "sse2_core", 0x00C132CE, None),
    ("acos",  "wrapper", 0x00C042F0, None),
    ("acos",  "x87_body", 0x00C04348, None),
    ("acos",  "sse2_entry", 0x00C13480, None),
    ("acos",  "sse2_core", 0x00C1349E, None),
    ("tan",   "wrapper", 0x00C046E0, None),
    ("tan",   "x87_body", 0x00C04738, None),
    ("tan",   "sse2_entry", 0x00C14E20, None),
    ("tan",   "sse2_core", 0x00C14E3E, None),
    ("log",   "wrapper", 0x00C04A60, None),
    ("log",   "x87_body", 0x00C04AB8, None),
    ("log",   "sse2_entry", 0x00C15080, None),
    ("log",   "sse2_core", 0x00C1509E, None),
    ("exp",   "wrapper", 0x00C04E1C, None),
    ("exp",   "sse2_entry", 0x00C15310, None),
    ("exp",   "sse2_core", 0x00C1532E, None),
    ("log10", "wrapper", 0x00C057D0, None),
    ("log10", "x87_body", 0x00C05828, None),
    ("log10", "sse2_entry", 0x00C155F0, None),
    ("log10", "sse2_core", 0x00C1560E, None),
    ("shared", "twoarg_dispatch", 0x00C100B0, 0x00C10360),
    ("shared", "fmod_sse2_dispatch", 0x00C10D3C, None),
    ("shared", "fmod_core", 0x00C10B36, None),
    ("shared", "support_cluster", 0x00C0BBC0, 0x00C0BDAC),
    ("shared", "twoarg_support_a", 0x00C0B9F0, None),
    ("shared", "twoarg_support_b", 0x00C0BA57, None),
    ("shared", "sse2_error_helper", 0x00C0DEF2, None),
    ("pow",   "helper_c", 0x00C03BA2, None),
    ("shared", "support_extra", 0x00C0BBA9, None),
    ("shared", "reporter_core", 0x00C1BC72, None),
    ("shared", "sse2_err_dep_a", 0x00C0C00D, None),
    ("shared", "sse2_err_dep_b", 0x00C02A76, None),
]

pe = pefile.PE(EXE)
BASE = pe.OPTIONAL_HEADER.ImageBase
secs = []
for s in pe.sections:
    secs.append((BASE + s.VirtualAddress, s.Misc_VirtualSize, s.PointerToRawData,
                 s.SizeOfRawData, s.Name.decode(errors="replace").strip("\x00")))

def sec_of(va):
    for lo, vs, praw, sraw, name in secs:
        if lo <= va < lo + vs:
            return name
    return "?"

def read(va, n):
    for lo, vs, praw, sraw, name in secs:
        if lo <= va < lo + vs:
            if va - lo >= sraw:
                return b"\x00" * n
            with open(EXE, "rb") as f:
                f.seek(praw + (va - lo))
                return f.read(n)
    return None

with open(FINDEX) as f:
    starts = sorted(int(e["address"], 16) for e in json.load(f))

def next_start(va):
    i = bisect.bisect_right(starts, va)
    return starts[i] if i < len(starts) else va + 0x1000

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True
X87_TRANSC = {"fsin", "fcos", "fsincos", "fptan", "fpatan", "fyl2x", "f2xm1",
              "fscale", "fprem", "fprem1", "fsqrt"}

manifest = []
blob = bytearray()
spans = []
raw_regions = []
for routine, kind, start, explicit_end in REGIONS:
    end = explicit_end if explicit_end else next_start(start)
    data = read(start, end - start)
    # trim trailing int3 padding
    trimmed = data.rstrip(b"\xcc")
    raw_regions.append((routine, kind, start, trimmed))
    spans.append((start, start + len(trimmed)))

def inside(va):
    return any(lo <= va < hi for lo, hi in spans)

for routine, kind, start, data in raw_regions:
    absrefs = {}
    ext_targets = set()
    census = {}
    for ins in md.disasm(data, start):
        census[ins.mnemonic] = census.get(ins.mnemonic, 0) + 1
        for op in ins.operands:
            if op.type == 3 and op.mem.base == 0 and op.mem.index == 0:
                d = op.mem.disp & 0xFFFFFFFF
                if BASE <= d < 0x1200000:
                    absrefs.setdefault(d, sec_of(d))
            if op.type == 2 and ins.mnemonic in ("call", "jmp"):
                t = op.imm
                if not inside(t):
                    ext_targets.add(t)
    off = len(blob)
    blob += data
    absref_list = []
    for d, sec in sorted(absrefs.items()):
        entry = {"va": d, "section": sec}
        if sec == ".rdata":
            raw8 = read(d, 8)
            entry["f64"] = struct.unpack("<d", raw8)[0]
        absref_list.append(entry)
    manifest.append({
        "routine": routine, "kind": kind, "va": start, "size": len(data),
        "blob_offset": off, "sha256": hashlib.sha256(data).hexdigest(),
        "x87_transcendentals": sorted(m for m in census if m in X87_TRANSC),
        "n_insns": sum(census.values()),
        "abs_refs": absref_list,
        "external_targets": sorted(ext_targets),
    })

with open(f"{OUTDIR}/crt_regions.json", "w") as f:
    json.dump({"image_base": BASE, "total_bytes": len(blob), "regions": manifest}, f, indent=1)
with open(f"{OUTDIR}/crt_bytes.bin", "wb") as f:
    f.write(blob)

# generated Rust manifest
lines = []
lines.append("// @generated by extract_regions.py from Fallout3.exe (MSVC 2005 CRT, statically linked).")
lines.append("// Byte regions of the __CI* math routines and their shared helpers.")
lines.append("// See CRT-PORT-REPORT.md for the mapping, semantics and inspection plan.")
lines.append("")
lines.append("/// Concatenated original machine-code regions, in REGIONS order.")
lines.append("pub static CRT_BYTES: &[u8] = include_bytes!(\"crt_bytes.bin\");")
lines.append("")
lines.append("/// One extracted code region of the original CRT implementation.")
lines.append("pub struct CrtRegion {")
lines.append("    pub routine: &'static str,")
lines.append("    pub kind: &'static str,")
lines.append("    /// Virtual address in the original image (image base 0x400000).")
lines.append("    pub va: u32,")
lines.append("    /// Offset into CRT_BYTES.")
lines.append("    pub offset: usize,")
lines.append("    pub size: usize,")
lines.append("    pub sha256: &'static str,")
lines.append("}")
lines.append("")
lines.append("pub static REGIONS: &[CrtRegion] = &[")
for m in manifest:
    lines.append(f"    CrtRegion {{ routine: \"{m['routine']}\", kind: \"{m['kind']}\", "
                 f"va: 0x{m['va']:08x}, offset: {m['blob_offset']}, size: {m['size']}, "
                 f"sha256: \"{m['sha256']}\" }},")
lines.append("];")
lines.append("")
with open(f"{OUTDIR}/crt_bytes.rs", "w") as f:
    f.write("\n".join(lines))

total = sum(m["size"] for m in manifest)
print(f"regions: {len(manifest)}  total bytes: {total}")
for m in manifest:
    print(f"{m['routine']:7s} {m['kind']:18s} 0x{m['va']:08x} size={m['size']:5d} insns={m['n_insns']:4d} "
          f"x87t={','.join(m['x87_transcendentals']) or '-':28s} absrefs={len(m['abs_refs'])} ext={len(m['external_targets'])}")
