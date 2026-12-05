//! # スキンパーティション実行時モデル
//!
//! ハードウェアスキニング用サブメッシュ分割（パーティション）の実行時表現と、
//! パーティション構築パイプライン（頂点リマップ、三角形リスト構築、重み削減、
//! ボーン LOD セット構築、三角形→セット対応付け、シリアライズ）を実装する。
//!
//! データレイアウトは NIF の `SkinPartition` 構造と同一に保つ:
//! 頂点重みとボーンインデックスは頂点ごとの固定長配列ではなく、
//! `頂点あたり重み数 * 頂点数` 要素のフラット配列として保持する。

use crate::RuntimeTypeRecord;
use std::io::{self, Read, Write};

// ---------------------------------------------------------------------------
// ストリーム入出力ヘルパ (リトルエンディアン固定)
// ---------------------------------------------------------------------------

fn read_u8<R: Read>(reader: &mut R) -> io::Result<u8> {
    let mut byte = [0u8; 1];
    reader.read_exact(&mut byte)?;
    Ok(byte[0])
}

fn read_bool<R: Read>(reader: &mut R) -> io::Result<bool> {
    Ok(read_u8(reader)? != 0)
}

fn read_u16<R: Read>(reader: &mut R) -> io::Result<u16> {
    let mut bytes = [0u8; 2];
    reader.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}

fn read_u32<R: Read>(reader: &mut R) -> io::Result<u32> {
    let mut bytes = [0u8; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_f32<R: Read>(reader: &mut R) -> io::Result<f32> {
    let mut bytes = [0u8; 4];
    reader.read_exact(&mut bytes)?;
    Ok(f32::from_le_bytes(bytes))
}

fn write_u8<W: Write>(writer: &mut W, value: u8) -> io::Result<()> {
    writer.write_all(&[value])
}

fn write_bool<W: Write>(writer: &mut W, value: bool) -> io::Result<()> {
    write_u8(writer, value as u8)
}

fn write_u16<W: Write>(writer: &mut W, value: u16) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

fn write_u32<W: Write>(writer: &mut W, value: u32) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

fn write_f32<W: Write>(writer: &mut W, value: f32) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

// ---------------------------------------------------------------------------
// パーティション本体
// ---------------------------------------------------------------------------

/// スキンパーティション 1 件分（サブメッシュ）の実行時データ。
///
/// 各配列は存在しない場合に `None` となる（ストリーム上の有無フラグに対応）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinPartitionData {
    /// 頂点数
    pub num_vertices: u16,
    /// 三角形数
    pub num_triangles: u16,
    /// ボーン数
    pub num_bones: u16,
    /// ストリップ数
    pub num_strips: u16,
    /// 頂点あたりの重み数
    pub num_weights_per_vertex: u16,
    /// ボーンパレット（ボーンインデックス列、`num_bones` 要素）
    pub bone_palette: Option<Vec<u16>>,
    /// 元ジオメトリ頂点への対応表（`num_vertices` 要素）
    pub source_vertex_indices: Option<Vec<u16>>,
    /// 頂点重み（フラット、`num_weights_per_vertex * num_vertices` 要素）
    pub vertex_weights: Option<Vec<f32>>,
    /// ストリップ長列（`num_strips` 要素）
    pub strip_lengths: Option<Vec<u16>>,
    /// フラットなインデックス列（三角形列またはストリップ列）
    pub tri_list: Option<Vec<u16>>,
    /// 頂点ごとのボーンインデックス（フラット、
    /// `num_weights_per_vertex * num_vertices` 要素）
    pub bone_indices: Option<Vec<u8>>,
}

impl SkinPartitionData {
    /// ストリップ長合計（全ストリップのインデックス総数）を返す。
    pub fn strip_index_count(&self) -> u32 {
        let mut sum: u32 = 0;
        if let Some(strip_lengths) = &self.strip_lengths {
            for i in 0..self.num_strips as usize {
                sum += strip_lengths[i] as u32;
            }
        }
        sum
    }

    /// ストリームからパーティションを読み込む。
    ///
    /// バージョンゲート: 頂点マップ有無・重み有無・面リスト有無の各フラグは
    /// ストリームバージョン >= 0x0a000112 のときだけ読み、それ未満では
    /// いずれも「有り」として扱う。ボーンパレット有無フラグは常時読む。
    pub fn load_binary<R: Read>(&mut self, reader: &mut R, stream_version: u32) -> io::Result<()> {
        self.num_vertices = read_u16(reader)?;
        self.num_triangles = read_u16(reader)?;
        self.num_bones = read_u16(reader)?;
        self.num_strips = read_u16(reader)?;
        self.num_weights_per_vertex = read_u16(reader)?;

        let mut bone_palette = Vec::with_capacity(self.num_bones as usize);
        for _ in 0..self.num_bones {
            bone_palette.push(read_u16(reader)?);
        }
        self.bone_palette = Some(bone_palette);

        let has_vertex_map = if stream_version >= 0x0a00_0112 {
            read_bool(reader)?
        } else {
            true
        };
        if has_vertex_map {
            let mut source_vertex_indices = Vec::with_capacity(self.num_vertices as usize);
            for _ in 0..self.num_vertices {
                source_vertex_indices.push(read_u16(reader)?);
            }
            self.source_vertex_indices = Some(source_vertex_indices);
        } else {
            self.source_vertex_indices = None;
        }

        // 重み・ボーンインデックスのフラット要素数
        let weight_count = self.num_weights_per_vertex as usize * self.num_vertices as usize;

        let has_weights = if stream_version >= 0x0a00_0112 {
            read_bool(reader)?
        } else {
            true
        };
        if has_weights {
            let mut vertex_weights = Vec::with_capacity(weight_count);
            for _ in 0..weight_count {
                vertex_weights.push(read_f32(reader)?);
            }
            self.vertex_weights = Some(vertex_weights);
        } else {
            self.vertex_weights = None;
        }

        let tri_list_length = if self.num_strips == 0 {
            self.num_triangles as usize * 3
        } else {
            let mut strip_lengths = Vec::with_capacity(self.num_strips as usize);
            for _ in 0..self.num_strips {
                strip_lengths.push(read_u16(reader)?);
            }
            let total = strip_lengths.iter().map(|&len| len as usize).sum();
            self.strip_lengths = Some(strip_lengths);
            total
        };

        let has_tri_list = if stream_version >= 0x0a00_0112 {
            read_bool(reader)?
        } else {
            true
        };
        if has_tri_list {
            let mut tri_list = Vec::with_capacity(tri_list_length);
            for _ in 0..tri_list_length {
                tri_list.push(read_u16(reader)?);
            }
            self.tri_list = Some(tri_list);
        } else {
            self.tri_list = None;
        }

        let has_bone_palette = read_bool(reader)?;
        if has_bone_palette {
            let mut bone_indices = Vec::with_capacity(weight_count);
            for _ in 0..weight_count {
                bone_indices.push(read_u8(reader)?);
            }
            self.bone_indices = Some(bone_indices);
        } else {
            self.bone_indices = None;
        }
        Ok(())
    }

    /// ストリームへパーティションを書き出す（読み込みと対称な並び）。
    pub fn write_to_stream<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        write_u16(writer, self.num_vertices)?;
        write_u16(writer, self.num_triangles)?;
        write_u16(writer, self.num_bones)?;
        write_u16(writer, self.num_strips)?;
        write_u16(writer, self.num_weights_per_vertex)?;
        if let Some(bone_palette) = &self.bone_palette {
            for i in 0..self.num_bones as usize {
                write_u16(writer, bone_palette[i])?;
            }
        }

        let weight_count = self.num_weights_per_vertex as usize * self.num_vertices as usize;

        let has_vertex_map = self.source_vertex_indices.is_some();
        write_bool(writer, has_vertex_map)?;
        if let Some(source_vertex_indices) = &self.source_vertex_indices {
            for i in 0..self.num_vertices as usize {
                write_u16(writer, source_vertex_indices[i])?;
            }
        }

        let has_weights = self.vertex_weights.is_some();
        write_bool(writer, has_weights)?;
        if let Some(vertex_weights) = &self.vertex_weights {
            for i in 0..weight_count {
                write_f32(writer, vertex_weights[i])?;
            }
        }

        let tri_list_length = if self.num_strips == 0 {
            self.num_triangles as usize * 3
        } else {
            if let Some(strip_lengths) = &self.strip_lengths {
                for i in 0..self.num_strips as usize {
                    write_u16(writer, strip_lengths[i])?;
                }
            }
            self.strip_index_count() as usize
        };

        let has_tri_list = self.tri_list.is_some();
        write_bool(writer, has_tri_list)?;
        if let Some(tri_list) = &self.tri_list {
            for i in 0..tri_list_length {
                write_u16(writer, tri_list[i])?;
            }
        }

        let has_bone_palette = self.bone_indices.is_some();
        write_bool(writer, has_bone_palette)?;
        if let Some(bone_indices) = &self.bone_indices {
            for i in 0..weight_count {
                write_u8(writer, bone_indices[i])?;
            }
        }
        Ok(())
    }

    /// もう一方のパーティションと要素単位で一致するか。
    ///
    /// 比較順: 頂点数 → 三角形数 → ボーン数 → ストリップ数 →
    /// 頂点あたり重み数 → ボーンパレット → 頂点対応表 → 頂点重み →
    /// （ストリップ無し: 三角形列 / 有り: ストリップ長列＋インデックス列）→
    /// ボーンインデックス（有無の一致も含む）。
    pub fn partition_equals(&self, other: &SkinPartitionData) -> bool {
        if self.num_vertices != other.num_vertices {
            return false;
        }
        if self.num_triangles != other.num_triangles {
            return false;
        }
        if self.num_bones != other.num_bones {
            return false;
        }
        if self.num_strips != other.num_strips {
            return false;
        }
        if self.num_weights_per_vertex != other.num_weights_per_vertex {
            return false;
        }
        if !buffers_equal_u16(
            other.bone_palette.as_deref(),
            self.bone_palette.as_deref(),
            self.num_bones as usize,
        ) {
            return false;
        }
        if !buffers_equal_u16(
            other.source_vertex_indices.as_deref(),
            self.source_vertex_indices.as_deref(),
            self.num_vertices as usize,
        ) {
            return false;
        }
        let count = self.num_vertices as usize * self.num_weights_per_vertex as usize;
        if !buffers_equal_f32(
            other.vertex_weights.as_deref(),
            self.vertex_weights.as_deref(),
            count,
        ) {
            return false;
        }
        if self.num_strips == 0 {
            if !buffers_equal_u16(
                other.tri_list.as_deref(),
                self.tri_list.as_deref(),
                self.num_triangles as usize * 3,
            ) {
                return false;
            }
        } else {
            if !buffers_equal_u16(
                other.strip_lengths.as_deref(),
                self.strip_lengths.as_deref(),
                self.num_strips as usize,
            ) {
                return false;
            }
            if !buffers_equal_u16(
                other.tri_list.as_deref(),
                self.tri_list.as_deref(),
                self.strip_index_count() as usize,
            ) {
                return false;
            }
        }
        if self.bone_indices.is_none() != other.bone_indices.is_none() {
            return false;
        }
        if self.bone_indices.is_some()
            && !buffers_equal_u8(
                other.bone_indices.as_deref(),
                self.bone_indices.as_deref(),
                count,
            )
        {
            return false;
        }
        true
    }

    /// このパーティションの三角形列から頂点リマップ表を構築する。
    ///
    /// 戻り値は旧→新の対応表（未使用頂点は 0xffff）。
    /// 副作用として、新→旧の対応表を `source_vertex_indices` に格納し、
    /// `num_vertices` を使用頂点数に更新する。
    pub fn build_vertex_remap_table(
        &mut self,
        triangle_ids: &[u16],
        geometry: &dyn TriangleGeometrySource,
    ) -> Vec<u16> {
        let vertex_total = geometry.vertex_count() as usize;
        let mut old_to_new = vec![0xffffu16; vertex_total];
        let mut new_count: i64 = 0;
        for i in 0..self.num_triangles as usize {
            let tri = geometry.triangle_vertex_indices(triangle_ids[i]);
            for j in 0..3 {
                let old = tri[j] as usize;
                if old_to_new[old] == 0xffff {
                    old_to_new[old] = new_count as u16;
                    new_count += 1;
                }
            }
        }
        let mut source_vertex_indices = vec![0u16; new_count as usize];
        self.num_vertices = new_count as u16;
        for i in 0..vertex_total {
            if old_to_new[i] != 0xffff {
                source_vertex_indices[old_to_new[i] as usize] = i as u16;
            }
        }
        self.source_vertex_indices = Some(source_vertex_indices);
        old_to_new
    }

    /// 三角形集合と頂点リマップから、このパーティションの三角形列を構築する。
    pub fn build_triangle_list(
        &mut self,
        triangle_ids: &[u16],
        geometry: &dyn TriangleGeometrySource,
        remap: &[u16],
    ) {
        let mut tri_list = Vec::with_capacity(self.num_triangles as usize * 3);
        for i in 0..self.num_triangles as usize {
            let indices = geometry.triangle_vertex_indices(triangle_ids[i]);
            tri_list.push(remap[indices[0] as usize]);
            tri_list.push(remap[indices[1] as usize]);
            tri_list.push(remap[indices[2] as usize]);
        }
        self.tri_list = Some(tri_list);
    }
}

