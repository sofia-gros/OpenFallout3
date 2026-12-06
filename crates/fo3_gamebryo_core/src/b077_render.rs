//! 描画まわりの下書き群 (草エントリ、光/霧グローバル、ワールド行列、モード対応)。

/// 複製数の初期値: 描画レベルが2以上なら0xE4、それ以外は0x50。
pub fn initial_copies(level: i32) -> u16 {
    if level >= 2 {
        0xe4
    } else {
        0x50
    }
}

/// 複製数を上限でクランプする (上限 = 0xFFFF / 除数)。
pub fn clamp_copies(copies: u16, divisor: u16) -> u16 {
    if divisor == 0 {
        return copies;
    }
    let max = 0xffff / divisor;
    if copies >= max {
        max
    } else {
        copies
    }
}

/// 三角リスト形状の複製結果。
#[derive(Clone, Debug, PartialEq)]
pub struct TriReplication {
    /// 複製された頂点列 (元頂点の繰り返し)。
    pub vertices: Vec<[f32; 3]>,
    /// 行番号を保持する数値列 (頂点ごとに行添字)。
    pub numbers: Vec<f32>,
    /// 複製された添字列 (行オフセット加算済み)。
    pub indices: Vec<u16>,
    /// グループ数 = 三角数。
    pub group: u16,
}

/// 三角リスト形状を copies 回複製する中核計算。
pub fn replicate_tri_list(
    verts: &[[f32; 3]],
    tri_list: &[u16],
    copies: u16,
) -> TriReplication {
    let us_verts = verts.len() as u16;
    let mut vertices = Vec::new();
    let mut numbers = Vec::new();
    let mut indices = Vec::new();
    for row in 0..copies {
        let base = row * us_verts;
        for (i, v) in verts.iter().enumerate() {
            let _ = i;
            vertices.push(*v);
            numbers.push(row as f32);
        }
        for &t in tri_list {
            indices.push(t + base);
        }
    }
    TriReplication {
        vertices,
        numbers,
        indices,
        group: (tri_list.len() / 3) as u16,
    }
}

/// ストリップ形状の複製結果。
#[derive(Clone, Debug, PartialEq)]
pub struct StripReplication {
    /// 複製された頂点列。
    pub vertices: Vec<[f32; 3]>,
    /// 行番号列。
    pub numbers: Vec<f32>,
    /// 添字列 (行間接続の重複点を含む)。
    pub indices: Vec<u16>,
    /// 新規ストリップ長 (先頭要素)。
    pub new_length: u16,
    /// グループ値: 元長が奇数なら+3、偶数なら+2。
    pub group: u16,
}

/// ストリップ形状を copies 回複製する中核計算。
/// 行間では前行の最終点と次行の先頭点を接続し、元長が奇数なら先頭点をもう1つ追加する。
pub fn replicate_strips(verts: &[[f32; 3]], strips: &[u16], copies: u16) -> StripReplication {
    let us_verts = verts.len() as u16;
    let len = strips.len() as u16;
    let mut vertices = Vec::new();
    let mut numbers = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    for row in 0..copies {
        let base = row * us_verts;
        for v in verts {
            vertices.push(*v);
            numbers.push(row as f32);
        }
        for &s in strips {
            indices.push(s + base);
        }
        if row < copies - 1 {
            indices.push(strips[(len - 1) as usize] + base);
            indices.push(strips[0] + (row + 1) * us_verts);
            if len % 2 == 1 {
                indices.push(strips[0] + (row + 1) * us_verts);
            }
        }
    }
    StripReplication {
        vertices,
        numbers,
        new_length: indices.len() as u16,
        group: if len % 2 == 1 { len + 3 } else { len + 2 },
        indices,
    }
}

/// 草エントリ取得のシーム (名前検索・遅延読み込み・ストリーム読み込みは外側)。
/// 本下書きでは「中核計算 (複製) を着地＋残部を名前つきシームとして明示」する部分着地。
pub trait GrassEntrySeams {
    /// 描画レベル。
    fn renderer_level(&self) -> i32;
    /// 名前で既存エントリを探す (有れば添字)。
    fn lookup(&mut self, name: &str) -> Option<usize>;
    /// 非同期読み込みが有効か。
    fn async_enabled(&self) -> bool;
}

/// 光と霧のグローバル出力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightFogGlobals {
    /// 光の値 (first, second, x, y, z, 末尾1.0) の6値。
    pub light: [f32; 6],
    /// 霧色 (x,y,z,0)。
    pub fog_color: [f32; 4],
    /// 霧パラメータ (far, far-near, density, 0)。
    pub fog_params: [f32; 4],
}

/// 霧の入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogInput {
    /// 近距離。
    pub near: f32,
    /// 遠距離。
    pub far: f32,
    /// 密度。
    pub density: f32,
    /// 色。
    pub color: [f32; 3],
}

/// 文脈が有る場合に光/霧グローバルを組み立てる。文脈が無ければ無し。
pub fn update_light_and_fog_globals(
    context: Option<([f32; 5], Option<FogInput>)>,
    enabled: i32,
) -> Option<LightFogGlobals> {
    let (light_raw, fog_opt) = context?;
    let mut out = LightFogGlobals {
        light: [light_raw[0], light_raw[1], light_raw[2], light_raw[3], light_raw[4], 1.0],
        fog_color: [0.0; 4],
        fog_params: [0.0; 4],
    };
    if enabled != 0 {
        if let Some(fog) = fog_opt {
            if fog.far != 0.0 || fog.near != 0.0 {
                out.fog_params = [fog.far, fog.far - fog.near, fog.density, 0.0];
                out.fog_color = [fog.color[0], fog.color[1], fog.color[2], 0.0];
            }
        }
    }
    Some(out)
}

