//! グループ衝突フィルタの判定とマスク操作。
//!
//! フィルタ情報は上位 16 ビットがグループ、下位側にサブグループとレイヤ番号を持つ。

/// ルート側のフィルタ情報を使うことを示す番兵値。
pub const USE_COLLIDABLE_FILTER_INFO: u32 = 0xffff_ffff;

/// グループ衝突フィルタ。32 レイヤ分の許可マスク表を持つ。
#[derive(Clone, Debug, PartialEq)]
pub struct GroupCollisionFilter {
    /// レイヤごとの許可ビットマスク
    pub masks: [u32; 32],
}

impl Default for GroupCollisionFilter {
    fn default() -> Self {
        Self { masks: [0; 32] }
    }
}

impl GroupCollisionFilter {
    /// 2 つのフィルタ情報が衝突可能かを判定する。
    /// グループが同じで 0 でない場合はサブグループの相互包含を調べ、
    /// それ以外はレイヤマスク表を引く。
    pub fn should_collide(&self, info_a: u32, info_b: u32) -> bool {
        if ((info_a ^ info_b) & 0xffff_0000) == 0 && (info_a & 0xffff_0000) != 0 {
            if (((info_b >> 5) ^ info_a) & 0x3e0) == 0 {
                return false;
            }
            if (((info_a >> 5) ^ info_b) & 0x3e0) == 0 {
                return false;
            }
            return true;
        }
        (self.masks[(info_a & 0x1f) as usize] & (1u32 << (info_b & 0x1f))) != 0
    }

    /// 2 つの情報の各ビットについて、相手側の情報を許可マスクへ加える。
    pub fn enable_collision_between_infos(&mut self, info_a: u32, info_b: u32) {
        for i in 0..32 {
            let mask = 1u32 << i;
            if info_a & mask != 0 {
                self.masks[i as usize] |= info_b;
            }
            if info_b & mask != 0 {
                self.masks[i as usize] |= info_a;
            }
        }
    }

    /// レイヤ対の許可ビットを双方向に消す。
    pub fn disable_collision_pair(&mut self, layer_a: i32, layer_b: i32) {
        self.masks[layer_a as usize] &= !(1u32 << layer_b);
        self.masks[layer_b as usize] &= !(1u32 << layer_a);
    }

    /// マスク A に含まれる行ではマスク B を、マスク B に含まれる行ではマスク A を消す。
    pub fn clear_masked_bits(&mut self, mask_a: u32, mask_b: u32) {
        for i in 0..32 {
            let bit = 1u32 << i;
            if mask_a & bit != 0 {
                self.masks[i as usize] &= !mask_b;
            }
            if mask_b & bit != 0 {
                self.masks[i as usize] &= !mask_a;
            }
        }
    }

    /// コンテナ側の情報が番兵値ならルート側の情報へ置き換えてから判定する。
    pub fn should_collide_resolved(
        &self,
        container_info_a: u32,
        root_info_a: u32,
        container_info_b: u32,
        root_info_b: u32,
    ) -> bool {
        let info_a = if container_info_a == USE_COLLIDABLE_FILTER_INFO { root_info_a } else { container_info_a };
        let info_b = if container_info_b == USE_COLLIDABLE_FILTER_INFO { root_info_b } else { container_info_b };
        self.should_collide(info_a, info_b)
    }
}

/// モードとスロット表を持つフィルタ補助構造の初期状態。
#[derive(Clone, Debug, PartialEq)]
pub struct FilterSlotTable {
    /// モード（初期値 2）
    pub mode: i32,
    /// スロット（初期値 -1）
    pub slots: [i32; 32],
    /// 使用中の長さ（初期値 0）
    pub array_length: i32,
}

impl Default for FilterSlotTable {
    fn default() -> Self {
        Self { mode: 2, slots: [-1; 32], array_length: 0 }
    }
}

/// グループフィルタが保持するグローバル関数ポインタ群の番地記録。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupFilterPointers {
    /// 第5ポインタ
    pub p5: usize,
    /// 第4ポインタ
    pub p4: usize,
    /// 第3ポインタ
    pub p3: usize,
    /// 第2ポインタ
    pub p2: usize,
    /// 第0ポインタ
    pub p0: usize,
}

impl GroupFilterPointers {
    /// 固定番地のグローバルを所定の順序で記録する。
    pub fn init_group_filter_pointers(&mut self) {
        self.p5 = 0x010c_3b8c;
        self.p4 = 0x010c_3bac;
        self.p3 = 0x010c_3b98;
        self.p2 = 0x010c_3b80;
        self.p0 = 0x0102_e388;
    }
}

/// 値つきペア判定の受け口（名前つきシーム）。所有者オブジェクト側の判定本体が接続される。
pub trait PairCollisionSink {
    /// 値と 2 つの整数を受けてペア判定を行う。
    fn should_collide_pair(&mut self, value: &mut i32, first: i32, second: i32);
}

/// 対象オブジェクトから値を取得し、所有者へ (値, データ側の値, 取得結果) を渡す。
pub fn call_get_value_and_dispatch<S: PairCollisionSink>(
    owner: &mut S,
    value: &mut i32,
    data_value_at_20: i32,
    get_value: &dyn Fn(i32) -> i32,
    input: i32,
) {
    let result = get_value(input);
    owner.should_collide_pair(value, data_value_at_20, result);
}

/// 所有者へ (値, 第1引数の +0x1c の値, 第2引数の +0x1c の値) を渡す。
pub fn dispatch_pair_from_offset_1c_fields<S: PairCollisionSink>(
    owner: &mut S,
    value: &mut i32,
    first_value_at_1c: i32,
    second_value_at_1c: i32,
) {
    owner.should_collide_pair(value, first_value_at_1c, second_value_at_1c);
}