/// バイト列比較（要素型ごとのバッファ等値判定）。
///
/// 原典の比較は両バッファを無条件に参照して先頭 `count` 要素を比べる
/// （要素数が 0 のときだけ何も参照せず等しいと判定する）。欠けた
/// バッファは原典では参照そのものが失敗する状態であり、所有モデル
/// では unwrap のパニックとして表す。ボーンインデックス用バッファ
/// だけは呼び出し側で有無を検査してから使う（原典どおり）。
fn buffers_equal_u16(right: Option<&[u16]>, left: Option<&[u16]>, count: usize) -> bool {
    if count == 0 {
        return true;
    }
    let right = right.unwrap();
    let left = left.unwrap();
    right.len() >= count && left.len() >= count && right[..count] == left[..count]
}

/// 浮動小数バッファはバイト列として比べる（原典の比較はバイト単位）
/// ため、値ではなくビットパターンで判定する: -0.0 と +0.0 は異なり、
/// 同じビットパターンの NaN は等しい。
fn buffers_equal_f32(right: Option<&[f32]>, left: Option<&[f32]>, count: usize) -> bool {
    if count == 0 {
        return true;
    }
    let right = right.unwrap();
    let left = left.unwrap();
    right.len() >= count
        && left.len() >= count
        && right[..count]
            .iter()
            .zip(left[..count].iter())
            .all(|(r, l)| r.to_bits() == l.to_bits())
}

fn buffers_equal_u8(right: Option<&[u8]>, left: Option<&[u8]>, count: usize) -> bool {
    if count == 0 {
        return true;
    }
    let right = right.unwrap();
    let left = left.unwrap();
    right.len() >= count && left.len() >= count && right[..count] == left[..count]
}

/// 三角形ジオメトリの読み取り元（構築パイプラインが要求する最小インターフェース）。
pub trait TriangleGeometrySource {
    /// 頂点総数
    fn vertex_count(&self) -> u16;
    /// 三角形 ID から 3 頂点インデックスを引く
    fn triangle_vertex_indices(&self, triangle_id: u16) -> [u16; 3];
    /// 三角形総数
    fn triangle_count(&self) -> u32;
    /// 三角形番号から 3 頂点インデックスを引く
    fn triangle(&self, triangle_index: u32) -> [u16; 3];
}

// ---------------------------------------------------------------------------
// ソート済みインデックス列とマージ
// ---------------------------------------------------------------------------

/// ソート済み u16 インデックス列（ボーン集合や頂点集合を保持する）。
///
/// `data` は確保済み容量分の長さを持ち、先頭 `count` 要素が有効要素。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SortedIndexList {
    /// バッファ（長さ = 確保済み容量）
    pub data: Vec<u16>,
    /// 有効要素数
    pub count: usize,
}

impl SortedIndexList {
    pub fn new() -> Self {
        SortedIndexList {
            data: Vec::new(),
            count: 0,
        }
    }

    /// 確保済み容量
    pub fn capacity(&self) -> usize {
        self.data.len()
    }

    /// 有効要素のスライス
    pub fn elements(&self) -> &[u16] {
        &self.data[..self.count]
    }

