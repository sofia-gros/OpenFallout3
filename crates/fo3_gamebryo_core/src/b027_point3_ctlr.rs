//! float 配列データ参照の 3成分点コントローラと、頂点レンダラの下書き。
//!
//! コントローラ: インデックスから 3 値を読んで点を作り送出シンクへ渡す、
//! 生成・複製・破棄、補間器の更新結果をデータの 3 値へ書き戻す更新、
//! ストリーム読み込み。
//! 頂点レンダラは部分着地: レイアウト計算・バッファ確保・ロックは
//! シームとし、位置/法線/色/UV の複写ループと重み検証を中核として実装する。

use crate::b027_anim_common::Point3;

/// 頂点ソースのモデル（位置・法線・色・UV 集合）。
#[derive(Clone, Debug, Default)]
pub struct VertexSource {
    /// 頂点位置。
    pub positions: Vec<Point3>,
    /// 頂点法線。
    pub normals: Vec<Point3>,
    /// 頂点色 (r, g, b, a)。
    pub colors: Vec<[f32; 4]>,
    /// UV 集合（集合ごとに頂点ごとの (u, v)）。
    pub uv_sets: Vec<Vec<[f32; 2]>>,
    /// テクスチャ集合を持つかどうかのフラグ bit0。
    pub has_texture: bool,
}

/// 頂点データのモデル（インデックス・属性・成分數）。
#[derive(Clone, Debug, Default)]
pub struct VertexData {
    /// 成分数。
    pub component_count: u16,
    /// 頂点数。
    pub vertex_count: u32,
    /// インデックス列。
    pub indices: Vec<u32>,
    /// 頂点属性（頂点ごとに component_count 件）。
    pub attributes: Vec<f32>,
}

/// レイアウト計算シームの結果。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VertexLayout {
    /// 書き込む頂点数。
    pub vertex_count: u32,
    /// ストライド。
    pub stride: usize,
    /// 位置オフセット。
    pub position_offset: usize,
    /// 属性オフセット。
    pub attribute_offset: usize,
    /// 法線オフセット。
    pub normal_offset: usize,
    /// 色オフセット。
    pub color_offset: usize,
    /// テクスチャオフセット。
    pub tex_offset: usize,
}

/// 頂点書き込みの中核トレース（部分着地）。
///
/// テクスチャ集合数は上限シーム値で切り、レイアウトシームで各オフセットを
/// 得て、ロック済みバッファ（シーム）へ: 位置（フラグ 1）→属性（重み合計
/// の検証つき。合計との差の絶対値が 1e-5 超なら警告文シーム）→法線
/// （フラグ 2）→色（フラグ 4、ARGB パック）→UV（フラグ 8、集合ごとに
/// ストライドずつ進む）の順に書き込む。
#[allow(clippy::too_many_arguments)]
pub fn render_vertices_core(
    source: &VertexSource,
    data: &VertexData,
    flags: u32,
    max_texture_sets: u32,
    layout: &VertexLayout,
    buffer: &mut [u8],
    warn: &mut dyn FnMut(String),
) {
    let texture_set_count = if source.has_texture {
        (source.uv_sets.len() as u32).min(max_texture_sets)
    } else {
        0
    };
    let num_vertices = data.vertex_count as u16;
    let stride = layout.stride;
    let write_point = |buffer: &mut [u8], offset: usize, point: Point3| {
        for (i, c) in point.iter().enumerate() {
            buffer[offset + i * 4..offset + i * 4 + 4].copy_from_slice(&c.to_le_bytes());
        }
    };
    if !source.positions.is_empty() && flags & 1 != 0 {
        let mut dst = layout.position_offset;
        for i in 0..num_vertices {
            let k = data.indices[i as usize] as usize;
            write_point(buffer, dst, source.positions[k]);
            dst += stride;
        }
    }
    // 属性: 重み合計の検証をしながら書き込む（最後の成分は対象外で、
    // 成分数が 3 または 1 のときだけ最後の成分も書く）。
    {
        let mut target = layout.attribute_offset;
        let mut attrib = 0usize;
        for i in 0..num_vertices {
            let mut sum = 1.0f32;
            for j in 0..data.component_count {
                sum -= data.attributes[attrib + j as usize];
            }
            let magnitude = sum.abs();
            if magnitude > 1e-5 {
                warn(format!(
                    "ILLEGAL WEIGHTS! Vertex {:4} - Weight Sum {:8.5} ({:8.5})\n",
                    i,
                    1.0 - sum as f64,
                    sum as f64
                ));
            }
            let limit = data.component_count.saturating_sub(1);
            let mut c = 0u16;
            while c < limit {
                buffer[target + c as usize * 4..target + c as usize * 4 + 4]
                    .copy_from_slice(&data.attributes[attrib + c as usize].to_le_bytes());
                c += 1;
            }
            if data.component_count == 3 || data.component_count == 1 {
                buffer[target + c as usize * 4..target + c as usize * 4 + 4]
                    .copy_from_slice(&data.attributes[attrib + c as usize].to_le_bytes());
            }
            target += stride;
            attrib += data.component_count as usize;
        }
    }
    if !source.normals.is_empty() && flags & 2 != 0 {
        let mut dst = layout.normal_offset;
        for i in 0..num_vertices {
            let k = data.indices[i as usize] as usize;
            write_point(buffer, dst, source.normals[k]);
            dst += stride;
        }
    }
    if !source.colors.is_empty() && flags & 4 != 0 {
        let mut dst = layout.color_offset;
        for i in 0..num_vertices {
            let color = source.colors[data.indices[i as usize] as usize];
            let a = (color[3] * 255.0) as i32 as u32;
            let r = (color[0] * 255.0) as i32 as u32;
            let g = (color[1] * 255.0) as i32 as u32;
            let b = (color[2] * 255.0) as i32 as u32;
            let packed = ((a << 8 | r) << 8 | g) << 8 | b;
            buffer[dst..dst + 4].copy_from_slice(&packed.to_le_bytes());
            dst += stride;
        }
    }
    if flags & 8 != 0 {
        for set in 0..texture_set_count as usize {
            let uv = &source.uv_sets[set];
            let mut out = layout.tex_offset + set * 8;
            for j in 0..num_vertices {
                let k = data.indices[j as usize] as usize;
                buffer[out..out + 4].copy_from_slice(&uv[k][0].to_le_bytes());
                buffer[out + 4..out + 8].copy_from_slice(&uv[k][1].to_le_bytes());
                out += stride;
            }
        }
    }
}