/// ワールド変換の入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldTransform {
    /// 3x3回転。
    pub rot: [[f32; 3]; 3],
    /// 平行移動。
    pub trans: [f32; 3],
    /// スケール。
    pub scale: f32,
}

/// ワールド行列を組み立てる。ガードのどれかで落ちれば無し。
/// 恒等指定なら調整値を平行移動に持つ単位行列、そうでなければ回転＋移動＋スケール。
pub fn update_world_matrix(
    renderer_enabled: bool,
    target_index: Option<i32>,
    gate_value: i32,
    identity: i32,
    world: &WorldTransform,
    adjust: [f32; 3],
) -> Option<[[f32; 4]; 4]> {
    if !renderer_enabled {
        return None;
    }
    match target_index {
        None => return None,
        Some(-1) => return None,
        _ => {}
    }
    if gate_value == 0 {
        return None;
    }
    let mut m = [[0.0f32; 4]; 4];
    if identity == 0 {
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = world.rot[r][c];
            }
            m[r][3] = world.trans[r];
        }
        m[3][3] = world.scale;
    } else {
        for (r, row) in m.iter_mut().enumerate().take(3) {
            row[r] = 1.0;
            row[3] = adjust[r];
        }
        m[3][3] = 1.0;
    }
    Some(m)
}

/// モード番号から表示モードコードへの対応 (スイッチ全体)。
pub fn map_display_mode(mode: i32, flag_a: bool, flag_b: bool, flag_c: bool) -> i32 {
    let mut result = 0;
    match mode {
        1 => result = 1,
        2 => result = 2,
        3 => result = 5,
        4 => result = 8,
        5 => {
            if flag_a {
                result = if flag_b { if flag_c { 13 } else { 12 } } else { 4 };
            } else {
                result = if flag_b { if flag_c { 11 } else { 10 } } else { 3 };
            }
        }
        6 => {
            if flag_a {
                result = if flag_b { if flag_c { 17 } else { 16 } } else { 7 };
            } else {
                result = if flag_b { if flag_c { 15 } else { 14 } } else { 6 };
            }
        }
        7 => {
            result = if flag_b {
                if flag_c { 19 } else { 18 }
            } else {
                9
            };
        }
        _ => {}
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_rules() {
        assert_eq!(initial_copies(2), 0xe4);
        assert_eq!(initial_copies(1), 0x50);
        assert_eq!(clamp_copies(0xe4, 100), 0xe4);
        assert_eq!(clamp_copies(0xe4, 1000), 65);
    }
    #[test]
    fn tri_replication() {
        let verts = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let out = replicate_tri_list(&verts, &[0, 1, 2], 2);
        assert_eq!(out.vertices.len(), 6);
        assert_eq!(out.indices, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(out.numbers, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        assert_eq!(out.group, 1);
    }
    #[test]
    fn strip_replication() {
        let verts = [[0.0; 3], [1.0, 0.0, 0.0]];
        // 元長3 (奇数): 行間接続は3点
        let out = replicate_strips(&verts, &[0, 1, 0], 2);
        assert_eq!(out.indices, vec![0, 1, 0, 0, 2, 2, 2, 3, 2]);
        assert_eq!(out.group, 6);
        assert_eq!(out.new_length, 9);
    }
    #[test]
    fn world_matrix() {
        let w = WorldTransform { rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], trans: [5.0, 6.0, 7.0], scale: 2.0 };
        let m = update_world_matrix(true, Some(0), 1, 0, &w, [0.0; 3]).unwrap();
        assert_eq!(m[0][3], 5.0);
        assert_eq!(m[3][3], 2.0);
        let id = update_world_matrix(true, Some(0), 1, 1, &w, [1.0, 2.0, 3.0]).unwrap();
        assert_eq!(id[0], [1.0, 0.0, 0.0, 1.0]);
        assert!(update_world_matrix(false, Some(0), 1, 0, &w, [0.0; 3]).is_none());
        assert!(update_world_matrix(true, Some(-1), 1, 0, &w, [0.0; 3]).is_none());
        assert!(update_world_matrix(true, Some(0), 0, 0, &w, [0.0; 3]).is_none());
    }
    #[test]
    fn mode_map() {
        assert_eq!(map_display_mode(3, false, false, false), 5);
        assert_eq!(map_display_mode(5, true, true, false), 12);
        assert_eq!(map_display_mode(5, false, false, false), 3);
        assert_eq!(map_display_mode(6, true, false, false), 7);
        assert_eq!(map_display_mode(7, false, false, false), 9);
        assert_eq!(map_display_mode(7, true, true, false), 18);
        assert_eq!(map_display_mode(99, true, true, true), 0);
    }
    #[test]
    fn fog_globals() {
        let fog = FogInput { near: 10.0, far: 110.0, density: 0.5, color: [0.1, 0.2, 0.3] };
        let out = update_light_and_fog_globals(Some(([1.0, 2.0, 3.0, 4.0, 5.0], Some(fog))), 1).unwrap();
        assert_eq!(out.fog_params, [110.0, 100.0, 0.5, 0.0]);
        assert_eq!(out.fog_color, [0.1, 0.2, 0.3, 0.0]);
        assert!(update_light_and_fog_globals(None, 1).is_none());
        let off = update_light_and_fog_globals(Some(([0.0; 5], Some(fog))), 0).unwrap();
        assert_eq!(off.fog_params, [0.0; 4]);
    }
}