    /// 有効要素の可変スライス
    pub fn elements_mut(&mut self) -> &mut [u16] {
        let count = self.count;
        &mut self.data[..count]
    }

    /// インデックス参照。範囲外は番兵値 0xffff を返す。
    pub fn get(&self, index: usize) -> u16 {
        if index < self.count {
            self.data[index]
        } else {
            0xffff
        }
    }

    /// バッファ容量を変更する（有効要素は先頭から保持される）。
    /// 要素数フィールドは変更しない: 容量より要素数が多い状態でも
    /// 要素数はそのまま残る（原典どおり。コピーできるのは新しい
    /// バッファに収まる分までで、それ以降の要素は保持されない）。
    pub fn set_size(&mut self, new_capacity: usize) {
        if new_capacity != self.capacity() {
            let mut fresh = vec![0u16; new_capacity];
            let keep = self.count.min(new_capacity);
            fresh[..keep].copy_from_slice(&self.data[..keep]);
            self.data = fresh;
        }
    }

    /// 末尾へ追加する（容量不足時は `set_size` で拡張する）。
    pub fn push(&mut self, value: u16) {
        if self.count == self.capacity() {
            let next = if self.capacity() > 0 {
                self.capacity() * 2
            } else {
                1
            };
            self.set_size(next);
        }
        self.data[self.count] = value;
        self.count += 1;
    }

    /// ソート済み包含判定: `other` の全要素がこの列に順序どおり含まれるか。
    pub fn contains_sorted_subset(&self, other: &SortedIndexList) -> bool {
        let mut src = 0usize;
        for dst in 0..other.count {
            while src < self.count && self.data[src] < other.data[dst] {
                src += 1;
            }
            if src == self.count {
                return false;
            }
            if self.data[src] != other.data[dst] {
                return false;
            }
            src += 1;
        }
        true
    }

    /// グループの全キー（レコード列のキー）が
    /// この列内に二分探索で見つかるか。
    pub fn contains_all_values(&self, records: &[BoneWeightRecord]) -> bool {
        for record in records {
            let key = record.bone;
            if self.elements().binary_search(&key).is_err() {
                return false;
            }
        }
        true
    }

    /// 三角形の 3 頂点それぞれの重みグループについて `contains_all_values`
    /// を行い、全て成功したら true（1 つでも失敗したら false）。
    pub fn triangle_groups_contained(
        &self,
        triangle: &[u16; 3],
        groups: &[VertexBoneWeights],
    ) -> bool {
        for i in 0..3 {
            let group = &groups[triangle[i] as usize];
            if !self.contains_all_values(&group.entries) {
                return false;
            }
        }
        true
    }

    /// もう一方のソート済み列とマージし、この列を結果で置き換える。
    /// 重複要素は 1 つに畳まれる。容量は両列の要素数合計になる。
    pub fn merge(&mut self, other: &SortedIndexList) {
        let total = self.count + other.count;
        let mut iter = MergePairIter {
            values: [self.get(0), other.get(0)],
            index_a: 0,
            index_b: 0,
            source_a: self,
            source_b: other,
        };
        let mut merged = vec![0u16; total];
        let mut written = 0usize;
        while iter.values[0] != 0xffff || iter.values[1] != 0xffff {
            merged[written] = iter.next_value();
            written += 1;
        }
        self.data = merged;
        self.count = written;
    }

    /// もう一方とのマージ後要素数（実際にマージせず数える）。
    pub fn merge_count(&self, other: &SortedIndexList) -> u32 {
        let mut iter = MergeIterator::new(self, other);
        let mut count: u32 = 0;
        while !iter.at_end() {
            iter.get_next();
            count += 1;
        }
        count
    }
}

/// 重みレコード（ボーン番号 + 重みの 8 バイトレコード）。
/// 包含判定では先頭のボーン番号だけが使われる。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneWeightRecord {
    /// ボーン番号
    pub bone: u16,
    /// 重み
    pub weight: f32,
}

/// 2 つのソート済み列を昇順に読み進めるマージイテレータ。
pub struct MergeIterator<'a> {
    /// 先行列の読み位置
    pub first_pos: usize,
    /// 後続列の読み位置
    pub second_pos: usize,
    /// 先行列の現在値
    pub first_value: u16,
    /// 後続列の現在値
    pub second_value: u16,
    /// 先行列
    pub first: &'a SortedIndexList,
    /// 後続列
    pub second: &'a SortedIndexList,
}

impl<'a> MergeIterator<'a> {
    pub fn new(first: &'a SortedIndexList, second: &'a SortedIndexList) -> Self {
        MergeIterator {
            first_pos: 0,
            second_pos: 0,
            first_value: first.get(0),
            second_value: second.get(0),
            first,
            second,
        }
    }

    /// 両列とも番兵値に到達したか。
    pub fn at_end(&self) -> bool {
        self.first_value == 0xffff && self.second_value == 0xffff
    }

    /// 小さい方の現在値を返し、その列を 1 つ進める。
    /// 同値の場合は先行列を返し、両列を進める。
    pub fn get_next(&mut self) -> u32 {
        if self.second_value < self.first_value {
            let result = self.second_value as u32;
            self.second_pos += 1;
            self.second_value = self.second.get(self.second_pos);
            return result;
        }
        let result = self.first_value as u32;
        if self.second_value == self.first_value {
            self.second_pos += 1;
            self.second_value = self.second.get(self.second_pos);
        }
        self.first_pos += 1;
        self.first_value = self.first.get(self.first_pos);
        result
    }
}

/// `SortedIndexList::merge` 専用の値ペア版イテレータ状態。
struct MergePairIter<'a> {
    values: [u16; 2],
    index_a: usize,
    index_b: usize,
    source_a: &'a SortedIndexList,
    source_b: &'a SortedIndexList,
}

impl<'a> MergePairIter<'a> {
    fn next_value(&mut self) -> u16 {
        // MergeIterator::get_next と同じ進行規則
        if self.values[1] < self.values[0] {
            let result = self.values[1];
            self.index_b += 1;
            self.values[1] = self.source_b.get(self.index_b);
            return result;
        }
        let result = self.values[0];
        if self.values[1] == self.values[0] {
            self.index_b += 1;
            self.values[1] = self.source_b.get(self.index_b);
        }
        self.index_a += 1;
        self.values[0] = self.source_a.get(self.index_a);
        result
    }
}

// ---------------------------------------------------------------------------
// 重みエントリとグループ
// ---------------------------------------------------------------------------

/// ボーン重みエントリ（キー = ボーン番号、値 = 重み）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneWeightEntry {
    /// ボーン番号
    pub bone: u32,
    /// 重み
    pub weight: f32,
}

/// 頂点 1 つ分のボーン重みグループ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneWeightGroup {
    /// エントリ列（先頭 `count` 要素が有効）
    pub entries: Vec<BoneWeightEntry>,
}

impl BoneWeightGroup {
    /// 有効要素数
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// 重み合計が 1 になるよう各エントリの重みを正規化する。
    pub fn normalize_weights(&mut self) {
        let mut sum = 0.0f32;
        for i in 0..self.entries.len() {
            sum += self.entries[i].weight;
        }
        let inverse = 1.0 / sum;
        for i in 0..self.entries.len() {
            self.entries[i].weight *= inverse;
        }
    }

    /// 指定ボーンのエントリを順序を保って取り除く。除去できたら true。
    pub fn remove_bone(&mut self, bone: u32) -> bool {
        for i in 0..self.entries.len() {
            if self.entries[i].bone == bone {
                self.entries.remove(i);
                return true;
            }
        }
        false
    }

    /// もう一方とボーン並びが完全一致するか（個数と各要素のボーン番号）。
    pub fn same_bones(&self, other: &BoneWeightGroup) -> bool {
        if other.count() != self.count() {
            return false;
        }
        for i in 0..other.count() {
            if other.entries[i].bone != self.entries[i].bone {
                return false;
            }
        }
        true
    }
}

/// 頂点ごとのボーン重み表（パーティション構築時の入力形式）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexBoneWeights {
    /// エントリ列
    pub entries: Vec<BoneWeightRecord>,
}

// ---------------------------------------------------------------------------
// 重みマップ（ボーン番号 → 重みのハッシュ表）
// ---------------------------------------------------------------------------

