//! 波B1-8c その6: VATS 効果生成・方位による対象切替・ハイライト更新。

/// VATS 効果の生成直後の状態（0x0069f540 コンストラクタ）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectCtor {
    pub f28c: f32,
    pub f118: u8,
    pub f129: u8,
    pub f290: f32,
    pub f298: u8,
    pub f284: u8,
    pub f2ac: f32,
    pub f2b0: f32,
    pub f294: f32,
    pub f2b4: u8,
    pub f2b5: u8,
    pub f240: i32,
    pub f004: i32,
    pub f000: i32,
    pub f00c: i32,
    pub f010: i32,
    pub accum_created: bool,
    /// コンストラクタで取得したテクスチャの保持先
    pub f2c4: u32,
    pub f2c8: i32,
    pub arr119: [u8; 16],
    pub arr16c: [i32; 16],
    pub arr12c: [i32; 16],
    pub arr1ac: [u8; 16],
}

/// 0x0069f540: 効果オブジェクトのコンストラクタ。定数 seam 値 f290、
/// 乱数項 (rand % rand_mod) + time を f294 へ、テクスチャ取得と
/// 加算器 (0x65,1,0x2f7) の生成、16件配列の零初期化を行う。
/// rand_mod が 0 の場合は原典でも除算ゼロ（未定義動作）のため 0 扱い。
pub fn vats_effect_new(rand_mod: u32, rand_val: u32, time: u32, const_a: f32, texture_ref: u32) -> EffectCtor {
    let rand_term = if rand_mod == 0 { 0 } else { rand_val % rand_mod };
    EffectCtor {
        f28c: 0.0,
        f118: 0,
        f129: 1,
        f290: const_a,
        f298: 0,
        f284: 0,
        f2ac: 0.0,
        f2b0: 0.0,
        f294: rand_term as f32 + time as f32,
        f2b4: 0,
        f2b5: 0,
        f240: 0,
        f004: 0,
        f000: 0,
        f00c: 0,
        f010: -1,
        accum_created: true,
        f2c4: texture_ref,
        f2c8: 1,
        arr119: [0; 16],
        arr16c: [0; 16],
        arr12c: [0; 16],
        arr1ac: [0; 16],
    }
}

/// 成功率エントリ seam。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chance {
    pub hit_area: i32,
}

/// 方位切替の対象 seam（0x0068e980）。bearing は中心から対象への方位（度）。
#[derive(Clone, Debug, PartialEq)]
pub struct CycleTarget {
    pub actor: u32,
    pub kind: i32,
    pub bearing: f32,
    pub chances: Vec<Chance>,
}

/// 0x0068e980 の chance 選択: 先頭を既定とし、type==1 の対象では
/// hit_area==1 のエントリが現れるたびに差し替える（最後が勝つ）。
pub fn select_chance(t: &CycleTarget) -> Option<usize> {
    if t.chances.is_empty() {
        return None;
    }
    let mut chosen = 0usize;
    if t.kind == 1 {
        for (i, c) in t.chances.iter().enumerate() {
            if c.hit_area == 1 {
                chosen = i;
            }
        }
    }
    Some(chosen)
}

/// 0x0068e980: 音を鳴らし、heading（度換算済み）から各対象への方位を
/// 引いた角を [-180,180] 寄りに直し（>180 で -360 のみ）、非 reverse
/// では 0 より大きく現在の最良より小さいもの、reverse では 0 より
/// 小さく最良より大きいものを採る。初期最良は ±360。
/// 戻り値は選ばれた対象の添字。
pub fn cycle_target_by_heading(
    targets: &[CycleTarget],
    heading_deg: f32,
    reverse: bool,
    log: &mut dyn FnMut(&'static str),
) -> Option<usize> {
    // 正典: 冒頭で効果音を取得して鳴らす
    log("sound_cycle");
    let mut best = if reverse { -360.0f32 } else { 360.0f32 };
    let mut chosen: Option<usize> = None;
    for (i, t) in targets.iter().enumerate() {
        let raw = heading_deg - t.bearing;
        let angle = if raw > 180.0 { raw - 360.0 } else { raw };
        if (!reverse && angle < best && angle > 0.0) || (reverse && angle > best && angle < 0.0) {
            best = angle;
            chosen = Some(i);
            let _ = select_chance(t);
        }
    }
    chosen
}

/// ハイライト更新の状態（0x0068ed00）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HlState {
    pub last_part: i32,
    pub last_highlight: u32,
    pub damage: f32,
}

/// 0x0068ed00: メニューが無ければ何もしない。force、またはモード 2 で
/// （部位値が変わった || ハイライト対象が変わった）ときにだけ更新する。
/// 更新時はダメージを再計算し、対象種別 2／多忙／武器なし／近接武器の
/// 経路ではモード 3 判定つきでハイライトを出し、それ以外では同じ
/// 部位値を持つ他の肢を一覧へ追加する。音は「非 force かつ同一対象
/// かつプレイヤーが多忙でない」ときだけ鳴る。
#[allow(clippy::too_many_arguments)]
pub fn highlight_update(
    s: &mut HlState,
    menu_present: bool,
    force: bool,
    mode: i32,
    target: u32,
    target_kind: i32,
    target_entry_present: bool,
    target_has_actor: bool,
    busy: bool,
    weapon_close: bool,
    has_weapon: bool,
    current_part: i32,
    current_flag: bool,
    part_value: &dyn Fn(i32) -> i32,
    damage: f32,
    limb_parts: &[i32],
    log: &mut dyn FnMut(&'static str),
) {
    if !menu_present {
        return;
    }
    let gate = force
        || (mode == 2 && (part_value(s.last_part) != part_value(current_part) || s.last_highlight != target));
    if !gate {
        return;
    }
    if !force && s.last_highlight == target && !busy {
        log("sound:UIVATSSelectTargetPart");
    }
    s.damage = damage;
    log("damage_update");
    // 正典: この経路は対象エントリが存在することが前提
    if target_entry_present && (target_kind == 2 || busy || !has_weapon || weapon_close) {
        if force || (mode == 2 && s.last_highlight != target) {
            if mode == 3 {
                log("highlight:part:1");
            } else {
                log("highlight:15:0");
            }
            s.last_highlight = target;
        }
        s.last_part = current_part;
    } else if target_has_actor {
        if !current_flag && mode == 3 {
            log("highlight:part:1");
        } else {
            log("highlight:part:0");
        }
        for &p in limb_parts {
            if part_value(p) == part_value(current_part) && p != current_part {
                log("append_part");
            }
        }
        s.last_part = current_part;
        s.last_highlight = target;
    }
}
