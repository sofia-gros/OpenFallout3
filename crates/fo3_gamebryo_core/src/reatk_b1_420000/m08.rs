//! m08: スロット埋め・転送・処理・タスク完了・ジオメトリ設定などの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m08.rs

use crate::reatk_b1_420000::chain::Chain;

#[cfg(test)]
#[path = "m08_tests.rs"]
mod tests;

/// m08b の項目を再公開する（テスト用）。
pub use crate::reatk_b1_420000::m08b::*;

// ================= 0x004266b0 =================

/// スロット埋め（0x004266b0）。
///
/// トレース: i を 0..20 で回し、ソース確認（シーム）が真で状態が
/// 6 でなければ、ソース取得（シーム）の結果をスロットへ書く。
/// 確認→状態判定の短絡順序も原典どおり。
pub fn fill_slots(
    slots: &mut [i32; 20],
    state: i32,
    check: &mut dyn FnMut(usize) -> bool,
    get: &mut dyn FnMut(usize) -> i32,
) {
    for i in 0..20 {
        if check(i) && state != 6 {
            slots[i] = get(i);
        }
    }
}

// ================= 0x00426730 =================

/// ペア転送（0x00426730）。
///
/// トレース: i を 0..20 で回し、second[i] が非 null のときだけ対象へ
/// 転送（シーム、first[i], second[i], i）を呼ぶ。最後に最終アイテムを
/// リソースへ解放（シーム）する。
pub fn forward_pairs(
    first: &[u32; 20],
    second: &[u32; 20],
    final_item: u32,
    call: &mut dyn FnMut(u32, u32, i32),
    release: &mut dyn FnMut(u32),
) {
    for i in 0..20 {
        if second[i] != 0 {
            call(first[i], second[i], i as i32);
        }
    }
    release(final_item);
}

// ================= 0x00426780 =================

/// 活性化対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActivateObj {
    /// 種別。
    pub kind: i32,
    /// 参照 id。
    pub refr: u32,
    /// アイテム id。
    pub item: u32,
    /// 参照の引数。
    pub ref_argument: u32,
}

/// 活性化または解放（0x00426780）。
///
/// トレース: 種別が 6 でなく参照がありシーン確認（シーム）が偽なら、
/// 参照へアイテムを付け（シーム）、管理者へ送出し（シーム、参照と
/// その引数、0、0）、参照を有効化（シーム、1）する。そうでなければ、
/// アイテムがあれば参照数を減らし（シーム）、0 になれば破棄して
/// アイテムを 0 にする。
pub fn activate_or_release(
    obj: &mut ActivateObj,
    event: &mut dyn FnMut(&'static str, u32),
    scene: &mut dyn FnMut(u32) -> bool,
    dec: &mut dyn FnMut(u32) -> i32,
) {
    if obj.kind != 6 && obj.refr != 0 && !scene(obj.refr) {
        event("attach", obj.item);
        event("dispatch", obj.ref_argument);
        event("activate", 1);
    } else {
        let p = obj.item;
        if p != 0 {
            event("dec", p);
            if dec(p) == 0 {
                event("destroy", p);
            }
            obj.item = 0;
        }
    }
}

// ================= 0x00426820 =================

/// 処理オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProcessObj {
    /// +0x10。
    pub field_10: i32,
    /// +0x0C。
    pub field_0c: i32,
    /// +0x28 のオブジェクトがあるか。
    pub has_unk28: bool,
}

