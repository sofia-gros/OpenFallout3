//! REATK-R5: f3blk_00660000 系の残り 4 行 (名前制御構築 2 件、文字可視判定、
//! トレイト判定)。シーン検索と子要素取得は named seam。

/// 子要素の型が 7..=11 のときだけ子を返す、本体三項式の繰り返し呼び出し形。
/// 本体は条件式の中で取得を最大 3 回呼ぶ (短絡順)。
fn child_in_range(get_child: &dyn Fn(usize) -> Option<(usize, i32)>, obj: usize) -> Option<usize> {
    if get_child(obj).is_none() {
        return None;
    }
    let second = get_child(obj);
    if !second.map(|(_, t)| (7..=11).contains(&t)).unwrap_or(false) {
        return None;
    }
    get_child(obj).map(|(id, _)| id)
}

/// 00674eb0 の構築結果。
#[derive(Clone, Copy, Default)]
pub struct NameControl {
    /// 更新コールバック (第1引数)
    pub update: usize,
    /// オフセット 0x14 の値 (第4引数)
    pub value: i32,
    /// 名前1で引いたオブジェクト
    pub obj_primary: usize,
    /// 型範囲を満たす子 (無ければ無し)
    pub activate: Option<usize>,
    /// 名前2で引いたオブジェクト (名前2が無い場合は未設定)
    pub obj_secondary: usize,
    /// 名前2側の子
    pub field08: Option<usize>,
}

/// 構築 00674eb0: update、値の順に代入し、シーン (大域 origin 0x01077040 の
/// 保有シーン) から名前1を引き、子を判定する。名前2があれば同じく引く。
/// 名前ラッパ (既定文字列 origin 0x00e207a8) の生成は seam 側の責務。
pub fn construct_74eb0(
    update: usize,
    name: Option<&str>,
    name2: Option<&str>,
    value: i32,
    get_object: &dyn Fn(Option<&str>) -> usize,
    get_child: &dyn Fn(usize) -> Option<(usize, i32)>,
) -> NameControl {
    let mut c = NameControl { update, value, ..Default::default() };
    c.obj_primary = get_object(name);
    c.activate = child_in_range(get_child, c.obj_primary);
    if name2.is_some() {
        c.obj_secondary = get_object(name2);
        c.field08 = child_in_range(get_child, c.obj_secondary);
    }
    c
}

/// 00675c10 の構築結果。
#[derive(Clone, Copy, Default)]
pub struct MultiControl {
    /// 更新コールバック (第1引数)
    pub update: usize,
    /// 有効化コールバック (第2引数)
    pub activate_cb: usize,
    /// 名前で引いたノード
    pub node: usize,
    /// 型範囲を満たす子
    pub child: Option<usize>,
}

/// 構築 00675c10: 本体は名前引きを 2 回行う (代入用と子判定用)。
/// 子判定の三項式は取得を最大 4 回呼ぶ形を保つ。
pub fn construct_75c10(
    update: usize,
    activate_cb: usize,
    name: Option<&str>,
    get_object: &dyn Fn(Option<&str>) -> usize,
    get_child: &dyn Fn(usize) -> Option<(usize, i32)>,
) -> MultiControl {
    let node = get_object(name);
    let n = get_object(name);
    let child = if get_child(n).is_none() {
        None
    } else if !get_child(n).map(|(_, t)| t >= 7).unwrap_or(false) {
        None
    } else if !get_child(n).map(|(_, t)| t <= 11).unwrap_or(false) {
        None
    } else {
        get_child(n).map(|(id, _)| id)
    };
    MultiControl { update, activate_cb, node, child }
}

/// 文字可視判定 0066a430: 文字列を走査し、変換 seam (移植済み呼び先) を
/// 通した文字ごとに、フォント 0 とフォント 6 の字形幅 (seam) を見る。
/// 幅 0 は無効。'\\' と '~' は無効。空白は未可視の間は可視にならない。
/// 戻り値: 可視かつ無効でなければ 1、それ以外 0。
/// フォント管理の大域は origin 0x011796f8。
pub fn text_visible(
    text: Option<&[u8]>,
    transform: &mut dyn FnMut(u8) -> u8,
    glyph_width: &dyn Fn(usize, u8) -> Option<f32>,
) -> i32 {
    let mut visible = false;
    let mut invalid = false;
    if let Some(bytes) = text {
        for &raw in bytes {
            if raw == 0 {
                break;
            }
            let c = transform(raw);
            invalid = c == b'\\' || c == b'~';
            for font in [0usize, 6usize] {
                if let Some(w) = glyph_width(font, c) {
                    if w != 0.0 {
                        if !visible && c == b' ' {
                            visible = false;
                        } else {
                            visible = true;
                        }
                    } else {
                        invalid = true;
                    }
                }
            }
            if invalid {
                break;
            }
        }
    }
    if visible && !invalid { 1 } else { 0 }
}

/// トレイト選択判定 0067a920: 選択トレイト (文字列 origin 0x00e04bc0 の
/// 名前引き、既定 -1 で一度だけ初期化される静的値。初期化は seam) が
/// 0 でなく、項目があり、項目がそのトレイトを持つとき真。
pub fn trait_selected(selected_trait: i32, item_present: bool, has_trait: &mut dyn FnMut(i32) -> bool) -> bool {
    selected_trait != 0 && item_present && has_trait(selected_trait)
}
