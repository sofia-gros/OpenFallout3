#!/usr/bin/env python3
"""Generate cases_f.txt / cases_q.txt (+ casemeta.json) for the pilot.

Canon-side format is consumed by driver.cpp; the Rust harness consumes the
same files plus casemeta.json (decoded seam values / strings). All constant
values are read from the original Fallout3.exe image, never invented.
"""
import json
import random
import struct

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
exe = open(EXE, "rb").read()
peoff = struct.unpack_from("<I", exe, 0x3C)[0]
nsec = struct.unpack_from("<H", exe, peoff + 6)[0]
opt = struct.unpack_from("<H", exe, peoff + 20)[0]
secs = []
for i in range(nsec):
    o = peoff + 24 + opt + i * 40
    vsz, va, rawsz, rawoff = struct.unpack_from("<IIII", exe, o + 8)
    secs.append((va + 0x400000, vsz, rawoff))


def va2off(va):
    for sva, vsz, rawoff in secs:
        if sva <= va < sva + vsz:
            return rawoff + (va - sva)
    raise KeyError(hex(va))


def f32bits(va):
    return struct.unpack_from("<I", exe, va2off(va))[0]


def cstr(va):
    o = va2off(va)
    e = exe.index(b"\x00", o)
    return exe[o:e].decode("ascii")


def hx(b):
    return b.hex()


F32 = lambda x: struct.unpack("<I", struct.pack("<f", x))[0]

meta = {"functions": {}}

# ---------------------------------------------------------------- F batch
C_F1 = f32bits(0x00F5EF20)     # FUN_00581a30's multiplier
C_LO = f32bits(0x00F60DD4)     # FUN_00582720 lo
C_HI = f32bits(0x00F60DE0)     # FUN_00582720 hi
meta["functions"]["00581a30"] = {"const_bits": "%08x" % C_F1}
meta["functions"]["00582720"] = {"lo_bits": "%08x" % C_LO, "hi_bits": "%08x" % C_HI}

corpus_f32 = [
    0x00000000, 0x80000000, 0x3F000000, 0xBF000000, 0x3F800000, 0x40000000,
    0x42C80000, 0xC2C80000, 0x7F7FFFFF, 0x00800000, 0x00000001, 0x007FFFFF,
    0x7F800000, 0xFF800000, 0x7FC00000, 0x7F800001, 0x3DCCCCCD, 0x3EAAAAAB,
]
rng = random.Random(0xF3)
for _ in range(16):
    corpus_f32.append(rng.getrandbits(32))

lines_f = []
lines_f.append("ROW 00581a30 PASS")
cid = 0
for cw in (0x007F, 0x027F, 0x037F):
    for v in corpus_f32:
        cid += 1
        lines_f.append("CASE f1_%03d F1 %04x 00 f32:%08x" % (cid, cw, v))
        lines_f.append("SET D ?FUN_00f5ef20@@3MA %s" % struct.pack("<I", C_F1).hex())
        lines_f.append("RUN")
lines_f.append("ROW 00582720 PASS")
pairs = []
for cnt in (0, 1, 2, 255, 256, 1000, 65535):
    for t in (0x00000000, 0x3F000000, 0x3F800000):
        pairs.append((cnt, t))
for t in (0xBF000000, 0x40000000, 0x3DCCCCCD, 0x3EAAAAAB, 0x7F7FFFFF,
          0x7F800000, 0x7FC00000, 0x00000001):
    pairs.append((7, t))
for _ in range(12):
    pairs.append((rng.randrange(0, 65536), rng.getrandbits(32)))
cid = 0
for cw in (0x007F, 0x027F, 0x037F):
    for cnt, t in pairs:
        cid += 1
        lines_f.append("CASE f2_%03d F2 %04x 00 u16:%d f32:%08x" % (cid, cw, cnt, t))
        lines_f.append("SET D ?DAT_00f60dd4@@3MA %s" % struct.pack("<I", C_LO).hex())
        lines_f.append("SET D ?DAT_00f60de0@@3MA %s" % struct.pack("<I", C_HI).hex())
        lines_f.append("RUN")