/// アクタ処理（0x00426820）。
///
/// トレース: 文脈ガード（シーム）を張る。対象があり確認 1（シーム）が
/// 真で仮想確認（シーム）が偽なら v030（シーム）。対象があればその
/// リストを走査（末尾空ノードで打ち切り、次へ進んでから処理）し、
/// アクタのコントローラ種別（シーム）が 4 のときだけ呼び出し
/// （シーム、第 1 引数は +0x10 を 16 ビット右シフトしたバイト）。
/// 最後に v02C（シーム）、+0x0C が 0 なら 5 を書き、v028（シーム）。
pub fn process_actors(
    obj: &mut ProcessObj,
    actors: Option<&Chain>,
    event: &mut dyn FnMut(&'static str, u32),
    check1: &mut dyn FnMut() -> bool,
    v1d0: &mut dyn FnMut() -> bool,
    ctrl_kind: &mut dyn FnMut(u32) -> i32,
) {
    event("guard", 0);
    if obj.has_unk28 {
        if check1() && !v1d0() {
            event("v030", 0);
        }
        if let Some(chain) = actors {
            let mut idx = 0usize;
            loop {
                if idx >= chain.items.len() {
                    break;
                }
                if chain.is_terminal_empty(idx) {
                    break;
                }
                let actor = chain.items[idx];
                idx += 1;
                if actor != 0 && ctrl_kind(actor) == 4 {
                    event("ctrl_call", ((obj.field_10 >> 16) as u8) as u32);
                }
            }
        }
    }
    event("v02c", 0);
    if obj.field_0c == 0 {
        obj.field_0c = 5;
    }
    event("v028", 0);
}

// ================= 0x00426930 =================

/// タスク。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Task {
    /// +0x0C。
    pub field_c: i32,
}

/// カウンタ群。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    /// +0xA4。
    pub a4: i32,
    /// +0xA0。
    pub a0: i32,
}

/// タスク保持者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskHolder {
    /// カウンタ群 id。
    pub counts: u32,
}

/// タスク対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskObj {
    /// タスク id（None = なし）。
    pub task: Option<u32>,
    /// 参照 id。
    pub refr: u32,
    /// 保持者 id。
    pub holder: u32,
}

/// タスク完了処理（0x00426930）。
///
/// トレース: タスクがあればその +0x0C へ 6 を書く。共通呼び出し
/// （シーム、a と b）を呼ぶ。参照があれば保持者へ設定（シーム）し、
/// 参照数を減らして（シーム）0 なら削除（シーム）し、参照を 0 に
/// して保持者をリセット（シーム）する。管理者へ保持者を通知
/// （シーム）する。カウンタ群があれば専用減算（シーム）を適用し、
/// 保持者確認（シーム）が真ならもう一方のカウンタを 1 減らして
/// 負なら 0 に戻す。
#[allow(clippy::too_many_arguments)]
pub fn finish_task(
    obj: &mut TaskObj,
    tasks: &mut Vec<Task>,
    holder: &mut TaskHolder,
    counts: &mut Vec<Counts>,
    a: i32,
    b: i32,
    event: &mut dyn FnMut(&'static str, u32),
    dec: &mut dyn FnMut(u32) -> i32,
    dec_a4: &mut dyn FnMut(&mut Counts),
    holder_check: &mut dyn FnMut(u32) -> bool,
) {
    if let Some(t) = obj.task {
        tasks[(t - 1) as usize].field_c = 6;
    }
    event("call", a as u32);
    event("call_b", b as u32);
    if obj.refr != 0 {
        event("holder_set", obj.refr);
        event("dec_ref", obj.refr);
        if dec(obj.refr) == 0 {
            event("delete", obj.refr);
        }
        obj.refr = 0;
        event("holder_reset", 0);
    }
    event("notify", obj.holder);
    let c = holder.counts;
    if c != 0 {
        dec_a4(&mut counts[(c - 1) as usize]);
        if holder_check(obj.holder) {
            event("check_holder", obj.holder);
            let entry = &mut counts[(c - 1) as usize];
            entry.a0 -= 1;
            if entry.a0 < 0 {
                entry.a0 = 0;
            }
        }
    }
}

// ================= 0x00426a00 =================

/// 読み込み所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoadOwner {
    /// リソースのフォーム id。
    pub resource_form: u32,
    /// 割り当てタグ。
    pub tag: u32,
    /// 生成されたオブジェクト id。
    pub object: u32,
}

