//! 50–99行帯その3: リンクリスト走査。
//! ノード列は (has_next, item) で表し、原典のセンチネル
//! （next が無く item も無いノードで停止）を再現する。

/// リストノード。item は関心のあるフィールドだけを抜き出したもの。
pub struct ListNode<T> {
    pub has_next: bool,
    pub item: Option<T>,
}

fn is_sentinel<T>(node: &ListNode<T>) -> bool {
    !node.has_next && node.item.is_none()
}

/// 0x006b74d0: 先頭取得の後、センチネルで止まるまで走査（next は処理前に進める）。
/// item があり unk08 == key なら unk44 = value とし適用 (0.0, true) を呼ぶ。
/// 設定したノードの index 列を返す。item は (unk08, unk44)。
pub fn set_value_by_key(
    nodes: &[ListNode<(i32, i32)>], value: i32, key: i32, mut ev: impl FnMut(&str),
) -> Vec<usize> {
    let mut set = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        if is_sentinel(node) {
            break;
        }
        if let Some((item_key, _)) = node.item {
            if item_key == key {
                set.push(i);
                ev(&format!("apply:{}", i));
            }
        }
        let _ = value;
    }
    set
}

/// 0x006b7270: センチネルで止まるまで走査。effect が無ければ次へ。
/// 型取得（原典は短絡評価で複数回呼ぶ）が 0,2,3,7,8 のいずれかなら適用。
/// そうでなければ変換し、変換先の unk34 が 0 のときだけ適用する。
pub fn apply_effects_by_type(
    nodes: &[ListNode<()>], arg: i32, mut type_of: impl FnMut(usize) -> i32,
    cast34: impl Fn(usize) -> Option<i32>, mut ev: impl FnMut(&str),
) {
    let _ = arg;
    for (i, node) in nodes.iter().enumerate() {
        if is_sentinel(node) {
            break;
        }
        if node.item.is_none() {
            continue;
        }
        if type_of(i) == 0
            || type_of(i) == 2
            || type_of(i) == 3
            || type_of(i) == 7
            || type_of(i) == 8
        {
            ev(&format!("apply:{}", i));
        } else if let Some(unk34) = cast34(i) {
            if unk34 == 0 {
                ev(&format!("apply:{}", i));
            }
        }
    }
}

/// 0x006b8990: 大域配列を [0, c4) と [b8, c8) の2区間について順に適用し、
/// 最後にプレイヤーがいればその処理を呼ぶ。要素は index で表す。
pub fn apply_to_all(c4: usize, b8: usize, c8: usize, has_player: bool, mut ev: impl FnMut(&str)) {
    for i in 0..c4 {
        ev(&format!("apply:{}", i));
    }
    for j in b8..c8 {
        ev(&format!("apply:{}", j));
    }
    if has_player {
        ev("player");
    }
}

/// 0x006b6f50 の effect 探査項目。
#[derive(Clone, Copy)]
pub struct EffectProbe {
    pub av_id: i32,
    pub unk2c: i32,
    pub flag7: bool,
    pub hostile: bool,
}

/// 走査ノード（do-while 形）。
pub struct EffNode {
    pub has_next: bool,
    pub item: Option<EffectProbe>,
}

/// 0x006b6f50: アクティブでなければ false。id が -1 または 0x49 でも false。
/// リストを do-while で走査し、actorValue が id と一致する effect について
/// 敵対なら found とする。ただし（チェック真 かつ unk2c==4 かつ flag7 でない
/// かつ敵対）の場合は found にしない。found になったら即座に抜ける。
pub fn has_hostile_effect(
    is_active: bool, has_actor: bool, id: i32, nodes: &[EffNode], check: impl Fn() -> bool,
) -> bool {
    let mut found = false;
    if is_active {
        if has_actor && id != -1 && id != 0x49 {
            for node in nodes {
                if found || (!node.has_next && node.item.is_none()) {
                    break;
                }
                if let Some(e) = node.item {
                    if e.av_id == id {
                        let b = e.unk2c == 4 && !e.flag7;
                        if !(check() && b && e.hostile) && e.hostile {
                            found = true;
                        }
                    }
                }
                if !node.has_next {
                    break;
                }
            }
            return found;
        }
    }
    false
}

/// 0x006b73b0 の effect 項目。
#[derive(Clone, Copy)]
pub struct QEff {
    pub item_id: i32,
    pub inactive: bool,
    pub caster: Option<i32>,
    pub key_differs: bool,
    pub magnitude: f32,
}

/// 走査ノード。
pub struct QNode2 {
    pub has_next: bool,
    pub item: Option<QEff>,
}

/// 0x006b73b0: alchemy（種別7かつ変換先 unkA0==13、解決済み真偽値）のとき
/// match は item 一致ではなく alchemy 自体で決まる。
/// 条件（非 inactive、match、caster 一致、キー相違）を満たせば found とし
/// magnitude に effect の magnitude を加算して走査を終える。
/// (found, 各ノードの magnitude) を返す。
/// 注: 原典は effect が無い場合に加算で null 参照となる（未定義動作のため対象外）。
pub fn find_and_accumulate(
    nodes: &[QNode2], alchemy: bool, _alchemy_value: Option<i32>, item_id: i32,
    caster: Option<i32>, effect_present: bool, effect_magnitude: f32,
) -> (bool, Vec<f32>) {
    let mut mags: Vec<f32> = nodes.iter().map(|n| n.item.map_or(0.0, |e| e.magnitude)).collect();
    let mut found = false;
    for (i, node) in nodes.iter().enumerate() {
        if !node.has_next && node.item.is_none() {
            break;
        }
        if let Some(eff) = node.item {
            let mut matched = eff.item_id == item_id;
            if alchemy {
                matched = true;
            }
            let caster_ok = match caster {
                Some(c) => eff.caster == Some(c),
                None => true,
            };
            let key_ok = if effect_present { eff.key_differs } else { true };
            if !eff.inactive && matched && caster_ok && key_ok {
                found = true;
                mags[i] += effect_magnitude;
            }
        }
        if found {
            break;
        }
    }
    (found, mags)
}

