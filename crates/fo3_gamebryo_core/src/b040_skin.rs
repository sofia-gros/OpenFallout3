//! スキンデータの対応付け・比較・予約・読み書き・境界計算。
//!
//! ストリーム読み書きや変換計算の実体は呼び出し側シームとし、
//! ここではトレースで確定した分岐・反復・順序の中核計算を担う。

/// 名前→値の対応表シームで根と各ボーン名を順に引く。
/// 根が見つかれば即真、次にボーン名を先頭から順に引き、
/// どれか見つかれば真、全て外れれば偽。
pub fn map_skin_data(
    root_key: u32,
    bone_name_keys: &[u32],
    lookup: &dyn Fn(u32) -> bool,
) -> bool {
    if lookup(root_key) {
        return true;
    }
    for &key in bone_name_keys {
        if lookup(key) {
            return true;
        }
    }
    false
}

/// リンク時に対象を取り込むバージョン範囲: 0x4000001 以上 0xa010065 未満。
pub fn link_takes_loaded_object(nif_version: u32) -> bool {
    nif_version >= 0x400_0001 && nif_version < 0xa01_0065
}

/// 生成直後のスキンオブジェクト状態（サイズ 0x48 の割当シームの内側）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkinObjectCreated {
    /// オフセット 8 のフィールド（0 初期化）
    pub field_08: i32,
    /// オフセット 0x40 のフィールド（0 初期化）
    pub field_40: i32,
}

/// 生成時の初期化値。
pub fn skin_object_created() -> SkinObjectCreated {
    SkinObjectCreated { field_08: 0, field_40: 0 }
}

/// スキン比較の部品。比較シームの戻りはトレースの分岐そのまま:
/// 根比較は「等しい」が真、部分比較は「異なる」が真を返す前提。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinShapePart {
    /// 末尾比較対象のキー・値ペア列
    pub pairs: Vec<(i32, i32)>,
    /// オフセット 0x48 の個数フィールドはペア列長と連動する保持側で管理
    pub tail_value: i32,
}

/// スキン全体の等価判定。
/// 根が不一致なら即偽、部分が「異なる」なら偽、個数が違えば偽、
/// 各形状について部分差異・末尾差異・個数差異・各ペアのキー値差異を
/// 順に調べ、全て通れば真。
pub fn skin_equals(
    root_equal: bool,
    sub_differs: bool,
    count_a: u32,
    count_b: u32,
    parts_a: &[SkinShapePart],
    parts_b: &[SkinShapePart],
    part_differs: &dyn Fn(&SkinShapePart, &SkinShapePart) -> bool,
    tail_differs: &dyn Fn(&SkinShapePart, &SkinShapePart) -> bool,
) -> bool {
    if !root_equal {
        return false;
    }
    if sub_differs {
        return false;
    }
    if count_a != count_b {
        return false;
    }
    for i in 0..count_a as usize {
        let (a, b) = (&parts_a[i], &parts_b[i]);
        if part_differs(a, b) {
            return false;
        }
        if tail_differs(a, b) {
            return false;
        }
        if a.pairs.len() != b.pairs.len() {
            return false;
        }
        for j in 0..a.pairs.len() {
            if a.pairs[j].0 != b.pairs[j].0 {
                return false;
            }
            if a.pairs[j].1 != b.pairs[j].1 {
                return false;
            }
        }
    }
    true
}

/// 動的配列の容量予約。現容量と同値なら何もしない。
/// 新容量が正なら新領域へ現要素を順に複写し、0 なら空にする。
/// 旧領域の解放は呼び出し側シーム。戻り値は新しい要素列。
pub fn reserve_elements<T: Clone>(current: &[T], current_capacity: usize, new_capacity: usize) -> Option<Vec<T>> {
    if new_capacity == current_capacity {
        return None;
    }
    if new_capacity > 0 {
        Some(current.to_vec())
    } else {
        Some(Vec::new())
    }
}

