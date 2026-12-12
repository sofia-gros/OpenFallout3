#!/usr/bin/env python3
"""Regenerate the fo3_spine dispatch layer in wiring-main/tree from the
wiring map (wiring-map-v2.tsv).

What changes vs the graft generator's dispatch.rs:
- Signatures are preserved verbatim (parsed from the existing file).
- Every body routes to unwired::unwired_slot(va, reason) so a panic
  names the exact slot and the measured reason it cannot light yet
  (part missing / model exists but state+seam backends missing /
  generated Env form / contested correspondence).
- The single 544-line dispatch.rs is split into dispatch/mod.rs +
  init_slots.rs + rest_slots.rs (repo rule: 400-line file limit).
  Call paths (crate::dispatch::slot_*) are unchanged.
- wiring_status.rs is emitted: the machine-readable wiring ledger
  (VA, phase, form, location) generated from the same map.

This is diagnostics and bookkeeping, NOT wiring progress: no slot is
made to run by this change. See WIRING-MAIN-REPORT.md.
"""
import csv, os, re, sys

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify/wiring-main")
SPINE = os.path.join(BASE, "tree/crates/fo3_spine/src")

# --- parse existing signatures ---
# First generation reads the graft generator's dispatch.rs; after the
# split, re-generation reads the split slot files instead.
_dispatch_rs = os.path.join(SPINE, "dispatch.rs")
if os.path.exists(_dispatch_rs):
    src = open(_dispatch_rs).read()
else:
    src = ""
    for _f in ("dispatch/init_slots.rs", "dispatch/rest_slots.rs"):
        src += open(os.path.join(SPINE, _f)).read()
sigs = {}          # va -> (signature_line, undecided_bool)
order = []
for m in re.finditer(r"/// canon 0x([0-9a-f]{8})\n(pub fn slot_[0-9a-f]{8}\([^)]*\)(?:\s*->\s*[^{]+)?)\s*\{\s*([^}]*)\}", src):
    va, sig, body = m.group(1), m.group(2).strip(), m.group(3)
    sigs[va] = (sig, "signature undecided" in body)
    order.append(va)
assert len(sigs) == len(order), (len(sigs), len(order))

# --- map ---
rows = list(csv.DictReader(open(os.path.join(BASE, "wiring-map-v2.tsv")), delimiter="\t"))
by_va = {}
for r in rows:
    by_va.setdefault(r["va"], r)

INIT = ["%08x" % v for v in [0x00aa5e70, 0x00aa5d90, 0x00aa5dc0, 0x00aa5df0, 0x00aa5e20, 0x006e4c30, 0x004766a0, 0x007f92a0, 0x007f9140, 0x0089f850, 0x00ab5c60, 0x00476920, 0x00bfc3f0, 0x00b458d0, 0x004340c0, 0x00aa65e0, 0x00404eb0, 0x00432f70, 0x00829290, 0x006ecb50, 0x00539ff0, 0x004302c0, 0x00491390, 0x0043b7a0, 0x0048fee0, 0x0048fb40, 0x00bce1f0, 0x006e4be0, 0x00bccee0, 0x00bce5f0, 0x00bc8140, 0x00bc7cc0, 0x006e4e40, 0x006e9720, 0x00617ca0, 0x006e4240, 0x004a0370, 0x006eb130, 0x006eb0c0, 0x006e4170, 0x006e9ba0, 0x0061ab60, 0x0058ee80, 0x006e49d0, 0x005cc010, 0x006e5720, 0x006e2570, 0x007facb0, 0x006eb1a0, 0x00724a80, 0x005f1140, 0x0044f4b0, 0x00609220, 0x005e9ad0, 0x005e31d0, 0x00491a90, 0x00435fb0, 0x00772750, 0x0078cf20, 0x0043bbe0, 0x006e7db0, 0x006e80e0, 0x0061abe0, 0x00c24b70, 0x00bc8600, 0x0043cd60, 0x00619c40, 0x007f9d50, 0x007fb230, 0x00aa4b30]]
FRAME = "006edbe0"

def reason(va):
    r = by_va[va]
    form = r["form"]
    if form == "main-model":
        base = "model exists: %s; needs the decomposed state and seam backends the model takes" % r["part_detail"]
    elif form == "draft-model":
        base = "draft model exists (not integrated into main): %s; needs integration plus the decomposed state and seam backends the model takes" % r["part_detail"]
    elif form == "generated-env":
        base = "generated module exists (Env harness form); needs an Env bridge over production state"
    elif form == "mention-only":
        base = "part missing: only a seam mention inside another model"
    elif form == "contested":
        base = "correspondence contested: the atol_like claim for this VA is rejected by the canon source (cell-load/place-player function); part missing for the true function"
    else:
        base = "part missing: no judged implementation in any form"
    if sigs[va][1]:
        base += "; spine signature undecided (body-evidence signature in wiring-entry slots.rs)"
    return base

def esc(s):
    return s.replace("\\", "\\\\").replace('"', '\\"')

def slot_fn(va):
    sig, _ = sigs[va]
    return "/// canon 0x%s\n%s {\n    crate::unwired::unwired_slot(0x%s, \"%s\")\n}\n" % (
        va, sig, va, esc(reason(va)))