# ---------------------------------------------------------------- Q batch
FMT_50F530 = cstr(0x00DD2198)
FMT_512B00 = cstr(0x00DD2D8C)
meta["functions"]["0050f530"] = {"fmt": FMT_50F530}
meta["functions"]["00512b00"] = {"fmt": FMT_512B00}
meta["functions"]["005122d0"] = {"fmt": "VATS Mode >> %0.2f"}
meta["functions"]["00512110"] = {"fmt": "GetDestroyed >> %.0f"}

lines_q = []
# Q1 / Q2: zero queries with debug flag on/off
for va, tgt, fmtsym, fmt in (
    ("0050f530", "Q1", "?DAT_00dd2198@@3QBDB", FMT_50F530),
    ("00512b00", "Q2", "?DAT_00dd2d8c@@3QBDB", FMT_512B00),
):
    lines_q.append("ROW %s MISMATCH" % va)
    cid = 0
    for cw in (0x007F, 0x027F):
        for flag in (0, 1):
            cid += 1
            lines_q.append("CASE %s_%d %s %04x 00 i32:0 i32:0 i32:0 out64:0"
                           % (tgt.lower(), cid, tgt, cw))
            lines_q.append("SET T ?DAT_0117c250@@3_NA %02x" % flag)
            lines_q.append("SET D %s %s" % (fmtsym, hx(fmt.encode() + b"\x00")))
            lines_q.append("RUN")
# Q3: VATS mode query; int -> double conversion probes FILD precision
lines_q.append("ROW 005122d0 MISMATCH")
ints = [0, 1, -1, 16777216, 16777217, 123456789, 2147483647, -2147483648]
cid = 0
for cw in (0x007F, 0x027F):
    for v in ints:
        for logging in (0, 1):
            cid += 1
            lines_q.append("CASE q3_%02d Q3 %04x 00 i32:0 i32:0 i32:0 out64:0" % (cid, cw))
            lines_q.append("SET D ?DAT_0108d0a0@f3m_005122d0@@3HA %s"
                           % struct.pack("<i", v).hex())
            tls = bytearray(0x251)
            tls[0x250] = logging
            lines_q.append("SET T ?g_tlsData@f3m_005122d0@@3UTLSData_5122d0@1@A %s"
                           % bytes(tls).hex())
            lines_q.append("RUN")
# Q4: destroyed query; flags bit 23, ref null/non-null, debug byte at +0x250
lines_q.append("ROW 00512110 MISMATCH")
flagvals = [0x00000000, 0x00800000, 0xFF800000, 0x007FFFFF, 0xFFFFFFFF, 0x00000001]
cid = 0
for dbg in (0, 1):
    for fl in flagvals:
        cid += 1
        lines_q.append("CASE q4_%02d Q4 007f 00 ptr:0 null i32:0 out64:64" % cid)
        form = struct.pack("<III", 0, 0, fl)
        lines_q.append("SETFIX 0 %s" % form.hex())
        tls = bytearray(0x251)
        tls[0x250] = dbg
        lines_q.append("SET T ?g_condDebug00512110@@3PADA %s" % bytes(tls).hex())
        lines_q.append("RUN")
# ref == null
cid += 1
lines_q.append("CASE q4_%02d Q4 007f 00 null null i32:0 out64:64" % cid)
tls = bytearray(0x251); tls[0x250] = 1
lines_q.append("SET T ?g_condDebug00512110@@3PADA %s" % bytes(tls).hex())
lines_q.append("RUN")

open("cases_f.txt", "w").write("\n".join(lines_f) + "\n")
open("cases_q.txt", "w").write("\n".join(lines_q) + "\n")
json.dump(meta, open("casemeta.json", "w"), indent=1)
print("cases_f lines:", len(lines_f), " cases_q lines:", len(lines_q))
print("F1 const:", hex(C_F1), " F2 lo/hi:", hex(C_LO), hex(C_HI))
print("fmt 50f530:", FMT_50F530, "| fmt 512b00:", FMT_512B00)
