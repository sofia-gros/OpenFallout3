//! 無照明シェーダのパス選択、定数エントリ複写、材質色更新、霧更新、
//! パス準備の下書き。パス選択表はトレースの分岐表そのままを写す。

/// テクニックシェーダのパス選択状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct TechniqueShader {
    /// パス番号ごとの通し番号テーブル（キー = パス番号、下記 `pass_value` 参照）。
    pub pass_values: [(u32, i32); 30],
    /// パス番号ごとの対象スロット（0 = 無し、その他はスロット識別値）。
    pub pass_targets: [(u32, u32); 30],
    /// 現在選択中のパス対象。
    pub current_target: u32,
}

/// トレースの分岐表: (パス番号, 対象スロット番号)。対象 0 は「無し」。
const PASS_TABLE: [(u32, u32); 30] = [
    (0x42, 0x184), (0x44, 0x18c), (0x43, 0x188), (0x45, 0x184), (0x4a, 0x190),
    (0x4c, 0x198), (0x4b, 0x194), (0x4d, 0x190), (0x46, 0x19c), (0x48, 0x1a4),
    (0x47, 0x1a0), (0x49, 0x19c), (0x4e, 0x1a8), (0x50, 0x1b0), (0x4f, 0x1ac),
    (0x51, 0x1a8), (0x52, 0), (0x53, 0), (0x54, 0), (0x55, 0),
    (0x56, 0), (0x57, 0), (0x2dc, 0x184), (0x2e2, 0x184), (0x2e8, 0x188),
    (0x2ee, 0x18c), (0x2dd, 0x19c), (0x2e3, 0x19c), (0x2e9, 0x1a0), (0x2ef, 0x1a4),
];

impl TechniqueShader {
    /// パスを選択する。該当パスでは大域の現在パス値へ通し番号を書き、
    /// 現在対象を差し替える。該当しないパスでは何もしない。
    /// 戻り値: 大域へ書かれた通し番号（該当なしは None）。
    pub fn set_pass(&mut self, technique: u32) -> Option<i32> {
        for (i, (key, target)) in PASS_TABLE.iter().enumerate() {
            if *key == technique {
                self.current_target = *target;
                return Some(self.pass_values[i].1);
            }
        }
        None
    }
}

/// エントリ複写: 供給元オブジェクト +0xb8 のコンテナから件数（+0x6c のバイト）と
/// エントリ列（+0x68）を読み、16 バイト単位で大域バッファへ複写し、
/// 自身 +0x170 のオブジェクトの +0x20 へ件数を書く。
/// ここではバイト列モデルで表す: `container_entries` がエントリ列、
/// `container_count` が件数。件数 0 では何もしない。
pub fn copy_entries_to_global_buffer(
    container_count: u8,
    container_entries: &[u8],
    global_buffer: &mut [u8],
    target_count_field: &mut i32,
) {
    if container_count > 0 {
        let bytes = (container_count as usize) << 4;
        global_buffer[..bytes].copy_from_slice(&container_entries[..bytes]);
        *target_count_field = container_count as i32;
    }
}

/// 材質色の更新結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialColorOut {
    /// 大域へ書かれる不透明度（材質 +0x28 の値を 1.0 で頭打ち）。
    pub opacity: f32,
    /// 大域へ書かれる色 r。
    pub r: f32,
    /// 大域へ書かれる色 g。
    pub g: f32,
    /// 大域へ書かれる色 b。
    pub b: f32,
}

/// 材質色を更新する。色源はシェーダ +0x34 のポインタ優先、無ければ +0x28 の内蔵色。
/// スケール有効時はシェーダ +0x40 の係数を掛ける。基準色と一致したら代替色へ差し替える。
#[allow(clippy::too_many_arguments)]
pub fn update_material_color(
    material_opacity: f32,
    pointed_color: Option<(f32, f32, f32)>,
    inline_color: (f32, f32, f32),
    scale_enabled: bool,
    scale_factor: f32,
    reference_color: (f32, f32, f32),
    fallback_color: (f32, f32, f32),
) -> MaterialColorOut {
    let opacity = if material_opacity < 1.0 { material_opacity } else { 1.0 };
    let mut color = pointed_color.unwrap_or(inline_color);
    if scale_enabled {
        color.0 *= scale_factor;
        color.1 *= scale_factor;
        color.2 *= scale_factor;
    }
    if color == reference_color {
        color = fallback_color;
    }
    MaterialColorOut { opacity, r: color.0, g: color.1, b: color.2 }
}

