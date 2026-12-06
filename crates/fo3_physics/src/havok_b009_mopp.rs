//! B009 バンドル（MOPP 構築・機械まわり）の下書き移植。
//!
//! 区間の範囲集計、キャッシュ済み範囲の集計、グリッドセルの
//! 初期化、球クエリ用 MOPP 状態の構築を収める。

/// 区間項目（軸方向の最小・最大）。
#[derive(Clone, Copy, Debug, Default)]
pub struct IntervalEntry {
    /// 区間の下限。
    pub low: f32,
    /// 区間の上限。
    pub high: f32,
}

/// 区間集合の範囲を集計する。
///
/// 先頭項目の範囲を取り出して全体の最小・最大の初期値とし、
/// 残りの項目は範囲を取り出して項目へ書き戻しながら最小・最大を
/// 更新する。出力先への書き込みは 2 件目以降の各反復で行う
/// （1 件だけの場合は出力先に触れない）。範囲の取得は継ぎ目として
/// 受け取る。
pub fn interval_set_compute_ranges(
    entries: &mut [IntervalEntry],
    axis: i32,
    get_range: impl Fn(usize, i32) -> (f32, f32),
    out_min: &mut f32,
    out_max: &mut f32,
) {
    let (low, high) = get_range(0, axis);
    entries[0].low = low;
    entries[0].high = high;
    let mut minimum = low;
    let mut maximum = high;
    for index in 1..entries.len() {
        let (low, high) = get_range(index, axis);
        entries[index].low = low;
        entries[index].high = high;
        minimum = if minimum < low { minimum } else { low };
        maximum = if maximum > high { maximum } else { high };
        *out_min = minimum;
        *out_max = maximum;
    }
}

/// キャッシュ済み範囲の並びから全体の最小・最大を集計する。
///
/// 先頭項目の範囲を初期値とし、残りは「現在の最小より小さく
/// なければ採用」「現在の最大より大きくなければ採用」という
/// 形で更新する。出力先への書き込みは各反復で行う。
pub fn cached_range_mediator_compute(
    node_ranges: &[Vec<IntervalEntry>],
    list_indices: &[usize],
    range_index: usize,
    out_min: &mut f32,
    out_max: &mut f32,
) {
    let first = &node_ranges[list_indices[0]][range_index];
    let mut minimum = first.low;
    let mut maximum = first.high;
    for &list_index in &list_indices[1..] {
        let entry = &node_ranges[list_index][range_index];
        if !(minimum < entry.low) {
            minimum = entry.low;
        }
        if !(maximum > entry.high) {
            maximum = entry.high;
        }
        *out_min = minimum;
        *out_max = maximum;
    }
}

/// 浮動小数点数を整数へ変換する（0 方向への切り捨て）。
fn float_to_int(value: f32) -> i32 {
    value as i32
}

/// MOPP グリッドの元データ（尺度、各軸の原点、コード）。
#[derive(Clone, Debug)]
pub struct MoppGridSource {
    /// 座標からグリッド単位への尺度。
    pub scale: f32,
    /// X 軸の原点。
    pub origin_x: f32,
    /// Y 軸の原点。
    pub origin_y: f32,
    /// Z 軸の原点。
    pub origin_z: f32,
    /// MOPP コード列。
    pub code: Vec<u8>,
}

/// グリッド境界（各軸の最小・最大座標）。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppGridBounds {
    /// X 軸の最小。
    pub min_x: f32,
    /// X 軸の最大。
    pub max_x: f32,
    /// Y 軸の最小。
    pub min_y: f32,
    /// Y 軸の最大。
    pub max_y: f32,
    /// Z 軸の最小。
    pub min_z: f32,
    /// Z 軸の最大。
    pub max_z: f32,
}

/// グリッドセルから作るクエリ局所状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppGridQuery {
    /// X 軸最大セルの上位半分＋1。
    pub max_x_cell_high_plus_one: i32,
    /// Y 軸最大セルの上位半分＋1。
    pub max_y_cell_high_plus_one: i32,
    /// Z 軸最大セルの上位半分＋1。
    pub max_z_cell_high_plus_one: i32,
    /// X 軸最小セルの上位半分。
    pub min_x_cell_high: i32,
    /// Y 軸最小セルの上位半分。
    pub min_y_cell_high: i32,
    /// Z 軸最小セルの上位半分。
    pub min_z_cell_high: i32,
}

/// MOPP グリッドセル。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppGridCell {
    /// 最小セル（X）。
    pub min_x: i32,
    /// 最大セル（X）。
    pub max_x: i32,
    /// 最小セル（Y）。
    pub min_y: i32,
    /// 最大セル（Y）。
    pub max_y: i32,
    /// 最小セル（Z）。
    pub min_z: i32,
    /// 最大セル（Z）。
    pub max_z: i32,
    /// 終端マスク（コード先頭が 13 のとき -1、それ以外は 0）。
    pub terminal_mask: i32,
}

