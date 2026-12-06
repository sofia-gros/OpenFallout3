//! 水面・保存・修飾子系の下書き群 (0x004fdbxx-0x004ff4xx)。
use super::Log;

#[derive(Clone, Copy)]
pub struct CellW {
    pub dist: f32,
}

pub struct GWater {
    pub blocked: bool,
    pub ready_1760: bool,
    pub ready_1768: bool,
    pub ac: bool,
    pub base: f32,
    pub extra_top: f32,
    pub other: f32,
    pub pos: (f32, f32),
    /// 5x5 grid in (i, j) order: index i*5+j
    pub cells: Vec<Option<CellW>>,
}

/// 0x004fdb90: 水面ノードの更新。グリッド中心 5x5 を走査し、
/// 内側セルは詳細、外周セルは簡易の呼び出しを行う。
pub fn water_update(g: &GWater, log: &mut Log) -> (i32, i32) {
    if g.blocked {
        log.push("early_call");
        return (0, 0);
    }
    if !g.ready_1760 {
        log.push("init_global");
    }
    log.push("assign_global");
    let top = g.base + g.extra_top;
    let level = g.base;
    let _ = level;
    if g.base < g.other + 0.5 {
        return (0, 0);
    }
    if !g.ready_1768 {
        log.push("ensure_node");
    }
    log.push("setup_range");
    let mut gx = (g.pos.0 as i32) / 4096;
    let mut gy = (g.pos.1 as i32) / 4096;
    if g.pos.0 < 0.0 {
        gx -= 1;
    }
    if g.pos.1 < 0.0 {
        gy -= 1;
    }
    log.push("center_call");
    for i in 0..5usize {
        for j in 0..5usize {
            if let Some(cell) = g.cells.get(i * 5 + j).copied().flatten() {
                let interior = i != 0 && i != 4 && j != 0 && j != 4;
                if interior && cell.dist < top {
                    log.push("cell_detail");
                } else {
                    log.push("cell_simple");
                }
            }
        }
    }
    if g.ac {
        log.push("release_node");
    }
    log.push("node_update");
    log.push("node_update2");
    (gx, gy)
}

/// 0x004fdf00: 0x34 を除く 0x00..0xc0 の全ワード (48 個) をバイトスワップする。
pub fn swap_words(words: &mut [u32; 48]) {
    for w in words.iter_mut() {
        *w = w.swap_bytes();
    }
}

pub struct WaterSettings {
    pub unk00: f32,
    pub unk04: f32,
    pub unk08: f32,
    pub unk0c: f32,
    pub unk10: f32,
    pub unk14: f32,
    pub unk18: f32,
    pub unk1c: f32,
    pub unk20: f32,
    pub unk24: f32,
    pub unk28: u32,
    pub unk2c: u32,
    pub unk30: u32,
    pub unk38: f32,
    pub unk3c: f32,
    pub unk40: f32,
    pub unk44: f32,
    pub unk48: f32,
    pub unk4c: f32,
    pub unk50: f32,
    pub unk54: f32,
    pub unk58: f32,
    pub unk5c: f32,
    pub unk60: f32,
    pub unk7c: f32,
    pub unk80: f32,
    pub unk84: f32,
    pub unk88: f32,
    pub unk8c: f32,
    pub unk90: f32,
    pub unk94: f32,
    pub unk98: f32,
    pub unk9c: f32,
    pub unka0: f32,
    pub unka4: f32,
    pub unka8: f32,
    pub unkac: f32,
    pub unkb0: f32,
    pub unkb4: f32,
}