/// 霧更新の出力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogUpdate {
    /// パスが有効化されたか。
    pub pass_enabled: bool,
    /// 位置から作る 4 成分値（xyz = 位置、w = 0）。
    pub position4: [f32; 4],
    /// 法線と平面距離から作る 4 成分値。
    pub plane4: [f32; 4],
}

/// 霧関連の更新。現在のパスが 0x2d8..=0x2ef の範囲でのみ行う。
/// 平面距離は (法線・位置 + 定数) としてシームから与える。
pub fn update_fog(pass: i32, position: [f32; 3], normal: [f32; 3], plane_distance: f32) -> Option<FogUpdate> {
    if (0x2d8..=0x2ef).contains(&pass) {
        Some(FogUpdate {
            pass_enabled: true,
            position4: [position[0], position[1], position[2], 0.0],
            plane4: [normal[0], normal[1], normal[2], plane_distance],
        })
    } else {
        None
    }
}

/// パス準備イベント（順序検証用）。
#[derive(Debug, Clone, PartialEq)]
pub enum PrepareEvent {
    /// オブジェクト変換の適用（true = 単位変換＋固定平行移動、false = ワールド変換）。
    ApplyTransform(bool),
    /// エントリ複写シーム。
    CopyEntries,
    /// 大域行列更新シーム。
    UpdateGlobalMatrix,
    /// 霧更新シーム。
    FogUpdate,
    /// 材質色更新シーム。
    MaterialColor,
    /// フォールオフ値の書き込み（ビット列）。
    WriteFalloff(u32),
    /// 頂点定数マップ構成シーム。
    ConfigureVertexMap,
    /// アルファ由来の 2 フラグ書き込み (r, g)。
    WriteAlphaFlags(i32, i32),
    /// ピクセル定数マップ構成シーム。
    ConfigurePixelMap,
    /// 補助シーム A（フラグ bit0 が無い場合）。
    AuxA,
    /// 補助シーム B（フラグ最上位ビットが無い場合）。
    AuxB,
    /// ワイヤフレーム設定シーム。
    SetWireframe,
}

/// パス準備の入力。
#[derive(Debug, Clone, Copy)]
pub struct PrepareInput {
    /// 現在のパス番号。
    pub pass: i32,
    /// スキンがあるか。
    pub has_skin: bool,
    /// プロパティのフォールオフ値ビット列。
    pub falloff_bits: u32,
    /// フラグ列 0。
    pub flags0: u32,
    /// フラグ列 1。
    pub flags1: u32,
    /// 頂点マップとプログラムが揃っているか。
    pub vertex_ready: bool,
    /// ピクセルマップとプログラムが揃っているか。
    pub pixel_ready: bool,
    /// アルファプロパティがあるか。
    pub has_alpha: bool,
    /// アルファのブレンド種別（オブジェクトフラグ >> 5 & 15）。
    pub blend: u32,
    /// ワイヤフレームがありフラグ bit0 が立つか。
    pub wireframe_active: bool,
}

