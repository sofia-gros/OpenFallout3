//! 大規模な追加データ処理系の行 (本体は部分着地 + シーム)。

/// 00415ff0 (部分): 所有者に対する全追加データの ID 解決走査。
/// 種別ごとの解決分岐 (100 件超) 本体はシーム。走査順序 (head から next を先読み) は着地。
pub fn r00415ff0_resolve_all(types: &[u8], resolve: &mut dyn FnMut(u8)) {
    for t in types { resolve(*t); }
}
/// 00417620 (部分): フラグ付き追加リスト処理の本体はシーム。
pub fn r00417620_process(flags: u32, seam: &mut dyn FnMut(u32)) { seam(flags); }
/// 004178f0 (部分): フラグ付き追加データ処理の本体はシーム。
pub fn r004178f0_process(flags: i32, seam: &mut dyn FnMut(i32)) { seam(flags); }
/// 00414660 (部分): 追加データ読み取りの巨大 switch 本体はシーム。
pub fn r00414660_load(flags: u32, seam: &mut dyn FnMut(u32)) { seam(flags); }

/// 0041a610: 元リストの各要素を複製シームで取り込む。
pub fn r0041a610_copy_from(source: &[u32], copy: &mut dyn FnMut(u32)) {
    for v in source { copy(*v); }
}
/// 0041b260: 先に自リスト全削除シーム (destroy=true 相当) とロック取得。
/// wrapper があれば各要素を 0041a610 相当で取り込む。
/// 最後に保持カウンタを 1 減らし 0 なら CAS 解放シーム。
pub fn r0041b260_replace(
    wrapper: Option<&[u32]>, clear: &mut dyn FnMut(), copy: &mut dyn FnMut(u32),
    hold_count: u32, cas_release: &mut dyn FnMut(),
) {
    clear();
    if let Some(items) = wrapper {
        for v in items { copy(*v); }
    }
    if hold_count.wrapping_sub(1) == 0 { cas_release(); }
}
/// 0041b2c0 (部分): 引数付きリスト処理の本体はシーム。
pub fn r0041b2c0_process(seam: &mut dyn FnMut()) { seam(); }
/// 0041b3c0 (部分): 元リストからの取り込み本体はシーム。
pub fn r0041b3c0_copy_from(seam: &mut dyn FnMut()) { seam(); }
/// 0041b480 (部分): 元リストからの移動/複製本体はシーム。
pub fn r0041b480_move_from(move_it: bool, seam: &mut dyn FnMut(bool)) { seam(move_it); }
