//! 距離 LOD データ: 距離区間の保持・ワールド換算・区間選択。
//!
//! 根拠: 台帳要素トレース（距離 LOD データ本体ファイルの各行）。
//! 基底 LOD データの読み込みと複写メンバは名前つきシームとして明示する。

use crate::{NiBound, NiTransform, Vec3};

/// LOD 区間（近端・遠端とそのワールド換算値、計 16 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LodRange {
    /// 近端距離。
    pub near: f32,
    /// 遠端距離。
    pub far: f32,
    /// ワールド換算した近端（near × ワールドスケール）。
    pub world_third: f32,
    /// ワールド換算した遠端（far × ワールドスケール）。
    pub world_fourth: f32,
}

/// 距離 LOD データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangeLodData {
    /// 中心点。
    pub center: Vec3,
    /// ワールド中心点。
    pub world_center: Vec3,
    /// 区間の列。
    pub ranges: Vec<LodRange>,
}

impl RangeLodData {
    /// 構築: 中心は原点、区間数は 0、区間配列はなし。
    pub fn new() -> Self {
        RangeLodData::default()
    }

    /// 等価判定: 区間数が違えば false、各区間の近端・遠端を順に比較する。
    pub fn equals(&self, other: &RangeLodData) -> bool {
        if self.ranges.len() != other.ranges.len() {
            return false;
        }
        for i in 0..self.ranges.len() {
            if other.ranges[i].near != self.ranges[i].near {
                return false;
            }
            if other.ranges[i].far != self.ranges[i].far {
                return false;
            }
        }
        true
    }

    /// ワールド換算: ワールド中心と各区間のワールド値を対象の変換から計算する。
    pub fn update_world(&mut self, world: &NiTransform) {
        self.world_center = world.rotation * (self.center * world.scale) + world.translation;
        for range in self.ranges.iter_mut() {
            range.world_third = range.near * world.scale;
            range.world_fourth = range.far * world.scale;
        }
    }

    /// 区間数を設定する: 0 なら配列を解放し、そうでなければ新しい配列へ
    /// 旧要素を小さい方の個数だけコピーする。
    pub fn set_range_count(&mut self, count: usize) {
        if count != self.ranges.len() {
            if count == 0 {
                self.ranges = Vec::new();
                return;
            }
            let mut new_ranges = vec![LodRange::default(); count];
            let copy = self.ranges.len().min(count);
            new_ranges[..copy].copy_from_slice(&self.ranges[..copy]);
            self.ranges = new_ranges;
        }
    }

    /// 視点に対する区間番号を探す: 中心との差を視方向へ射影した距離が
    /// 区間 [near, far) に入る最初の区間を返し、なければ -1。
    pub fn find_range_index(&self, view: &RangeLodView) -> i32 {
        let offset = [
            self.world_center.x - view.position.x,
            self.world_center.y - view.position.y,
            self.world_center.z - view.position.z,
        ];
        let mut distance = view.direction[1] * offset[1]
            + view.direction[0] * offset[0]
            + view.direction[2] * offset[2];
        distance *= view.distance_factor;
        distance = distance.abs();
        for (i, range) in self.ranges.iter().enumerate() {
            if !(range.near <= distance) {
                continue;
            }
            if range.far > distance {
                return i as i32;
            }
        }
        -1
    }

    /// ランクに対する区間選択: ランクを [0, 区間数-1] に丸め、near が
    /// 昇順になるよう rank+1 回の最小値走査で選ぶ。
    pub fn select_lod_range(&self, rank: i32) -> i32 {
        let mut rank = rank;
        if rank <= 0 {
            rank = 0;
        }
        let count = self.ranges.len() as i32;
        rank = if rank < count - 1 { rank } else { count - 1 };
        let mut threshold = -f32::MAX;
        let mut selected = -1;
        for _step in 0..=rank {
            let mut nearest = f32::MAX;
            for index in 0..count {
                let near = self.ranges[index as usize].near;
                if near > threshold && near <= nearest {
                    threshold = near;
                    selected = index;
                    nearest = near;
                }
            }
        }
        selected
    }

    /// 複写先へ写す: 中心とワールド中心を写し、区間数を合わせて中身を写す。
    pub fn copy_to(&self, dest: &mut RangeLodData) {
        dest.center = self.center;
        dest.world_center = self.world_center;
        dest.set_range_count(self.ranges.len());
        dest.ranges.copy_from_slice(&self.ranges);
    }