/// 所有者へ (値, 第1引数の +0x24 の値, 第2引数の +0x1c の値) を渡す。
pub fn dispatch_pair_from_offset_24_and_1c_fields<S: PairCollisionSink>(
    owner: &mut S,
    value: &mut i32,
    first_value_at_24: i32,
    second_value_at_1c: i32,
) {
    owner.should_collide_pair(value, first_value_at_24, second_value_at_1c);
}

/// 形状コレクションに対するフィルタ判定の入力シーム群。
pub struct ShapeCollectionFilterSeams<'a> {
    /// 親形状の種別に代替種別があるかを返すシーム
    pub has_alternate_type: &'a dyn Fn(i32, i32) -> bool,
    /// 親コレクションから子キーの情報を引くシーム
    pub collection_info_for_key: &'a dyn Fn(i32) -> u32,
    /// 親コンテナから子キーの情報を引くシーム
    pub container_info_for_key: &'a dyn Fn(i32) -> u32,
    /// 最上位までたどった子側コリダブルの情報を返すシーム
    pub topmost_child_info: &'a dyn Fn() -> u32,
}

/// 形状コレクション側の情報を解決してからグループ判定を行う。
/// B 側はコンテナ情報が番兵値ならルート情報へ置換する。A 側は親が無ければ
/// ルート情報を使い、親があれば祖先を近い順にたどって各祖先形状の代替種別
/// (7, 8, 21, 22) をその順で調べ、最初に一致した取得先で確定する。
/// どの祖先も一致しなければ最上位の子の情報を用いる。
#[allow(clippy::too_many_arguments)]
pub fn shape_collection_filter(
    filter: &GroupCollisionFilter,
    seams: &ShapeCollectionFilterSeams,
    container_info_b: u32,
    root_info_b: u32,
    parent_shape_types: &[i32],
    root_info_a: u32,
) -> bool {
    let info_b = if container_info_b == USE_COLLIDABLE_FILTER_INFO { root_info_b } else { container_info_b };
    let info_a: u32;
    if parent_shape_types.is_empty() {
        info_a = root_info_a;
    } else {
        let mut resolved: Option<u32> = None;
        for &parent_type in parent_shape_types {
            if (seams.has_alternate_type)(parent_type, 7) {
                resolved = Some((seams.collection_info_for_key)(0));
                break;
            } else if (seams.has_alternate_type)(parent_type, 8) {
                resolved = Some((seams.container_info_for_key)(0));
                break;
            } else if (seams.has_alternate_type)(parent_type, 21) {
                resolved = Some(root_info_a);
                break;
            } else if (seams.has_alternate_type)(parent_type, 22) {
                return true;
            }
        }
        info_a = resolved.unwrap_or_else(|| (seams.topmost_child_info)());
    }
    filter.should_collide(info_a, info_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_collide_same_group_subgroup_mismatch() {
        let f = GroupCollisionFilter::default();
        // 同一グループ (上位 0x0001)、サブグループが相互に含まれない組み合わせ。
        let a = 0x0001_0000u32;
        let b = 0x0001_0000u32;
        assert!(!f.should_collide(a, b));
    }

    #[test]
    fn should_collide_mask_table() {
        let mut f = GroupCollisionFilter::default();
        f.masks[3] = 1 << 5;
        assert!(f.should_collide(3, 5));
        assert!(!f.should_collide(5, 3));
        f.disable_collision_pair(3, 5);
        assert!(!f.should_collide(3, 5));
    }

    #[test]
    fn enable_and_clear_masks() {
        let mut f = GroupCollisionFilter::default();
        f.enable_collision_between_infos(0b0010, 0b0100);
        assert_eq!(f.masks[1], 0b0100);
        assert_eq!(f.masks[2], 0b0010);
        f.clear_masked_bits(0b0010, 0b0100);
        assert_eq!(f.masks[1], 0);
    }

    #[test]
    fn slot_table_defaults() {
        let t = FilterSlotTable::default();
        assert_eq!(t.mode, 2);
        assert!(t.slots.iter().all(|&s| s == -1));
        assert_eq!(t.array_length, 0);
    }

    #[test]
    fn shape_collection_filter_walks_ancestor_chain() {
        // 祖先チェーン: 最初の祖先は代替種別なし、次の祖先が種別 21 を持つ。
        // 正典はチェーンをたどるため、2 番目の祖先でルート情報に確定する。
        let mut f = GroupCollisionFilter::default();
        f.masks[3] = 1 << 5;
        let seams = ShapeCollectionFilterSeams {
            has_alternate_type: &|ty: i32, alt: i32| ty == 40 && alt == 21,
            collection_info_for_key: &|_| 0,
            container_info_for_key: &|_| 0,
            topmost_child_info: &|| 0,
        };
        // ルート情報 A=3, B=5 → masks[3] に bit5 があるので衝突可。
        assert!(shape_collection_filter(&f, &seams, 5, 5, &[30, 40], 3));
        // 種別 22 を持つ祖先が後方にあれば無条件で衝突可になる。
        let seams22 = ShapeCollectionFilterSeams {
            has_alternate_type: &|ty: i32, alt: i32| ty == 40 && alt == 22,
            collection_info_for_key: &|_| 0,
            container_info_for_key: &|_| 0,
            topmost_child_info: &|| 0,
        };
        assert!(shape_collection_filter(&f, &seams22, 5, 5, &[30, 40], 0));
    }

    #[test]
    fn pointers_init_order_values() {
        let mut p = GroupFilterPointers::default();
        p.init_group_filter_pointers();
        assert_eq!(p.p0, 0x0102_e388);
        assert_eq!(p.p5, 0x010c_3b8c);
    }
}
