//! B106: アクター行動判定の各行 (台帳 G018, 前半)。
//! 判定の中核は実装し、未モデル化の呼び出しは op ログのシームへ
//! 分離する (部分着地の行は各関数の doc に明記する)。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 00700a80: 行動可否判定 (中核を実装)。
/// context が無ければ false。flags&0x400 のとき mode 1/2/6 は即
/// true、mode 4 は若返り効果 (age<30) の走査で判定する。
/// 最後にコントローラ状態 1/3/2/4/5 のいずれかで true。
pub struct BusyInput {
    pub has_context: bool,
    pub flags: u32,
    pub mode: i32,
    /// mode 4 のときの効果リスト (若返り効果の age、None は非該当)。
    pub effects: Vec<Option<i32>>,
    pub controller_state: Option<i32>,
}

pub fn is_busy_actor(input: &BusyInput) -> bool {
    if !input.has_context {
        return false;
    }
    if input.flags & 0x400 != 0 {
        if input.mode == 1 || input.mode == 2 || input.mode == 6 {
            return true;
        }
        if input.mode == 4 {
            for e in &input.effects {
                if let Some(age) = e {
                    if *age < 30 {
                        return true;
                    }
                }
            }
        }
    }
    if let Some(state) = input.controller_state {
        if state == 1 || state == 3 || state == 2 || state == 4 || state == 5 {
            return true;
        }
    }
    false
}

/// VA 00701ab0: 値の適用先の振り分け。
/// プレイヤーなら 2 つの対象へ順に適用して戻り、それ以外は
/// コントローラの対象がある場合だけ適用する。
pub fn apply_value_dispatch(
    is_player: bool,
    targets: [bool; 2],
    controller_target: Option<bool>,
    apply: &mut dyn FnMut(&'static str, i32),
    value: i32,
) {
    if is_player {
        if targets[0] {
            apply("first", value);
        }
        if targets[1] {
            apply("second", value);
        }
        return;
    }
    if let Some(true) = controller_target {
        apply("controller", value);
    }
}

/// VA 00701b40: モデル選択の中核。
/// 名前引き (シーム) で見つからなければ子を走査し、先頭 3 文字が
/// 一致しない名前の子からモデルが得られたものを選ぶ。
/// どちらも無ければ root を選び、モデルが無ければ選択先から取る。
pub fn select_model(
    has_controller: bool,
    has_input: bool,
    named: Option<usize>,
    root: usize,
    children: &[ChildCand],
    model_of: &dyn Fn(usize) -> Option<usize>,
) -> Option<usize> {
    if !has_controller || !has_input {
        return None;
    }
    let mut selected: Option<usize> = named;
    let mut model: Option<usize> = None;
    if selected.is_none() {
        for child in children {
            // 名前があり、先頭 3 文字比較で一致しない子だけが候補。
            if child.has_name && child.name_differs {
                if let Some(cand) = child.node {
                    if cand != 0 {
                        if let Some(m) = model_of(cand) {
                            model = Some(m);
                            selected = Some(cand);
                            break;
                        }
                    }
                }
            }
        }
    }
    if selected.is_none() {
        selected = Some(root);
    }
    if model.is_none() {
        model = selected.and_then(|s| model_of(s));
    }
    model
}

/// VA 00701b40 の子候補。
#[derive(Clone, Copy, Debug)]
pub struct ChildCand {
    pub has_name: bool,
    pub name_differs: bool,
    pub node: Option<usize>,
}

/// VA 00702430: アニメーショングループ割り当ての中核ループ。
/// count は特殊フラグで 3、無ければ 1。i==0 は引き直しと
/// 通常グループへの差し戻し判定を行い、i>0 は id の連番を使う。
/// 引き当てと通知はシーム。
pub struct AnimAssignSeams<'a> {
    pub special: bool,
    pub iron_sights: bool,
    pub resolve_special: &'a dyn Fn(i32, i32) -> i32,
    pub group_of: &'a dyn Fn(i32) -> i32,
    pub is_normal_group: &'a dyn Fn(i32) -> bool,
    pub select: &'a dyn Fn(i32) -> i32,
    pub anim_get: &'a dyn Fn(i32) -> i32,
    pub is_player_anim: bool,
}

