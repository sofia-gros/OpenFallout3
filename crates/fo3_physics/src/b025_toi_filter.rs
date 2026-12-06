//! B025 ドラフト: TOI リソース管理 (確保・メモリ割り当て・破棄補助) と
//! グループ衝突フィルタ (レイヤマスク判定) の関数群。
//!
//! マスク累積や確保時のフィールド設定のような純粋計算はトレース通りに
//! 写し、アロケータやメモリルータは名前付きシームとして明示する。

// ------------------------------------------------------------ TOI リソース

/// TOI リソース確保の出力。原典トレースの代入列で設定される値群。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToiResourcesOut {
    /// 文字バッファのサイズ (= 管理側の現在個数)。
    pub character_buffer_size: i32,
    /// 第 1 値。
    pub first_value: i32,
    /// 第 2 整数。
    pub second_integer: i32,
    /// 第 3 値。
    pub third_value: i32,
    /// 第 4 値。
    pub fourth_value: i32,
    /// 第 5 整数。
    pub fifth_integer: i32,
    /// ソルバの必要ステップ数。
    pub required_steps_for_solver: i32,
}

/// TOI リソースの確保。原典トレース: イベントが確保可能 (シーム) なら、
/// 管理側の現在個数を最大個数へ設定し、バッファを割り当て (シーム)、
/// 出力へ 1000 を 3 値、3 を 2 値、ステップ数 4 を書き、成功を返す。
/// 確保不能なら失敗を返す。
pub fn toi_allocate_resources(
    can_allocate: bool,
    max_num_resources: i32,
    current_num_resources: &mut i32,
    allocate_buffer: impl FnOnce(i32),
) -> (bool, ToiResourcesOut) {
    let mut out = ToiResourcesOut::default();
    if can_allocate {
        *current_num_resources = max_num_resources;
        out.character_buffer_size = *current_num_resources;
        allocate_buffer(*current_num_resources);
        out.third_value = 1000;
        out.fourth_value = 1000;
        out.second_integer = 1000;
        out.fifth_integer = 3;
        out.required_steps_for_solver = 4;
        out.first_value = 3;
        return (true, out);
    }
    (false, out)
}

/// 常に 0 を返す補助 (TOI リソース側のクエリ相当)。
pub fn toi_always_zero(_arg: i32) -> i32 {
    0
}

/// メモリ割り当て。原典トレース: 保持する割り当てサイズと情報の
/// メモリ種別を読み、メモリルータ (シーム) 経由で割り当てて返す。
pub fn toi_allocate_memory(
    allocation_size: i32,
    memory_type: i32,
    router_allocate: impl FnOnce(i32, i32) -> usize,
) -> usize {
    router_allocate(memory_type, allocation_size)
}

/// TOI リソース管理オブジェクトの構築時フィールド。原典トレース:
/// パディングフラグへ 1、フィールドへ 0x20000 が設定される
/// (仮想テーブルポインタの設定はレイアウト層の責務としてここでは扱わない)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToiResourceManagerFields {
    /// パディングフラグ。
    pub pad_flag: u8,
    /// 容量フィールド。
    pub capacity_field: i32,
}

impl ToiResourceManagerFields {
    /// 構築時の値。
    pub fn new_constructed() -> Self {
        ToiResourceManagerFields { pad_flag: 1, capacity_field: 0x20000 }
    }
}

// ------------------------------------------------------------ グループ衝突フィルタ

/// レイヤフィルタ。原典トレース: 32 本のレイヤマスクと既定結果を持つ。
#[derive(Clone, Debug, PartialEq)]
pub struct LayerFilter {
    /// レイヤごとのマスク (32 本)。
    pub layer_masks: [i32; 32],
    /// マスクまたは値が 0 の場合の既定結果。
    pub default_result: bool,
}

