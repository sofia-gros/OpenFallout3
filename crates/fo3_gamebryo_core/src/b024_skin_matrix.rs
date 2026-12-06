//! # ワールド→スキン変換とスキニング行列ブロック
//!
//! ワールド空間からスキン空間への変換（回転×スケール、平行移動は
//! 大域オフセットを引いたもの、スケールは 1 固定）を構築する処理と、
//! ボーンごとの変換を詰める行列ブロックの管理・充填を実装する。
//! 変換合成そのものと大域オフセットは名前つきシームとして明示する。

/// 3×3 回転行列（行優先）。
pub type Mat3f = [[f32; 3]; 3];
/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

/// ワールド→スキン変換 1 件（12 要素＋スケール）。
///
/// 実レイアウトは 16 要素で、要素 12〜14 は詰め物、スケールは要素 15 に入る。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldToSkin {
    /// 並び: 列 0（3）、tx、列 1（3）、ty、列 2（3）、tz。
    pub entries: [f32; 12],
    /// スケール（常に 1.0 が入る）。
    pub scale: f32,
}

/// ワールド→スキン変換を構築する。
///
/// 代入順序は原典通り: 回転の各列へスケールを掛けた値と平行移動を
/// まず入れ、次に平行移動だけを「平行移動 − 大域オフセット」で
/// 上書きし、最後にスケールへ 1.0 を入れる。
/// 大域オフセットは実行時に設定される値のため引数（シーム）で受ける。
pub fn build_world_to_skin(
    orientation: &Mat3f,
    translation: &Vec3f,
    scale: f32,
    world_offset: &Vec3f,
) -> WorldToSkin {
    let mut out = WorldToSkin {
        entries: [0.0; 12],
        scale: 0.0,
    };
    out.entries[0] = orientation[0][0] * scale;
    out.entries[1] = orientation[0][1] * scale;
    out.entries[2] = orientation[0][2] * scale;
    out.entries[3] = translation[0];
    out.entries[4] = orientation[1][0] * scale;
    out.entries[5] = orientation[1][1] * scale;
    out.entries[6] = orientation[1][2] * scale;
    out.entries[7] = translation[1];
    out.entries[8] = orientation[2][0] * scale;
    out.entries[9] = orientation[2][1] * scale;
    out.entries[10] = orientation[2][2] * scale;
    out.entries[11] = translation[2];
    out.entries[3] = translation[0] - world_offset[0];
    out.entries[7] = translation[1] - world_offset[1];
    out.entries[11] = translation[2] - world_offset[2];
    out.scale = 1.0;
    out
}

/// 変換 1 件（回転・平行移動・スケール）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform3 {
    /// 回転。
    pub orientation: Mat3f,
    /// 平行移動。
    pub translation: Vec3f,
    /// スケール。
    pub scale: f32,
}

/// スキニング行列ブロック。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinMatrixBlock {
    /// 現在のエントリ識別子。
    pub entry: usize,
    /// 変換バッファ（浮動小数列）。
    pub buffer: Vec<f32>,
    /// 確保済み容量（バイト数）。
    pub capacity: u32,
    /// 格納中のボーン数。
    pub count: usize,
    /// 格納済みの行数（3 または 4）。
    pub rows_stored: u32,
}

/// ボーン 1 本分の入力（合成済み変換はシームとして呼び出し側が用意する）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneInput {
    /// ボーンのワールドスケール（非一様スケール判定用）。
    pub world_scale: f32,
    /// 合成済みの最終変換。
    pub final_transform: Transform3,
}

/// 行列ブロック充填の入力一式。
pub struct SkinBlockInput<'a> {
    /// 新しいエントリ識別子。
    pub entry_point: usize,
    /// 要求行数（3 または 4）。
    pub rows: u32,
    /// 転置するかどうか（行数 3 の場合は強制的に true になる）。
    pub transpose: bool,
    /// 親変換との合成を省略するかどうか（合成はシーム側で行うため、
    /// ここでは書き込み自体は省略されない）。
    pub skip_extra: bool,
    /// ルート合成変換のスケール（非一様スケール判定用）。
    pub root_scale: f32,
    /// スケール判定の境界値（シーム定数）。
    pub scale_bound: f32,
    /// 大域オフセット（シーム）。
    pub world_offset: Vec3f,
    /// ボーン列。
    pub bones: &'a [BoneInput],
}