pub fn assign_anim_groups(
    group_in: i32,
    s: &AnimAssignSeams,
    play: &mut dyn FnMut(i32, Option<i32>),
    clear_track: &mut dyn FnMut(i32),
    notify: &mut dyn FnMut(i32, Option<i32>),
) {
    let mut group = group_in;
    let count: i32 = if s.special { 3 } else { 1 };
    let mut id: i32 = 0xff;
    for i in 0..count {
        let mut g = group;
        let mut nid: i32 = 0xff;
        if g != 0xff {
            if s.special && s.iron_sights {
                g = (s.resolve_special)(g, i);
            } else {
                g = group + i;
            }
            if i == 0 {
                nid = (s.select)(g);
                id = nid;
                if s.special && (s.is_normal_group)(g) {
                    let normal_group = g - 3;
                    if (s.group_of)(nid) == normal_group {
                        g = normal_group;
                        group -= 3;
                    }
                }
            } else if id != 0xff {
                id += 1;
                nid = (s.anim_get)(id);
            }
            if (s.group_of)(nid) != g {
                nid = 0xff;
            }
        }
        if nid != 0xff {
            play(i, Some(nid));
            if !s.is_player_anim {
                notify(i, Some(nid));
            }
        } else {
            clear_track(i);
            if !s.is_player_anim {
                notify(i, None);
            }
        }
    }
}

/// VA 00704050: 対象クリアの中核。
/// process が無ければ何もしない。keep でなければ v288 を呼び、
/// アイテム条件と対象条件で changed を立て、最後に通知する。
pub struct ClearTargetInput {
    pub has_process: bool,
    pub keep: bool,
    pub target_is_player_target: bool,
    pub item: Option<(u32, bool)>,
    pub target: Option<TargetState>,
    pub flag_f8: bool,
    pub can_ready: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct TargetState {
    pub has_target_fn: bool,
    pub form_type: u32,
    pub count: i32,
}

pub fn clear_target(input: &ClearTargetInput, ops: &mut Vec<&'static str>) {
    if !input.has_process {
        return;
    }
    if !input.keep {
        ops.push("v288");
    }
    let mut target = input.target;
    if input.target_is_player_target {
        target = None;
    }
    let mut changed = false;
    if let Some((itype, _)) = input.item {
        if !(input.keep && itype == 0x1c) && itype != 0x1a {
            ops.push("clear210");
            changed = true;
        }
    }
    if let Some(t) = target {
        if t.has_target_fn {
            if t.form_type == 0x17 {
                ops.push("dec_target_count");
            }
            let saved = input.flag_f8;
            if input.can_ready && saved {
                ops.push("fun_6f6a80");
            }
            ops.push("v04c0");
            ops.push("clear230");
            ops.push("set708");
            ops.push("maybe_set24");
            changed = true;
        }
    }
    if changed {
        ops.push("set290");
    }
}

/// VA 007038a0: 入力の配信。
pub fn dispatch_input(
    has_input: bool,
    list_empty: bool,
    has_actor: bool,
    actor_active_after: bool,
    query_ok: bool,
    ops: &mut Vec<&'static str>,
) {
    if !has_input {
        return;
    }
    if !list_empty && has_actor {
        ops.push("set_player");
        ops.push("set_active");
        ops.push("dispatch");
        if !query_ok && actor_active_after {
            ops.push("finish");
        }
    }
}

/// VA 0070a680: 配置呼び出しへの橋渡し (値計算はシーム)。
pub fn place_bridge(
    saved: u32,
    value: i32,
    ops: &mut Vec<&'static str>,
) -> (u32, i32) {
    ops.push("place_70a070");
    (saved, value)
}

/// VA 0070a6c0 / 00710af0 共通の走査中核:
/// データベースに mode の項目があり context があるとき、状態の
/// 各要素について「実体があり、種別判定を通り、骨走査を通る」
/// 要素へ適用する。0070a6c0 は mode==0 でフラグを落としてから
/// 適用し、00710af0 は direct 分岐で順序が変わるため、ここでは
/// 0070a6c0 形 (フラグ操作 → 適用 → 登録) を実装する。
pub fn apply_to_bones(
    mode: i32,
    has_db_entry: bool,
    has_context: bool,
    items: &[Option<(bool, bool)>],
    apply: &mut dyn FnMut(usize, bool),
) {
    if !has_db_entry || !has_context {
        return;
    }
    for (i, item) in items.iter().enumerate() {
        if let Some((exists, passes)) = item {
            if *exists && *passes {
                let clear_flag = mode == 0;
                apply(i, clear_flag);
            }
        }
    }
}

/// VA 00711700: 結果オブジェクトの取得と後処理。
pub fn acquire_result(
    found: Option<usize>,
    has_child: bool,
    global_flag: bool,
    refresh_needed: bool,
    ops: &mut Vec<&'static str>,
) -> Option<usize> {
    if let Some(_r) = found {
        if has_child {
            ops.push("attach_child");
        }
        if !global_flag {
            ops.push("set_flag800000");
        }
        if refresh_needed {
            ops.push("refresh_models");
        }
    }
    found
}

/// VA 00710cf0: モデルパス適用の振り分け。
pub fn apply_model_paths(is_player: bool, ops: &mut Vec<&'static str>) {
    if is_player {
        ops.push("apply_first");
        ops.push("apply_second_named");
    } else {
        ops.push("apply_anim");
    }
}
#[cfg(test)]
#[path = "nw_b106_actor_a_tests.rs"]
mod tests;
