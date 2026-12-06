//! 拡張メッシュ形状の子範囲検証と形状キー走査（B013 残り分）。

/// 子グループ。
pub struct ChildGroup<'a> {
    /// 子の戻り値列。
    pub child_results: &'a [i32],
    /// 条件フラグ A。
    pub flag_a: bool,
    /// 条件フラグ B。
    pub flag_b: bool,
}

/// 全グループの子戻り値が上限範囲内かを検証する。
///
/// 上限は両フラグ偽で 0x200、A のみ真で 0x1d0、それ以外で 0x1a0。
/// 範囲外があれば即座に -1、全て範囲内なら 0xc0 を返す。
/// 子へは (第一引数, 0x100) で問い合わせる（シーム側で再現）。
pub fn validate_child_ranges(groups: &[ChildGroup], query: &mut dyn FnMut(usize, usize) -> i32) -> i32 {
    for (gi, group) in groups.iter().enumerate() {
        for ci in 0..group.child_results.len() {
            let r = query(gi, ci);
            let limit = if !group.flag_a && !group.flag_b {
                0x200
            } else if group.flag_b && !group.flag_a {
                // 元の分岐は B 偽かつ A 真で 0x1d0、それ以外は 0x1a0。
                0x1a0
            } else if !group.flag_b && group.flag_a {
                0x1d0
            } else {
                0x1a0
            };
            if r < 0 || r > limit {
                return -1;
            }
        }
    }
    0xc0
}

/// 形状キーを決めるための対象シーム。
pub trait ShapeKeySource {
    /// 退化判定用の 3 点を取り出す対象があるか。
    fn shape_kind(&self, key: u32) -> i32;
    /// 退化しているか（対象形状について）。
    fn is_degenerate(&self) -> bool;
    /// 代替キー取得スロット。
    fn alternate_key(&self, key: u32) -> i32;
}

/// 形状キーの取得。
///
/// 2 つのカウンタ合計が 0 なら -1。第一カウンタが非ゼロならキー 0、
/// そうでなければ最上位ビットを立てたキーで形状を引き、種別が 4 で
/// なければそのキー、退化していなければそのキー、退化していれば
/// 代替スロットの結果を返す。
pub fn get_shape_key(
    count_a: i32,
    count_b: i32,
    source: &dyn ShapeKeySource,
) -> i32 {
    if count_a + count_b == 0 {
        return -1;
    }
    let key: u32 = if count_a != 0 { 0 } else { 0x8000_0000 };
    if source.shape_kind(key) != 4 {
        return key as i32;
    }
    if !source.is_degenerate() {
        return key as i32;
    }
    source.alternate_key(key)
}

/// メッシュ形状のキー走査に必要な情報のシーム。
pub trait MeshKeySpace {
    /// 部分インデックス用ビット数。
    fn subpart_bits(&self) -> u32;
    /// 三角部分の数。
    fn num_triangle_subparts(&self) -> u32;
    /// 形状部分の数。
    fn num_shape_subparts(&self) -> u32;
    /// 三角部分の三角数。
    fn triangle_count(&self, subpart: u32) -> i32;
    /// 形状部分の子形状数。
    fn child_shape_count(&self, subpart: u32) -> i32;
    /// キーで引いた形状の種別。
    fn shape_type_for_key(&self, key: u32) -> i32;
    /// 三角が退化しているか。
    fn is_degenerate_for_key(&self, key: u32) -> bool;
}

/// 次の非退化形状キーを探す。
///
/// 初期キーから部分種別・部分インデックス・末端インデックスを分解し、
/// 末端を進めながら境界で部分を切り替え、種別 4 かつ退化の三角を
/// 読み飛ばす。見つからなければ 0xffffffff を返す。
pub fn find_next_nondegenerate_key(space: &dyn MeshKeySpace, initial_key: u32) -> u32 {
    let bits = space.subpart_bits();
    let mut subpart_index = (initial_key & 0x7fff_ffff) >> (32 - bits);
    let mut terminal_index: i32 = (initial_key & (!0u32 >> bits)) as i32;
    let mut subpart_type = initial_key & 0x8000_0000;
    loop {
        if subpart_type == 0 {
            terminal_index += 1;
            if terminal_index >= space.triangle_count(subpart_index) {
                subpart_index += 1;
                terminal_index = 0;
                if subpart_index >= space.num_triangle_subparts() {
                    if space.num_shape_subparts() == 0 {
                        return 0xffff_ffff;
                    }
                    subpart_index = 0;
                    subpart_type = 0x8000_0000;
                    terminal_index = -1;
                    continue;
                }
            }
        } else {
            terminal_index += 1;
            if terminal_index >= space.child_shape_count(subpart_index) {
                subpart_index += 1;
                if subpart_index >= space.num_shape_subparts() {
                    return 0xffff_ffff;
                }
                terminal_index = 0;
            }
        }
        let key = (subpart_index << (32 - bits)) | subpart_type | (terminal_index as u32);
        if space.shape_type_for_key(key) == 4 && space.is_degenerate_for_key(key) {
            continue;
        }
        return key;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_limits() {
        let groups = [ChildGroup { child_results: &[0x1d0], flag_a: true, flag_b: false }];
        assert_eq!(validate_child_ranges(&groups, &mut |_, _| 0x1d0), 0xc0);
        assert_eq!(validate_child_ranges(&groups, &mut |_, _| 0x1d1), -1);
        let groups2 = [ChildGroup { child_results: &[0], flag_a: false, flag_b: false }];
        assert_eq!(validate_child_ranges(&groups2, &mut |_, _| 0x200), 0xc0);
        assert_eq!(validate_child_ranges(&groups2, &mut |_, _| -1), -1);
    }

    struct Src {
        kind: i32,
        degen: bool,
    }
    impl ShapeKeySource for Src {
        fn shape_kind(&self, _k: u32) -> i32 {
            self.kind
        }
        fn is_degenerate(&self) -> bool {
            self.degen
        }
        fn alternate_key(&self, k: u32) -> i32 {
            (k as i32) + 100
        }
    }

    #[test]
    fn shape_key_paths() {
        assert_eq!(get_shape_key(0, 0, &Src { kind: 4, degen: true }), -1);
        assert_eq!(get_shape_key(1, 0, &Src { kind: 1, degen: true }), 0);
        assert_eq!(get_shape_key(0, 2, &Src { kind: 4, degen: false }), i32::MIN);
        assert_eq!(get_shape_key(0, 2, &Src { kind: 4, degen: true }), i32::MIN + 100);
    }

    struct Space;
    impl MeshKeySpace for Space {
        fn subpart_bits(&self) -> u32 {
            8
        }
        fn num_triangle_subparts(&self) -> u32 {
            1
        }
        fn num_shape_subparts(&self) -> u32 {
            0
        }
        fn triangle_count(&self, _s: u32) -> i32 {
            3
        }
        fn child_shape_count(&self, _s: u32) -> i32 {
            0
        }
        fn shape_type_for_key(&self, _k: u32) -> i32 {
            1
        }
        fn is_degenerate_for_key(&self, _k: u32) -> bool {
            false
        }
    }

    #[test]
    fn next_key_advances_and_exhausts() {
        assert_eq!(find_next_nondegenerate_key(&Space, 0), 1);
        assert_eq!(find_next_nondegenerate_key(&Space, 2), 0xffff_ffff);
    }
}
