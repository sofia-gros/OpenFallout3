//! 値の取得・変換・選択系の行。

/// 00401630: flags&1 なら value を float 化、でなければ対象値シーム(0) を返す。
pub fn r00401630_conditional_value(flags: u32, value: i32, object_value: &mut dyn FnMut(i32) -> f32) -> f32 {
    if flags & 1 != 0 { return value as f32; }
    object_value(0)
}
/// 00405550: 00401630 と同形 (引数 0 で対象値シーム)。
pub fn r00405550_conditional_value(flags: u32, value: i32, object_value: &mut dyn FnMut(i32) -> f32) -> f32 {
    r00401630_conditional_value(flags, value, object_value)
}
/// 00405ce0: 00401630 と同形。
pub fn r00405ce0_conditional_value(flags: u32, value: i32, object_value: &mut dyn FnMut(i32) -> f32) -> f32 {
    r00401630_conditional_value(flags, value, object_value)
}

/// 004036d0 (部分): モード別対象値の本体はシーム。呼び出し規約と戻りだけ着地。
pub fn r004036d0_object_value(mode: i32, seam: &mut dyn FnMut(i32) -> f32) -> f32 { seam(mode) }

/// 00401dd0: item が無ければ data=0 で表引きするトレースだが、data 参照前に進むため
/// 実トレースは item あり前提で: type で生成関数表を引き、あれば生成し、結果があれば文脈設定シーム。
pub fn r00401dd0_create(
    item_type: Option<usize>,
    table: &[Option<fn(u32, u32) -> Option<u32>>],
    a: u32, b: u32, set_context: &mut dyn FnMut(u32),
) -> Option<u32> {
    let ty = item_type?;
    let create = table.get(ty).copied().flatten()?;
    let result = create(a, b)?;
    set_context(result);
    Some(result)
}

