//! 追加データ経由の取得・委譲系の行。

/// 0040cac0: 種別 0x53 の要素があればその検索シーム結果、無ければ 0。
pub fn r0040cac0_find(extra: Option<u32>, key: u32, find: &mut dyn FnMut(u32, u32) -> i32) -> i32 {
    match extra { Some(e) => find(e, key), None => 0 }
}
/// 0040cae0: 種別 0x53 の要素→引数で検索→値があれば value04、無ければ 0.0。
pub fn r0040cae0_get_float(extra: Option<&[(i32, f32)]>, argument: i32) -> f32 {
    if let Some(list) = extra {
        for (k, v) in list { if *k == argument { return *v; } }
    }
    0.0
}
/// 0040ce30: 種別 0x76 の要素のデータ配列 [index]、データが無ければ 0。
pub fn r0040ce30_get_indexed(data: Option<&[i32]>, index: usize) -> i32 {
    match data { Some(d) => d[index], None => 0 }
}
/// 0040cea0: 種別 0x77 の要素のデータ配列 [index]、無ければ 0。
pub fn r0040cea0_get_indexed(data: Option<&[i32]>, index: usize) -> i32 {
    match data { Some(d) => d[index], None => 0 }
}
/// 0040ce80: 種別 0x7b の要素があれば、その data の enabled を (enabled != 0) にする。
pub fn r0040ce80_set_enabled(extra: Option<&mut bool>, enabled: u8) {
    if let Some(d) = extra { *d = enabled != 0; }
}
/// 0040d000: 種別 0x7c の要素があれば、その処理へ (a, b) を委譲する。
pub fn r0040d000_delegate(extra: Option<u32>, a: i32, b: i32, apply: &mut dyn FnMut(u32, i32, i32)) {
    if let Some(e) = extra { apply(e, a, b); }
}
/// 0040dd50: 種別 0x45 の要素があればその値シーム、無ければ 0。
pub fn r0040dd50_get(extra: Option<u32>, value_of: &mut dyn FnMut(u32) -> i32) -> i32 {
    match extra { Some(e) => value_of(e), None => 0 }
}
/// 0040e730: 種別 0x88 の要素が無ければ true。あればその判定シームの真偽を返す。
pub fn r0040e730_check(extra: Option<u32>, argument: i32, check: &mut dyn FnMut(u32, i32) -> bool) -> bool {
    match extra { None => true, Some(e) => check(e, argument) }
}
/// 0040e7e0: unk00 があればその処理シームを呼ぶ。
pub fn r0040e7e0_call(member: Option<u32>, call: &mut dyn FnMut(u32)) {
    if let Some(m) = member { call(m); }
}
/// 0040e070 (部分): 対象が無いか無効で、flags&0x20000 なら種別 0x2b の要素の
/// フィールドへ基底処理シームを呼んで返す。それ以外の本体はシーム。
pub fn r0040e070_validate(flags: i32, obj_valid: bool, field_extra: Option<u32>, base_call: &mut dyn FnMut(u32) -> bool, seam: &mut dyn FnMut() -> bool) -> bool {
    if !obj_valid {
        if flags & 0x20000 != 0 { return base_call(field_extra.unwrap_or(0)); }
    }
    seam()
}
/// 0040e0c0 (部分): 参照処理の本体はシーム。
pub fn r0040e0c0_process_ref(seam: &mut dyn FnMut()) { seam(); }

/// 00410af0: 解決シームで対象を得て、親があれば親を、無ければ対象を処理シームへ。
/// 解決できなければ警告シーム。
pub fn r00410af0_resolve_apply(
    resolved: Option<(u32, Option<u32>)>, apply: &mut dyn FnMut(u32), warn: &mut dyn FnMut(),
) {
    match resolved {
        Some((target, parent)) => apply(parent.unwrap_or(target)),
        None => warn(),
    }
}
/// 00410f00 (部分): 参照オブジェクト取得の本体はシーム。
pub fn r00410f00_get_ref(seam: &mut dyn FnMut() -> Option<u32>) -> Option<u32> { seam() }
/// 00411020 (部分): 参照オブジェクト取得の本体はシーム。
pub fn r00411020_get_ref(seam: &mut dyn FnMut() -> Option<u32>) -> Option<u32> { seam() }
/// 00411f50 (部分): 引数付き要素取得の本体はシーム。
pub fn r00411f50_get(seam: &mut dyn FnMut() -> Option<u32>) -> Option<u32> { seam() }