/// 重みマップのノード。
#[derive(Clone, Debug)]
pub struct WeightMapNode {
    /// 次ノード
    pub next: Option<Box<WeightMapNode>>,
    /// ボーン番号
    pub bone: u32,
    /// 重み
    pub weight: f32,
}

/// ボーン番号をキーとする重みハッシュ表（バケット数 37）。
pub struct WeightMap {
    /// バケット列（各バケットはチェイン先頭ノード）
    pub buckets: Vec<Option<Box<WeightMapNode>>>,
    /// 登録済み要素数
    pub count: usize,
    /// プールへ返却済みノード数カウンタ（プール解放の残数管理）
    pub pooled_count: usize,
}

impl WeightMap {
    /// バケット数 37 で初期化する。
    pub fn initialize() -> Self {
        WeightMap {
            buckets: (0..37).map(|_| None).collect(),
            count: 0,
            pooled_count: 0,
        }
    }

    /// キーのハッシュ（バケット番号）。
    fn hash_key(&self, key: u32) -> usize {
        (key as usize) % self.buckets.len()
    }

    /// キー比較。
    fn keys_equal(left: u32, right: u32) -> bool {
        left == right
    }

    /// ノードへキーと重みを設定する（キー = +4 相当、重み = +8 相当の配置）。
    fn initialize_node(node: &mut WeightMapNode, key: u32, weight: f32) {
        node.weight = weight;
        node.bone = key;
    }

    /// キーを登録する。同キーが既にあれば重みを上書きし、
    /// 無ければバケット先頭へ新規ノードを挿入して要素数を増やす。
    pub fn insert_or_update(&mut self, key: u32, value: f32) {
        let index = self.hash_key(key);
        {
            let mut node = &mut self.buckets[index];
            while let Some(current) = node {
                if Self::keys_equal(key, current.bone) {
                    current.weight = value;
                    return;
                }
                node = &mut current.next;
            }
        }
        let mut fresh = Box::new(WeightMapNode {
            next: None,
            bone: 0,
            weight: 0.0,
        });
        Self::initialize_node(&mut fresh, key, value);
        fresh.next = self.buckets[index].take();
        self.buckets[index] = Some(fresh);
        self.count += 1;
    }

    /// 全要素を取り除く（要素数も 0 に戻す）。
    pub fn remove_all(&mut self) {
        for bucket in &mut self.buckets {
            *bucket = None;
        }
        self.count = 0;
    }

    /// 後片付け: 2 段階の全要素除去を行い、バケット配列を解放する。
    pub fn cleanup(&mut self) {
        self.remove_all();
        self.remove_all();
        self.buckets = Vec::new();
    }

    /// 破棄処理: 2 つの基底段階それぞれで全要素除去を行い、
    /// バッファを解放する。`flags` の bit 0 が立っていれば
    /// オブジェクト自体の解放対象であることを戻り値で示す。
    pub fn destroy(&mut self, flags: u32) -> bool {
        self.remove_all();
        self.remove_all();
        self.buckets = Vec::new();
        flags & 1 != 0
    }

    /// イテレーション開始位置（最初の非空バケットの先頭ノードへの
    /// バケット番号 + ノード参照）を返す。
    pub fn begin(&self) -> Option<WeightMapPosition> {
        for i in 0..self.buckets.len() {
            if self.buckets[i].is_some() {
                return Some(WeightMapPosition {
                    bucket: i,
                    node_index: 0,
                });
            }
        }
        None
    }

    /// 現在位置の（ボーン, 重み）を返し、位置を次へ進める。
    /// 進めた先が無ければ `position` は `None` になる。
    pub fn next(
        &self,
        position: &mut Option<WeightMapPosition>,
    ) -> Option<(u32, f32)> {
        let pos = (*position)?;
        let (bone, weight, advanced) = self.read_at(&pos);
        *position = advanced;
        Some((bone, weight))
    }

    fn read_at(&self, pos: &WeightMapPosition) -> (u32, f32, Option<WeightMapPosition>) {
        // バケット内チェインを node_index 番目まで辿る
        let mut node = &self.buckets[pos.bucket];
        for _ in 0..pos.node_index {
            node = &node.as_ref().unwrap().next;
        }
        let current = node.as_ref().unwrap();
        let bone = current.bone;
        let weight = current.weight;
        if current.next.is_some() {
            return (
                bone,
                weight,
                Some(WeightMapPosition {
                    bucket: pos.bucket,
                    node_index: pos.node_index + 1,
                }),
            );
        }
        // 次の非空バケットを探す（現在キーのハッシュ + 1 から）
        let mut bucket = self.hash_key(bone) + 1;
        while bucket < self.buckets.len() {
            if self.buckets[bucket].is_some() {
                return (
                    bone,
                    weight,
                    Some(WeightMapPosition {
                        bucket,
                        node_index: 0,
                    }),
                );
            }
            bucket += 1;
        }
        (bone, weight, None)
    }
}

/// 重みマップのイテレーション位置。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeightMapPosition {
    /// バケット番号
    pub bucket: usize,
    /// バケット内チェインの深さ
    pub node_index: usize,
}

/// ノードプール（重みマップ用ノードのフリーリスト）。
pub struct WeightNodePool {
    /// フリーリスト（先頭が次に使われるノード）
    pub free_list: Vec<WeightMapNode>,
    /// 使用中ノード数
    pub active_count: usize,
}

impl WeightNodePool {
    pub fn new() -> Self {
        WeightNodePool {
            free_list: Vec::new(),
            active_count: 0,
        }
    }

    /// ノードをプールへ返却する: 重みとキーを 0 に戻し、
    /// フリーリスト先頭へ積み、使用中カウントを減らす。
    pub fn free_node(&mut self, mut node: WeightMapNode) {
        node.weight = 0.0;
        node.bone = 0;
        node.next = None;
        self.active_count = self.active_count.saturating_sub(1);
        self.free_list.push(node);
    }
}

/// 3 つの頂点グループのエントリを重みマップへマージする。
///
/// 各エントリは、既存値が無いか既存の重みより大きい場合だけ登録される。
pub fn merge_group_weights(
    map: &mut WeightMap,
    group_indices: &[u16; 3],
    groups: &[BoneWeightGroup],
) {
    for group_index in 0..3 {
        let group = &groups[group_indices[group_index] as usize];
        let item_count = group.count();
        for item_index in 0..item_count {
            let key = group.entries[item_index].bone;
            let index = map.hash_key(key);
            let mut node = &map.buckets[index];
            let mut skip = false;
            while let Some(current) = node {
                if WeightMap::keys_equal(key, current.bone) {
                    let previous_weight = current.weight;
                    if !(previous_weight < group.entries[item_index].weight) {
                        skip = true;
                    }
                    break;
                }
                node = &current.next;
            }
            if skip {
                continue;
            }
            map.insert_or_update(key, group.entries[item_index].weight);
        }
    }
}

// ---------------------------------------------------------------------------
// 容量管理付き配列
// ---------------------------------------------------------------------------

/// 8 バイトペア要素の容量管理配列（重みエントリ列のバッファ）。
pub struct WeightedPairArray {
    /// バッファ
    pub buffer: Vec<BoneWeightEntry>,
    /// 有効要素数
    pub item_count: usize,
    /// バッファ容量（要素数）。要素数変更では書き換えられない。
    pub capacity: usize,
}

impl WeightedPairArray {
    pub fn new() -> Self {
        WeightedPairArray {
            buffer: Vec::new(),
            item_count: 0,
            capacity: 0,
        }
    }

    /// バッファ容量（要素数）
    pub fn buffer_capacity(&self) -> usize {
        self.capacity
    }

    /// 要素数を変更する。同数なら何もしない。
    /// 新要素数分のバッファを確保し、旧容量分の要素をそのままコピーして
    /// 差し替える。容量フィールド自体はこの処理では書き換えられない。
    pub fn set_size(&mut self, new_count: usize) {
        if new_count == self.item_count {
            return;
        }
        let mut fresh = Vec::new();
        if new_count > 0 {
            fresh = vec![BoneWeightEntry::default(); new_count];
            let old_capacity = self.buffer_capacity();
            for i in 0..old_capacity {
                if i < fresh.len() && i < self.buffer.len() {
                    fresh[i] = self.buffer[i];
                }
            }
        }
        self.buffer = fresh;
        self.item_count = new_count;
    }
}