/// 3成分点コントローラのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct FloatsExtraDataPoint3Controller {
    /// float 配列データへの参照トークン。
    pub floats_data: Option<u64>,
    /// データ内の開始インデックス（-1 は未設定）。
    pub floats_extra_data_index: i32,
    /// コントローラ ID（空文字列トークン相当）。
    pub ctlr_id_empty: bool,
    /// 制御対象の値（読み込みで得る点）。
    pub point3_value: Point3,
    /// コントローラ時刻。
    pub controller_time: f32,
    /// メンバー文字列フィールド（破棄時に解放判定する）。
    pub member_string: Option<u64>,
}

impl Default for FloatsExtraDataPoint3Controller {
    fn default() -> Self {
        Self { floats_data: None, floats_extra_data_index: 0, ctlr_id_empty: false, point3_value: [0.0; 3], controller_time: 0.0, member_string: None }
    }
}

/// 空文字列を表すトークン（文字列解放の番兵値）。
pub const EMPTY_STRING_SENTINEL: u64 = u64::MAX;

impl FloatsExtraDataPoint3Controller {
    /// 生成トレース: 確保→時間コントローラ初期化シーム→インデックス -1 と
    /// 空 ID を置く。確保失敗なら None。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        let mut ctl = Self::default();
        ctl.floats_extra_data_index = -1;
        ctl.ctlr_id_empty = true;
        Some(ctl)
    }

    /// 複製トレース: 生成と同じ初期化→メンバー複写シーム→インデックス複写。
    /// 複写先が確保できなかった場合は複写シームを呼ばず None。
    pub fn create_clone(&self, alloc_ok: bool, copy_members: &mut dyn FnMut(&mut Self)) -> Option<Self> {
        let mut clone = Self::create_object(alloc_ok)?;
        copy_members(&mut clone);
        clone.floats_extra_data_index = self.floats_extra_data_index;
        Some(clone)
    }

    /// 破棄トレース: メンバー文字列が番兵でなければ解放シーム→後始末
    /// シーム→フラグ bit0 があれば領域解放シーム。戻り値は自分自身のトークン。
    pub fn destroy(&mut self, flags: u8, free_string: &mut dyn FnMut(u64), cleanup: &mut dyn FnMut(), free_memory: &mut dyn FnMut()) {
        if let Some(s) = self.member_string {
            if s != EMPTY_STRING_SENTINEL {
                free_string(s);
            }
        }
        cleanup();
        if flags & 1 != 0 {
            free_memory();
        }
    }

    /// 値の構築と送出トレース: データ参照から開始インデックスの 3 値を
    /// 読んで点を作り、確保した送出先シンクの構築シームへ渡す。
    /// 確保失敗なら 0 を返す。
    pub fn build_and_dispatch_vec12(
        &self,
        get_value_at: &mut dyn FnMut(i32) -> f32,
        alloc_ok: bool,
        sink_construct: &mut dyn FnMut(Point3) -> i32,
    ) -> i32 {
        let v: Point3 = [
            get_value_at(self.floats_extra_data_index),
            get_value_at(self.floats_extra_data_index + 1),
            get_value_at(self.floats_extra_data_index + 2),
        ];
        if alloc_ok {
            return sink_construct(v);
        }
        0
    }

    /// 更新トレース: マスターコントローラありなら時刻をマスター時刻
    /// センチネルへ差し替え、時刻ゲートシームが偽で補間器が常時更新で
    /// なければ戻る。補間器更新シームが成功しデータがあれば 3 値を書き戻す。
    #[allow(clippy::too_many_arguments)]
    pub fn update_controller(
        &mut self,
        time: f32,
        has_master_controller: bool,
        master_time_sentinel: f32,
        time_gate: &mut dyn FnMut(f32) -> bool,
        has_interpolator: bool,
        always_update: bool,
        interpolator_update: &mut dyn FnMut(f32, &mut Point3) -> bool,
        set_value: &mut dyn FnMut(i32, f32),
    ) {
        if has_master_controller {
            self.controller_time = master_time_sentinel;
        } else if time_gate(time) && (!has_interpolator || !always_update) {
            return;
        }
        if has_interpolator {
            let mut value: Point3 = [0.0; 3];
            if interpolator_update(self.controller_time, &mut value) {
                if self.floats_data.is_some() {
                    set_value(self.floats_extra_data_index, value[0]);
                    set_value(self.floats_extra_data_index + 1, value[1]);
                    set_value(self.floats_extra_data_index + 2, value[2]);
                }
            }
        }
    }

    /// 読み込みトレース: 基底読み込みシーム→裏ストリームから点を 4 バイト
    /// ×3 で読む。
    pub fn load_binary(&mut self, base_load: &mut dyn FnMut(), read_float: &mut dyn FnMut() -> f32) {
        base_load();
        self.point3_value = [read_float(), read_float(), read_float()];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_object_sets_index_minus_one() {
        let ctl = FloatsExtraDataPoint3Controller::create_object(true).unwrap();
        assert_eq!(ctl.floats_extra_data_index, -1);
        assert!(ctl.ctlr_id_empty);
        assert!(FloatsExtraDataPoint3Controller::create_object(false).is_none());
    }

    #[test]
    fn dispatch_reads_three_consecutive_values() {
        let mut ctl = FloatsExtraDataPoint3Controller::default();
        ctl.floats_extra_data_index = 5;
        let mut got = None;
        let ret = ctl.build_and_dispatch_vec12(&mut |i| i as f32 * 10.0, true, &mut |v| { got = Some(v); 42 });
        assert_eq!(ret, 42);
        assert_eq!(got, Some([50.0, 60.0, 70.0]));
        assert_eq!(ctl.build_and_dispatch_vec12(&mut |_| 0.0, false, &mut |_| 9), 0);
    }

    #[test]
    fn update_writes_back_three_values() {
        let mut ctl = FloatsExtraDataPoint3Controller::default();
        ctl.floats_data = Some(1);
        ctl.floats_extra_data_index = 2;
        let mut written = Vec::new();
        ctl.update_controller(1.0, false, 0.0, &mut |_| false, true, false, &mut |_, v| { *v = [1.0, 2.0, 3.0]; true }, &mut |i, x| written.push((i, x)));
        assert_eq!(written, vec![(2, 1.0), (3, 2.0), (4, 3.0)]);
    }

    #[test]
    fn update_gate_returns_early() {
        let mut ctl = FloatsExtraDataPoint3Controller::default();
        ctl.floats_data = Some(1);
        let mut called = false;
        ctl.update_controller(1.0, false, 0.0, &mut |_| true, true, false, &mut |_, _| { called = true; true }, &mut |_, _| {});
        assert!(!called);
    }

    #[test]
    fn render_positions_and_colors() {
        let source = VertexSource {
            positions: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
            colors: vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]],
            ..Default::default()
        };
        let data = VertexData { component_count: 1, vertex_count: 2, indices: vec![1, 0], attributes: vec![1.0, 1.0] };
        let layout = VertexLayout { vertex_count: 2, stride: 16, position_offset: 0, attribute_offset: 12, normal_offset: 0, color_offset: 12, tex_offset: 0 };
        let mut buffer = vec![0u8; 32];
        let mut warnings = Vec::new();
        render_vertices_core(&source, &data, 1 | 4, 0, &layout, &mut buffer, &mut |s| warnings.push(s));
        // 先頭頂点はインデックス 1 の位置 (4,5,6)
        assert_eq!(f32::from_le_bytes(buffer[0..4].try_into().unwrap()), 4.0);
        assert!(warnings.is_empty());
    }

    #[test]
    fn render_warns_on_illegal_weights() {
        let source = VertexSource::default();
        let data = VertexData { component_count: 2, vertex_count: 1, indices: vec![0], attributes: vec![0.25, 0.25] };
        let layout = VertexLayout { stride: 8, attribute_offset: 0, ..Default::default() };
        let mut buffer = vec![0u8; 8];
        let mut warnings = Vec::new();
        render_vertices_core(&source, &data, 0, 0, &layout, &mut buffer, &mut |s| warnings.push(s));
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("ILLEGAL WEIGHTS! Vertex    0"));
    }
}