/// 0x006b76e0 の effect 項目。
#[derive(Clone, Copy)]
pub struct RemEff {
    pub inactive: bool,
    pub category: i32,
    pub matches: bool,
    pub same3c: bool,
    pub owner_differs: bool,
}

/// 走査ノード。
pub struct RemNode {
    pub has_next: bool,
    pub item: Option<RemEff>,
}

/// 0x006b76e0: do-while で走査。非 inactive・カテゴリ一致・Matches のものについて、
/// target が無ければ即時処理（updating なら振替キュー、他は直接）。
/// target があれば Same3c かつ owner が異なるときだけ同じ処理をして抜ける。
pub fn remove_matching_effects(
    nodes: &[RemNode], category: i32, has_target: bool, updating: bool,
    mut ev: impl FnMut(&str),
) {
    for (i, node) in nodes.iter().enumerate() {
        if !node.has_next && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            if !item.inactive && item.category == category && item.matches {
                if has_target {
                    if item.same3c && item.owner_differs {
                        if updating {
                            ev(&format!("queue:{}", i));
                        } else {
                            ev(&format!("direct:{}", i));
                        }
                        break;
                    }
                } else if updating {
                    ev(&format!("queue:{}", i));
                } else {
                    ev(&format!("direct:{}", i));
                }
            }
        }
        if !node.has_next {
            break;
        }
    }
}

/// 0x006a89b0 の候補項目。
#[derive(Clone, Copy)]
pub struct Cand {
    pub kind: u32,
    pub inactive: bool,
    pub cast_ok: bool,
    pub magnitude: f32,
}

/// 走査ノード。
pub struct CandNode {
    pub has_next: bool,
    pub item: Option<Cand>,
}

/// 0x006a89b0: owner が無ければ何もしない。kind==0xd かつ非 inactive の候補を
/// 変換し、最大 magnitude のものを残して他は解除する。最後に勝者を有効化する。
/// 勝者の index を返す。
pub fn select_best_effect(
    has_owner: bool, nodes: &[CandNode], mut ev: impl FnMut(&str),
) -> Option<usize> {
    if !has_owner {
        return None;
    }
    let mut best: Option<usize> = None;
    for (i, node) in nodes.iter().enumerate() {
        if !node.has_next && node.item.is_none() {
            break;
        }
        if let Some(effect) = node.item {
            if effect.kind == 0xd && !effect.inactive && effect.cast_ok {
                match best {
                    Some(b) if !(nodes[b].item.unwrap().magnitude < effect.magnitude) => {
                        ev(&format!("off:{}", i));
                    }
                    _ => {
                        if let Some(b) = best {
                            ev(&format!("off:{}", b));
                        }
                        best = Some(i);
                    }
                }
            }
        }
    }
    if let Some(b) = best {
        ev(&format!("on:{}", b));
    }
    best
}

/// 0x006a4960: host と wanted がそろえば、スロット i について
/// wanted と form の両方が真で装着が空の最初の位置へ装着して true。
/// （原典はリスト項目を走査する。本下書きは単一項目分を表す。）
pub fn attach_first_free(
    has_host: bool, has_wanted: bool, wanted: &[bool], form: &[bool], occupied: &[bool],
    mut ev: impl FnMut(&str),
) -> bool {
    if has_host && has_wanted {
        for i in 0..0x14usize {
            let w = wanted.get(i).copied().unwrap_or(false);
            let f = form.get(i).copied().unwrap_or(false);
            let o = occupied.get(i).copied().unwrap_or(false);
            if w && f && !o {
                ev(&format!("attach:0:{}", i));
                return true;
            }
        }
    }
    false
}

/// 0x006a2630: 基底フラグ bit10 が立てば cleanup を呼ぶ。
/// 各 ref（あるものだけ）へ Update(arg) と登録を行う。
pub fn update_cell_refs(flags: u32, refs: &[Option<i32>], arg: i32, mut ev: impl FnMut(&str)) {
    if ((flags >> 10) as i8 as u8) & 1 != 0 {
        ev("cleanup");
    }
    for r in refs {
        if let Some(id) = r {
            ev(&format!("upd:{}:{}", id, arg));
            ev(&format!("reg:{}", id));
        }
    }
}

/// 0x006ba2e0: 基底コピーの後、対象を変換できれば script を写す。
/// script と eventList がそろえば新しいリストを作って内容と変数を写し、
/// extra があれば新しい extra を作る。
pub fn clone_script_effect(
    cast_ok: bool, has_script: bool, has_event_list: bool, vars: &[(i32, f64)],
    has_extra: bool, mut ev: impl FnMut(&str),
) {
    ev("base");
    if cast_ok {
        ev("script");
        if has_script && has_event_list {
            ev("newlist");
            ev("copy");
            for (id, data) in vars {
                ev(&format!("var:{}:{}", id, data));
            }
            if has_extra {
                ev("extra");
            }
        }
    }
}
