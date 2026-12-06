//! B014 下書き: Havok 制約（チェーン／プーリー／制約ユーティリティ）の計算群。
//!
//! 台帳トレースの代入・分岐順序を写した純計算と、確保・生成を伴う箇所の
//! 名前つきシーム（トレイト）からなる。


/// 剛体スプリングチェーンのソルバ情報。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ConstraintInfo {
    /// ブリッジアトム群への参照があるか（元のポインタ代入に対応する印）。
    pub has_bridge_atoms: bool,
    /// スキーマのバイト数。
    pub schema_byte_size: i32,
    /// 全アトムの合計サイズ（ブリッジアトム構造体のサイズ）。
    pub size_of_all_atoms: usize,
    /// ソルバ結果の数。
    pub solver_result_count: i32,
    /// ソルバ要素一時領域の数。
    pub solver_element_temporary_count: i32,
    /// 外部スレーブ接触点の最大数。
    pub max_external_slave_contact_points: i32,
}

/// ブリッジアトム構造体のバイト数（元の sizeof 相当）。
pub const BRIDGE_ATOMS_SIZE: usize = 16;

/// 剛体スプリングチェーンの制約情報を要素数から組み立てる。
///
/// 代入順序: 参照設定 → 各カウント 0 → スキーマ 16 → 合計サイズ →
/// スキーマへ (要素数×80 + 36 + 15) を 16 境界へ切り捨てた分を加算 →
/// 結果数・一時数へ要素数を設定。
pub fn stiff_spring_chain_constraint_info(element_count: i32) -> ConstraintInfo {
    let mut info = ConstraintInfo {
        has_bridge_atoms: true,
        solver_result_count: 0,
        solver_element_temporary_count: 0,
        max_external_slave_contact_points: 0,
        schema_byte_size: 16,
        size_of_all_atoms: BRIDGE_ATOMS_SIZE,
    };
    let size = element_count;
    info.schema_byte_size += (size * 80 + 36 + 15) & !15;
    info.solver_result_count = size;
    info.solver_element_temporary_count = size;
    info
}

/// チェーン要素数からデータ量の組を返す（有効フラグなしなら両方 0）。
///
/// 有効時: 第 2 要素 = 要素数フィールド、第 1 要素 = その 8 倍。
pub fn stiff_spring_chain_data_size(enabled: bool, element_count: u32) -> [u32; 2] {
    if enabled {
        let u = element_count;
        [u * 8, u]
    } else {
        [0, 0]
    }
}

/// プーリー制約データの寸法組を返す（チェーンと同じ形: 有効時のみ [8倍, 本体]）。
pub fn pulley_data_size(enabled: bool, value: i32) -> [i32; 2] {
    if enabled {
        [8, value]
    } else {
        [0, 0]
    }
}

/// プーリー制約の有効判定: 2 つの長さ成分が両方とも正であること。
pub fn pulley_rope_lengths_valid(first: f32, second: f32) -> bool {
    first > 0.0 && second > 0.0
}

/// プーリー制約データの内部バッファ初期化シーム（元の転送先呼び出し）。
pub trait PulleyInitSeam {
    /// バッファ先頭オフセット 0x10、長さ 0x70 で初期化転送を行う。
    fn init_buffer(&mut self, offset: usize, len: usize, value: i32);
}

/// プーリー初期化の転送本体: シームへ (0x10, 0x70, value) をそのまま渡す。
pub fn pulley_init_forward<S: PulleyInitSeam>(seam: &mut S, value: i32) {
    seam.init_buffer(0x10, 0x70, value);
}

/// ジオメトリコマンド列への追記（容量不足なら拡張シームを呼ぶ）。
pub struct GeometryCommandArray {
    /// コマンド列本体。
    pub data: Vec<i32>,
    /// 容量（要素数とは別管理。元の容量フィールド相当）。
    pub capacity: i32,
}

/// コマンド列の拡張シーム。
pub trait GrowSeam {
    /// 1 要素ぶんのバイト数を受けて容量を広げる。
    fn grow(&mut self, element_size: usize);
}

