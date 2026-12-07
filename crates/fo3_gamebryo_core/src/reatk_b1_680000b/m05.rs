//! m05: アニメコントローラ・デカール・ダイアログ生成群。
use crate::reatk_b1_680000b::Log;

/// 0x0068a0f0: コントローラがあれば方向でシーケンス名を選び、時刻を進めて
/// シーケンスを更新し、同種コントローラの先頭を更新する。最後は常時ノード更新。
pub fn anim_controller_68a0f0(
    has_controller: bool,
    direction: u32,
    seq_found: bool,
    time: &mut f32,
    delta: f32,
    kind_ctrl: Option<usize>,
    log: &mut Log,
) {
    if has_controller {
        let named = matches!(direction, 1 | 2 | 3);
        let new_time = *time + delta;
        *time = new_time;
        if named && seq_found {
            log.push("seq_update");
            if kind_ctrl.is_some() {
                log.push("ctrl_update");
            }
        }
    }
    log.push("node_update");
}

/// 0x0068a2b0: アニメ番号とタイマを初期化し、管理があれば名前でシーケンスを
/// 取得して有効化・リセットする。戻り値は (anim, frame_timer)。
pub fn set_anim_68a2b0(anim: i32, mgr_present: bool, seq_found: bool, log: &mut Log) -> (i32, f32) {
    let timer = 0.0f32;
    if mgr_present {
        let named = matches!(anim, 1 | 2 | 3);
        if named && seq_found {
            log.push("deactivate_all");
            log.push("activate_seq");
            log.push("set_active");
            log.push("reset_seq");
        }
    }
    log.push("geom_update");
    (anim, timer)
}

/// 0x0068a510 のデカールパラメータ。
pub struct DecalParams {
    pub pos: (f32, f32, f32),
    pub tex_good: bool,
    pub angle: f32,
    pub scale: (f32, f32),
    pub f40: f32,
    pub f58: f32,
}

/// 0x0068a510: 画面座標をレイ化（seam）し、ピック命中点（z+10）か既定位置へ
/// 手術デカールを配置する。角度は乱数 * 1.462918119976564e-09。
#[allow(clippy::too_many_arguments)]
pub fn place_decal_68a510(
    _x: f32,
    _y: f32,
    good: bool,
    _scale_x: f32,
    _scale_y: f32,
    pick_hit: Option<(f32, f32, f32)>,
    base_pos: (f32, f32, f32),
    rng_raw: i64,
    log: &mut Log,
) -> DecalParams {
    let mut pos = base_pos;
    if let Some(hit) = pick_hit {
        pos = (hit.0, hit.1, hit.2 + 10.0);
    }
    // 乱数は整数のまま double へ正確に変換し、double 乗算の結果を
    // 一度だけ float へ格納する (事前の float 丸めは無い)。
    let angle = ((rng_raw as u32) as f64 * 1.462918119976564e-09) as f32;
    log.push("create_decal");
    DecalParams { pos, tex_good: good, angle, scale: (0.5, 0.5), f40: 20.0, f58: 75.0 }
}

/// 0x0068cc10: テキスト編集メニューを開く。既存メニューは削除し、
/// ID が 0x41b の時だけタイトル／初期文字列／コールバックを設定して true。
#[allow(clippy::too_many_arguments)]
pub fn open_text_edit_68cc10(
    prev_present: bool,
    menu_present: bool,
    menu_has_tile: bool,
    id_ok: bool,
    root_float: f32,
    _depth: f32,
    _input_max: f32,
    log: &mut Log,
) -> bool {
    if prev_present {
        log.push("delete_prev");
    }
    log.push("read_xml");
    if menu_present {
        if id_ok {
            log.push("set_tile");
            if root_float == 6006.0 || root_float == 102.0 {
                log.push("set_depth");
            }
            for name in ["set_title", "set_input", "set_max", "set_both", "set_enabled", "set_accept", "set_callback", "update", "finish"] {
                log.push(name);
            }
            return true;
        }
        // 正典: 削除はタイルがある場合のみ
        if menu_has_tile {
            log.push("delete_menu");
        }
    }
    false
}

/// 0x0068d080 の入力。
#[derive(Default)]
pub struct MsgIn {
    pub old_present: bool,
    pub root_present: bool,
    pub menu_id_ok: bool,
    pub depth_match: bool,
    pub flag: bool,
    pub g28: bool,
    pub gcac: bool,
    pub list_present: bool,
    pub target_index: Option<usize>,
    pub item_count: usize,
    pub has_tile: bool,
}

/// 0x0068d080 の結果。
pub struct MsgOut {
    pub ret: bool,
    pub unk48: usize,
    pub unk4c: usize,
}

/// 0x0068d080: メッセージメニューを開く。対象の位置を数えてカウンタ文字列を出し、
/// 対象があれば表示処理を行って true、無ければメニューを破棄して false。
pub fn open_message_68d080(inp: &MsgIn, log: &mut Log) -> MsgOut {
    let mut out = MsgOut { ret: false, unk48: 0, unk4c: 0 };
    if inp.old_present {
        log.push("delete_old");
    }
    log.push("read_xml");
    if !inp.root_present {
        return out;
    }
    if !inp.menu_id_ok {
        if inp.has_tile {
            log.push("delete_menu");
        }
        return out;
    }
    log.push("set_tile");
    if inp.depth_match {
        log.push("set_depth");
    }
    log.push("set_unk44");
    let mut target = inp.target_index;
    if inp.flag {
        log.push(if inp.g28 && !inp.gcac { "form_165" } else { "form_163" });
        // 正典: flag 分岐では2タイルへ文字列を設定する
        log.push("set_unk2c_text");
        log.push("set_unk30_text");
        if inp.list_present && target.is_none() {
            target = Some(0);
        }
    } else {
        log.push("hide_buttons");
    }
    log.push("set_unk34");
    let mut found = false;
    for i in 0..inp.item_count {
        if !found && target == Some(i) {
            out.unk48 = out.unk4c;
            found = true;
        }
        out.unk4c += 1;
    }
    if found {
        log.push("counter_text");
    } else {
        log.push("hide_counter");
        out.unk4c = 0;
    }
    if target.is_some() {
        log.push("call_68cfd0");
        log.push("call_68cf70");
        log.push("root_fa9");
        log.push("bfd010_false");
        out.ret = true;
        return out;
    }
    log.push("delete_menu");
    out
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn decal_angle_no_float_pre_rounding() {
        // 判別値 raw=16777217: 整数→double 直接変換が正典形。
        // float 事前丸め形とは結果が異なることを併せて固定する。
        let raw = (1i64 << 24) + 1;
        let p = place_decal_68a510(0.0, 0.0, true, 0.0, 0.0, None, (0.0, 0.0, 0.0), raw, &mut Vec::new());
        let expect = ((raw as u32) as f64 * 1.462918119976564e-09) as f32;
        assert_eq!(p.angle, expect);
        assert_eq!(p.angle as f64, 0.024543695151805878f32 as f64);
        let pre_rounded = (((raw as u32) as f32) as f64 * 1.462918119976564e-09) as f32;
        assert_ne!(p.angle, pre_rounded);
    }

    #[test]
    fn text_edit_delete_requires_tile() {
        let mut log = Vec::new();
        assert!(!open_text_edit_68cc10(false, true, false, false, 0.0, 0.0, 0.0, &mut log));
        assert!(!log.contains(&"delete_menu"));
    }
}
