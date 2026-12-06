//! d02b: 0x004613b0 の下書き。
//! 未同定の呼び出し先・全域値は named seam として差し込む。

// ---------- 0x004613b0: 破棄処理 ----------

/// 型照合トークン A（原典の全域データ 0x01091f0c に対応する seam 値）。
pub const TOKEN_A: usize = 0x0109_1f0c;
/// 型照合トークン B（原典の全域データ 0x01091f6c に対応する seam 値）。
pub const TOKEN_B: usize = 0x0109_1f6c;

/// 参照カウント付きオブジェクト。
#[derive(Clone, Copy, Debug, Default)]
pub struct RefObj {
    /// オブジェクトトークン。
    pub id: usize,
    /// 参照カウント。
    pub ref_count: i32,
    /// 破棄 seam 実行済みか。
    pub deleted: bool,
}

/// アニメーションポインタの中身。
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimPtr {
    /// 本体オブジェクト。
    pub obj: RefObj,
    /// 内側オブジェクト（オフセット 0x2C）。
    pub inner2c: Option<RefObj>,
}

/// リストの1ノード。
#[derive(Clone, Copy, Debug, Default)]
pub struct ListNode {
    /// 項目トークン。
    pub item: Option<usize>,
}

/// 破棄対象の状態。
#[derive(Clone, Debug, Default)]
pub struct DtorState {
    /// 型照合の対象オブジェクト（オフセット 0x08 のポインタ先）。
    pub obj08: Option<usize>,
    /// アニメーションポインタ（オフセット 0xD8）。
    pub anim: Option<AnimPtr>,
    /// マップ（キー・値列、走査順）。
    pub map: Option<Vec<(i16, Option<usize>)>>,
    /// 項目リスト（オフセット 0x104 の連鎖）。
    pub items104: Vec<ListNode>,
    /// フィールド 0x0C。
    pub field0c: i32,
    /// 解放対象リスト（オフセット 0x128 の連鎖）。
    pub list128: Vec<ListNode>,
    /// 項目リストの消去 seam 実行済みか。
    pub list104_cleared: bool,
    /// 解放対象リストの消去 seam 実行済みか。
    pub list128_cleared: bool,
    /// 破棄後のアニメーション参照カウント（観測用）。
    pub last_anim_ref_count: Option<i32>,
    /// 破棄後のアニメーション削除有無（観測用）。
    pub last_anim_deleted: Option<bool>,
}

/// 0x004613b0 が使う外部呼び出しの seam 群。
pub trait DtorSeams {
    /// 先行クリーンアップ。
    fn cleanup(&mut self);
    /// 全域レジストリからの除去。
    fn registry_remove(&mut self);
    /// 型照合（トークンで引く）。
    fn cast_query(&mut self, obj: usize, token: usize) -> Option<usize>;
    /// オブジェクトからの解放通知。
    fn release_from(&mut self, obj: usize, target: usize);
    /// アニメーションのイーズ設定。
    fn anim_set_ease(&mut self, anim: usize, value: f32);
    /// アニメーション停止。
    fn anim_stop(&mut self, anim: usize);
    /// 内側オブジェクトの仮想チェック。
    fn inner_check(&mut self, obj: usize) -> bool;
    /// マップ値の破棄。
    fn kill_value(&mut self, val: usize, arg: i32);
    /// 項目の解放。
    fn item_release(&mut self, item: usize);
    /// メモリ解放。
    fn free_mem(&mut self, item: Option<usize>);
}

/// 0x004613b0（デストラクタ）: クリーンアップ→登録解除→アニメーション解放→
/// マップ値の破棄→項目リスト解放→マップ消去・削除→リスト解放の順で処理する。
/// 項目リスト走査では「後続が無く項目も空」のノードで打ち切る（原典トレースどおり）。
/// 後続があるのに項目が空のノードは原典ではヌル参照（未定義動作）となるため、
/// ここでは解放を呼ばずに進める（記録のみ）。
pub fn destroy(state: &mut DtorState, seams: &mut dyn DtorSeams, token_a: usize, token_b: usize) {
    seams.cleanup();
    seams.registry_remove();
    if let Some(mut anim) = state.anim.take() {
        if let Some(obj) = state.obj08 {
            let a = seams.cast_query(obj, token_a);
            let b = seams.cast_query(obj, token_b);
            if let Some(a) = a {
                seams.release_from(obj, a);
            }
            if let Some(b) = b {
                seams.release_from(obj, b);
            }
        }
        seams.anim_set_ease(anim.obj.id, 0.0);
        seams.anim_stop(anim.obj.id);
        if let Some(inner) = anim.inner2c {
            if seams.inner_check(inner.id) {
                seams.release_from(inner.id, anim.obj.id);
            }
        }
        anim.obj.ref_count -= 1;
        if anim.obj.ref_count == 0 {
            anim.obj.deleted = true;
        }
        state.last_anim_ref_count = Some(anim.obj.ref_count);
        state.last_anim_deleted = Some(anim.obj.deleted);
    }
    if let Some(entries) = state.map.take() {
        for (_, val) in &entries {
            if let Some(v) = val {
                seams.kill_value(*v, 1);
            }
        }
    }
    let len = state.items104.len();
    for idx in 0..len {
        let node = state.items104[idx];
        let is_last = idx + 1 == len;
        if is_last && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            seams.item_release(item);
        }
    }
    state.list104_cleared = true;
    state.field0c = 0;
    let first = state.list128.first().copied();
    if let Some(first) = first {
        if state.list128.len() > 1 || first.item.is_some() {
            for node in &state.list128 {
                seams.free_mem(node.item);
            }
            state.list128_cleared = true;
        }
    }
}