/// 行列ブロックを充填する（部分着地: 変換合成は `BoneInput` のシーム、
/// 4 行・非転置時の書き込みは `write_transposed` シーム）。
///
/// 順序: エントリと行数が同じなら何もしない。エントリを更新し、
/// 必要量（ボーン数 × 行数 × 16 バイト）が容量を超えたら再確保する。
/// 4 行の場合は先に第 4 列のパターン（0,0,0,1 相当）を全ボーンへ書く。
/// その後ボーンごとに最終変換を書き込み、非一様スケールの有無を
/// 通知シームへ渡す。
pub fn fill_skin_matrix_block(
    block: &mut SkinMatrixBlock,
    input: &SkinBlockInput<'_>,
    write_transposed: &dyn Fn(&mut [f32], &Transform3, &Vec3f),
    notify_non_unit_scale: &mut dyn FnMut(bool),
) {
    if block.entry == input.entry_point && input.rows == block.rows_stored {
        return;
    }
    block.entry = input.entry_point;
    let bone_count = input.bones.len();
    let mut transpose = input.transpose;
    if input.rows == 3 {
        transpose = true;
    }
    let need = ((bone_count as u32 * input.rows) << 4) as usize;
    if need as u32 > block.capacity {
        block.buffer = vec![0.0; need / 4];
        block.capacity = need as u32;
    }
    block.count = bone_count;
    block.rows_stored = input.rows;
    if input.rows == 4 && bone_count > 0 {
        for bone in 0..bone_count {
            let base = bone * 16 + 13;
            if transpose {
                block.buffer[base + 1] = 0.0;
                block.buffer[base] = 0.0;
                block.buffer[base - 1] = 0.0;
            } else {
                block.buffer[base - 2] = 0.0;
                block.buffer[base - 6] = 0.0;
                block.buffer[base - 10] = 0.0;
            }
            block.buffer[base + 2] = 1.0;
        }
    }
    let mut non_unit_scale = false;
    if input.root_scale < input.scale_bound && input.root_scale > 1.01 {
        non_unit_scale = true;
    }
    // 親変換との合成（skip_extra が偽の場合）はシーム側で済ませた
    // final_transform を受け取る。書き込み自体は常に行われる。
    let _ = input.skip_extra;
    for (i, bone) in input.bones.iter().enumerate() {
        if bone.world_scale < input.scale_bound && bone.world_scale > 1.01 {
            non_unit_scale = true;
        }
        let t = &bone.final_transform;
        if input.rows == 4 {
            let start = i * 16;
            if transpose {
                let skin = build_world_to_skin(
                    &t.orientation,
                    &t.translation,
                    t.scale,
                    &input.world_offset,
                );
                block.buffer[start..start + 12].copy_from_slice(&skin.entries);
                block.buffer[start + 15] = skin.scale;
            } else {
                let (head, _) = block.buffer.split_at_mut(start + 16);
                write_transposed(&mut head[start..], t, &input.world_offset);
            }
        } else {
            let skin = build_world_to_skin(
                &t.orientation,
                &t.translation,
                t.scale,
                &input.world_offset,
            );
            let start = i * 12;
            block.buffer[start..start + 12].copy_from_slice(&skin.entries);
        }
    }
    notify_non_unit_scale(non_unit_scale);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_world_to_skin_layout() {
        let orientation = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let out = build_world_to_skin(&orientation, &[10.0, 20.0, 30.0], 2.0, &[1.0, 2.0, 3.0]);
        assert_eq!(
            out.entries,
            [2.0, 4.0, 6.0, 9.0, 8.0, 10.0, 12.0, 18.0, 14.0, 16.0, 18.0, 27.0]
        );
        assert_eq!(out.scale, 1.0);
    }

    fn bone(scale: f32) -> BoneInput {
        BoneInput {
            world_scale: 1.0,
            final_transform: Transform3 {
                orientation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                translation: [1.0, 2.0, 3.0],
                scale,
            },
        }
    }

    #[test]
    fn fill_rows3_writes_entries_and_skips_when_unchanged() {
        let bones = [bone(1.0), bone(1.0)];
        let mut block = SkinMatrixBlock::default();
        let mut notified = None;
        let input = SkinBlockInput {
            entry_point: 5,
            rows: 3,
            transpose: false,
            skip_extra: false,
            root_scale: 1.0,
            scale_bound: f32::MAX,
            world_offset: [0.0, 0.0, 0.0],
            bones: &bones,
        };
        fill_skin_matrix_block(
            &mut block,
            &input,
            &|_, _, _| panic!("rows3 must not use transposed writer"),
            &mut |v| notified = Some(v),
        );
        assert_eq!(block.entry, 5);
        assert_eq!(block.count, 2);
        assert_eq!(block.rows_stored, 3);
        assert_eq!(block.capacity, (2 * 3) << 4);
        assert_eq!(notified, Some(false));
        // 1 本目: 単位回転×スケール1、平行移動 (1,2,3)
        assert_eq!(
            block.buffer[0..12],
            [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 1.0, 3.0]
        );
        // 同じエントリ・行数なら再充填しない
        block.buffer[0] = 99.0;
        fill_skin_matrix_block(&mut block, &input, &|_, _, _| {}, &mut |_| {});
        assert_eq!(block.buffer[0], 99.0);
    }

    #[test]
    fn fill_rows4_pattern_column() {
        let bones = [bone(1.0)];
        let mut block = SkinMatrixBlock::default();
        let input = SkinBlockInput {
            entry_point: 1,
            rows: 4,
            transpose: true,
            skip_extra: true,
            root_scale: 1.0,
            scale_bound: f32::MAX,
            world_offset: [0.0, 0.0, 0.0],
            bones: &bones,
        };
        fill_skin_matrix_block(&mut block, &input, &|_, _, _| {}, &mut |_| {});
        assert_eq!(block.buffer.len(), 16);
        assert_eq!(block.buffer[12], 0.0);
        assert_eq!(block.buffer[13], 0.0);
        assert_eq!(block.buffer[14], 0.0);
        assert_eq!(block.buffer[15], 1.0);
    }
}