/// 一致インデックス収集リスト（値が一致した位置のインデックスを集める）。
pub struct MatchingIndexList {
    /// 収集済みインデックス列
    pub list: SortedIndexList,
}

impl MatchingIndexList {
    pub fn new() -> Self {
        MatchingIndexList {
            list: SortedIndexList::new(),
        }
    }

    /// `values` の先頭 `count` 要素を走査し、`value` と一致する位置の
    /// インデックスを末尾へ追加する（容量不足時は 2 倍、初期は 1 に拡張）。
    pub fn append_matching_indices(&mut self, value: i32, values: &[i32], count: usize) {
        for i in 0..count {
            if values[i] == value {
                if self.list.count == self.list.capacity() {
                    let next = if self.list.capacity() > 0 {
                        self.list.capacity() * 2
                    } else {
                        1
                    };
                    self.list.set_size(next);
                }
                let pos = self.list.count;
                self.list.data[pos] = i as u16;
                self.list.count += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ボーン LOD コントローラセット
// ---------------------------------------------------------------------------

/// ボーン LOD コントローラセット（ソート済みボーン列 + グループキー）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneLodControllerSet {
    /// ソート済みボーン列
    pub bones: SortedIndexList,
    /// グループキー
    pub key: u32,
}

impl BoneLodControllerSet {
    /// ボーンの位置を引く。無ければ `None`。
    pub fn find_bone(&self, bone: u16) -> Option<usize> {
        for n in 0..self.bones.count {
            if self.bones.data[n] == bone {
                return Some(n);
            }
        }
        None
    }

    /// ボーンを追加する（容量不足時は 2 倍、初期は 1 に拡張）。
    pub fn add_bone(&mut self, bone: u16) {
        self.bones.push(bone);
    }

    /// ボーン列を昇順に整列する。
    pub fn sort_bones(&mut self) {
        self.bones.elements_mut().sort_unstable();
    }

    /// もう一方のボーン列を包含するか（ソート済み包含判定）。
    pub fn contains(&self, other: &BoneLodControllerSet) -> bool {
        self.bones.contains_sorted_subset(&other.bones)
    }
}

/// ボーン LOD セットの集合（容量管理付き）。
#[derive(Clone, Debug, Default)]
pub struct BoneLodSetList {
    /// セット列（先頭 `count` 要素が有効という容量モデルを Vec で代替）
    pub items: Vec<BoneLodControllerSet>,
    /// 確保済み容量
    pub capacity: usize,
}

impl BoneLodSetList {
    pub fn new() -> Self {
        BoneLodSetList {
            items: Vec::new(),
            capacity: 0,
        }
    }

    /// 要素数
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// 容量を拡張する（要素は保持される）。
    pub fn realloc(&mut self, new_capacity: usize) {
        self.capacity = new_capacity;
    }

    /// 末尾へ追加する（容量不足時は 2 倍、初期は 1 に拡張）。
    pub fn add(&mut self, set: BoneLodControllerSet) {
        if self.items.len() == self.capacity {
            self.realloc(if self.capacity > 0 {
                self.capacity * 2
            } else {
                1
            });
        }
        self.items.push(set);
    }
}

/// 三角形が退化している（同じ頂点を 2 回以上参照する）か。
fn triangle_is_degenerate(indices: &[u16; 3]) -> bool {
    if indices[0] == indices[1] {
        return true;
    }
    if indices[1] == indices[2] {
        return true;
    }
    if indices[2] == indices[0] {
        return true;
    }
    false
}

/// メッシュの三角形と頂点ボーン重みからボーン LOD コントローラセットを
/// 構築し、重複・包含関係にあるセットを整理する。
///
/// `remap` がある場合は頂点のグループキーをキーとしてセットをまとめ、
/// 無い場合は三角形ごとにセットを作り、既存セットに包含されるものは
/// 破棄し、既存セットを包含するものは既存セットと置き換える。
pub fn build_bone_lod_controller_sets(
    geometry: &dyn TriangleGeometrySource,
    weights: &[VertexBoneWeights],
    sets: &mut BoneLodSetList,
    remap: Option<&[u32]>,
) {
    let triangle_count = geometry.triangle_count();
    if let Some(remap) = remap {
        for mapped_triangle in 0..triangle_count {
            let vertices = geometry.triangle(mapped_triangle);
            let keys = [
                remap[vertices[0] as usize],
                remap[vertices[1] as usize],
                remap[vertices[2] as usize],
            ];
            for corner in 0..3 {
                let mut found = false;
                for index in 0..sets.count() {
                    if sets.items[index].key == keys[corner] {
                        found = true;
                        for vertex in 0..3 {
                            let list = &weights[vertices[vertex] as usize];
                            for entry in &list.entries {
                                let bone = entry.bone;
                                if sets.items[index].find_bone(bone).is_none() {
                                    sets.items[index].add_bone(bone);
                                }
                            }
                        }
                        sets.items[index].sort_bones();
                    }
                }
                if !found {
                    let mut set = BoneLodControllerSet::default();
                    set.key = keys[corner];
                    for vertex in 0..3 {
                        let list = &weights[vertices[vertex] as usize];
                        for entry in &list.entries {
                            let bone = entry.bone;
                            if set.find_bone(bone).is_none() {
                                set.add_bone(bone);
                            }
                        }
                    }
                    set.sort_bones();
                    sets.add(set);
                }
            }
        }
    } else {
        for ordinary_triangle in 0..triangle_count {
            let vertices = geometry.triangle(ordinary_triangle);
            if vertices[0] == vertices[1] || vertices[1] == vertices[2] || vertices[2] == vertices[0]
            {
                continue;
            }
            let mut set = BoneLodControllerSet::default();
            for corner in 0..3 {
                let list = &weights[vertices[corner] as usize];
                for entry in &list.entries {
                    let bone = entry.bone;
                    if set.find_bone(bone).is_none() {
                        set.add_bone(bone);
                    }
                }
            }
            set.sort_bones();
            let mut index = 0usize;
            let mut discarded = false;
            while index < sets.count() {
                if sets.items[index].contains(&set) {
                    discarded = true;
                    break;
                }
                if set.contains(&sets.items[index]) {
                    let last = sets.items.len() - 1;
                    sets.items.swap(index, last);
                    sets.items.truncate(last);
                } else {
                    index += 1;
                }
            }
            if !discarded && index == sets.count() {
                sets.add(set);
            }
        }
    }
}

/// フラグが `key` と一致し、三角形の全頂点グループを包含する最初の
/// セットのインデックスを探す。見つけた要素のフラグは 1 に書き換わる。
/// 無ければ -1。
pub fn find_matching_item(
    items: &[BoneLodControllerSet],
    triangle: &[u16; 3],
    groups: &[VertexBoneWeights],
    flags: &mut [u8],
    key: u8,
) -> i32 {
    for i in 0..items.len() {
        if flags[i] == key {
            if items[i].bones.triangle_groups_contained(triangle, groups) {
                flags[i] = 1;
                return i as i32;
            }
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// 三角形→セット対応付け
// ---------------------------------------------------------------------------

/// 整数キーのハッシュ表（バケット数 37）。
pub struct IntKeyMap {
    buckets: Vec<Vec<(i32, i32)>>,
    /// 登録済み要素数
    pub count: usize,
}

impl IntKeyMap {
    pub fn new() -> Self {
        IntKeyMap {
            buckets: (0..37).map(|_| Vec::new()).collect(),
            count: 0,
        }
    }

    fn hash(&self, key: i32) -> usize {
        (key as u32 as usize) % self.buckets.len()
    }

    /// キーを登録する。同キーがあれば値を上書きする。
    pub fn insert_or_update(&mut self, key: i32, value: i32) {
        let index = self.hash(key);
        for entry in &mut self.buckets[index] {
            if entry.0 == key {
                entry.1 = value;
                return;
            }
        }
        self.buckets[index].push((key, value));
        self.count += 1;
    }

    /// キーを引く。あれば値を `value` へ書き込み true、無ければ false。
    pub fn get_at(&self, key: i32, value: &mut i32) -> bool {
        let index = self.hash(key);
        for entry in &self.buckets[index] {
            if entry.0 == key {
                *value = entry.1;
                return true;
            }
        }
        false
    }

    /// キーを引く。無ければ -1。
    pub fn lookup(&self, key: i32) -> i32 {
        let index = self.hash(key);
        for entry in &self.buckets[index] {
            if entry.0 == key {
                return entry.1;
            }
        }
        -1
    }
}

/// 三角形→セット対応表を構築する。
///
/// 手順: ボーン LOD セット構築 → `finalize_sets` によるセット後処理 →
/// 対応表の確保 → グループ ID がある場合はキー引きで、
/// 無い場合は包含判定で各三角形の所属セットを決める。
/// グループ ID 使用時、1 三角形の 3 頂点が全て異なるグループに属する
/// 場合は失敗 (false) を返す。未使用セットは詰めて除去され、
/// 対応表は新しい番号へ振り直される。
///
/// 戻り値: (成功フラグ, 対応表, セット数)。
/// セット数は成功時にだけ確定値へ更新される。失敗時は原典では
/// セット数へ何も代入されないため、呼び出し側が保持していた前回値
/// `previous_count` をそのまま返す（呼び出し側は戻り値を前回値として
/// 次回へ渡す）。
/// 対応表のうち所属が決まらなかった要素は原典では未初期化領域に
/// 残る。未初期化メモリは安全な Rust では表せないため、決して
/// 割り当てられない番兵値 i32::MIN で初期化して表す（-1 は退化
/// 三角形等へ実際に割り当てられる値なので区別する）。
pub fn build_triangle_set_mapping(
    geometry: &dyn TriangleGeometrySource,
    weights: &[VertexBoneWeights],
    sets: &mut BoneLodSetList,
    input: u32,
    finalize_sets: &mut dyn FnMut(u32, &mut BoneLodSetList),
    group_ids: Option<&[i32]>,
    previous_count: usize,
) -> (bool, Vec<i32>, usize) {
    let triangles = geometry.triangle_count() as usize;
    let remap_u32: Option<Vec<u32>> = group_ids.map(|ids| ids.iter().map(|&v| v as u32).collect());
    build_bone_lod_controller_sets(geometry, weights, sets, remap_u32.as_deref());
    finalize_sets(input, sets);
    let mut mapping = vec![i32::MIN; triangles];
    let set_count = sets.count();
    let mut used_flags = vec![0u8; set_count];

    if let Some(group_ids) = group_ids {
        let mut map = IntKeyMap::new();
        for k in 0..sets.count() {
            map.insert_or_update(sets.items[k].key as i32, k as i32);
        }
        for tri in 0..triangles {
            let indices = geometry.triangle(tri as u32);
            let mut found: i32 = -1;
            if group_ids[indices[0] as usize] == group_ids[indices[1] as usize]
                && group_ids[indices[1] as usize] == group_ids[indices[2] as usize]
                && group_ids[indices[0] as usize] == group_ids[indices[2] as usize]
            {
                map.get_at(group_ids[indices[0] as usize], &mut found);
                if found != -1 {
                    mapping[tri] = found;
                }
            } else {
                let a = group_ids[indices[0] as usize];
                let b = group_ids[indices[1] as usize];
                let c = group_ids[indices[2] as usize];
                let low_bc = if b < c { b } else { c };
                let mut low = if a < low_bc { a } else { low_bc };
                let high_bc = if b > c { b } else { c };
                let high = if a > high_bc { a } else { high_bc };
                if high > 100 {
                    low = high;
                }
                let selected = map.lookup(low);
                if selected != -1 {
                    mapping[tri] = selected;
                }
            }
            if group_ids[indices[0] as usize] != group_ids[indices[1] as usize]
                && group_ids[indices[1] as usize] != group_ids[indices[2] as usize]
                && group_ids[indices[0] as usize] != group_ids[indices[2] as usize]
            {
                // 失敗時は何も代入しない: セット数は前回値のまま、
                // 作業用フラグも解放されない（原典どおり）。
                return (false, mapping, previous_count);
            }
        }
    } else {
        for tri in 0..triangles {
            let indices = geometry.triangle(tri as u32);
            if triangle_is_degenerate(&indices) {
                mapping[tri] = -1;
            } else {
                let mut selected = find_matching_item(&sets.items, &indices, weights, &mut used_flags, 1);
                if selected < 0 {
                    selected = find_matching_item(&sets.items, &indices, weights, &mut used_flags, 0);
                }
                mapping[tri] = selected;
            }
        }
        let mut k = 0usize;
        while k < sets.count() {
            if used_flags[k] != 0 {
                k += 1;
            } else {
                let last = sets.items.len() - 1;
                sets.items.swap(k, last);
                sets.items.truncate(last);
                let old_index = sets.count() as i32;
                for tri in 0..triangles {
                    if mapping[tri] == old_index {
                        mapping[tri] = k as i32;
                    }
                }
            }
        }
    }
    let count = sets.count();
    (true, mapping, count)
}

// ---------------------------------------------------------------------------
// パーティションデータ充足
// ---------------------------------------------------------------------------

/// パーティション構築用の三角形集合ワークスペース（不透明）。
#[derive(Clone, Debug, Default)]
pub struct PartitionBuildSet {
    /// 作業用三角形 ID 列
    pub triangle_ids: Vec<u16>,
}

/// 三角形の分割・展開処理（パーティション充足から呼ばれる外部処理）。
pub trait PartitionSplitter {
    /// 三角形を分割し、旧→新の頂点リマップ表を返す。
    fn split_triangles(
        &mut self,
        partition: &mut SkinPartitionData,
        geometry: &dyn TriangleGeometrySource,
        set: &mut PartitionBuildSet,
    ) -> Vec<u16>;
    /// リマップ表を使って三角形列を展開する。
    fn expand_triangles(
        &mut self,
        partition: &mut SkinPartitionData,
        geometry: &dyn TriangleGeometrySource,
        set: &mut PartitionBuildSet,
        remap: &[u16],
    );
}

impl SkinPartitionData {
    /// ソースパレットと頂点グループからパーティションのデータを充足する。
    ///
    /// 手順: ボーン数 = max(ソースボーン数, 頂点あたりボーン数) を確定し
    /// パレットを埋める（不足分は 0）→ 三角形を分割・展開する →
    /// 重みモードではグループの重みを大きい順に並べ替えて
    /// パレット内インデックスと共に格納し、非重みモードでは
    /// ソースパレット順に重みを引き、必要なら 0 始まりのパレット
    /// インデックス列を生成する。
    ///
    /// 注: 三角形数の欄にはジオメトリの頂点数が入る（原典どおり）。
    #[allow(clippy::too_many_arguments)]
    pub fn populate_skin_data(
        &mut self,
        geometry: &dyn TriangleGeometrySource,
        source_palette: &[u16],
        build_set: &mut PartitionBuildSet,
        splitter: &mut dyn PartitionSplitter,
        groups: &[BoneWeightGroup],
        use_weights: bool,
        zero_palette: bool,
        bones_per_vertex: u8,
        total_bones: u32,
    ) {
        let mut n = source_palette.len() as i32;
        if n <= bones_per_vertex as i32 {
            n = bones_per_vertex as i32;
        }
        self.num_bones = n as u16;
        self.num_triangles = geometry.vertex_count();
        let mut bone_palette = Vec::with_capacity(self.num_bones as usize);
        for i in 0..self.num_bones as usize {
            bone_palette.push(if i < source_palette.len() {
                source_palette[i]
            } else {
                0
            });
        }
        self.bone_palette = Some(bone_palette);

        let remap = splitter.split_triangles(self, geometry, build_set);
        splitter.expand_triangles(self, geometry, build_set, &remap);
        drop(remap);

        if use_weights {
            self.num_weights_per_vertex = bones_per_vertex as u16;
            let count = self.num_weights_per_vertex as usize * self.num_vertices as usize;
            let mut vertex_weights = vec![0.0f32; count];
            let mut bone_indices = vec![0u8; count];
            // パレット内位置への逆引き表
            let mut table = vec![0u32; total_bones as usize];
            for i in 0..source_palette.len() {
                table[self.bone_palette.as_ref().unwrap()[i] as usize] = i as u32;
            }
            let wpv = self.num_weights_per_vertex as usize;
            let mut tmp_weights = vec![0.0f32; wpv];
            let mut tmp_indices = vec![0u8; wpv];
            let source_indices = self.source_vertex_indices.clone().unwrap_or_default();
            for s in 0..self.num_vertices as usize {
                let group = &groups[source_indices[s] as usize];
                let mut j = 0usize;
                while j < group.count() && j < wpv {
                    let item = &group.entries[j];
                    tmp_weights[j] = item.weight;
                    tmp_indices[j] = table[item.bone as usize] as u8;
                    j += 1;
                }
                while j < wpv {
                    tmp_weights[j] = 0.0;
                    tmp_indices[j] = 0;
                    j += 1;
                }
                // 重みの大きい順に取り出す（同点は先勝ち、取り出し済みは最小値で潰す）
                for k in 0..wpv {
                    let mut index = 0usize;
                    let mut best = tmp_weights[0];
                    for j in 1..wpv {
                        if tmp_weights[j] > best {
                            best = tmp_weights[j];
                            index = j;
                        }
                    }
                    vertex_weights[s * wpv + k] = tmp_weights[index];
                    bone_indices[s * wpv + k] = tmp_indices[index];
                    tmp_weights[index] = -3.4028234663852886e+38f32;
                }
            }
            self.vertex_weights = Some(vertex_weights);
            self.bone_indices = Some(bone_indices);
        } else {
            self.num_weights_per_vertex = self.num_bones;
            let count = self.num_bones as usize * self.num_vertices as usize;
            let mut vertex_weights = vec![0.0f32; count];
            let source_indices = self.source_vertex_indices.clone().unwrap_or_default();
            for s in 0..self.num_vertices as usize {
                let group = &groups[source_indices[s] as usize];
                let mut out = s * self.num_bones as usize;
                for j in 0..source_palette.len() {
                    let mut weight = 0.0f32;
                    for k in 0..group.count() {
                        if group.entries[k].bone == source_palette[j] as u32 {
                            weight = group.entries[k].weight;
                            break;
                        }
                    }
                    vertex_weights[out] = weight;
                    out += 1;
                }
                for _ in source_palette.len()..self.num_bones as usize {
                    vertex_weights[out] = 0.0;
                    out += 1;
                }
            }
            self.vertex_weights = Some(vertex_weights);
            if zero_palette {
                let mut bone_indices = vec![0u8; count];
                for s in 0..self.num_vertices as usize {
                    for j in 0..self.num_bones as usize {
                        bone_indices[s * self.num_bones as usize + j] = j as u8;
                    }
                }
                self.bone_indices = Some(bone_indices);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 重み削減
// ---------------------------------------------------------------------------

/// 重み削減がジオメトリへ要求するインターフェース。
pub trait WeightGeometrySource: TriangleGeometrySource {
    /// 頂点のソート順序表（順序表と逆引き表）を構築する。
    fn build_index_mappings(&self, sorted: bool) -> (Vec<u16>, Vec<u16>);
    /// 2 頂点を比較する。等しければ 0 を返す。
    fn compare_vertices(&self, first: u32, second: u32, use_weights: bool) -> i32;
}

/// u32 インデックス列（容量管理付き）。
struct UIntIndexList {
    data: Vec<u32>,
    count: usize,
}

impl UIntIndexList {
    fn new() -> Self {
        UIntIndexList {
            data: Vec::new(),
            count: 0,
        }
    }

    fn capacity(&self) -> usize {
        self.data.len()
    }

    fn resize(&mut self, size: usize) {
        if size != self.capacity() {
            let mut fresh = vec![0u32; size];
            let keep = self.count.min(size);
            fresh[..keep].copy_from_slice(&self.data[..keep]);
            self.data = fresh;
        }
    }

    fn add(&mut self, value: u32) {
        if self.count == self.capacity() {
            let next = if self.capacity() > 0 {
                self.capacity() * 2
            } else {
                1
            };
            self.resize(next);
        }
        self.data[self.count] = value;
        self.count += 1;
    }
}

/// 三角形あたり・頂点あたりのボーン重み数を上限以下へ削減する。
///
/// 三角形ごとに 3 頂点の重みをマージし、上限を超えたら最小重みの
/// ボーンを、同じボーン構成を持つ近傍頂点群から繰り返し取り除く
/// （空になるグループが出たら失敗として false を返す）。
/// 最後に頂点ごとの上限も適用し、重みを降順に並べ替えて正規化する。
pub fn reduce_group_weights(
    geometry: &dyn WeightGeometrySource,
    max_per_triangle: u8,
    max_per_vertex: u8,
    groups: &mut [BoneWeightGroup],
) -> bool {
    let vertices = geometry.vertex_count() as usize;
    let triangles = geometry.triangle_count();
    let mut map = WeightMap::initialize();
    let mut linked_vertices = UIntIndexList::new();
    let (order, reverse) = geometry.build_index_mappings(true);

    for triangle in 0..triangles {
        let indices = geometry.triangle(triangle);
        if indices[0] != indices[1] && indices[1] != indices[2] && indices[2] != indices[0] {
            merge_group_weights(&mut map, &indices, groups);
            let mut count = map.count;
            if count > max_per_triangle as usize {
                loop {
                    let mut position = map.begin();
                    let mut least = f32::MAX;
                    let mut remove = 0u32;
                    while let Some((bone, weight)) = map.next(&mut position) {
                        if weight < least {
                            least = weight;
                            remove = bone;
                        }
                    }

                    for corner in 0..3 {
                        let vertex = indices[corner] as usize;
                        linked_vertices.add(vertex as u32);
                        // 対象頂点のボーン並びを控える（借用の都合）
                        let target_bones: Vec<u32> =
                            groups[vertex].entries.iter().map(|e| e.bone).collect();
                        let mut before = reverse[vertex] as usize;
                        let mut center = before;
                        while before > 0
                            && geometry.compare_vertices(
                                order[before - 1] as u32,
                                vertex as u32,
                                true,
                            ) == 0
                        {
                            let other = order[before - 1] as usize;
                            if groups[other]
                                .entries
                                .iter()
                                .map(|e| e.bone)
                                .collect::<Vec<u32>>()
                                == target_bones
                                && groups[other].count() == target_bones.len()
                            {
                                linked_vertices.add(other as u32);
                            }
                            before -= 1;
                        }
                        while center < vertices - 1
                            && geometry.compare_vertices(
                                order[center + 1] as u32,
                                vertex as u32,
                                true,
                            ) == 0
                        {
                            let other = order[center + 1] as usize;
                            if groups[other]
                                .entries
                                .iter()
                                .map(|e| e.bone)
                                .collect::<Vec<u32>>()
                                == target_bones
                                && groups[other].count() == target_bones.len()
                            {
                                linked_vertices.add(other as u32);
                            }
                            center += 1;
                        }

                        for n in 0..linked_vertices.count {
                            let other = linked_vertices.data[n] as usize;
                            let group = &mut groups[other];
                            if group.remove_bone(remove) {
                                if group.count() == 0 {
                                    map.cleanup();
                                    return false;
                                }
                                group.normalize_weights();
                            }
                        }
                        linked_vertices.count = 0;
                    }
                    count -= 1;
                    if count == max_per_triangle as usize {
                        break;
                    }
                    map.remove_all();
                    merge_group_weights(&mut map, &indices, groups);
                }
            }
            map.remove_all();
        }
    }

    for corner in 0..vertices {
        let group = &mut groups[corner];
        if group.count() > max_per_vertex as usize {
            group
                .entries
                .sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(std::cmp::Ordering::Equal));
            group.entries.truncate(max_per_vertex as usize);
            group.normalize_weights();
        }
    }
    map.cleanup();
    true
}

// ---------------------------------------------------------------------------
// パーティション集合（ブロック全体）
// ---------------------------------------------------------------------------

/// スキンパーティション集合全体。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinPartitionSet {
    /// パーティション列
    pub partitions: Vec<SkinPartitionData>,
    /// 同一性判定用の種別 ID
    pub kind_id: u32,
}

impl SkinPartitionSet {
    /// 同種オブジェクトか（同一性判定の前段）。
    pub fn is_same_as(&self, other: &SkinPartitionSet) -> bool {
        self.kind_id == other.kind_id
    }

    /// もう一方と要素単位で一致するか: 同種でなければ false、
    /// パーティション数が違えば false、全パーティションが
    /// 要素一致すれば true。
    pub fn equals(&self, other: &SkinPartitionSet) -> bool {
        if !self.is_same_as(other) {
            return false;
        }
        if self.partitions.len() != other.partitions.len() {
            return false;
        }
        for i in 0..self.partitions.len() {
            if !self.partitions[i].partition_equals(&other.partitions[i]) {
                return false;
            }
        }
        true
    }

    /// ストリームから集合全体を読み込む（基底読み込みの後に
    /// パーティション数と各パーティションが続く）。
    pub fn load_binary<R: Read>(&mut self, reader: &mut R, stream_version: u32) -> io::Result<()> {
        let count = read_u32(reader)?;
        self.partitions.clear();
        for _ in 0..count {
            let mut partition = SkinPartitionData::default();
            partition.load_binary(reader, stream_version)?;
            self.partitions.push(partition);
        }
        Ok(())
    }

    /// ストリームへ集合全体を書き出す（パーティション数 + 各パーティション）。
    pub fn save_binary<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        write_u32(writer, self.partitions.len() as u32)?;
        for partition in &self.partitions {
            partition.write_to_stream(writer)?;
        }
        Ok(())
    }

    /// ビューア表示文字列を追加する: 基底分 → クラス名 →
    /// パーティションごとの「Partition <番号> = <ボーン数> bones」。
    pub fn get_viewer_strings(&self, strings: &mut Vec<String>, base_strings: &[String]) {
        strings.extend(base_strings.iter().cloned());
        strings.push("NiSkinPartition".to_string());
        for i in 0..self.partitions.len() {
            strings.push(format!(
                "Partition {} = {} bones",
                i, self.partitions[i].num_bones
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// その他このモジュールに属する実行時オブジェクト
// ---------------------------------------------------------------------------

/// ソート用アキュムレータ（ソートカメラを保持する）。
#[derive(Clone, Debug, Default)]
pub struct SortingAccumulator {
    /// 蓄積カメラ（不透明 ID、無ければ None）
    pub accumulation_camera: Option<usize>,
}

impl SortingAccumulator {
    /// ソートカメラを設定する。
    pub fn set_sorting_camera(&mut self, camera: Option<usize>) {
        self.accumulation_camera = camera;
    }
}

/// 参照カウント付きメモリブロック。
#[derive(Clone, Debug, Default)]
pub struct RefCountedBlock {
    /// 参照カウント
    pub ref_count: i32,
    /// 解放関数へ渡された引数（呼ばれた場合のみ）
    pub release_argument: Option<i32>,
    /// メモリ管理側で解放されたか
    pub deallocated: bool,
}

/// レンダラ登録先（登録解除コールの記録）。
#[derive(Clone, Debug, Default)]
pub struct RendererRegistry {
    /// 登録解除されたオブジェクト ID 列
    pub unregistered: Vec<usize>,
}

/// レンダラへ登録される参照オブジェクト。
/// 破棄時はレンダラ登録を解除し、保持ブロックを解放する。
#[derive(Clone, Debug, Default)]
pub struct RendererRegisteredObject {
    /// オブジェクト ID
    pub object_id: usize,
    /// 保持する参照カウント付きブロック
    pub owned_block: Option<RefCountedBlock>,
    /// 基底の破棄が完了したか
    pub base_destroyed: bool,
}

impl RendererRegisteredObject {
    /// 破棄処理: レンダラがあれば登録解除コールを発行し、
    /// 保持ブロックがあれば（参照カウントが残っていれば引数 3 で
    /// 解放関数を呼び、無ければメモリ管理側で解放する）、
    /// 最後に基底を破棄する。
    pub fn destroy(&mut self, renderer: Option<&mut RendererRegistry>) {
        if let Some(registry) = renderer {
            registry.unregistered.push(self.object_id);
        }
        if let Some(block) = &mut self.owned_block {
            if block.ref_count != 0 {
                block.release_argument = Some(3);
            } else {
                block.deallocated = true;
            }
        }
        self.base_destroyed = true;
    }
}

/// 13 ワードの変換ペイロードを持つ初期化オブジェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransformHolderObject {
    /// 変換ペイロード（13 ワード）
    pub payload: [i32; 13],
    /// 第 1 引数の格納先
    pub stored_first: i32,
    /// 第 2 引数の格納先
    pub stored_second: i32,
    /// 初期化で 0 に戻されるフィールド
    pub cleared_field: i32,
    /// 後段初期化へ渡された引数（呼ばれた場合のみ）
    pub post_init_argument: Option<i32>,
}

impl TransformHolderObject {
    /// データから初期化する: 基底初期化 → クリア対象を 0 →
    /// ペイロードをコピー → 第 2 引数・第 1 引数の順に格納 →
    /// 後段初期化を第 4 引数で呼ぶ。
    pub fn init_from_data(
        &mut self,
        first: i32,
        second: i32,
        data: &[i32; 13],
        post_init: i32,
    ) -> &mut Self {
        self.cleared_field = 0;
        self.payload = *data;
        self.stored_second = second;
        self.stored_first = first;
        self.post_init_argument = Some(post_init);
        self
    }
}

/// 3 ワードの値オブジェクト（生成時に全て 0 で初期化される）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartitionKeyTriple {
    /// 第 1 ワード
    pub first: i32,
    /// 第 2 ワード
    pub second: i32,
    /// 第 3 ワード
    pub third: i32,
}

impl PartitionKeyTriple {
    pub fn new() -> Self {
        PartitionKeyTriple {
            first: 0,
            second: 0,
            third: 0,
        }
    }
}

/// パーティション関連の共有静的データ。実体は方向性ライトの
/// 実行時型情報レコードで、名前と親レコードへの参照を持つ。
pub type SkinPartitionSharedData = RuntimeTypeRecord;

/// 共有静的データへの参照を返す。
pub fn skin_partition_shared_data() -> &'static SkinPartitionSharedData {
    &crate::DIRECTIONAL_LIGHT_RUNTIME_TYPE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_data_record_carries_directional_light_name_and_parent_chain() {
        let record = skin_partition_shared_data();
        assert_eq!(record.name, "NiDirectionalLight");
        let light = record.parent.expect("parent record");
        assert_eq!(light.name, "NiLight");
        let effect = light.parent.expect("parent record");
        assert_eq!(effect.name, "NiDynamicEffect");
        let av_object = effect.parent.expect("parent record");
        assert_eq!(av_object.name, "NiAVObject");
        let object_net = av_object.parent.expect("parent record");
        assert_eq!(object_net.name, "NiObjectNET");
        let object = object_net.parent.expect("parent record");
        assert_eq!(object.name, "NiObject");
        assert!(object.parent.is_none());
    }

    #[test]
    fn set_size_copies_old_capacity_pairs_and_keeps_capacity() {
        let mut array = WeightedPairArray::new();
        array.buffer = vec![
            BoneWeightEntry { bone: 1, weight: 0.5 },
            BoneWeightEntry { bone: 2, weight: 0.25 },
            BoneWeightEntry { bone: 3, weight: 0.125 },
        ];
        array.item_count = 1;
        array.capacity = 3;
        array.set_size(2);
        assert_eq!(array.item_count, 2);
        assert_eq!(array.buffer_capacity(), 3);
        assert_eq!(array.buffer.len(), 2);
        assert_eq!(array.buffer[0], BoneWeightEntry { bone: 1, weight: 0.5 });
        assert_eq!(array.buffer[1], BoneWeightEntry { bone: 2, weight: 0.25 });
        // 2 回目も容量は据え置きで、コピー範囲は容量で決まる。
        array.set_size(1);
        assert_eq!(array.item_count, 1);
        assert_eq!(array.buffer_capacity(), 3);
        assert_eq!(array.buffer[0], BoneWeightEntry { bone: 1, weight: 0.5 });
    }

    #[test]
    fn set_size_with_same_count_does_nothing() {
        let mut array = WeightedPairArray::new();
        array.buffer = vec![BoneWeightEntry { bone: 7, weight: 1.0 }];
        array.item_count = 1;
        array.capacity = 1;
        array.set_size(1);
        assert_eq!(array.buffer.len(), 1);
        assert_eq!(array.buffer[0].bone, 7);
        assert_eq!(array.buffer_capacity(), 1);
    }
}
