//! B076 グローバル・再帰・可視性群の下書き。
//! 対象: CPU オブジェクト値取得 (HELD)、描画済みテクスチャ登録シーム、累積ディスパッチシーム、
//! グローバル整数取得 (HELD)、カウンタ減算、グローバル初期値群 (判明分)、
//! プロパティ値の再帰設定、レンダーターゲット全消去シーム、可視性走査 (部分着地)。

/// 保持している値をそのまま返すオブジェクト (HELD 行: トレースは `RET value` のみで
/// フィールド位置が特定できないため、値保持として下書きし接続は後段)。
#[derive(Debug, Default, PartialEq)]
pub struct CpuValue { /// 保持値。
    pub value: i32 }
impl CpuValue { /// 保持値を返す。
    pub fn get(&self) -> i32 { self.value } }

/// グローバル整数をそのまま返す取得 (HELD 行)。
pub fn global_int_value(global: i32) -> i32 { global }

/// 描画済みテクスチャ登録の順序: 対象が非空のときだけ登録し、その後ポインタを 0 にする。
pub fn add_rendered_texture_order(has_texture: bool) -> Vec<&'static str> {
    if has_texture { vec!["add_rendered_texture", "clear_pointer"] } else { vec![] }
}
/// 累積ディスパッチ呼出の引数記録 (a,b,c,d,1) と、それに続くアイドル時カウンタ呼出 (1,1)。
pub fn accumulate_dispatch_args(a: u32, b: u32, c: u32, d: u32) -> [(u32, u32, u32, u32, u32); 1] { [(a, b, c, d, 1)] }
/// 二つのグローバルカウンタをそれぞれ 1 減らし、アイドル時カウンタ呼出 (0,0) が続く処理。
pub fn decrement_counters(a: &mut i32, b: &mut i32) -> (i32, i32) { *a -= 1; *b -= 1; (0, 0) }

/// グローバル初期値群 (生成処理で設定される判明分のみ着地、残りは後段で接続する)。
#[derive(Debug, PartialEq)]
pub struct GlobalDefaults {
    /// false になるフラグ群の数 (先頭二つを含む)。
    pub flag_9308: bool, /// false。
    pub flag_9200: bool, /// true。
    pub flag_91df: bool, /// 0。
    pub val_91e4: i32, /// 0。
    pub val_91e0: i32, /// true。
    pub flag_91de: bool, /// false。
    pub flag_91dd: bool, /// 47。
    pub val_91d8: i32, /// true。
    pub flag_91c7: bool, /// false。
    pub flag_91c6: bool, /// false。
    pub flag_91c5: bool, /// false。
    pub flag_91a7: bool, /// 0。
    pub val_91c0: i32, /// 0。
    pub val_91bc: i32, /// true。
    pub flag_91a5: bool, /// 35 要素のゼロ初期化配列。
    pub zero_array_35: [i32; 35],
}
impl Default for GlobalDefaults {
    fn default() -> Self {
        Self { flag_9308: false, flag_9200: false, flag_91df: true, val_91e4: 0, val_91e0: 0,
            flag_91de: true, flag_91dd: false, val_91d8: 47, flag_91c7: true, flag_91c6: false,
            flag_91c5: false, flag_91a7: false, val_91c0: 0, val_91bc: 0, flag_91a5: true, zero_array_35: [0; 35] }
    }
}

/// プロパティ値再帰設定の対象ノード (シーム表現)。
#[derive(Debug, Default)]
pub struct PropNode {
    /// ジオメトリかどうか。
    pub is_geometry: bool, /// プロパティ 2 の値 (None はなし)。
    pub prop2_value: Option<i32>, /// プロパティ 3 のフラグ (None はなし)。
    pub shader_flags: Option<u32>, /// シーンノードの場合の子群。
    pub children: Vec<PropNode>,
}
/// 値を再帰設定する: 空なら戻る。ジオメトリなら両プロパティがあり
/// シェーダフラグの 0x20000000 ビットが立っている場合だけ値を書く。
/// それ以外で子を持つ場合は子を順に再帰する。
pub fn set_property_value_recursive(node: &mut PropNode, value: i32) {
    if node.is_geometry {
        if node.prop2_value.is_some() && node.shader_flags.is_some_and(|f| f & 0x2000_0000 > 0) {
            node.prop2_value = Some(value);
        }
    } else {
        for child in &mut node.children { set_property_value_recursive(child, value); }
    }
}

/// レンダーターゲット全消去の順序: 一つの呼出の後に 8 回のターゲット消去が続く。
pub fn clear_targets_order() -> Vec<&'static str> {
    let mut v = vec!["dispatch_call"]; for _ in 0..8 { v.push("set_target_zero"); } v
}

/// 可視性走査の状態 (部分着地: 中核のフラグ操作と保留キューだけを着地し、
/// フラスタム/ポータル計算は名前付きシームとして後段接続する)。
#[derive(Debug, Default)]
pub struct VisibilityState {
    /// 1DC 相当フラグ。
    pub flag_1dc: bool, /// 保留キュー (地域添字、None はワールド全体)。
    pub pending: Vec<Option<usize>>,
}
impl VisibilityState {
    /// 走査開始: reset なら flag を false にする。開始地域がなければ flag を true にし
    /// ワールド全体 (None) を保留へ積む。あればその地域を保留へ積む。
    pub fn begin(&mut self, start: Option<usize>, reset: bool) {
        if reset { self.flag_1dc = false; }
        if start.is_none() { self.flag_1dc = true; self.pending.push(None); } else { self.pending.push(start); }
    }
    /// 保留を 1 件取り出す (シーム: 取り出した地域の可視化処理は後段)。
    pub fn pop_pending(&mut self) -> Option<Option<usize>> { self.pending.pop() }
    /// シーム: フラスタム初期化。
    pub fn seam_init_frustum(&self) -> &'static str { "b076_visibility_frustum_seam" }
    /// シーム: ポータル通過とフラスタム合成。
    pub fn seam_portal_traversal(&self) -> &'static str { "b076_visibility_portal_seam" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn counters() { let (mut a, mut b) = (5, 3); assert_eq!(decrement_counters(&mut a, &mut b), (0, 0)); assert_eq!((a, b), (4, 2)); }
    #[test] fn recursive_prop() { let mut n = PropNode { children: vec![PropNode { is_geometry: true, prop2_value: Some(0), shader_flags: Some(0x2000_0000), ..Default::default() }, PropNode { is_geometry: true, prop2_value: Some(0), shader_flags: Some(0), ..Default::default() }], ..Default::default() }; set_property_value_recursive(&mut n, 9); assert_eq!(n.children[0].prop2_value, Some(9)); assert_eq!(n.children[1].prop2_value, Some(0)); }
    #[test] fn defaults_check() { let d = GlobalDefaults::default(); assert_eq!((d.val_91d8, d.zero_array_35.len()), (47, 35)); }
    #[test] fn visibility_begin() { let mut s = VisibilityState { flag_1dc: true, ..Default::default() }; s.begin(None, true); assert!(s.flag_1dc); assert_eq!(s.pending, vec![None]); }
}
