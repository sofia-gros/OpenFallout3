#!/usr/bin/env python3
"""Phase 11c golden generator.

Independent re-derivation of the Phase 11c formulas from the Fallout3.exe
v1.7.0.3 listings/decompiles (see PHASE11C-STATUS.md for the function map).
Emits golden_formulas.tsv + golden_dict.tsv next to this script; the Rust
tests compare the fo3_ui implementation against these tables.

Run on the PC (needs the game install for the dictionary extraction):
  python golden_gen.py "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data"
"""
import math
import os
import re
import struct
import sys
import zlib

# ---- live GMST values (exe static defaults overridden by Fallout3.esm) ----
# measured by the Phase 11c probes (p11c_gmst.txt / p11c_names.txt / p11c_final.txt)
G = {
    "fLockSkillBase": 10.0,
    "iLockLevelMax": [0, 25, 50, 75, 100, 255],
    "fHackLevelMult": 0.25,
    "iHackingMinWords": 5,
    "iHackingMaxWords": 20,
    "fBarterBuyBase": 1.55,      # ESM override (exe 1.5)
    "fBarterSellBase": 0.45,     # ESM override (exe 0.5)
    "fBarterBuyMult": -0.45,     # ESM override (exe -0.5)
    "fBarterSellMult": 0.45,     # ESM override (exe 0.5)
    "fBarterDispBase": 1.5,
    "fItemConditionValueMult": 0.031599998474121094,
    "fItemConditionValueBase": 0.0,   # ESM override (exe 0.25)
    "fItemConditionValueExp": 1.5,
    "fEnchantmentPointsMult": 0.4000000059604645,
    "fEnchantmentEffectPointsMult": 0.4000000059604645,
    "fPickBreakSecs": 1.0,
}


def ftol_trunc(x):
    """原典アドレス 0x00c00690 の関数 fast path: float -> int truncation toward zero."""
    return math.trunc(x)


def round_half_up(x):
    """原典アドレス 0x0047ca30 の関数(x, 1.0): i = trunc(x); if x - i < 0.5 -> i else i + 1."""
    i = math.trunc(x)
    return i if (x - i) < 0.5 else i + 1


def round_fpu(x):
    """fistp with the default control word: round to nearest, ties to even."""
    return round(x)  # python round() is ties-to-even


# ---- lockpicking ----
def lock_band(level):
    """原典アドレス 0x0041cda0 の関数."""
    m = G["iLockLevelMax"]
    if level <= m[0]:
        return 0
    if level <= m[1]:
        return 1
    if level <= m[2]:
        return 2
    if level <= m[3]:
        return 3
    return 5 if level > m[4] else 4


def band_max_level(band):
    """原典アドレス 0x0041cdf0 の関数."""
    if 0 <= band <= 5:
        return G["iLockLevelMax"][band]
    return 0


def menu_band(band):
    """原典アドレス 0x0065be50 の関数 clamp."""
    if band < 1:
        return 0
    if band > 3:
        return 4
    return band


def force_lock_chance(skill, required):
    """原典アドレス 0x005851e0 の関数 listing: clamp(trunc(fLockSkillBase) + skill - required, 0, 100)."""
    v = ftol_trunc(G["fLockSkillBase"]) + skill - required
    if v >= 100:
        return 100
    if v <= 0:
        return 0
    return v


# ---- hacking ----
def difficulty_tier(base_tier, leveled, rand16):
    """Canon form: signed base tier, truncating bump, cap only when leveled."""
    tier = base_tier
    if leveled:
        tier = tier + int((rand16 & 0xFFFF) * 0.25)
        if tier > 4:
            return 4
    return tier


def word_length(tier, flag_bit0):
    """原典アドレス 0x004a8c50 の関数."""
    n = tier * 2 + 4 + (1 if flag_bit0 else 0)
    return 12 if n > 12 else n