/// リソース読み込みの保証（0x00426a00）。
///
/// トレース: タグ範囲（シーム）を張る。フォーム確認（シーム）が真
/// なら、リソース確認（シーム）が真で未読み込み（シーム）なら生成
/// （シーム、true）して保持し、生成物があれば初期化（シーム）する。
/// その内側に入った場合のみ true を返す。
pub fn ensure_loaded(
    owner: &mut LoadOwner,
    event: &mut dyn FnMut(&'static str, u32),
    check_form: &mut dyn FnMut(u32, u32) -> bool,
    check_res: &mut dyn FnMut(u32) -> bool,
    loaded: &mut dyn FnMut(u32) -> bool,
    create: &mut dyn FnMut(bool) -> u32,
) -> bool {
    let mut result = false;
    event("scope", owner.tag);
    event("check_form", owner.resource_form);
    if check_form(owner.resource_form, 0) {
        event("check_res", owner.resource_form);
        if check_res(owner.resource_form) {
            event("loaded", owner.resource_form);
            if !loaded(owner.resource_form) {
                owner.object = create(true);
                event("create", owner.object);
                if owner.object != 0 {
                    event("init_obj", owner.object);
                }
            }
        }
        result = true;
    }
    result
}

// ================= 0x00426b40 =================

/// ジオメトリデータ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GeomData {
    /// +0x38。
    pub f38: u8,
    /// +0x39。
    pub f39: u8,
}

/// ジオメトリ設定（0x00426b40）。
///
/// トレース: 参照を生成（シーム、引数 0）し、無ければ戻る。ジオメトリ
/// を引き（シーム）、そのデータを引き（データ id は引数）、データへ
/// 0x4000 で呼び（シーム）、+0x38=0x11、+0x39=1 を書く。確定呼び出し
/// （シーム）をして、プロパティ取得（シーム、種別 3）を原典の評価
/// 回数どおり（最大 3 回）呼び、プロパティの +0x1C（シーム）が 10 の
/// ときだけプロパティを採用する。採用時はフラグ設定（シーム、
/// 0x2000 と 0x400000）をしてから v34（シーム）、不採用時も v34。
#[allow(clippy::too_many_arguments)]
pub fn setup_geometry(
    data_id: u32,
    datas: &mut Vec<GeomData>,
    event: &mut dyn FnMut(&'static str, u32),
    create: &mut dyn FnMut(i32) -> u32,
    geom_of: &mut dyn FnMut(u32) -> u32,
    get_prop: &mut dyn FnMut(u32, i32) -> u32,
    prop_field: &mut dyn FnMut(u32) -> i32,
) {
    event("create", 0);
    let refr = create(0);
    if refr == 0 {
        return;
    }
    let geom = geom_of(refr);
    event("data_method", 0x4000);
    let data = &mut datas[(data_id - 1) as usize];
    data.f38 = 0x11;
    data.f39 = 1;
    event("finalize", geom);
    event("get_prop", 3);
    let p1 = get_prop(geom, 3);
    let prop = if p1 == 0 {
        0
    } else {
        event("get_prop", 3);
        let p2 = get_prop(geom, 3);
        if prop_field(p2) == 10 {
            event("get_prop", 3);
            get_prop(geom, 3)
        } else {
            0
        }
    };
    if prop != 0 {
        event("set_flag", 0x2000);
        event("set_flag", 0x400000);
        event("v34", refr);
    } else {
        event("v34", refr);
    }
}

// ================= 0x00426bf0 =================

/// アクタタスク（0x00426bf0）。
///
/// トレース: アクタの仮想関数（シーム）を呼ぶ。大域フラグ（シームの
/// セル）を保存し、アクタがプレイヤーでなく確認（シーム）が偽なら
/// フラグを立てる。条件確認（シーム）が真ならアクタへ呼び出す
/// （シーム）。処理本体（シーム）を呼び、フラグを保存値へ戻す。
pub fn actor_task(
    actor: u32,
    player_id: u32,
    global_flag: &mut bool,
    event: &mut dyn FnMut(&'static str, u32),
    check: &mut dyn FnMut(u32) -> bool,
    check_flagged: &mut dyn FnMut(u32) -> bool,
) {
    event("vfn", actor);
    let saved = *global_flag;
    if actor != player_id && !check(actor) {
        *global_flag = true;
    }
    if check_flagged(actor) {
        event("call_flagged", actor);
    }
    event("process", actor);
    *global_flag = saved;
}