impl GrowSeam for GeometryCommandArray {
    fn grow(&mut self, _element_size: usize) {
        self.capacity = if self.capacity <= 0 { 4 } else { self.capacity * 2 };
        self.data.reserve(self.capacity as usize);
    }
}

/// コマンドを 1 つ追記する: 要素数 == 容量なら先に拡張し、末尾へ書いて要素数を進める。
pub fn append_geometry_command(commands: &mut GeometryCommandArray, value: i32) {
    if commands.data.len() as i32 == commands.capacity {
        commands.grow(std::mem::size_of::<i32>());
    }
    commands.data.push(value);
}

/// 2 つの対象の比較結果を返すコンストラクションキットの照合シーム。
pub trait ConstructionKitSeam {
    /// 対象 A（+0xe0 の行列）から一時値を構築する。
    fn build_temp(&mut self, source_offset_e0: &[f32; 16]) -> i32;
    /// 第 1 一時値で照合して結果コードを得る。
    fn compare_first(&mut self, temp: i32) -> i32;
    /// 第 2 一時値で照合する（結果は捨てる）。
    fn compare_second(&mut self, temp: i32);
}

/// 照合本体: A・B それぞれの一時値を構築 → A で結果取得 → B で照合 →
/// 2 つの「済み」フラグを立て → 結果を返す。
pub fn construction_kit_compare<S: ConstructionKitSeam>(
    seam: &mut S,
    a_matrix: &[f32; 16],
    b_matrix: &[f32; 16],
    flags: &mut [bool; 2],
) -> i32 {
    let t1 = seam.build_temp(a_matrix);
    let t2 = seam.build_temp(b_matrix);
    let result = seam.compare_first(t1);
    seam.compare_second(t2);
    flags[0] = true;
    flags[1] = true;
    result
}

/// 制約モータ値の取得結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorQuery {
    /// 取得成功（値 A, B, D）。
    Values(i32, i32, i32),
    /// モータを持たない種別（エラー報告シーム側で文面化する）。
    Unsupported,
}

/// 制約種別ごとのモータ値取得。
///
/// 種別 2: A = 保持値、B = D = 0。種別 7: 3 つの取得子シームの戻り。
/// それ以外: 全て 0 を書いたうえで Unsupported。
pub trait MotorValueSeam {
    /// 種別 7 の第 1 取得子。
    fn motor_value_a(&self) -> i32;
    /// 種別 7 の第 2 取得子。
    fn motor_value_b(&self) -> i32;
    /// 種別 7 の第 3 取得子。
    fn motor_value_d(&self) -> i32;
}

/// モータ値取得の本体分岐。
pub fn constraint_motor_values(
    kind: i32,
    stored_b0: i32,
    seam: &dyn MotorValueSeam,
    out: &mut [i32; 3],
) -> MotorQuery {
    match kind {
        2 => {
            out[0] = stored_b0;
            out[1] = 0;
            out[2] = 0;
            MotorQuery::Values(out[0], out[1], out[2])
        }
        7 => {
            out[0] = seam.motor_value_a();
            out[1] = seam.motor_value_b();
            out[2] = seam.motor_value_d();
            MotorQuery::Values(out[0], out[1], out[2])
        }
        _ => {
            out[2] = 0;
            out[1] = 0;
            out[0] = 0;
            MotorQuery::Unsupported
        }
    }
}

/// ラグドール準備用の姿勢ペア取得結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RagdollPoseQuery {
    /// 取得成功。
    Ok,
    /// 未対応種別（エラー報告シーム側で文面化する）。
    Unsupported,
}