    /// 複製を作る（生成経路）: 新規構築の後に中心と区間だけを写す。
    /// ワールド中心は写さない。
    pub fn clone_via_create(&self) -> RangeLodData {
        let mut data = RangeLodData::new();
        data.center = self.center;
        data.set_range_count(self.ranges.len());
        data.ranges.copy_from_slice(&self.ranges);
        data
    }

    /// 複製を作る（複写メンバ経路）: 新規構築して全メンバを複写する。
    pub fn create_clone(&self) -> RangeLodData {
        let mut data = RangeLodData::new();
        self.copy_to(&mut data);
        data
    }

    /// 読み込み: 基底読み込み（名前つきシーム、中心を読む）の後、
    /// ワールド中心・区間数・各区間の近端と遠端を読む。
    pub fn load_binary(&mut self, cursor: &mut &[u8]) -> bool {
        let Some(center) = read_point3(cursor) else { return false };
        self.center = center;
        let Some(world_center) = read_point3(cursor) else { return false };
        self.world_center = world_center;
        let Some(count) = read_u32(cursor) else { return false };
        self.set_range_count(count as usize);
        for i in 0..count as usize {
            let Some(near) = read_f32(cursor) else { return false };
            let Some(far) = read_f32(cursor) else { return false };
            self.ranges[i].near = near;
            self.ranges[i].far = far;
        }
        true
    }

    /// 表示用文字列の列: クラス名・中心・ワールド中心・各区間の整形文字列。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = vec![
            "NiRangeLODData".to_string(),
            format!("m_kCenter = ({}, {}, {})", self.center.x, self.center.y, self.center.z),
            format!(
                "m_kWorldCenter = ({}, {}, {})",
                self.world_center.x, self.world_center.y, self.world_center.z
            ),
        ];
        for (i, range) in self.ranges.iter().enumerate() {
            out.push(format!(
                "range[{}] = {}   {}",
                i,
                crate::b047_quaternion::g_format(range.near),
                crate::b047_quaternion::g_format(range.far)
            ));
        }
        out
    }
}

/// 区間探索に使う視点情報（位置・視方向・距離係数）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangeLodView {
    /// 視点位置。
    pub position: Vec3,
    /// 視方向ベクトル。
    pub direction: [f32; 3],
    /// 距離への乗算係数。
    pub distance_factor: f32,
}

/// 時刻つき浮動キー列（色つき）の保存データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedFloatKeys {
    /// 色（3 成分）。
    pub color: [f32; 3],
    /// (時刻, 値) のキー列。
    pub keys: Vec<(f32, f32)>,
}

/// 書き出しイベント（保存順序の検証用）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StreamWrite {
    /// 基底の保存（名前つきシーム）。
    BaseSave,
    /// 色の保存。
    Color([f32; 3]),
    /// 32 ビット値。
    U32(u32),
    /// 単精度値。
    F32(f32),
}

impl TimedFloatKeys {
    /// 書き出し: 基底保存・色保存の後、キー数と各キーの時刻と値を書く。
    pub fn save_binary(&self, out: &mut Vec<StreamWrite>) {
        out.push(StreamWrite::BaseSave);
        out.push(StreamWrite::Color(self.color));
        out.push(StreamWrite::U32(self.keys.len() as u32));
        for (time, value) in &self.keys {
            out.push(StreamWrite::F32(*time));
            out.push(StreamWrite::F32(*value));
        }
    }
}

/// バイト列から f32 を 1 つ読む。
pub fn read_f32(cursor: &mut &[u8]) -> Option<f32> {
    if cursor.len() < 4 {
        return None;
    }
    let value = f32::from_le_bytes([cursor[0], cursor[1], cursor[2], cursor[3]]);
    *cursor = &cursor[4..];
    Some(value)
}

/// バイト列から u32 を 1 つ読む。
pub fn read_u32(cursor: &mut &[u8]) -> Option<u32> {
    if cursor.len() < 4 {
        return None;
    }
    let value = u32::from_le_bytes([cursor[0], cursor[1], cursor[2], cursor[3]]);
    *cursor = &cursor[4..];
    Some(value)
}