/// 破棄手順の操作列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinDestroyOp {
    /// 基底後片付け A
    BaseCleanupA,
    /// 保持値の解放シーム
    ReleaseValue,
    /// 参照カウントを減らし 0 なら解放
    ReleaseCounted,
    /// 基底後片付け B
    BaseCleanupB,
    /// フラグ bit0 があれば最終解放
    FreeSelf,
}

/// 破棄の中核順序: 基底 A → 値解放 → 参照解放 → 基底 B → (任意) 自身解放。
pub fn skin_destroy_ops(has_counted: bool, flags: u8) -> Vec<SkinDestroyOp> {
    let mut ops = vec![SkinDestroyOp::BaseCleanupA, SkinDestroyOp::ReleaseValue];
    if has_counted {
        ops.push(SkinDestroyOp::ReleaseCounted);
    }
    ops.push(SkinDestroyOp::BaseCleanupB);
    if flags & 1 != 0 {
        ops.push(SkinDestroyOp::FreeSelf);
    }
    ops
}

/// 読み込み時の重み有無: バージョン 0x0401000d 以上ではストリーム値、
/// 未満では常に真。
pub fn load_has_weights(version: u32, stream_value: bool) -> bool {
    if version >= 0x0401_000d {
        stream_value
    } else {
        true
    }
}

/// 読み込み時の追加読み飛ばし判定: バージョン帯が
/// 0x04000001 以上 0x0a010065 未満のときだけ追加読みを行う。
pub fn load_extra_read(version: u32) -> bool {
    version >= 0x0400_0001 && version < 0x0a01_0065
}

/// 特殊メッシュ向けエラー条件: ユーザーバージョン 11 未満、
/// 別フィールドが 0、ボーン数が非 0、ファイル名が対象名と一致。
pub fn rat_mesh_error_condition(user_version: u32, flag_3b8: u32, bone_count: u32, name_matches: bool) -> bool {
    user_version < 11 && flag_3b8 == 0 && bone_count != 0 && name_matches
}

/// 最終読み飛ばし判定: バージョンがちょうど 0x04010009 のとき 1 件読む。
pub fn load_trailing_unused(version: u32) -> bool {
    version == 0x0401_0009
}

/// ボーン 1 件の読み込み計画: 重みがあれば頂点数分の (頂点, 重み) を読み、
/// なければ重み列はなし。
pub fn bone_weight_reads(has_weights: bool, vertex_count: u32) -> Option<u32> {
    if has_weights {
        Some(vertex_count)
    } else {
        None
    }
}

/// 頂点重み 1 件。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VertexWeight {
    /// ボーン添字
    pub bone_index: u16,
    /// 重み
    pub weight: f32,
}

/// ボーンデータ 1 件（保存対象）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneSaveData {
    /// 頂点重み列（なし = 重みなし）
    pub vertex_weights: Option<Vec<VertexWeight>>,
}

/// 保存の中核順序をイベント列で返す（書き込み実体はシーム）。
/// 全体に重み有無を 1 件書き、各ボーンで変換・境界・重み個数を書き、
/// 重みがある場合のみ各重みの (添字, 重み) を順に書く。
pub fn save_binary_plan(bones: &[BoneSaveData]) -> Vec<(u16, f32)> {
    let has_weights = bones.first().map(|b| b.vertex_weights.is_some()).unwrap_or(false);
    let mut written: Vec<(u16, f32)> = Vec::new();
    if has_weights {
        for bone in bones {
            if let Some(weights) = &bone.vertex_weights {
                for w in weights {
                    written.push((w.bone_index, w.weight));
                }
            }
        }
    }
    written
}

/// 保存冒頭の重み有無フラグ: 先頭ボーンの重み列有無で決まる。
pub fn save_has_vertex_weights(bones: &[BoneSaveData]) -> bool {
    bones.first().map(|b| b.vertex_weights.is_some()).unwrap_or(false)
}

