//! B092 ドラフト (スケルトンマッパーデータ / 重み正規化系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_types::*;

/// VA 00963a50: 14 フィールド (オフセット 0x00,0x02 と 0x10..0x3c の
/// 4 バイト値 12 個) のコピー代入。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MappingRecord {
    pub unk00: u16,
    pub unk02: u16,
    pub fields: [u32; 12],
}

pub fn mapping_record_assign(dst: &mut MappingRecord, src: &MappingRecord) {
    dst.unk00 = src.unk00;
    dst.unk02 = src.unk02;
    dst.fields = src.fields;
}

/// VA 00963ab0: スカラ 4 個と 6 要素配列のコピー代入。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainRecord {
    pub s0: u32,
    pub s1: u32,
    pub s2: u32,
    pub s3: u32,
    pub v: [u32; 6],
}

pub fn chain_record_assign(dst: &mut ChainRecord, src: &ChainRecord) {
    dst.s0 = src.s0;
    dst.s1 = src.s1;
    dst.s2 = src.s2;
    dst.s3 = src.s3;
    for i in 0..6 {
        dst.v[i] = src.v[i];
    }
}

/// VA 00963ba0: スケルトンマッパーデータ全体のコピー代入。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkeletonMapperData {
    pub skeleton_a: usize,
    pub skeleton_b: usize,
    pub simple_mappings: Vec<MappingRecord>,
    pub chain_mappings: Vec<ChainRecord>,
    pub unmapped_bones: Vec<u32>,
    pub keep_unmapped_local: bool,
}

pub fn skeleton_mapper_data_assign(dst: &mut SkeletonMapperData, src: &SkeletonMapperData) {
    dst.skeleton_a = src.skeleton_a;
    dst.skeleton_b = src.skeleton_b;
    dst.simple_mappings = src.simple_mappings.clone();
    dst.chain_mappings = src.chain_mappings.clone();
    dst.unmapped_bones = src.unmapped_bones.clone();
    dst.keep_unmapped_local = src.keep_unmapped_local;
}

/// VA 00963a00: マッパー構築 = データのコピー代入のみ。
pub fn skeleton_mapper_new(source: &SkeletonMapperData) -> SkeletonMapperData {
    let mut data = SkeletonMapperData::default();
    skeleton_mapper_data_assign(&mut data, source);
    data
}

/// VA 009639c0: 3 つの取得シームの結果を構築シームへ渡す仲介。
/// a = *g2 の取得値、b = *g3 の取得値、c = g3 の第 2 取得値 (参照先)。
pub fn skeleton_mapper_build_bridge(
    get_a: impl Fn() -> usize,
    get_b: impl Fn() -> usize,
    get_c: impl Fn() -> usize,
    mut build: impl FnMut(usize, usize, usize),
) {
    let a = get_a();
    let b = get_b();
    let c = get_c();
    build(a, b, c);
}

/// VA 00963fc0: 各変換の平行移動とスケールを重みの逆数で割り、最後に
/// 回転正規化シームを呼ぶ。
pub fn normalize_transform_weights(
    transforms: &mut [QsTransform],
    weights: &[f32],
    num_transforms: usize,
    mut normalize_rotations: impl FnMut(&mut [QsTransform], usize),
) {
    for i in 0..num_transforms {
        let inv_weight = 1.0 / weights[i];
        transforms[i].translation = transforms[i].translation.mul4(inv_weight);
        transforms[i].scale = transforms[i].scale.mul4(inv_weight);
    }
    normalize_rotations(transforms, num_transforms);
}

/// VA 00969d20: コンテナレコードのコピー構築。スカラ 4 個をコピーし、
/// 3 つの部分オブジェクトをリセットしてからコピーし、末尾 2 バイトを
/// コピーする。リセット/コピーはシーム (呼び出し順序を記録できる)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerRecord {
    pub unk00: u32,
    pub unk04: u32,
    pub unk08: u32,
    pub unk0c: u32,
    pub part_a: Vec<u32>,
    pub part_b: Vec<u32>,
    pub part_c: Vec<u32>,
    pub unk34: u8,
    pub unk35: u8,
}

pub fn container_record_copy(dst: &mut ContainerRecord, src: &ContainerRecord) {
    dst.unk00 = src.unk00;
    dst.unk04 = src.unk04;
    dst.unk08 = src.unk08;
    dst.unk0c = src.unk0c;
    dst.part_a.clear();
    dst.part_b.clear();
    dst.part_c.clear();
    dst.unk34 = src.unk34;
    dst.unk35 = src.unk35;
    dst.part_a = src.part_a.clone();
    dst.part_b = src.part_b.clone();
    dst.part_c = src.part_c.clone();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_assigns() {
        let src = MappingRecord {
            unk00: 3,
            unk02: 4,
            fields: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
        };
        let mut dst = MappingRecord::default();
        mapping_record_assign(&mut dst, &src);
        assert_eq!(dst, src);
        let csrc = ChainRecord {
            s0: 1,
            s1: 2,
            s2: 3,
            s3: 4,
            v: [5, 6, 7, 8, 9, 10],
        };
        let mut cdst = ChainRecord::default();
        chain_record_assign(&mut cdst, &csrc);
        assert_eq!(cdst, csrc);
    }

    #[test]
    fn mapper_data_assign_and_new() {
        let src = SkeletonMapperData {
            skeleton_a: 11,
            skeleton_b: 22,
            simple_mappings: vec![MappingRecord {
                unk00: 1,
                ..Default::default()
            }],
            chain_mappings: vec![],
            unmapped_bones: vec![7, 8],
            keep_unmapped_local: true,
        };
        let made = skeleton_mapper_new(&src);
        assert_eq!(made, src);
    }

    #[test]
    fn normalize_weights_divides() {
        let mut ts = vec![
            QsTransform {
                translation: V4::new(2.0, 4.0, 6.0, 8.0),
                scale: V4::new(1.0, 1.0, 1.0, 1.0),
                ..Default::default()
            },
            QsTransform {
                translation: V4::new(1.0, 1.0, 1.0, 1.0),
                scale: V4::new(4.0, 4.0, 4.0, 4.0),
                ..Default::default()
            },
        ];
        let mut called = 0usize;
        normalize_transform_weights(&mut ts, &[2.0, 4.0], 2, |_, n| called = n);
        assert_eq!(ts[0].translation, V4::new(1.0, 2.0, 3.0, 4.0));
        assert_eq!(ts[1].scale, V4::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(called, 2);
    }

    #[test]
    fn container_copy_order_fields() {
        let src = ContainerRecord {
            unk00: 1,
            unk04: 2,
            unk08: 3,
            unk0c: 4,
            part_a: vec![9],
            part_b: vec![8, 7],
            part_c: vec![],
            unk34: 5,
            unk35: 6,
        };
        let mut dst = ContainerRecord {
            part_a: vec![99],
            ..Default::default()
        };
        container_record_copy(&mut dst, &src);
        assert_eq!(dst, src);
    }

    #[test]
    fn bridge_passes_values() {
        let mut got = (0, 0, 0);
        skeleton_mapper_build_bridge(|| 10, || 20, || 30, |a, b, c| got = (a, b, c));
        assert_eq!(got, (10, 20, 30));
    }
}