/// 00402190 (部分): 準備完了判定の本体はシーム (保留中の内部判定を含む)。
pub fn r00402190_ready(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 004021b0 (部分): 保存値の取り込み本体はシーム。
pub fn r004021b0_store(value: u32, seam: &mut dyn FnMut(u32)) { seam(value); }
/// 00402270 (部分): 入力レコードからの構築。本体はシーム。
pub fn r00402270_ctor(seam: &mut dyn FnMut()) { seam(); }
/// 00402690 (部分): float 取得の本体はシーム。
pub fn r00402690_get(seam: &mut dyn FnMut() -> f32) -> f32 { seam() }
/// 00402710 (部分): 参照付き float 取得の本体はシーム。
pub fn r00402710_get(seam: &mut dyn FnMut() -> f32) -> f32 { seam() }

/// 00403750 (部分): 種別と正負で効果項目を探す本体はシーム。
pub fn r00403750_find_effect(ai_type: i32, positive: bool, seam: &mut dyn FnMut(i32, bool) -> Option<usize>) -> Option<usize> { seam(ai_type, positive) }

/// 004037f0: 項目 (種別 3, 正でない) を探し、あればその値シーム、無ければ -1。
pub fn r004037f0_first_value(find: &mut dyn FnMut(i32, bool) -> Option<u32>, value_of: &mut dyn FnMut(u32) -> i32) -> i32 {
    let mut result = -1;
    if let Some(obj) = find(3, false) { result = value_of(obj); }
    result
}

/// 00406000: 形式オブジェクトならその unk0C、物体オブジェクトならその unk0c、どちらでもなければ 0。
pub fn r00406000_magic_id(form_field: Option<u32>, object_field: Option<u32>) -> u32 {
    if let Some(v) = form_field { return v; }
    if let Some(v) = object_field { return v; }
    0
}

/// 00406050: ID で引いたフォームが形式/物体のどちらかならそれ、でなければ 0 相当 (None)。
pub fn r00406050_lookup_magic(lookup: &mut dyn FnMut(u32) -> Option<(bool, bool, u32)>, form_id: u32) -> Option<u32> {
    let (is_form, is_object, id) = lookup(form_id)?;
    if is_form { return Some(id); }
    if is_object { return Some(id); }
    None
}

/// 004060d0 (部分): 範囲 aiRange に対して最良の効果設定を選ぶ走査。
/// リストを辿り条件シームを満たす候補のうち選択シームで最良を返す。本体走査は着地し、
/// 項目ごとの適格・範囲・費用はシーム。
pub fn r004060d0_best_effect(
    items: &[u32], ai_range: i32,
    range_of: &mut dyn FnMut(u32) -> i32,
    cost_of: &mut dyn FnMut(u32) -> i32,
    better: &mut dyn FnMut(i32, i32, i32, i32) -> bool,
) -> Option<u32> {
    // 初期値: best=なし, best_range=aiRange, best_cost=-1 (トレースの初期化順)
    if items.is_empty() { return None; }
    let mut best: Option<u32> = None;
    let mut best_range = ai_range;
    let mut best_cost = -1i32;
    for &item in items {
        let r = range_of(item);
        let c = cost_of(item);
        // 候補の適格判定と比較の詳細は正典の項目内部にあるためシームに分離する
        if better(r, c, best_range, best_cost) {
            best = Some(item);
            best_range = r;
            best_cost = c;
        }
    }
    best
}

/// 00408c10: 基底種別が 2/3 でなければ対象は actor のまま、それ以外は対象なし。
/// flags&1: result=value。対象があれば補正シーム (値, 対象の属性A, 対象の属性11)。
/// flags&1 でない: 対象で対象値シームを呼ぶ。
pub fn r00408c10_value(
    base_type: i32, flags: u32, value: i32, has_actor: bool,
    stat_a: f32, stat_11: f32,
    adjust: &mut dyn FnMut(f32, f32, f32) -> f32,
    object_value: &mut dyn FnMut(bool) -> f32,
) -> f32 {
    let target = base_type != 2 && base_type != 3 && has_actor;
    if flags & 1 != 0 {
        let mut result = value as f32;
        if target { result = adjust(result, stat_a, stat_11); }
        result
    } else {
        object_value(target)
    }
}

/// 00408ca0: flags&1 なら value、でなければスロット値シーム。
pub fn r00408ca0_value(flags: u32, value: i32, slot_value: &mut dyn FnMut() -> i32) -> i32 {
    if flags & 1 != 0 { return value; }
    slot_value()
}

/// 004073c0: コード→表スロット。1→0, 3→1, 4→2, 2→3, 5→4, 6→5, その他→6 (既定エントリ)。
pub fn r004073c0_by_code(code: i32, pick: &dyn Fn(u8) -> u32) -> u32 {
    match code {
        1 => pick(0),
        3 => pick(1),
        4 => pick(2),
        2 => pick(3),
        5 => pick(4),
        6 => pick(5),
        _ => pick(6),
    }
}

/// 0041cd50: 値シームで value を得て、!=0 なら必要数 2、そうでなければ 1。unk0c >= 必要数。
pub fn r0041cd50_has_count(unk0c: u32, query: &mut dyn FnMut(&mut f32)) -> bool {
    let mut value = 0.0f32;
    query(&mut value);
    let result: u32 = if value != 0.0 { 2 } else { 1 };
    unk0c >= result
}

/// 0041cdf0 (部分): インデックス表引きの本体はシーム。
pub fn r0041cdf0_by_index(index: u32, seam: &mut dyn FnMut(u32) -> u32) -> u32 { seam(index) }
/// 0041ce40 (部分): 供給値での所有者生成の本体はシーム。
pub fn r0041ce40_owner(supplied: u32, seam: &mut dyn FnMut(u32) -> u32) -> u32 { seam(supplied) }
/// 0041ccc0 (部分): actor に対するデータ値の本体はシーム。
pub fn r0041ccc0_data_value(seam: &mut dyn FnMut() -> i32) -> i32 { seam() }
/// 0041ece0 (部分): 値変換の本体はシーム。
pub fn r0041ece0_convert(value: i32, seam: &mut dyn FnMut(i32) -> i32) -> i32 { seam(value) }

/// 004057f0 (部分): フォーム/actor が無ければ false。種別 0x2b なら true。
/// 変換シームに失敗すれば false。以後の種別分岐はシーム。
pub fn r004057f0_usable(has_form: bool, has_actor: bool, form_type: u8, cast_ok: bool, seam: &mut dyn FnMut() -> bool) -> bool {
    if !has_form || !has_actor { return false; }
    if form_type == 0x2b { return true; }
    if !cast_ok { return false; }
    seam()
}