/// 0x004fe0f0: 水面シェーダ設定の既定値一括代入 (原典の代入順どおり)。
pub fn water_settings() -> WaterSettings {
    WaterSettings {
        unk00: 0.1,
        unk04: 90.0,
        unk08: 0.5,
        unk0c: 1.0,
        unk10: 50.0,
        unk14: 0.5,
        unk18: 0.025,
        unk1c: 0.0,
        unk20: 0.0,
        unk24: 0.0,
        unk84: 1.0,
        unk90: 0.0,
        unk94: 1000.0,
        unk8c: 1.0,
        unk28: 0x808000,
        unk2c: 0x190000,
        unk30: 0xffffff,
        unk38: 0.1,
        unk3c: 0.6,
        unk40: 0.985,
        unk44: 2.0,
        unk48: 0.01,
        unk4c: 0.4,
        unk50: 0.6,
        unk54: 0.985,
        unk58: 10.0,
        unk5c: 0.05,
        unk7c: 0.0,
        unk80: 0.0,
        unk60: 1.0,
        unk88: 500.0,
        unkac: 100.0,
        unkb0: 100.0,
        unkb4: 100.0,
        unk98: 250.0,
        unk9c: 100.0,
        unka0: 1.0,
        unka4: 10000.0,
        unka8: 1.0,
    }
}

/// 0x004fe240: 水面オブジェクトがなければ作成し初期化して保持する。
pub fn get_water(existing: bool, log: &mut Log) -> bool {
    if existing {
        return false;
    }
    for e in [
        "create",
        "init",
        "flag40000000",
        "flag400",
        "flag8",
        "flag10",
        "flag20",
        "set_name",
        "set_owner",
    ] {
        log.push(e);
    }
    true
}

/// 0x004fe5b0: 相手が自身なら所有を消して slot4C、そうでなければ設定して slot48。
pub fn set_owner(same: bool, other: u32, log: &mut Log) -> Option<u32> {
    if same {
        log.push("slot4c");
        None
    } else {
        log.push("slot48");
        Some(other)
    }
}

/// 0x004fe8d0: フォームの保存。戻りはグループ ID 配列 (無い分は 0)。
pub fn save_form(
    sound: Option<u32>,
    extra: Option<u32>,
    groups: [Option<u32>; 3],
    swap: bool,
    _name_len: u32,
    _model_len: u32,
    log: &mut Log,
) -> [u32; 3] {
    log.push("begin");
    log.push("comp");
    log.push("write_name");
    log.push("write_a");
    log.push("write_f");
    log.push("write_model");
    if sound.is_some() {
        log.push("write_sound");
    }
    if extra.is_some() {
        log.push("write_extra");
    }
    log.push("close1");
    if swap {
        log.push("swap");
    }
    log.push("write_data");
    if swap {
        log.push("swap");
    }
    let ids = [
        groups[0].unwrap_or(0),
        groups[1].unwrap_or(0),
        groups[2].unwrap_or(0),
    ];
    log.push("write_groups");
    log.push("close2");
    ids
}

pub struct OwnerIn {
    pub name: Option<&'static str>,
    pub form_id: u32,
}

/// 0x004ff4a0: 4 つの修飾子を順に解決する。失敗時は所有者の
/// エディタ名の有無で 3 種のエラー報告 (seam) を使い分ける。
pub fn resolve_modifiers(
    owner: Option<OwnerIn>,
    reentry: &mut bool,
    mods: &[Option<u32>],
    casts: &[Option<u32>],
    log: &mut Log,
) -> Vec<Option<u32>> {
    let mut out: Vec<Option<u32>> = mods.to_vec();
    for i in 0..4.min(mods.len()) {
        if mods[i].is_none() {
            continue;
        }
        if owner.is_some() {
            log.push("adjust");
        }
        log.push("cast");
        out[i] = casts.get(i).copied().flatten();
        if out[i].is_some() {
            continue;
        }
        match &owner {
            Some(o) => {
                let mut reported_a = false;
                if !*reentry {
                    *reentry = true;
                    let len = o.name.map(|s| s.len()).unwrap_or(0);
                    *reentry = false;
                    if len != 0 {
                        log.push("error_a");
                        reported_a = true;
                    }
                }
                if !reported_a {
                    log.push("error_b");
                }
            }
            None => log.push("error_c"),
        }
    }
    out
}