def f32(x):
    """Round a Python float to the nearest f32 value."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def word_count(science, tier_min_skill):
    """Word-count block of the hacking menu creation.

    Canon form (VV-115, settled by disassembly of the binary):
    every named intermediate (skill / current / remaining / divisor /
    ratio / product) is stored as f32; the only wider steps are the
    100.0 comparison (double constant) and the ratio, whose division
    and subtraction run in extended precision and are rounded to f32
    once at the store. Then round-half-up (the callee's own rule),
    the (unsigned) conversion with wrapping addition and only the
    >20 clamp. Discriminators: science=90, A=0 -> 7; 120,0 -> 2;
    120,50 -> 20 (the extended-precision ratio makes the product
    land on -6.0); 150,0 -> 20.
    The divisor-zero ratio is the binary's double constant 0.5
    (measured in the binary, same constant as the callee threshold).
    """
    max_w = min(G["iHackingMaxWords"], 20)
    min_w = min(G["iHackingMinWords"], max_w)
    high, low = max_w, min_w
    current = f32(tier_min_skill)
    if current < 0.0:
        current = 0.0
    if current > 100.0:
        current = 100.0
    remaining = f32(f32(science) - current)
    if remaining < 0.0:
        remaining = 0.0
    divisor = f32(100.0 - current)
    if divisor == 0.0:
        ratio = 0.5
    else:
        # Division and subtraction in extended precision (Python float
        # is wider than f32), rounded to f32 once at the store.
        ratio = f32(1.0 - remaining / divisor)
    rounded = round_half_up(f32((high - low) * ratio))
    count = (low + (rounded & 0xFFFFFFFF)) & 0xFFFFFFFF
    if count > 20:
        return 20
    return count


def likeness(a, b):
    """原典アドレス 0x0063f7b0 の関数."""
    n = min(len(a), len(b))
    return sum(1 for i in range(n) if a[i] == b[i])


# ---- barter ----
def skill_factors(skill):
    """原典アドレス 0x005854e0 の関数."""
    buy = G["fBarterBuyBase"] + (skill * G["fBarterBuyMult"]) / 100.0
    sell = (G["fBarterSellMult"] * skill) / 100.0 + G["fBarterSellBase"]
    return buy, sell


def f32(x):
    """Round a Python float (f64) to the nearest f32 value, matching the
    exe's float storage and casts."""
    return struct.unpack("f", struct.pack("f", x))[0]


def disp_term(disp):
    """(disp - 50) / 10 with C integer division (truncate toward zero)."""
    return ((disp - 50) // 10) if (disp - 50) >= 0 else -((50 - disp) // 10)


def merchant_buy_factor(skill, disp):
    """merchant buy factor (canon, ledger-S011 row 102): GMST inputs are f32 values
    widened to f64; capped = skill > 100 ? 100.0 : skill (f64);
    value = (f32)(BuyBase - sqrt(200 - capped) * BuyMult
    - disp_term * DispBase); result = (f32)((f64)value * 0.01)."""
    capped = 100.0 if skill > 100.0 else float(skill)
    value = f32(f32(G["fBarterBuyBase"])
                - math.sqrt(200.0 - capped) * f32(G["fBarterBuyMult"])
                - disp_term(disp) * f32(G["fBarterDispBase"]))
    return f32(value * 0.01)


def merchant_sell_factor(skill, disp):
    """merchant sell factor (canon, ledger-S011 row 103): steps in f64 with GMST
    inputs as f32 widened to f64: t = 200 - capped; t = sqrt(t);
    t *= SellMult; t += SellBase; t += disp_term * DispBase; f = (f32)t;
    result = (f32)((f64)f * 0.01)."""
    t = 100.0 if skill > 100.0 else float(skill)
    t = 200.0 - t
    t = math.sqrt(t)
    t *= f32(G["fBarterSellMult"])
    t += f32(G["fBarterSellBase"])
    t += disp_term(disp) * f32(G["fBarterDispBase"])
    f = f32(t)
    return f32(f * 0.01)


def condition_adjusted_value(value, cond_raw):
    """原典アドレス 0x005844d0 の関数 listing: cond_raw is 原典アドレス 0x0047cf30 の関数's return (percent scale)."""
    result = value
    if value > 0.0:
        cond = cond_raw / 10.0
        # listing: FLDZ; FCOM cond -> C0 set iff 0 < cond; the fallback load of
        # 10.0 (db8ea4) runs only when neither C0 nor C3 is set, i.e. cond < 0.
        if cond < 0.0:
            cond = 10.0
        result = (G["fItemConditionValueMult"] * value
                  * (1.0 - G["fItemConditionValueBase"]) * (cond ** G["fItemConditionValueExp"])
                  + G["fItemConditionValueBase"] * value)
    if abs(result) > 1.0:
        result = float(round_half_up(result))
    return result


def enchanted_value(base, points, effect_points):
    """原典アドレス 0x00585020 の関数."""
    if base == 0.0:
        return 0.0
    return (G["fEnchantmentEffectPointsMult"] * effect_points
            + G["fEnchantmentPointsMult"] * points + base)


def round_price(x):
    """原典アドレス 0x0044a250 の関数: i = trunc(x); if i - x < 0 -> i + 1 (as float)."""
    i = ftol_trunc(x)
    if (i - x) < 0.0:
        i += 1
    return float(i)


def barter_price(value, cond_raw, mode, factor_skill, disp, merchant_gold):
    """原典アドレス 0x0047d610 の関数 composition. mode: 0 = value only, 1 = branch A (006f7710),
    2 = branch B (006f76d0). The script-event hook (原典アドレス 0x00543420 の関数) is a seam and
    is not applied here or in the Rust model."""
    if mode == 0:
        return condition_adjusted_value(value, cond_raw)
    if mode == 1:
        price = merchant_buy_factor(factor_skill, disp) * value
        price = round_price(price)
        if price < value:
            price = value
        return price if price > 0.0 else 0.0
    price = merchant_sell_factor(factor_skill, disp) * value
    price = condition_adjusted_value(price, cond_raw)
    price = round_price(price)
    if price > value:
        price = value
    if merchant_gold < price:
        price = float(merchant_gold)
    return price if price > 0.0 else 0.0


def main():
    out = []
    out.append("# Phase 11c golden formulas - generated by golden_gen.py")
    for level in list(range(0, 262, 7)) + [0, 1, 25, 26, 50, 51, 75, 76, 100, 101, 255]:
        out.append("lock_band\t%d\t%d" % (level, lock_band(level)))
    for band in range(0, 7):
        out.append("band_max\t%d\t%d" % (band, band_max_level(band)))
        out.append("menu_band\t%d\t%d" % (band, menu_band(band)))
    for skill in range(0, 121, 5):
        for req in [0, 25, 50, 75, 100]:
            out.append("force_lock\t%d\t%d\t%d" % (skill, req, force_lock_chance(skill, req)))
    for tier in range(0, 5):
        for flag in (0, 1):
            out.append("word_len\t%d\t%d\t%d" % (tier, flag, word_length(tier, flag)))
        for r in [0, 2, 4, 6, 16, 100, 1000, 65535]:
            out.append("tier\t%d\t%d\t%d" % (tier, r, difficulty_tier(tier, True, r)))
            out.append("tier_nl\t%d\t%d\t%d" % (tier, r, difficulty_tier(tier, False, r)))
    for sci in [0, 5, 25, 50, 75, 90, 100, 120]:
        for a in [0.0, 25.0, 50.0, 75.0, 100.0]:
            out.append("word_count\t%d\t%r\t%d" % (sci, a, word_count(float(sci), a)))
    for a, b in [("ABC", "ABC"), ("ABC", "ABD"), ("CRANE", "CRATE"), ("", "X"),
                 ("AAAA", "AA"), ("VAULT", "FAULT")]:
        out.append("likeness\t%s\t%s\t%d" % (a, b, likeness(a, b)))
    for skill in range(0, 101, 4):
        buy, sell = skill_factors(float(skill))
        out.append("skill_factors\t%d\t%r\t%r" % (skill, buy, sell))
    for skill in [0, 10, 25, 50, 75, 100, 120]:
        for disp in [-50, 0, 25, 50, 60, 75, 100]:
            out.append("merchant_buy\t%d\t%d\t%r" % (skill, disp, merchant_buy_factor(float(skill), disp)))
            out.append("merchant_sell\t%d\t%d\t%r" % (skill, disp, merchant_sell_factor(float(skill), disp)))
    for value in [0.5, 1.0, 10.0, 100.0, 999.0]:
        for cond in [-1.0, 0.0, 10.0, 25.0, 50.0, 75.0, 100.0]:
            out.append("cond_value\t%r\t%r\t%r" % (value, cond, condition_adjusted_value(value, cond)))
    for base in [0.0, 50.0, 100.0]:
        for pts in [0.0, 10.0, 100.0]:
            for eff in [0.0, 10.0, 100.0]:
                out.append("ench_value\t%r\t%r\t%r\t%r" % (base, pts, eff, enchanted_value(base, pts, eff)))
    for x in [0.0, 0.4, 0.5, 1.0, 1.5, 2.3, 46.55, 100.0, 100.2, 999.9, -2.3, -2.0]:
        out.append("round_price\t%r\t%r" % (x, round_price(x)))
    for value in [10.0, 100.0, 250.0]:
        for mode in (0, 1, 2):
            for skill in [0, 50, 100]:
                for disp in [0, 50, 100]:
                    for gold in [0, 40, 100000]:
                        out.append("price\t%r\t%d\t%d\t%d\t%d\t%r" % (
                            value, mode, skill, disp, gold,
                            barter_price(value, 100.0, mode, float(skill), disp, gold)))
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "golden_formulas.tsv"), "w", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print("golden_formulas.tsv: %d rows" % len(out))

    # ---- INI census on the real Fallout_default.ini ----
    if len(sys.argv) >= 2:
        install = os.path.dirname(os.path.abspath(sys.argv[1]))
        ini_path = os.path.join(install, "Fallout_default.ini")
        registry = set()
        reg_rs = os.path.join(here, "..", "src", "ini_registry.rs")
        if os.path.exists(reg_rs):
            text_rs = open(reg_rs, encoding="utf-8").read()
            block = text_rs.split("INI_REGISTRY")[1].split("INI_DEFAULTS")[0]
            for m in re.finditer(r'\("([^"]+)", "([^"]+)"\)', block):
                registry.add((m.group(1).lower(), m.group(2).lower()))
        total = 0
        referenced = 0
        cur = ""
        for raw in open(ini_path, encoding="cp1252"):
            line = raw.strip()
            mm = re.match(r"\[(.+)\]", line)
            if mm:
                cur = mm.group(1)
                continue
            if "=" in line and not line.startswith(";"):
                total += 1
                k = line.split("=", 1)[0].strip().lower()
                if (cur.lower(), k) in registry:
                    referenced += 1
        with open(os.path.join(here, "golden_ini.tsv"), "w", encoding="utf-8") as f:
            f.write("# real Fallout_default.ini census (independent python parser)\n")
            f.write("total_keys\t%d\n" % total)
            f.write("referenced\t%d\n" % referenced)
        print("golden_ini.tsv: total=%d referenced=%d" % (total, referenced))

    # ---- dictionary census from the real BSA ----
    if len(sys.argv) < 2:
        print("no Data dir arg; skipping dictionary census")
        return
    data_dir = sys.argv[1]
    bsa_path = os.path.join(data_dir, "Fallout - Misc.bsa")
    words = extract_dict(bsa_path)
    by_len = {}
    for w in words:
        by_len.setdefault(len(w), []).append(w)
    lines = ["# falloutdict.txt census from Fallout - Misc.bsa (real data)"]
    lines.append("total\t%d" % len(words))
    for ln in sorted(by_len):
        ws = by_len[ln]
        lines.append("len\t%d\t%d\t%s\t%s" % (ln, len(ws), ws[0], ws[-1]))
    with open(os.path.join(here, "golden_dict.tsv"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print("golden_dict.tsv: %d words, lengths %s" % (len(words), sorted(by_len)))


def extract_dict(bsa_path):
    """Minimal BSA v104 reader: extract menus\\falloutdict.txt.
    Mirrors the sequential layout used by the port's fo3_bsa reader:
    header -> folder records -> folder data blocks (in order) ->
    file name block -> file data."""
    data = open(bsa_path, "rb").read()
    assert data[:4] == b"BSA\x00"
    (version, folder_off, archive_flags, folder_count, _file_count,
     _tfnl, _tfln, _file_flags) = struct.unpack_from("<8I", data, 4)
    assert version == 104
    pos = folder_off
    counts = []
    for _ in range(folder_count):
        _hash, count, _off = struct.unpack_from("<QII", data, pos)
        pos += 16
        counts.append(count)
    folders = []  # (name, [(size, offset)])
    for count in counts:
        nlen = data[pos]
        pos += 1
        name = data[pos:pos + nlen].split(b"\x00")[0].decode("cp1252").lower()
        pos += nlen
        recs = []
        for _ in range(count):
            _h, size, foff = struct.unpack_from("<QII", data, pos)
            pos += 16
            recs.append((size, foff))
        folders.append((name, recs))
    for name, recs in folders:
        for (size, foff) in recs:
            end = data.index(b"\x00", pos)
            fname = data[pos:end].decode("cp1252").lower()
            pos = end + 1
            if fname == "falloutdict.txt":
                raw = data[foff:foff + (size & 0x3FFFFFFF)]
                compressed = bool(size & 0x40000000) ^ bool(archive_flags & 0x4)
                if compressed:
                    usize = struct.unpack_from("<I", raw, 0)[0]
                    raw = zlib.decompress(raw[4:])
                    assert len(raw) == usize
                # Canon tokenization (verified against the original
                # reader): the dictionary is read in 32-byte buffer
                # chunks delimited by the space byte 0x20 only -- there
                # is no line concept. The delimiter is consumed but not
                # stored, at most 31 bytes are stored per read (longer
                # tokens are split into 31-byte chunks), empty reads are
                # dropped, and each token ends at its first NUL byte.
                tokens = []
                pos = 0
                while True:
                    stored = bytearray()
                    consumed = 0
                    while len(stored) < 31:
                        if pos >= len(raw):
                            break
                        c = raw[pos]
                        pos += 1
                        consumed += 1
                        if c == 0x20:
                            break
                        stored.append(c)
                    if consumed == 0:
                        break
                    tok = bytes(stored)
                    z = tok.find(b"\x00")
                    if z >= 0:
                        tok = tok[:z]
                    if tok:
                        tokens.append(tok.decode("cp1252"))
                return tokens
    raise SystemExit("falloutdict.txt not found in " + bsa_path)


if __name__ == "__main__":
    main()
