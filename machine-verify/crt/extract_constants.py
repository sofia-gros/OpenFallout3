#!/usr/bin/env python3
"""Read the key .rdata/.data constants the CRT math routines use, and check which
CW-normalization pattern each x87 body uses (fldcw [const] vs call 0xc0bc35)."""
import struct, re
import pefile

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
pe = pefile.PE(EXE)
BASE = pe.OPTIONAL_HEADER.ImageBase

def read(va, n):
    for s in pe.sections:
        lo = BASE + s.VirtualAddress
        if lo <= va < lo + s.Misc_VirtualSize:
            if va - lo >= s.SizeOfRawData:
                return b"\x00" * n  # zero-fill tail (no raw bytes in file)
            off = s.PointerToRawData + (va - lo)
            with open(EXE, "rb") as f:
                f.seek(off)
                return f.read(n)
    return None

def f80(b):
    sig, exp = struct.unpack("<QH", b)
    e = exp & 0x7FFF
    try:
        approx = (sig / 2**64) * 2.0**(e - 16383) if e else 0.0
        s = f"{approx:.17g}"
    except OverflowError:
        s = "(overflow/inf-nan pattern)"
    return f"sig=0x{sig:016x} exp_field=0x{exp:04x} approx={s}"

for va, what in [(0xEAB5B8, "CW constant (2 bytes) + f80 at +2"),
                 (0xEAB5B0, "f64 used by 0xc0bc4c fadd"),
                 (0x106B180, "f80 error-return constant"),
                 (0x117A768, "dispatch flag (SSE2 enable)"),
                 (0x1179AEC, "matherr-path flag"),
                 (0x1179AF0, "fmod SSE2 flag")]:
    raw = read(va, 16)
    print(f"0x{va:08x} {what}: bytes={raw.hex()}")
    if va == 0xEAB5B8:
        print(f"   CW = 0x{struct.unpack('<H', raw[:2])[0]:04x}; f80 at 0xeab5ba: {f80(raw[2:12])}")
    if va == 0xEAB5B0:
        print(f"   f64 = {struct.unpack('<d', raw[:8])[0]!r}")
    if va == 0x106B180:
        print(f"   f80: {f80(raw[:10])}")
    if va >= 0x1179000:
        print(f"   dword init value = {struct.unpack('<I', raw[:4])[0]}")

# info records (first 16 bytes each)
for name, va in [("sqrt", 0x106AB60), ("sin", 0x106ADF0), ("atan2", 0x106B9E0),
                 ("fmod", 0x106AD80), ("exp", 0x106BBCA)]:
    raw = read(va, 16)
    print(f"info record {name} @0x{va:08x}: {raw.hex()} dwords={[hex(x) for x in struct.unpack('<4I', raw)]}")

# which CW pattern does each x87 body use?
DIS = open("/home/hatch/workspace/openfallout3/machine-verify/crt/crt_disasm.txt").read()
blocks = re.split(r"===== ", DIS)
for b in blocks:
    if "helper_" in b[:40] or "__CI" in b[:40]:
        name = b.split(" ")[0]
        uses_const = "fldcw word ptr [0xeab5b8]" in b
        uses_call = "call 0xc0bc35" in b
        has_fsin = " fsin" in b; has_fsqrt = " fsqrt" in b
        has_fprem = " fprem" in b; has_fyl2x = " fyl2x" in b; has_f2xm1 = " f2xm1" in b
        has_fptan = " fptan" in b; has_fpatan = " fpatan" in b; has_fscale = " fscale" in b
        flags = [k for k, v in [("fldcw_const", uses_const), ("call_bc35", uses_call),
                                ("FSIN", has_fsin), ("FSQRT", has_fsqrt), ("FPREM/1", has_fprem),
                                ("FYL2X", has_fyl2x), ("F2XM1", has_f2xm1), ("FPTAN", has_fptan),
                                ("FPATAN", has_fpatan), ("FSCALE", has_fscale)] if v]
        if flags:
            print(f"{name:22s} {' '.join(flags)}")