init_vas = [v for v in INIT if v in sigs] + [FRAME]
rest_vas = [v for v in order if v not in init_vas]
assert set(init_vas) | set(rest_vas) == set(order), (len(init_vas), len(rest_vas), len(order))

os.makedirs(os.path.join(SPINE, "dispatch"), exist_ok=True)
with open(os.path.join(SPINE, "dispatch/mod.rs"), "w") as f:
    f.write("""//! ディスパッチ層: 背骨 VA ごとに、正典の復号署名を持つ関数を1件ずつ置く。
//!
//! 本体は現時点では全件 `unwired::unwired_slot` へ落ち、VA と「なぜまだ
//! 点灯できないか」の実測理由を添えて panic する。理由と部品の所在は
//! 配線マップ（machine-verify/wiring-main/wiring-map-v2.tsv）が正であり、
//! このファイル群は同マップから gen_dispatch.py で生成した。
//! 点灯したスロットは 0 件である（理由は WIRING-MAIN-REPORT.md）。
#![allow(dead_code)]

mod init_slots;
mod rest_slots;

pub use init_slots::*;
pub use rest_slots::*;
""")
with open(os.path.join(SPINE, "dispatch/init_slots.rs"), "w") as f:
    f.write("//! 初期化列（正典順）と毎フレーム関数のディスパッチ。\n#![allow(dead_code)]\n\n")
    for va in init_vas:
        f.write(slot_fn(va) + "\n")
with open(os.path.join(SPINE, "dispatch/rest_slots.rs"), "w") as f:
    f.write("//! 終了列と、背骨から呼ばれていない（署名未復号）スロットのディスパッチ。\n#![allow(dead_code)]\n\n")
    for va in rest_vas:
        f.write(slot_fn(va) + "\n")
if os.path.exists(_dispatch_rs):
    os.remove(_dispatch_rs)

# --- wiring_status.rs ---
with open(os.path.join(SPINE, "wiring_status.rs"), "w") as f:
    f.write("""//! 配線台帳（機械可読）: 背骨の全スロットについて、部品の形と所在を
//! VA 単位で保持する。配線マップ（wiring-map-v2.tsv）から生成したもので、
//! スロットを点灯させる作業はこの表と dispatch の本体を対で更新する。
#![allow(dead_code)]

/// (VA, 段階, 部品の形, 所在) 段階は init / frame / shutdown / entry / wndproc / quit_check。
/// 部品の形: main-model（分解トレースモデルあり）/ generated-env（生成済み・Env 形）/
/// mention-only（言及のみ）/ contested（対応に競合・正典で裁定済み）/ missing（部品待ち）。
pub static WIRING_STATUS: &[(u32, &str, &str, &str)] = &[
""")
    for r in rows:
        f.write("    (0x%s, \"%s\", \"%s\", \"%s\"),\n" % (
            r["va"], r["phase"], r["form"], esc(r["part_detail"])))
    f.write("""];

/// VA から配線状態を引く（最初に一致した段階の行を返す）。
pub fn status_of(va: u32) -> Option<(&'static str, &'static str, &'static str)> {
    WIRING_STATUS.iter().find(|e| e.0 == va).map(|e| (e.1, e.2, e.3))
}
""")

# --- unwired.rs: add unwired_slot ---
uw = open(os.path.join(SPINE, "unwired.rs")).read()
if "unwired_slot" not in uw:
    uw += """
/// 未配線スロットの明示的な拒否。VA と、配線マップに基づく
/// 「なぜまだ点灯できないか」の理由を添えて panic する。
/// スタブではない: 実行を続けることは決してしない。
pub fn unwired_slot<T>(va: u32, reason: &str) -> T {
    panic!("unwired canon slot 0x{va:08x}: {reason}")
}
"""
    open(os.path.join(SPINE, "unwired.rs"), "w").write(uw)

# --- lib.rs: register wiring_status ---
lib = open(os.path.join(SPINE, "lib.rs")).read()
if "wiring_status" not in lib:
    lib = lib.replace("pub mod wiring;", "pub mod wiring;\npub mod wiring_status;")
    open(os.path.join(SPINE, "lib.rs"), "w").write(lib)

# --- entry.rs: quit_requested diagnostic ---
en = open(os.path.join(SPINE, "entry.rs")).read()
en = en.replace("""fn quit_requested() -> bool {
    crate::unwired::unwired()
}""", """fn quit_requested() -> bool {
    // 正典の quit 判定はグローバルオブジェクト上の呼出（0x005dc960、
    // 関数入口 0x005dc8d0 の内側）で、独立したセンサス項目が無い。
    // グローバルオブジェクト自体が本体側に無いため、ここも部品待ちである。
    crate::unwired::unwired_slot(0x005dc960, "quit flag read on the globals object (inside canon 0x005dc8d0, no independent census entry); needs the globals object")
}""")
open(os.path.join(SPINE, "entry.rs"), "w").write(en)

print("slots total:", len(order), "init+frame:", len(init_vas), "rest:", len(rest_vas))
print("dispatch/mod.rs, init_slots.rs, rest_slots.rs, wiring_status.rs written")
