#!/usr/bin/env python3
"""Refine wiring-map.tsv into wiring-map-v2.tsv.

Adds, from direct inspection of the main tree (grep + reading the hit
contexts on 2026-12-11), the decomposed-model locations that the
insertion extraction (821 VA) did not cover, the adjudication of the
006e7db0 correspondence conflict, and a per-slot 'need' (what lighting
the slot requires). All additions are evidence-based; see
WIRING-MAIN-REPORT.md for the reasoning.
"""
import csv, os

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify/wiring-main")
rows = list(csv.DictReader(open(os.path.join(BASE, "wiring-map.tsv")), delimiter="\t"))
by_va = {}
for r in rows:
    by_va.setdefault(r["va"], []).append(r)

# va -> (form, location, need)   form: main-model / generated-env / mention-only / missing / contested
EXTRA = {
    # --- grep-annotated models in main tree (not in the 821 insertion set) ---
    "006e4c30": ("main-model", "fo3_script/src/reatk_6e_b1a/m02.rs::user_paths",
                 "seam backend (path/string seams) and the globals state it resolves against"),
    "006edbe0": ("main-model", "fo3_script/src/reatk_6e_b1d4/m04.rs::run_frame",
                 "a production driver that supplies FrameIn from real game state and executes the seam calls (updater/flags/sky/...) for real"),
    "006e5130": ("main-model", "fo3_script/src/reatk_6e_b1b/m04.rs (wndproc model)",
                 "a real window/message backend behind the event seam"),
    "006ee300": ("main-model", "fo3_script/src/reatk_6e_b1d4/m07.rs::run_startup + m08.rs::run_iteration",
                 "a production driver supplying StartupIn/LoopIn from real process state (mutex, window, INI, messages) and executing the seams"),
    "00491a90": ("main-model", "fo3_esm/src/nw_b108_mid1.rs::init_scene (partial landing)",
                 "the scene state and the rest-seam backend"),
    "00491e00": ("main-model", "fo3_esm/src/nw_b108_listb.rs::state_cleanup_full",
                 "the owning state object the cleanup decomposes"),
    "0058ee80": ("main-model", "fo3_combat/src/reatk_b1_580000d/m04.rs (scoped thread-tag model)",
                 "the thread/context state the model decomposes"),
    "0058ef20": ("main-model", "fo3_combat/src/vv103_lifecycle.rs (global destroy model)",
                 "the global slot it destroys and the destroy seam backend"),
    "0059b5f0": ("main-model", "fo3_combat/src/vv103_lifecycle.rs (global destroy model)",
                 "the global slot it destroys and the destroy seam backend"),
    "006e80e0": ("main-model", "fo3_script/src/reatk_6e_b1c/m05.rs (place-the-player model)",
                 "the world/cell state the placement resolves against"),
    "006e9ba0": ("main-model", "fo3_script/src/reatk_6e_b1c2/m06.rs (render flag word, pure part + state part)",
                 "the settings state for the pure part's inputs; the pure part itself is callable once settings exist"),
    "006eb1a0": ("main-model", "fo3_script/src/reatk_6e_b1d3/m04.rs::init_world",
                 "InitState from real game state and the InitSeam backend"),
    "007f9d50": ("main-model", "fo3_gamebryo_core/src/b117/m2_small.rs (handle wait model)",
                 "the handle-owning state and the wait seam backend"),
    "00bc8600": ("main-model", "fo3_gamebryo_core/src/b137_values.rs::store_const_8600",
                 "the production global slot this stores 0x20000 into (no globals object exists in the body path yet)"),
    "00bce5f0": ("main-model", "fo3_gamebryo_core/src/b137_values.rs::store_globals_e5f0",
                 "the production global slots this stores into (no globals object exists in the body path yet)"),
    "006ecb50": ("main-model", "fo3_script/src/nextwave_6e_b140/forward_ops.rs::singleton_get",
                 "the singleton state cell and the create seam backend"),
    "005e9ad0": ("mention-only", "fo3_script/src/reatk_b141/m2_modes.rs (seam comment in another model)",
                 "part missing: no judged implementation of this function in any form"),
    # --- adjudicated conflict ---
    "006e7db0": ("contested", "insertion claim fo3_script reatk_6e_b1c/m11.rs::atol_like REJECTED by canon: f3_decomp FUN_006e7db0(const char* apCellName, Point68* apPos) is the load-cell-and-place-player function (called from WinMain with (startupFlags3, &position25))",
                 "part missing for the true function (cell load + placement); do not wire the atol claim"),
    # --- draft-form models in vm-drafts that never landed in main ---
    # Found by post-delivery verification of the interrupted draft grep
    # (the original sampling truncated grep output with head -2 and
    # missed these). Same decomposed style as the main models.
    "00aa5e70": ("draft-model", "vm-drafts/wv-b27/crates/fo3_gamebryo_core/src/wv_b27/m1.rs (InitState + init body model; not in main tree)",
                 "integrate the draft model into main, then supply its InitState and reset seam from the production driver"),
    "005cc010": ("draft-model", "vm-drafts/reatk-b1-5c0000/crates/fo3_gamebryo_core/src/reatk_b1_5c0000/m01.rs::v005cc010 (allocate-object seam model; not in main tree)",
                 "integrate the draft model into main, then supply the allocation seam and the global slot from the production driver"),
}

NEED_BY_FORM = {
    "generated-env": "an Env bridge over production state (generated modules take &mut Env from the verification harness; no production Env exists)",
    "missing": "part missing: no judged implementation in any form (main model / generated / draft)",
}

for r in rows:
    va = r["va"]
    if va in EXTRA:
        form, loc, need = EXTRA[va]
        r["form"] = form
        r["part_detail"] = loc
        r["need"] = need
        if form in ("main-model", "contested", "mention-only"):
            r["part"] = "main" if form == "main-model" else form
    elif r["part"] == "main":
        r["form"] = "main-model"
        r["need"] = "semantic adapter plus the decomposed state/seam backends the model takes (see adapter_class)"
    elif r["part"] == "generated":
        r["form"] = "generated-env"
        r["need"] = NEED_BY_FORM["generated-env"]
    else:
        r["form"] = "missing"
        r["need"] = NEED_BY_FORM["missing"]

cols = list(rows[0].keys())
with open(os.path.join(BASE, "wiring-map-v2.tsv"), "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=cols, delimiter="\t")
    w.writeheader()
    for r in rows:
        w.writerow(r)

import collections
spine = [r for r in rows if r["phase"] in ("init", "frame", "shutdown")]
print("spine rows:", len(spine), "distinct VA:", len(set(r['va'] for r in spine)))
print("spine by form:", collections.Counter(r["form"] for r in spine))
print("all rows by form:", collections.Counter(r["form"] for r in rows))