/// グリッドセルを初期化し、クエリを実行する。
///
/// 各軸について (境界－原点)×尺度 を整数化し、最小側は 1 を引き、
/// 最大側は 1 を足す。局所状態は各セルの上位半分から組み立て、
/// 残りの欄は 0 にする。コード先頭バイトが 13 かどうかで終端
/// マスクを決める。クエリ実行自体は継ぎ目として受け取る。
pub fn mopp_grid_cell_initialize(
    cell: &mut MoppGridCell,
    source: &MoppGridSource,
    bounds: &MoppGridBounds,
    execute: impl FnOnce(&MoppGridQuery, &[u8], i32),
) {
    let scale = source.scale;
    cell.min_x = float_to_int((bounds.min_x - source.origin_x) * scale) - 1;
    cell.max_x = float_to_int((bounds.max_x - source.origin_x) * scale) + 1;
    cell.min_y = float_to_int((bounds.min_y - source.origin_y) * scale) - 1;
    cell.max_y = float_to_int((bounds.max_y - source.origin_y) * scale) + 1;
    cell.min_z = float_to_int((bounds.min_z - source.origin_z) * scale) - 1;
    cell.max_z = float_to_int((bounds.max_z - source.origin_z) * scale) + 1;
    let query = MoppGridQuery {
        max_x_cell_high_plus_one: (cell.max_x >> 16) + 1,
        max_y_cell_high_plus_one: (cell.max_y >> 16) + 1,
        max_z_cell_high_plus_one: (cell.max_z >> 16) + 1,
        min_x_cell_high: cell.min_x >> 16,
        min_y_cell_high: cell.min_y >> 16,
        min_z_cell_high: cell.min_z >> 16,
    };
    cell.terminal_mask = if source.code[0] != 13 { 0 } else { -1 };
    execute(&query, &source.code, 0);
}

/// 球クエリ用 MOPP 状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppSphereQueryState {
    /// 各軸のグリッド位置（上位半分）。
    pub axis: [i32; 3],
    /// 半径（グリッド単位、上位半分＋1）。
    pub radius: i32,
    /// 原点（常に 0）。
    pub origin: [i32; 3],
    /// ずれ量（常に 0）。
    pub offset: i32,
    /// シフト量（常に 16）。
    pub shift: i32,
    /// プロパティ（先頭は 0）。
    pub properties: [i32; 1],
}

/// 球クエリ用 MOPP 状態を構築して機械へ渡す。
///
/// 各軸は (位置－原点)×尺度 を整数化して 1 を引き、半径は
/// 整数化して 2 を足す。状態へは上位半分を取り、半径はさらに
/// 1 を足す。機械の実行は継ぎ目として受け取る。
pub fn mopp_sphere_machine_setup(
    code_offsets: [f32; 3],
    code_scale: f32,
    sphere_position: [f32; 3],
    sphere_radius: f32,
    run: impl FnOnce(&MoppSphereQueryState),
) {
    let mut axis = [0i32; 3];
    for component in 0..3 {
        axis[component] = float_to_int((sphere_position[component] - code_offsets[component]) * code_scale) - 1;
    }
    let radius = float_to_int(sphere_radius * code_scale) + 2;
    let mut state = MoppSphereQueryState::default();
    for component in 0..3 {
        state.axis[component] = axis[component] >> 16;
    }
    state.radius = (radius >> 16) + 1;
    state.origin = [0, 0, 0];
    state.offset = 0;
    state.shift = 16;
    state.properties[0] = 0;
    run(&state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_ranges_track_min_max() {
        let mut entries = vec![IntervalEntry::default(); 3];
        let ranges = [(2.0f32, 5.0f32), (1.0, 4.0), (3.0, 9.0)];
        let (mut out_min, mut out_max) = (0.0f32, 0.0f32);
        interval_set_compute_ranges(&mut entries, 0, |index, _axis| ranges[index], &mut out_min, &mut out_max);
        assert_eq!(out_min, 1.0);
        assert_eq!(out_max, 9.0);
        assert_eq!(entries[1].low, 1.0);
    }

    #[test]
    fn cached_ranges_track_min_max() {
        let node_ranges = vec![
            vec![IntervalEntry { low: 2.0, high: 5.0 }],
            vec![IntervalEntry { low: 1.0, high: 4.0 }],
            vec![IntervalEntry { low: 3.0, high: 9.0 }],
        ];
        let (mut out_min, mut out_max) = (0.0f32, 0.0f32);
        cached_range_mediator_compute(&node_ranges, &[0, 1, 2], 0, &mut out_min, &mut out_max);
        assert_eq!(out_min, 1.0);
        assert_eq!(out_max, 9.0);
    }

    #[test]
    fn grid_cell_computes_cells_and_mask() {
        let source = MoppGridSource {
            scale: 2.0,
            origin_x: 0.0,
            origin_y: 0.0,
            origin_z: 0.0,
            code: vec![13, 0, 0],
        };
        let bounds = MoppGridBounds { min_x: 0.6, max_x: 1.6, min_y: 0.0, max_y: 0.0, min_z: 0.0, max_z: 0.0 };
        let mut cell = MoppGridCell::default();
        let mut seen_query = None;
        mopp_grid_cell_initialize(&mut cell, &source, &bounds, |query, _code, _offset| {
            seen_query = Some(*query);
        });
        // (0.6*2)=1.2 → 1、最小は 1-1=0。(1.6*2)=3.2 → 3、最大は 3+1=4。
        assert_eq!(cell.min_x, 0);
        assert_eq!(cell.max_x, 4);
        assert_eq!(cell.terminal_mask, -1);
        assert_eq!(seen_query.unwrap().max_x_cell_high_plus_one, 1);
    }

    #[test]
    fn sphere_setup_shifts_axis() {
        let mut seen = None;
        mopp_sphere_machine_setup([0.0, 0.0, 0.0], 2.0, [3.0, 0.0, 0.0], 1.0, |state| {
            seen = Some(*state);
        });
        let state = seen.unwrap();
        // (3*2)=6 → 6-1=5、上位半分は 0。半径は (1*2)+2=4 → 上位 0 +1 = 1。
        assert_eq!(state.axis[0], 0);
        assert_eq!(state.radius, 1);
        assert_eq!(state.shift, 16);
    }
}