/// 無照明シェーダのパス準備。中核の分岐と順序を着地し、
/// 描画系の実処理はイベントシームとして明示する（部分着地）。
pub fn prepare_shader_pass(input: &PrepareInput, events: &mut Vec<PrepareEvent>) {
    events.push(PrepareEvent::ApplyTransform(input.has_skin));
    if (82..=87).contains(&input.pass) {
        events.push(PrepareEvent::CopyEntries);
    }
    events.push(PrepareEvent::UpdateGlobalMatrix);
    events.push(PrepareEvent::FogUpdate);
    events.push(PrepareEvent::MaterialColor);
    // パス 86..=87 ではフラグ bit6 が無い場合にゼロ色、それ以外はフォールオフ。
    let falloff = if (86..=87).contains(&input.pass) && (input.flags0 & 0x40) == 0 {
        0
    } else {
        input.falloff_bits
    };
    events.push(PrepareEvent::WriteFalloff(falloff));
    if input.vertex_ready {
        events.push(PrepareEvent::ConfigureVertexMap);
    }
    let (mut r, mut g) = (0i32, 0i32);
    if input.has_alpha {
        if input.blend == 0 {
            r = 1;
        } else if input.blend == 2 {
            g = 1;
        }
    }
    events.push(PrepareEvent::WriteAlphaFlags(r, g));
    if input.pixel_ready {
        events.push(PrepareEvent::ConfigurePixelMap);
    }
    if (input.flags1 & 1) == 0 {
        events.push(PrepareEvent::AuxA);
    }
    if (input.flags0 & 0x8000_0000) == 0 {
        events.push(PrepareEvent::AuxB);
    }
    if input.wireframe_active {
        events.push(PrepareEvent::SetWireframe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_pass_table() {
        let mut s = TechniqueShader::default();
        for (i, (k, _)) in PASS_TABLE.iter().enumerate() {
            s.pass_values[i] = (*k, 100 + i as i32);
        }
        assert_eq!(s.set_pass(0x42), Some(100));
        assert_eq!(s.current_target, 0x184);
        assert_eq!(s.set_pass(0x52), Some(116));
        assert_eq!(s.current_target, 0);
        assert_eq!(s.set_pass(0x2ef), Some(129));
        assert_eq!(s.current_target, 0x1a4);
        assert_eq!(s.set_pass(0x9999), None);
    }

    #[test]
    fn copy_entries_moves_count_times_16() {
        let entries: Vec<u8> = (0..48).collect();
        let mut buf = [0u8; 64];
        let mut field = -1;
        copy_entries_to_global_buffer(2, &entries, &mut buf, &mut field);
        assert_eq!(field, 2);
        assert_eq!(&buf[..32], &entries[..32]);
        let mut field2 = -1;
        copy_entries_to_global_buffer(0, &entries, &mut buf, &mut field2);
        assert_eq!(field2, -1);
    }

    #[test]
    fn material_color_clamps_and_replaces() {
        let out = update_material_color(1.7, None, (0.5, 0.5, 0.5), false, 2.0, (0.5, 0.5, 0.5), (0.1, 0.2, 0.3));
        assert_eq!(out.opacity, 1.0);
        assert_eq!((out.r, out.g, out.b), (0.1, 0.2, 0.3));
        let out2 = update_material_color(0.25, Some((1.0, 1.0, 1.0)), (0.0, 0.0, 0.0), true, 0.5, (9.0, 9.0, 9.0), (0.0, 0.0, 0.0));
        assert_eq!(out2.opacity, 0.25);
        assert_eq!(out2.r, 0.5);
    }

    #[test]
    fn fog_only_in_range() {
        assert!(update_fog(0x2d8, [1.0, 2.0, 3.0], [0.0, 1.0, 0.0], 4.0).is_some());
        assert!(update_fog(0x2d7, [0.0; 3], [0.0; 3], 0.0).is_none());
    }

    #[test]
    fn prepare_falloff_zero_in_pass_86_without_flag() {
        let input = PrepareInput {
            pass: 86, has_skin: false, falloff_bits: 77, flags0: 0, flags1: 1,
            vertex_ready: false, pixel_ready: false, has_alpha: true, blend: 2, wireframe_active: false,
        };
        let mut ev = Vec::new();
        prepare_shader_pass(&input, &mut ev);
        assert!(ev.contains(&PrepareEvent::WriteFalloff(0)));
        assert!(ev.contains(&PrepareEvent::WriteAlphaFlags(0, 1)));
        assert!(!ev.contains(&PrepareEvent::AuxA));
        assert!(ev.contains(&PrepareEvent::AuxB));
    }
}
