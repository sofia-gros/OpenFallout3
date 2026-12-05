#!/usr/bin/env python3
"""Phase 7 golden generator — INDEPENDENT implementation of PHASE7-SPEC.md.

Reads the GOTY load order (6 ESMs) with its own parser (no repo code),
implements the combat specification formulas, and emits golden TSVs that the
Rust real-data test compares against. FormID globalization mirrors the
repository's LoadOrder::globalize semantics (top byte = master index in the
defining plugin, resolved to the load-order index of that master).

Usage: python3 golden_gen.py <Data dir> <out_dir>
"""
import math
import os
import struct
import sys

FISTS_FORMID = 0x000001F4
LOAD_ORDER = [
    "Fallout3.esm", "Anchorage.esm", "ThePitt.esm",
    "BrokenSteel.esm", "PointLookout.esm", "Zeta.esm",
]


def parse_esm(path):
    data = open(path, "rb").read()
    start = 24 + struct.unpack_from("<I", data, 4)[0]
    records = []

    def recs(s, e):
        off = s
        while off + 24 <= e:
            sig = data[off:off + 4]
            size = struct.unpack_from("<I", data, off + 4)[0]
            if sig == b"GRUP":
                g = struct.unpack_from("<I", data, off + 4)[0]
                yield from recs(off + 24, off + g)
                off += g
            else:
                yield off, sig, size
                off += 24 + size

    def subs(off, size):
        p, end = off + 24, off + 24 + size
        out = []
        while p + 6 <= end:
            s = data[p:p + 4]
            ln = struct.unpack_from("<H", data, p + 4)[0]
            if s == b"XXXX":
                ln2 = struct.unpack_from("<I", data, p + 6)[0]
                out.append((data[p + 10:p + 14], data[p + 14:p + 14 + ln2]))
                p += 14 + ln2
            else:
                out.append((s, data[p + 6:p + 6 + ln]))
                p += 6 + ln
        return out

    # TES4 masters (MAST subrecords, in order)
    tes4_size = struct.unpack_from("<I", data, 4)[0]
    masters = []
    for s, b in subs(0, tes4_size):
        if s == b"MAST":
            masters.append(b.rstrip(b"\0").decode("ascii", "replace"))

    for off, sig, size in recs(start, len(data)):
        fid = struct.unpack_from("<I", data, off + 12)[0]
        records.append((sig, fid, subs(off, size)))
    return masters, records


def edid(sl):
    for s, b in sl:
        if s == b"EDID":
            return b.rstrip(b"\0").decode("ascii", "replace")
    return ""


def sub(sl, name):
    for s, b in sl:
        if s == name:
            return b
    return None


class ScriptedRng:
    def __init__(self):
        self.values = [0.25, 0.75]
        self.i = 0

    def next(self):
        v = self.values[self.i % len(self.values)]
        self.i += 1
        return v