/// 種別ごとの姿勢ペア取得: 種別 0 は近位ペア (m_20, m_30)、
/// 種別 1・2・7 は遠位ペア (m_50, m_90) を返す。それ以外は未対応。
pub fn ragdoll_pose_pair(kind: i32, near: ([f32; 4], [f32; 4]), far: ([f32; 4], [f32; 4])) -> (RagdollPoseQuery, Option<([f32; 4], [f32; 4])>) {
    match kind {
        0 => (RagdollPoseQuery::Ok, Some(near)),
        1 | 2 | 7 => (RagdollPoseQuery::Ok, Some(far)),
        _ => (RagdollPoseQuery::Unsupported, None),
    }
}

/// 配列への挿入＋削除（元の汎用配列操作）。
///
/// 新要素数 = 現在数 + 挿入数 − 削除数。動かす要素数 = 現在数 − 位置 − 削除数。
/// 容量が足りなければ先に広げ、後続をずらし、挿入ぶんを先頭側から構築する。
pub fn insert_and_delete<T: Clone>(
    data: &mut Vec<T>,
    capacity: &mut usize,
    index: usize,
    num_delete: usize,
    insert: &[T],
) {
    let count = data.len();
    let new_size = count + insert.len() - num_delete;
    let _num_to_move = count - index - num_delete;
    if new_size > *capacity {
        *capacity = new_size;
    }
    // 後続要素を (index + 挿入数) の位置へずらす: 削除と挿入を一度に行う。
    let tail: Vec<T> = data.drain(index + num_delete..).collect();
    data.truncate(index);
    for item in insert {
        data.push(item.clone());
    }
    data.extend(tail);
    debug_assert_eq!(data.len(), new_size);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stiff_spring_info_sizes() {
        let info = stiff_spring_chain_constraint_info(3);
        // 16 + ((240 + 36 + 15) & !15) = 16 + 288 = 304
        assert_eq!(info.schema_byte_size, 304);
        assert_eq!(info.solver_result_count, 3);
        assert_eq!(info.solver_element_temporary_count, 3);
        assert_eq!(info.max_external_slave_contact_points, 0);
        assert!(info.has_bridge_atoms);
    }

    #[test]
    fn chain_data_size_flag() {
        assert_eq!(stiff_spring_chain_data_size(true, 5), [40, 5]);
        assert_eq!(stiff_spring_chain_data_size(false, 5), [0, 0]);
        assert_eq!(pulley_data_size(true, 7), [8, 7]);
        assert_eq!(pulley_data_size(false, 7), [0, 0]);
    }

    #[test]
    fn pulley_validity() {
        assert!(pulley_rope_lengths_valid(1.0, 2.0));
        assert!(!pulley_rope_lengths_valid(0.0, 2.0));
        assert!(!pulley_rope_lengths_valid(1.0, -1.0));
    }

    #[test]
    fn motor_values_by_kind() {
        struct Seam;
        impl MotorValueSeam for Seam {
            fn motor_value_a(&self) -> i32 { 11 }
            fn motor_value_b(&self) -> i32 { 22 }
            fn motor_value_d(&self) -> i32 { 33 }
        }
        let mut out = [9, 9, 9];
        assert_eq!(constraint_motor_values(2, 42, &Seam, &mut out), MotorQuery::Values(42, 0, 0));
        assert_eq!(constraint_motor_values(7, 42, &Seam, &mut out), MotorQuery::Values(11, 22, 33));
        assert_eq!(constraint_motor_values(5, 42, &Seam, &mut out), MotorQuery::Unsupported);
        assert_eq!(out, [0, 0, 0]);
    }

    #[test]
    fn insert_and_delete_shifts() {
        let mut data = vec![1, 2, 3, 4, 5];
        let mut cap = 5;
        insert_and_delete(&mut data, &mut cap, 1, 2, &[9, 8, 7]);
        assert_eq!(data, vec![1, 9, 8, 7, 4, 5]);
        assert_eq!(cap, 6);
    }

    #[test]
    fn append_command_grows() {
        let mut arr = GeometryCommandArray { data: Vec::new(), capacity: 0 };
        append_geometry_command(&mut arr, 7);
        append_geometry_command(&mut arr, 8);
        assert_eq!(arr.data, vec![7, 8]);
    }
}