impl LayerFilter {
    /// 衝突可否判定。原典トレース: マスクか値が 0 なら既定結果。
    /// そうでなければ、マスクの下位バイトから 8 本ずつ 4 段に分けて、
    /// 立っているビットに対応するレイヤマスクを累積し、最後に
    /// 値と累積マスクの論理積が非ゼロかどうかを返す。
    pub fn is_collision_enabled(&self, mask: i32, value: i32) -> bool {
        if mask == 0 || value == 0 {
            return self.default_result;
        }
        let mut accumulated: i32 = 0;
        if mask & 0xff != 0 {
            for i in 0..8 {
                if mask & (1 << i) != 0 {
                    accumulated |= self.layer_masks[i];
                }
            }
        }
        if mask & 0xff00 != 0 {
            for i in 8..16 {
                if mask & (1 << i) != 0 {
                    accumulated |= self.layer_masks[i];
                }
            }
        }
        if mask & 0xff_0000 != 0 {
            for i in 16..24 {
                if mask & (1 << i) != 0 {
                    accumulated |= self.layer_masks[i];
                }
            }
        }
        if mask & 0xff00_0000u32 as i32 != 0 {
            for i in 24..32 {
                if mask & (1 << i) != 0 {
                    accumulated |= self.layer_masks[i];
                }
            }
        }
        (value & accumulated) != 0
    }
}

/// 形状ペアのフィルタ判定。原典トレース: 両形状のキーに対応する
/// フィルタ情報 (シーム) を取得し、一方をマスク・他方を値として
/// レイヤ判定へ渡す。
pub fn group_filter_pair(
    filter: &LayerFilter,
    info_for_key_a: impl FnOnce() -> u32,
    info_for_key_b: impl FnOnce() -> u32,
) -> bool {
    let info_a = info_for_key_a();
    let info_b = info_for_key_b();
    filter.is_collision_enabled(info_a as i32, info_b as i32)
}

/// レイキャストのフィルタ判定。原典トレース: 入力側のフィルタ情報を
/// マスク、対象形状のキーに対応する情報 (シーム) を値として判定する。
pub fn group_filter_ray(
    filter: &LayerFilter,
    input_filter_info: u32,
    info_for_key_b: impl FnOnce() -> u32,
) -> bool {
    let info_b = info_for_key_b();
    filter.is_collision_enabled(input_filter_info as i32, info_b as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toi_allocate_sets_trace_literals() {
        let mut current = 0;
        let mut allocated = 0;
        let (ok, out) = toi_allocate_resources(true, 42, &mut current, |n| allocated = n);
        assert!(ok);
        assert_eq!(current, 42);
        assert_eq!(allocated, 42);
        assert_eq!(out.character_buffer_size, 42);
        assert_eq!(out.third_value, 1000);
        assert_eq!(out.fourth_value, 1000);
        assert_eq!(out.second_integer, 1000);
        assert_eq!(out.fifth_integer, 3);
        assert_eq!(out.required_steps_for_solver, 4);
        assert_eq!(out.first_value, 3);
        let (ok, _) = toi_allocate_resources(false, 42, &mut current, |_| panic!("must not allocate"));
        assert!(!ok);
    }

    #[test]
    fn toi_manager_fields_match_trace() {
        let fields = ToiResourceManagerFields::new_constructed();
        assert_eq!(fields.pad_flag, 1);
        assert_eq!(fields.capacity_field, 0x20000);
        assert_eq!(toi_always_zero(5), 0);
        assert_eq!(toi_allocate_memory(64, 2, |t, s| (t * 1000 + s) as usize), 2064);
    }

    #[test]
    fn layer_filter_accumulates_selected_masks() {
        let mut masks = [0i32; 32];
        masks[0] = 0b0010;
        masks[9] = 0b0100;
        masks[31] = 0b1000;
        let filter = LayerFilter { layer_masks: masks, default_result: true };
        // マスク 0 または値 0 では既定結果
        assert!(filter.is_collision_enabled(0, 5));
        assert!(filter.is_collision_enabled(5, 0));
        // ビット 0 と 9 が立つマスク: 累積 = 0b0110
        let mask = (1 << 0) | (1 << 9);
        assert!(filter.is_collision_enabled(mask, 0b0100));
        assert!(!filter.is_collision_enabled(mask, 0b1000));
        // 最上位ビット (31) の段も累積される
        assert!(filter.is_collision_enabled(1 << 31, 0b1000));
    }

    #[test]
    fn group_filter_pair_and_ray_delegate() {
        let mut masks = [0i32; 32];
        masks[1] = 0b1;
        let filter = LayerFilter { layer_masks: masks, default_result: false };
        assert!(group_filter_pair(&filter, || 0b10, || 0b01));
        assert!(group_filter_ray(&filter, 0b10, || 0b01));
        assert!(!group_filter_ray(&filter, 0b10, || 0b10));
    }
}
