//! m02: メニュー構築（00681540）・アニメ更新・小規模ハンドラ群。
use crate::reatk_b1_680000b::Log;

// 00681540 のコールバック識別子（原典の関数アドレス）。
pub const CB_67F8E0: u32 = 0x0067f8e0;
pub const CB_6808D0: u32 = 0x006808d0;
pub const CB_67F8A0: u32 = 0x0067f8a0;
pub const CB_679820: u32 = 0x00679820;
pub const CB_67F830: u32 = 0x0067f830;

/// 00681540 の選択肢1件。
#[derive(Clone, Copy)]
pub struct Opt81540 {
    pub callback: u32,
    pub value: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum List81540 {
    First,
    Second,
}

/// 0x00681540 の入力。
#[derive(Default)]
pub struct Menu81540In {
    pub main: bool,
    pub mode: bool,
    pub has_global: bool,
    pub save_mgr_present: bool,
    pub found: bool,
    pub tile_disabled_check: bool,
    pub options: Vec<Opt81540>,
    pub count_first: u32,
    pub count_second: u32,
    pub root_alpha: f32,
    pub alpha_limit: f32,
    pub ids: Vec<i32>,
    pub id_tiles: Vec<(bool, u32)>,
    pub has_unk5c_child: bool,
    pub can_switch: bool,
    pub iface_present: bool,
    pub iface_flags: u32,
    pub play_check: bool,
    pub elapsed_nonzero: bool,
}

/// 0x00681540 の結果。
pub struct Menu81540Out {
    pub flags: u32,
    /// 対象側フラグの変更後の値
    pub iface_flags: u32,
    pub tiles: Vec<Option<(List81540, bool)>>,
    pub unk1b8: Option<usize>,
    pub unk1c0: Option<usize>,
    pub unk1bc: Option<usize>,
    pub count_first: u32,
    pub count_second: u32,
    pub unk5c_child_value: Option<f32>,
}

/// 0x00681540: メインメニュー／サブメニューの構築。フラグ設定、6リストのセットアップ、
/// 選択肢ごとの無効判定と振り分け、件数書き込み、メイン時は ID 一覧のリンク構築を行う。
pub fn menu_setup_81540(inp: &Menu81540In, log: &mut Log) -> Menu81540Out {
    log.push("guard_13");
    log.push("register_path");
    let mut flags: u32 = 0;
    if inp.main {
        flags |= 1;
    } else {
        flags &= !1;
    }
    if inp.mode {
        flags |= 4;
    } else {
        flags &= !4;
    }
    flags |= if inp.has_global && !inp.main { 0x80000 } else { 0x10 };
    for name in ["setup_first", "setup_second", "setup_third", "setup_fourth", "setup_sixth", "setup_fifth"] {
        log.push(name);
    }
    if !inp.main {
        flags |= 0x80;
    } else {
        flags &= !0x80;
    }
    log.push("find_file");
    let mut out = Menu81540Out {
        flags,
        iface_flags: inp.iface_flags,
        tiles: Vec::new(),
        unk1b8: None,
        unk1c0: None,
        unk1bc: None,
        count_first: inp.count_first,
        count_second: inp.count_second,
        unk5c_child_value: None,
    };
    for (i, opt) in inp.options.iter().enumerate() {
        let cb = opt.callback;
        let disabled = (cb == CB_67F8E0 && !inp.save_mgr_present)
            || (cb == CB_6808D0 && ((inp.main && inp.mode) || (!inp.main && !inp.found)))
            || (cb == CB_67F8A0 && !inp.found)
            || (cb == CB_679820 && inp.tile_disabled_check);
        let v = opt.value;
        let tile = if (inp.main && ((v >> 1) as u8 & 1 == 1)) || (!inp.main && (v as u8 & 1 == 1)) {
            Some((List81540::First, disabled))
        } else if ((v >> 2) as u8 & 1) == 1 {
            Some((List81540::Second, disabled))
        } else {
            None
        };
        if cb == CB_67F830 {
            out.unk1b8 = Some(i);
        } else if cb == CB_6808D0 {
            out.unk1c0 = Some(i);
        } else if cb == CB_67F8A0 {
            out.unk1bc = Some(i);
        }
        if tile.is_some() {
            log.push("tile_text");
            if disabled {
                log.push("tile_channel0");
            }
        }
        out.tiles.push(tile);
    }
    log.push("count_first");
    log.push("count_second");
    for name in ["text_50", "text_4c", "text_78", "text_64", "text_3c", "set_1004_ratio"] {
        log.push(name);
    }
    if inp.main {
        log.push("main_fades");
        // 正典: ルート alpha が上限未満のときだけフェード要素を呼ぶ
        if inp.root_alpha < inp.alpha_limit {
            log.push("bf05a0_alpha");
        }
        log.push("list_show");
        log.push("call_67bd60");
        if inp.has_unk5c_child {
            out.unk5c_child_value = Some((1.3333f32).abs());
        }
        for (k, id) in inp.ids.iter().enumerate() {
            if *id == 0x3f5 {
                break;
            }
            match id {
                0x3f0 | 0x3f1 | 0x3f4 | 0x3f6 | 0x3f8 | 0x403 | 0x418 | 0x41b | 0x41d | 0x420 | 0x423 => {
                    let (present, unk24) = inp.id_tiles.get(k).copied().unwrap_or((false, 0));
                    if present && unk24 == 1 {
                        log.push("link_tile");
                    }
                }
                _ => {}
            }
        }
        if inp.can_switch {
            log.push("call_6ecc50");
        }
        log.push("call_bcf970");
    } else {
        log.push("sub_fades");
    }
    if (out.flags >> 2) & 1 == 1 {
        if inp.iface_present {
            log.push("iface_fade");
            log.push("iface_ed50");
            out.iface_flags &= !8;
        }
    }
    // 正典: 対象が不在でも終了処理へ到達する
    if inp.iface_present && inp.iface_flags & 1 == 0 {
        log.push("call_619780");
    } else {
        log.push("call_66a3a0");
    }
    if inp.play_check {
        log.push("call_619ba0");
    }
    if inp.elapsed_nonzero && inp.iface_present {
        log.push("iface_10000");
        out.iface_flags |= 0x10000;
    }
    if inp.iface_flags & 1 == 0 {
        log.push("extra_trait");
    }
    log.push("bfd010_false");
    out
}

/// 0x00683550 の状態。
#[derive(Default)]
pub struct Anim683550 {
    pub flags: u32,
    pub alternate: bool,
    pub skip_first: bool,
}

/// 0x00683550 の入力。
#[derive(Default)]
pub struct Anim683550In {
    pub mode: u8,
    pub active: u8,
    pub has_b4_global: bool,
    pub first_present: bool,
    pub second_present: bool,
    pub third_present: bool,
    pub save_enabled: bool,
    pub root_value: f32,
    pub alpha_limit: f32,
    pub elapsed_nonzero: bool,
}

/// 0x00683550: メニューアニメ更新。非 alternate 時は入力モードに応じ
/// メッセージ表示か汎用更新を行い、後段でフェードと alternate 用処理を行う。
pub fn anim_update_683550(st: &mut Anim683550, inp: &Anim683550In, log: &mut Log) {
    if !st.alternate {
        log.push("call_6d4e80");
        log.push("component_update");
        log.push("call_681440");
        if !st.skip_first {
            let _active = inp.mode != 0 && inp.active != 0; // set_first の値（seam ログでは記録のみ）
            if inp.mode != 0 && !inp.has_b4_global {
                log.push("msg_619700");
                st.flags |= 0x400;
                log.push("input_reset");
            } else {
                log.push("call_c24b70");
            }
            if inp.first_present {
                log.push("set_first");
            }
            log.push("call_679740");
        }
        if inp.second_present {
            log.push("set_second");
        }
        if inp.third_present {
            log.push("set_third");
        }
        log.push("call_67bd60");
        st.flags &= !2;
    }
    let current = st.flags;
    if (current >> 17) as u8 & 1 == 1 {
        st.flags = current & !0x20000;
        return;
    }
    if !inp.elapsed_nonzero {
        if inp.root_value < inp.alpha_limit {
            log.push("fade_root");
        }
        log.push("anim_a7f0");
    }
    if st.alternate && !inp.elapsed_nonzero {
        log.push("anim_d9c0");
        st.flags &= !0x10000;
    }
}

/// 0x006842a0: 有効で action==10 かつコントロール値が真なら項目9を選択し効果音を鳴らす。
pub fn action_select_6842a0(enabled: bool, action: i32, control: bool, log: &mut Log) -> bool {
    if enabled && action == 10 && control {
        log.push("select_9");
        log.push("sound_ok");
        return true;
    }
    false
}

/// 0x006847f0: 現在値と目標値を比較し、増減方向のエフェクトを呼んで現在値を同期する。
pub fn slider_sync_6847f0(value: u32, current: &mut u32, log: &mut Log) {
    if *current < value {
        log.push("effect_pos");
        *current = value;
        return;
    }
    if *current > value {
        log.push("effect_neg");
    }
    *current = value;
}

/// 0x006849e0: 項目表示。タイトル／本文を設定し、幅差分（負は0）を比率化して
/// seam の MathX を通し、+1 した値を第2タイルへ書く。最終値を返す。
pub fn item_title_6849e0(
    divisor: f32,
    first_a: f64,
    parent_a: f64,
    math: &mut dyn FnMut(f32) -> f32,
    log: &mut Log,
) -> f32 {
    log.push("title_fa3");
    log.push("title_text");
    log.push("first_text");
    log.push("first_update");
    let mut diff = (first_a - parent_a) as f32;
    if 0.0 > diff {
        diff = 0.0;
    }
    let ratio = diff / divisor;
    let result = math(ratio);
    log.push("second_value");
    log.push("second_zero");
    log.push("second_one");
    // 正典: 第2タイルへの書込値は結果 + 1.0 (double 加算してから float 化)
    ((result as f64) + 1.0) as f32
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn iface_absent_still_reaches_done() {
        let mut inp = Menu81540In::default();
        inp.iface_present = false;
        let mut log = Vec::new();
        menu_setup_81540(&inp, &mut log);
        assert!(log.contains(&"call_66a3a0"));
    }

    #[test]
    fn iface_flags_changes_are_output() {
        let mut inp = Menu81540In::default();
        inp.main = false;
        inp.mode = true; // flags bit2 を立てる
        inp.iface_present = true;
        inp.iface_flags = 0x8 | 0x1;
        inp.elapsed_nonzero = true;
        let out = menu_setup_81540(&inp, &mut Vec::new());
        assert_eq!(out.iface_flags & 0x8, 0);
        assert_eq!(out.iface_flags & 0x10000, 0x10000);
    }
}