def f32(x):
    """Round a Python float to the nearest f32 value."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def main():
    data_dir, out_dir = sys.argv[1], sys.argv[2]
    index_of = {name.lower(): i for i, name in enumerate(LOAD_ORDER)}

    def globalize(plugin_idx, masters, local):
        top = (local >> 24) & 0xFF
        low = local & 0x00FF_FFFF
        if top < len(masters):
            target = index_of[masters[top].lower()]
        else:
            target = plugin_idx
        return (target << 24) | low

    settings = {}
    ammo_speed = {}   # global formid -> speed
    proj_type = {}    # global formid -> type
    weapons = {}      # global formid -> weapon dict

    for plugin_idx, fname in enumerate(LOAD_ORDER):
        masters, records = parse_esm(os.path.join(data_dir, fname))
        for sig, fid, sl in records:
            if sig == b"GMST":
                name = edid(sl)
                d = sub(sl, b"DATA")
                if d is None or len(d) < 4:
                    continue
                if name.startswith("f"):
                    settings[name] = struct.unpack_from("<f", d, 0)[0]
                elif name.startswith(("i", "u")):
                    settings[name] = float(struct.unpack_from("<i", d, 0)[0])
            elif sig == b"AMMO":
                d = sub(sl, b"DATA")
                if d and len(d) >= 13:
                    ammo_speed[globalize(plugin_idx, masters, fid)] = \
                        struct.unpack_from("<f", d, 0)[0]
            elif sig == b"PROJ":
                d = sub(sl, b"DATA")
                if d and len(d) >= 4:
                    proj_type[globalize(plugin_idx, masters, fid)] = \
                        struct.unpack_from("<H", d, 2)[0]
            elif sig == b"WEAP":
                w = {"edid": edid(sl), "origin": plugin_idx, "masters": masters}
                d = sub(sl, b"DATA")
                w["damage"] = struct.unpack_from("<h", d, 12)[0] if d and len(d) >= 15 else 0
                dn = sub(sl, b"DNAM")
                if dn and len(dn) >= 52:
                    w["anim"] = struct.unpack_from("<I", dn, 0)[0]
                    w["projectile_local"] = struct.unpack_from("<I", dn, 36)[0]
                    w["range_base"] = struct.unpack_from("<f", dn, 44)[0]
                    w["ap"] = struct.unpack_from("<f", dn, 68)[0] if len(dn) >= 72 else 0.0
                else:
                    w.update(anim=0, projectile_local=0, range_base=0.0, ap=0.0)
                nam0 = sub(sl, b"NAM0")
                w["ammo_local"] = struct.unpack_from("<I", nam0, 0)[0] if nam0 and len(nam0) >= 4 else 0
                nnam = sub(sl, b"NNAM")
                if nnam and len(nnam) >= 4:
                    w["projectile_local"] = struct.unpack_from("<I", nnam, 0)[0]
                weapons[globalize(plugin_idx, masters, fid)] = w

    def S(name, default=0.0):
        return settings.get(name, default)

    STATIC = {
        "fDamageWeaponMult": 1.0, "fDamageArmConditionBase": 0.2,
        "fDamageArmConditionMult": 0.8, "fVATSMaxChance": 95.0,
        "fVATSMeleeMaxDistance": 300.0, "fVATSThrownWeaponRangeMult": 2.0,
        "fVATSGrenadeRangeMult": 2.0, "fVATSGrenadeRangeMin": 128.0,
        "fVATSGrenadeSkillFactor": 0.4, "fVATSGrenadeChanceMult": 1.0,
        "fVATSMeleeArmConditionBase": 0.2, "fVATSMeleeArmConditionMult": 0.8,
        "fVATSSkillFactor": 1.0, "fVATSHitChanceMult": 1.0,
        "fVATSDistanceFactor": 2.0, "fVATSScreenPercentFactor": 1.0,
        "fVATSRangeSpreadMax": 2.0, "fVATSGrenadeTargetArea": 25.0,
        "fVATSStealthMult": 0.5, "fVATSSpreadMult": 1.0,
        "fVATSRangeSpreadUncertainty": 0.2,
    }

    def G(name):
        return settings.get(name, STATIC.get(name, 0.0))

    def resolve_ammo_speed(w):
        if not w["ammo_local"]:
            return None
        g = globalize(w["origin"], w["masters"], w["ammo_local"])
        return ammo_speed.get(g)

    def resolve_proj_type(w):
        if not w["projectile_local"]:
            return None
        g = globalize(w["origin"], w["masters"], w["projectile_local"])
        return proj_type.get(g)

    def skill_av(w):
        ammo = resolve_ammo_speed(w)
        energy = (ammo is not None and ammo >= 10.0) or resolve_proj_type(w) == 4
        t = w["anim"]
        if t == 0:
            return 45
        if t in (1, 2):
            return 38
        if t in (3, 5, 6):
            return 34 if energy else 41
        if t == 8:
            return 34 if energy else 33
        if t == 9:
            return 33
        if t in (10, 11, 12):
            return 35
        return 41

    def paper_damage(w, gfid, skill, cond):
        rng = ScriptedRng()
        t = w["anim"]
        base = w["damage"] * G("fDamageWeaponMult")
        ammo = resolve_ammo_speed(w)
        ammo_bonus = 0.0
        if ammo is not None:
            ammo_bonus = (G("fDamageGunWeapCondBase") + G("fDamageGunWeapCondMult") * cond) * ammo
        if t in (1, 2):
            cond_f = G("fDamageMeleeWeapCondBase") + G("fDamageMeleeWeapCondMult") * cond
        elif t in (10, 11):
            cond_f = 1.0
        elif t == 0:
            if gfid == FISTS_FORMID:
                cond_f = 1.0
            else:
                r1 = rng.next()
                r2 = rng.next()
                cond_f = r2 + r1 * cond
        else:
            cond_f = G("fDamageGunWeapCondBase") + G("fDamageGunWeapCondMult") * cond
        if t == 0:
            factor = G("fDamageArmConditionBase") + G("fDamageArmConditionMult") * 1.0
        else:
            arm = 1.0
            if t in (1, 2):
                arm = G("fDamageArmConditionBase") + G("fDamageArmConditionMult") * 1.0
            factor = G("fDamageSkillBase") + G("fDamageSkillMult") * 0.01 * skill * arm
        return (ammo_bonus + base) * factor * cond_f * 1.0

    def class_ap(t):
        return {
            0: G("fActionPointsAttackUnarmed"), 1: G("fActionPointsAttackOneHandMelee"),
            2: G("fActionPointsAttackTwoHandMelee"), 3: G("fActionPointsAttackPistol"),
            5: G("fActionPointsAttackRifle"), 6: G("fActionPointsAttackRifle"),
            8: G("fActionPointsAttackRifle"), 9: G("fActionPointsAttackLauncher"),
            10: G("fActionPointsAttackGrenade"), 11: G("fActionPointsAttackMine"),
            12: G("fActionPointsAttackMine"),
        }.get(t, G("fActionPointsAttackHandle"))

    def vats_chance(w, dist, spread):
        t = w["anim"]
        if t < 3:
            c = 100.0 if dist <= G("fVATSMeleeMaxDistance") else 0.0
            return min(c, G("fVATSMaxChance")) / 100.0
        if t in (10, 11, 12):
            rb = w["range_base"]
            if dist > rb * G("fVATSThrownWeaponRangeMult"):
                return 0.0
            mod_range = rb * G("fVATSGrenadeRangeMult")
            rmin = G("fVATSGrenadeRangeMin")
            gap = mod_range - rmin
            falloff = 1.0 - max(dist - rmin, 0.0) / gap
            arm = G("fVATSMeleeArmConditionBase") \
                + G("fVATSMeleeArmConditionMult") * 1.0
            skill_calc = (50.0 * G("fVATSGrenadeSkillFactor") / 100.0
                          + (1.0 - G("fVATSSkillFactor"))) * arm
            c = G("fVATSGrenadeChanceMult") * (falloff + skill_calc) * 100.0
            return min(c, G("fVATSMaxChance")) / 100.0
        # Gun path: the chance is built from the spread geometry itself.
        # angle -> tan(angle) * distance -> pow(radius, exponent) * pi,
        # target area shrinks when the cone diameter is below the bound,
        # and the area ratio is capped. All steps in f32, with the angle,
        # tangent and power evaluated in f64 and rounded at the same
        # points as the reference composition.
        weight = min(G("fVATSScreenPercentFactor"), 1.0)
        condition = weight * 1.0 + (1.0 - weight)
        angle = f32(f32(spread * G("fVATSSpreadMult")
                        + G("fVATSRangeSpreadUncertainty"))
                    * 0.01745329238474369)
        radius = f32(f32(math.tan(angle)) * dist)
        area = f32(f32(math.pow(radius, G("fVATSDistanceFactor")))
                   * 3.1415927410125732)
        bound = 120.0
        target_area = f32(f32(bound / 3.0) * bound)
        if radius * 2.0 < bound:
            target_area = f32(f32(radius * 2.0 / bound) * target_area)
        ratio = min(f32(target_area / area), G("fVATSRangeSpreadMax"))
        odds = G("fVATSHitChanceMult") * condition * ratio * 1.0
        return min(odds, G("fVATSMaxChance")) / 100.0

    ordered = sorted(weapons.items())
    with open(out_dir + "/golden_paper_damage.tsv", "w", encoding="utf-8") as f:
        f.write("# Phase 7 golden: paper damage (FUN_00583a40 spec) per weapon x skill x condition\n")
        f.write("# attacker: governing skill = grid value, AV27/28 = 100, AV17/56 = 0, external = 1.0, rng = [0.25, 0.75]\n")
        f.write("# formid(global)\tedid\tskill\tcondition\tdamage\n")
        for gfid, w in ordered:
            for skill in (0.0, 50.0, 100.0):
                for cond in (0.0, 0.5, 1.0):
                    f.write(f"{gfid:08x}\t{w['edid']}\t{skill}\t{cond}\t{paper_damage(w, gfid, skill, cond):.6f}\n")

    with open(out_dir + "/golden_vats.tsv", "w", encoding="utf-8") as f:
        f.write("# Phase 7 golden: VATS AP cost + hit chance (FUN_005830a0 spec)\n")
        f.write("# scenario: bound 120, skill 50, arm usability 1.0, weapon condition 1.0, ammo chance 1.0\n")
        f.write("# formid(global)\tedid\tap_cost\tdistance\tspread\tchance\n")
        for gfid, w in ordered:
            ap = w["ap"] if w["ap"] > 0 else class_ap(w["anim"])
            for dist in (500.0, 2000.0):
                for spread in (10.0, 60.0):
                    f.write(f"{gfid:08x}\t{w['edid']}\t{ap:.4f}\t{dist}\t{spread}\t{vats_chance(w, dist, spread):.6f}\n")
    print(f"weapons: {len(weapons)}")


if __name__ == "__main__":
    main()