/// バイト列から i32 を 1 つ読む。
pub fn read_i32(cursor: &mut &[u8]) -> Option<i32> {
    read_u32(cursor).map(|v| v as i32)
}

/// バイト列から点（3 つの f32）を読む。
pub fn read_point3(cursor: &mut &[u8]) -> Option<Vec3> {
    let x = read_f32(cursor)?;
    let y = read_f32(cursor)?;
    let z = read_f32(cursor)?;
    Some(Vec3::new(x, y, z))
}

/// バイト列からバウンド（中心 3 つと半径）を読む。
pub fn read_bound(cursor: &mut &[u8]) -> Option<NiBound> {
    let center = read_point3(cursor)?;
    let radius = read_f32(cursor)?;
    Some(NiBound { center, radius })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RangeLodData {
        let mut data = RangeLodData::new();
        data.set_range_count(3);
        data.ranges[0] = LodRange { near: 0.0, far: 10.0, ..Default::default() };
        data.ranges[1] = LodRange { near: 10.0, far: 50.0, ..Default::default() };
        data.ranges[2] = LodRange { near: 50.0, far: 200.0, ..Default::default() };
        data
    }

    #[test]
    fn new_is_empty() {
        let data = RangeLodData::new();
        assert_eq!(data.center, Vec3::ZERO);
        assert!(data.ranges.is_empty());
    }

    #[test]
    fn set_range_count_zero_clears() {
        let mut data = sample();
        data.set_range_count(0);
        assert!(data.ranges.is_empty());
    }

    #[test]
    fn set_range_count_preserves_prefix() {
        let mut data = sample();
        data.set_range_count(2);
        assert_eq!(data.ranges.len(), 2);
        assert_eq!(data.ranges[1].far, 50.0);
    }

    #[test]
    fn equals_checks_ranges() {
        let a = sample();
        let mut b = sample();
        assert!(a.equals(&b));
        b.ranges[1].far = 51.0;
        assert!(!a.equals(&b));
    }

    #[test]
    fn update_world_scales_ranges() {
        let mut data = sample();
        data.center = Vec3::new(1.0, 0.0, 0.0);
        let world = NiTransform { rotation: crate::Mat3::IDENTITY, translation: Vec3::ZERO, scale: 2.0 };
        data.update_world(&world);
        assert_eq!(data.world_center, Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(data.ranges[1].world_third, 20.0);
        assert_eq!(data.ranges[1].world_fourth, 100.0);
    }

    #[test]
    fn find_range_index_by_distance() {
        let mut data = sample();
        data.world_center = Vec3::ZERO;
        let view = RangeLodView { position: Vec3::new(0.0, 0.0, -30.0), direction: [0.0, 0.0, 1.0], distance_factor: 1.0 };
        assert_eq!(data.find_range_index(&view), 1);
        let view_far = RangeLodView { position: Vec3::new(0.0, 0.0, -500.0), ..view };
        assert_eq!(data.find_range_index(&view_far), -1);
    }

    #[test]
    fn select_lod_range_picks_nth_smallest_near() {
        let data = sample();
        assert_eq!(data.select_lod_range(0), 0);
        assert_eq!(data.select_lod_range(1), 1);
        assert_eq!(data.select_lod_range(99), 2);
    }

    #[test]
    fn clone_via_create_skips_world_center() {
        let mut data = sample();
        data.world_center = Vec3::new(5.0, 5.0, 5.0);
        let clone = data.clone_via_create();
        assert_eq!(clone.world_center, Vec3::ZERO);
        assert_eq!(clone.ranges.len(), 3);
        let clone2 = data.create_clone();
        assert_eq!(clone2.world_center, Vec3::new(5.0, 5.0, 5.0));
    }

    #[test]
    fn timed_float_keys_save_order() {
        let data = TimedFloatKeys { color: [1.0, 0.5, 0.25], keys: vec![(0.0, 2.0)] };
        let mut out = Vec::new();
        data.save_binary(&mut out);
        assert_eq!(out[0], StreamWrite::BaseSave);
        assert_eq!(out[1], StreamWrite::Color([1.0, 0.5, 0.25]));
        assert_eq!(out[2], StreamWrite::U32(1));
        assert_eq!(out[3], StreamWrite::F32(0.0));
        assert_eq!(out[4], StreamWrite::F32(2.0));
    }
}