/// 境界計算の中核: 各ボーンについて、その重み列が指す頂点を順に集め、
/// ボーンごとの点列を返す。球計算と変換は呼び出し側シーム。
pub fn collect_bone_points(bones: &[BoneSaveData], vertices: &[[f32; 3]]) -> Vec<Vec<[f32; 3]>> {
    let mut result = Vec::new();
    for bone in bones {
        let mut points = Vec::new();
        if let Some(weights) = &bone.vertex_weights {
            for w in weights {
                points.push(vertices[w.bone_index as usize]);
            }
        }
        result.push(points);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_lookup_order() {
        assert!(map_skin_data(1, &[2, 3], &|k| k == 1));
        assert!(map_skin_data(1, &[2, 3], &|k| k == 3));
        assert!(!map_skin_data(1, &[2, 3], &|_| false));
    }

    #[test]
    fn version_ranges() {
        assert!(link_takes_loaded_object(0x400_0001));
        assert!(!link_takes_loaded_object(0x400_0000));
        assert!(!link_takes_loaded_object(0xa01_0065));
        assert!(load_extra_read(0x0a01_0064));
        assert!(load_has_weights(0x0401_000c, false));
        assert!(load_has_weights(0x0401_000c, true));
        assert!(!load_has_weights(0x0401_000d, false));
        assert!(load_trailing_unused(0x0401_0009));
        assert!(!load_trailing_unused(0x0401_000a));
    }

    #[test]
    fn rat_condition() {
        assert!(rat_mesh_error_condition(10, 0, 2, true));
        assert!(!rat_mesh_error_condition(11, 0, 2, true));
        assert!(!rat_mesh_error_condition(10, 1, 2, true));
        assert!(!rat_mesh_error_condition(10, 0, 0, true));
    }

    #[test]
    fn equals_and_reserve() {
        let a = vec![SkinShapePart { pairs: vec![(1, 2)], tail_value: 0 }];
        let b = a.clone();
        assert!(skin_equals(true, false, 1, 1, &a, &b, &|_, _| false, &|_, _| false));
        assert!(!skin_equals(false, false, 1, 1, &a, &b, &|_, _| false, &|_, _| false));
        assert!(!skin_equals(true, true, 1, 1, &a, &b, &|_, _| false, &|_, _| false));
        let mut b2 = a.clone();
        b2[0].pairs[0].1 = 9;
        assert!(!skin_equals(true, false, 1, 1, &a, &b2, &|_, _| false, &|_, _| false));
        assert_eq!(reserve_elements(&[1, 2], 4, 4), None);
        assert_eq!(reserve_elements(&[1, 2], 4, 8), Some(vec![1, 2]));
        assert_eq!(reserve_elements(&[1, 2], 4, 0), Some(Vec::<i32>::new()));
    }

    #[test]
    fn destroy_ops_and_save() {
        assert_eq!(
            skin_destroy_ops(true, 1),
            vec![
                SkinDestroyOp::BaseCleanupA,
                SkinDestroyOp::ReleaseValue,
                SkinDestroyOp::ReleaseCounted,
                SkinDestroyOp::BaseCleanupB,
                SkinDestroyOp::FreeSelf
            ]
        );
        assert_eq!(skin_destroy_ops(false, 0).len(), 3);
        let bones = vec![
            BoneSaveData { vertex_weights: Some(vec![VertexWeight { bone_index: 0, weight: 0.5 }]) },
            BoneSaveData { vertex_weights: Some(vec![VertexWeight { bone_index: 1, weight: 0.25 }]) },
        ];
        assert!(save_has_vertex_weights(&bones));
        assert_eq!(save_binary_plan(&bones), vec![(0, 0.5), (1, 0.25)]);
        let verts = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
        let pts = collect_bone_points(&bones, &verts);
        assert_eq!(pts[0], vec![[1.0, 2.0, 3.0]]);
        assert_eq!(pts[1], vec![[4.0, 5.0, 6.0]]);
        assert_eq!(bone_weight_reads(true, 7), Some(7));
        assert_eq!(bone_weight_reads(false, 7), None);
    }
}
