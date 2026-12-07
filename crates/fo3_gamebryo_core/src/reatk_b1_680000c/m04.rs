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

/// 0x0069a4b0: 描画メニューの初期化。加算器 (100,1,0x2f7) を作り 10 を
/// 設定、画面テクスチャを取得して既定テクスチャにし、ぼかし半径と
/// 強度の大域値を読み、影テクスチャを取得して初期化済みにする。
/// 生成モードは 100 (0x64)。
pub fn rendered_menu_init(blur_radius: f32, blur_intensity: f32, log: &mut dyn FnMut(&'static str)) -> (f32, f32, bool) {
    log("accum_new:100,1,2f7");
    log("accum_set:10");
    log("get_texture:screen");
    log("set_default_texture");
    log("get_texture:shadow");
    (blur_radius, blur_intensity, true)
}

/// 部位選択の入力 (0x006908e0 本体)。
#[derive(Clone, Debug, Default)]
pub struct LimbSelectIn {
    /// 大域の状態値が 3 でない
    pub state_not_3: bool,
    pub is_melee: bool,
    pub target_kind: i32,
    pub no_weapon: bool,
    pub close_weapon: bool,
    /// 対象の種族の体データ印 (25 を選ぶ条件)
    pub race_body_flag: bool,
    /// ゲームパッド経路が有効 (軸読み取りの条件)
    pub pad_active: bool,
    /// 軸7/軸8 の読み値
    pub axis: (i32, i32),
    /// 各肢の (角度 (度), 距離, 重複肢のデータが自分自身と一致するか,
    /// 現在選択中の肢そのものか)
    pub stick_candidates: Vec<(f32, f32, bool, bool)>,
    /// 角度の既定上限 (最小角度パスの初期値の seam)
    pub default_angle: f32,
    /// 選択値の大域の現在値 (選択が起きなければそのまま戻る)
    pub selection_in: i32,
}

/// 0x006908e0 本体: 冒頭の早期リターン経路、スティック方向選択経路、
/// ホイール経路の3経路を持つ部位選択。
/// 戻り値は (選択肢の添字 Option, 選択値の大域)。ホイール経路は
/// `vats_limb_cycle` を部品として使い、各段で選択値を更新する。
pub fn vats_limb_select(
    limbs: &[Limb],
    current: usize,
    direction: i32,
    inp: &LimbSelectIn,
    latch: &mut bool,
    part_value: &dyn Fn(i32) -> i32,
    log: &mut dyn FnMut(&'static str),
) -> (Option<usize>, i32) {
    // (a) 早期リターン経路
    if inp.state_not_3 && (inp.is_melee || inp.target_kind == 2 || inp.no_weapon || inp.close_weapon) {
        let selection = if inp.target_kind == 2 {
            -1
        } else if inp.race_body_flag {
            25
        } else {
            -1
        };
        log("early_select");
        return (None, selection);
    }
    // (b) スティック方向選択経路
    if inp.pad_active {
        let (ax7, ax8) = inp.axis;
        let quarter = 32767 / 4;
        // 中央寄せでラッチを立てる。ラッチは呼び出しをまたいで保持され、
        // 選択が起きるたびに選択処理の中で落とされる。
        if ax7.abs() < quarter && ax8.abs() < quarter {
            *latch = true;
            log("stick_centered");
        }
        let three_quarter = 32767 * 3 / 4;
        let mut selection = inp.selection_in;
        let mut chosen: Option<usize> = None;
        if *latch && (ax7.abs() > three_quarter || ax8.abs() > three_quarter) {
            // 選択処理: 選択値を更新し、ラッチを落とし、タイル消灯を記録する
            // (改善のたびに呼ばれる)。
            let mut select = |i: usize,
                              selection: &mut i32,
                              chosen: &mut Option<usize>,
                              latch: &mut bool,
                              log: &mut dyn FnMut(&'static str)| {
                *selection = part_value(limbs[i].id);
                *latch = false;
                *chosen = Some(i);
                log("stick_select");
            };
            // 第1パス (最小距離): 角度45未満・距離非0・重複データ一致で、
            // 改善のたびに選択する。
            let mut best_dist = f32::MAX;
            let mut found = false;
            for (i, &(angle, dist, dup_self, _)) in inp.stick_candidates.iter().enumerate() {
                if angle < 45.0 && dist != 0.0 && dup_self && dist < best_dist {
                    best_dist = dist;
                    found = true;
                    select(i, &mut selection, &mut chosen, latch, log);
                }
            }
            if !found {
                // 第2パス (最小角度): 現在選択中の肢そのものではなく、
                // 重複データが一致する肢だけが対象。
                let mut best_angle = inp.default_angle;
                for (i, &(angle, _, dup_self, is_original)) in inp.stick_candidates.iter().enumerate() {
                    if angle < best_angle && !is_original && dup_self {
                        best_angle = angle;
                        select(i, &mut selection, &mut chosen, latch, log);
                    }
                }
            }
        }
        return (chosen, selection);
    }
    // (c) ホイール経路
    let mut selection = 0;
    let next = vats_limb_cycle_tracked(limbs, current, direction, part_value, &mut selection, log);
    (Some(next), selection)
}

/// ホイール経路の内部実装: 各段で選択値の大域へ現在肢の部位値を代入し、
/// 末尾でハイライト更新を呼ぶ。
fn vats_limb_cycle_tracked(
    limbs: &[Limb],
    current: usize,
    direction: i32,
    part_value: &dyn Fn(i32) -> i32,
    selection: &mut i32,
    log: &mut dyn FnMut(&'static str),
) -> usize {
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
        *selection = part_value(limbs[cur].id);
        if limbs[cur].tile_visible {
            break;
        }
    }
    log("select_limb");
    log("update_highlight");
    cur
}

#[cfg(test)]
mod tests_vv96 {
    use super::*;

    fn limbs() -> Vec<Limb> {
        vec![
            Limb { id: 10, pos: [0.0; 3], tile_visible: true },
            Limb { id: 20, pos: [0.0; 3], tile_visible: true },
            Limb { id: 30, pos: [0.0; 3], tile_visible: true },
        ]
    }

    fn inp(axis: (i32, i32), cands: Vec<(f32, f32, bool, bool)>) -> LimbSelectIn {
        LimbSelectIn {
            state_not_3: false,
            is_melee: false,
            target_kind: 0,
            no_weapon: false,
            close_weapon: false,
            race_body_flag: false,
            pad_active: true,
            axis,
            stick_candidates: cands,
            default_angle: 360.0,
            selection_in: -7,
        }
    }

    #[test]
    fn stick_selection_requires_latch_from_centered_call() {
        // 判別: ラッチが無いまま大きく倒しても選択は起きない。
        let ls = limbs();
        let mut latch = false;
        let mut logs = Vec::new();
        let (sel, val) = vats_limb_select(&ls, 0, 0, &inp((30000, 0), vec![(10.0, 5.0, true, false)]), &mut latch, &|id| id, &mut |t| logs.push(t));
        assert_eq!(sel, None);
        assert_eq!(val, -7);
        // 中央寄せした呼び出しでラッチが立ち、次の大きく倒した呼び出しで選択される。
        let mut logs = Vec::new();
        let _ = vats_limb_select(&ls, 0, 0, &inp((0, 0), vec![]), &mut latch, &|id| id, &mut |t| logs.push(t));
        assert!(latch);
        let mut logs = Vec::new();
        let (sel, val) = vats_limb_select(&ls, 0, 0, &inp((30000, 0), vec![(10.0, 5.0, true, false), (20.0, 9.0, true, false), (30.0, 7.0, true, false)]), &mut latch, &|id| id, &mut |t| logs.push(t));
        assert_eq!(sel, Some(0));
        assert_eq!(val, 10);
        // 選択でラッチは落ちている。
        assert!(!latch);
    }

    #[test]
    fn stick_pass2_skips_original_and_non_duplicate() {
        // 判別: 第2パスは現在選択中の肢そのものと、重複データ不一致の肢を選ばない。
        let ls = limbs();
        let mut latch = true;
        let mut logs = Vec::new();
        // 全候補が第1パス不成立 (距離 0)。角度最小は index0 だが現在選択中、
        // index1 は重複不一致、index2 が正解。
        let cands = vec![(5.0, 0.0, true, true), (10.0, 0.0, false, false), (20.0, 0.0, true, false)];
        let (sel, val) = vats_limb_select(&ls, 0, 0, &inp((30000, 0), cands), &mut latch, &|id| id, &mut |t| logs.push(t));
        assert_eq!(sel, Some(2));
        assert_eq!(val, 30);
    }

    #[test]
    fn stick_pass1_selects_per_improvement() {
        // 判別: 第1パスは改善のたびに選択が記録される (最後の改善が残る)。
        let ls = limbs();
        let mut latch = true;
        let mut logs = Vec::new();
        let cands = vec![(10.0, 9.0, true, false), (20.0, 5.0, true, false), (30.0, 7.0, true, false)];
        let (sel, val) = vats_limb_select(&ls, 0, 0, &inp((30000, 0), cands), &mut latch, &|id| id, &mut |t| logs.push(t));
        assert_eq!(sel, Some(1));
        assert_eq!(val, 20);
        assert_eq!(logs.iter().filter(|l| **l == "stick_select").count(), 2);
    }
}