/// 00415b40: 種別 0x4d の記録があればその value0C を返し、それが有効なら
/// (value14, value28, value18, argument) で処理シームを呼ぶ。記録が無ければ 0 相当。
pub fn r00415b40_get_item(record: Option<(u32, bool, u32, u32, u32)>, argument: u32, apply: &mut dyn FnMut(u32, u32, u32, u32)) -> Option<u32> {
    let (item, valid, v14, v28, v18) = record?;
    if valid { apply(v14, v28, v18, argument); }
    Some(item)
}

/// 00415d70: 次ノードがあれば、先頭をその次へ進め、値を取り出し、元ノードを
/// 切り離して破棄シームへ。無ければ value=0。
pub fn r00415d70_pop(chain: &mut Vec<u32>, destroy: &mut dyn FnMut(u32)) -> u32 {
    // chain は this->next から始まるノード値列。正典: node=next があれば
    // next=node->next, value=node->value, node を切り離して破棄。無ければ value=0。
    if chain.is_empty() { return 0; }
    let node = chain.remove(0);
    destroy(node);
    node
}

/// 00417080 (部分): 種別文字での処理本体はシーム。
pub fn r00417080_by_type(ty: u8, seam: &mut dyn FnMut(u8)) { seam(ty); }
/// 00417250 (部分): 引数付き処理の本体はシーム。
pub fn r00417250_process(param: i32, seam: &mut dyn FnMut(i32)) { seam(param); }
/// 00417440 (部分): オブジェクト取得の本体はシーム。
pub fn r00417440_get(seam: &mut dyn FnMut() -> Option<u32>) -> Option<u32> { seam() }
/// 004175f0 (部分): 値の除去処理の本体はシーム。
pub fn r004175f0_remove_value(seam: &mut dyn FnMut()) { seam(); }

/// 004171f0: key==0 なら即帰る。種別 0x53 の要素があれば key で検索し、
/// 結果があればリストからその値を外し、解放シームを呼び、要素が空になれば
/// 種別 0x53 の無効化シームを呼ぶ。
pub fn r004171f0_remove_key(
    key: i32, extra_list: Option<&mut Vec<i32>>, find: &mut dyn FnMut(i32) -> Option<i32>,
    free: &mut dyn FnMut(i32), invalidate: &mut dyn FnMut(),
) {
    if key == 0 { return; }
    let Some(list) = extra_list else { return };
    if let Some(found) = find(key) {
        list.retain(|v| *v != found);
        free(found);
        if list.is_empty() { invalidate(); }
    }
}
/// 004175c0: 種別 0x7b の要素があり、そのリストがあれば値の除去シームを呼ぶ。
pub fn r004175c0_remove_value(extra_list: Option<&mut Vec<u32>>, value: u32, remove: &mut dyn FnMut(&mut Vec<u32>, u32)) {
    if let Some(l) = extra_list { remove(l, value); }
}
/// 0041ffa0: 件数分ループ。各要素を引き、無ければ継続。2 つの仮想判定が
/// どちらも真でなければ継続。unk60 が無ければ継続。あれば (要素, b, a) の順で呼ぶ。
pub fn r0041ffa0_apply_all(
    items: &[u32], a: i32, b: i32,
    lookup: &mut dyn FnMut(u32) -> Option<(bool, bool, Option<u32>)>,
    apply: &mut dyn FnMut(u32, i32, i32),
) {
    for &item in items {
        let Some((v1, v2, s)) = lookup(item) else { continue };
        if !v1 { continue; }
        if !v2 { continue; }
        let Some(s) = s else { continue };
        apply(s, b, a);
    }
}
