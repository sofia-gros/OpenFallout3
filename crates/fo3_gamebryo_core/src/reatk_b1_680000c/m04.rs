//! 波B1-8c その4: スタートメニュー理由処理・VATS 肢選択・描画メニュー初期化。

/// スタートメニューの状態 seam（0x00682fd0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartState {
    pub save_ready: bool,
    pub flag12: bool,
    pub dl_ready: bool,
    pub flag20: bool,
    pub flag1: bool,
    pub index_ready: bool,
    pub index_flag8: bool,
    pub selected_is_save: bool,
}

/// 0x00682fd0 の理由分岐: 5→全体再描画、4→保存リスト系（ready なら
/// フラグ 0x2000 を挟んで読込、flag12 なら確認ダイアログ、他は一覧
/// 構築）、15→DL リスト ready なら構築＋2件、1→2件、0→flag20 で
/// なければ初期レイアウト一式（リスト再配置・フラグ操作・条件付き処理）。
pub fn start_menu_reason(s: &StartState, reason: i32, log: &mut dyn FnMut(&'static str)) {
    match reason {
        5 => log("refresh_all"),
        4 => {
            if s.save_ready {
                log("flag:8192:1");
                log("load_game");
                log("flag:8192:0");
            } else if s.flag12 {
                log("confirm_dialog");
            } else {
                log("populate_saves");
            }
        }
        15 => {
            if s.dl_ready {
                log("populate_downloads");
                log("be30");
                log("f6e0");
            }
        }
        1 => {
            log("c840");
            log("dff0");
        }
        0 => {
            if !s.flag20 {
                log("c840");
                if s.index_ready {
                    if s.index_flag8 {
                        log("confirm_dialog");
                    }
                    log("post14");
                    log("index_clear");
                }
                log("post1");
                log("second_off");
                log("second_on");
                log("save_on");
                log("save_highlight");
                log("flag:262144:0");
                log("e360");
                log("save_off");
                log("post6");
                log("third_off");
                log("post7");
                log("first_on");
                log("first_on2");
                log("post5");
                if s.flag1 {
                    log("extra_refresh");
                    log("flag:2:0");
                }
            }
        }
        _ => {}
    }
}

/// クリックされた項目（0x00682fd0 後段）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickHit {
    pub list: usize,
    pub has_callback: bool,
    pub callback_is_c6f0: bool,
    pub callback_is_809b0: bool,
}

/// 0x00682fd0 のクリック分岐: 4リストを順に引き、コールバック付きの
/// ヒットがあれば（c6f0 以外で選択通知、third 以外かつ 809b0 以外で
/// リスト消灯）コールバックを呼んで戻る。無ければ保存エントリ判定 →
/// 保存キー＋flag3 の名前付け経路 → 索引キーの経路の順に処理し、
/// 最後に DL の親項目の値循環（reason 100 で -1、他は +1、型条件あり）。
#[allow(clippy::too_many_arguments)]
pub fn start_menu_click(
    hits: [Option<ClickHit>; 4],
    save_entry: Option<bool>,
    save_contains: bool,
    flag3: bool,
    index_contains: bool,
    index_is_minus1: bool,
    user_option: Option<(i32, i32, i32)>,
    reason: i32,
    log: &mut dyn FnMut(&'static str),
) -> Option<(i32, i32, i32)> {
    for (i, hit) in hits.iter().enumerate() {
        if let Some(h) = hit {
            if h.has_callback {
                if !h.callback_is_c6f0 {
                    log("select_notify");
                }
                if i != 2 && !h.callback_is_809b0 {
                    log("list_off");
                }
                log("callback");
                return user_option;
            }
        }
    }
    if let Some(enabled) = save_entry {
        if flag3 || enabled {
            log("load_game");
        }
    }
    if save_entry.is_none() || !(flag3 || save_entry.unwrap()) {
        if save_contains && flag3 {
            log("set_name_text");
            log("save_select");
            log("tile_zero");
            log("flag:16384:1");
        } else if index_contains && index_is_minus1 {
            log("input_flush");
        }
    }
    if let Some((ty, value, count)) = user_option {
        if reason == 100 || reason == 101 || ty == 0 || (ty == 1 && value < count - 1) {
            let nv = (value + count + if reason != 100 { 1 } else { -1 }) % count;
            log("option_dirty");
            log("tile_ff5");
            return Some((ty, nv, count));
        }
    }
    user_option
}

/// VATS 肢ノード seam（0x006908e0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limb {
    pub id: i32,
    pub pos: [f32; 3],
    pub tile_visible: bool,
}

/// 0x006908e0 のホイール経路: direction=+1 で次へ、-1 で前へ、末尾/
/// 先頭で巻き戻し、タイル trait 0xfa3 が見える肢に当たるまで繰り返す。
/// 各段で部位値 seam を呼び直す。戻り値は新しい添字。
pub fn vats_limb_cycle(limbs: &[Limb], current: usize, direction: i32, part_value: &dyn Fn(i32) -> i32, log: &mut dyn FnMut(&'static str)) -> usize {
    if limbs.is_empty() {
        return current;
    }
    let mut cur = current;
    loop {
        if direction > 0 {
            cur = if cur + 1 < limbs.len() { cur + 1 } else { 0 };
        } else {
            cur = if cur == 0 { limbs.len() - 1 } else { cur - 1 };
        }
        let _ = part_value(limbs[cur].id);
        if limbs[cur].tile_visible {
            break;
        }
    }
    log("select_limb");
    cur
}

/// 0x0069a4b0: 描画メニューの初期化。加算器 (0x65,1,0x2f7) を作り 10 を
/// 設定、画面テクスチャを取得して既定テクスチャにし、ぼかし半径と
/// 強度の大域値を読み、影テクスチャを取得して初期化済みにする。
pub fn rendered_menu_init(blur_radius: f32, blur_intensity: f32, log: &mut dyn FnMut(&'static str)) -> (f32, f32, bool) {
    log("accum_new:2f7");
    log("accum_set:10");
    log("get_texture:screen");
    log("set_default_texture");
    log("get_texture:shadow");
    (blur_radius, blur_intensity, true)
}
