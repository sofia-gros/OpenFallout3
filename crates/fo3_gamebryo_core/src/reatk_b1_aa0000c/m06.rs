//! 第六群: ストリーム読み書き、子処理、三角形形状の構築。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// 読み取り装置 (位置を持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Reader {
    pub position: u32,
}

/// 0x00ab60d0: 基底読み取り seam を呼び、入力から 4 バイトを値へ読む。
/// 読み取り seam の戻り分だけ入力位置が進む。サイズ変数は 4 で初期化され
/// seam へ渡る。
pub fn load_float(
    value: &mut f32,
    reader: &mut Reader,
    base_load: &mut dyn FnMut(),
    read: &mut dyn FnMut(&mut [u8; 4], u32, &mut u32, u32) -> u32,
) {
    base_load();
    let mut bytes = [0u8; 4];
    let mut size: u32 = 4;
    let n = read(&mut bytes, 4, &mut size, 1);
    reader.position = reader.position.wrapping_add(n);
    *value = f32::from_le_bytes(bytes);
}

/// 書き込み装置 (書き込み済みバイト数を持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Writer {
    pub bytes_written: u32,
}

/// 色の保存 seam へ 3 色を順に渡すための共通処理は各関数内に置く。

/// 状態の保存先一式 (0x00ab6640)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SaveState {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
    pub threshold: f32,
    pub blend_mode: f32,
}

/// 0x00ab6640: 基底保存 seam を呼び、赤・緑・青・アルファ・閾値・
/// ブレンドモードの順に 4 バイトずつ書く。各書き込みの前に書き込み
/// 装置を取り直し (モデルでは同一装置)、要素幅 4 を seam へ渡し、
/// 戻り分を書き込み済みに加える。最後に色 1・2・3 の保存 seam を
/// 順に呼ぶ。
pub fn save_state(
    state: &SaveState,
    writer: &mut Writer,
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8; 4], u32, &mut u32, u32) -> u32,
    save_color: &mut dyn FnMut(u8),
) {
    base_save();
    let fields = [
        state.red,
        state.green,
        state.blue,
        state.alpha,
        state.threshold,
        state.blend_mode,
    ];
    for f in fields {
        let bytes = f.to_le_bytes();
        let mut width: u32 = 4;
        let n = write(&bytes, 4, &mut width, 1);
        writer.bytes_written = writer.bytes_written.wrapping_add(n);
    }
    save_color(0);
    save_color(1);
    save_color(2);
}

/// 0x00aadb40: 基底保存 seam、点の保存 seam の順に呼び、書き込み装置で
/// 値 (4 バイト) を書いて戻り分だけ位置を進める。
pub fn save_point_value(
    value: i32,
    writer: &mut Writer,
    base_save: &mut dyn FnMut(),
    save_point: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8; 4], u32, &mut u32, u32) -> u32,
) {
    base_save();
    save_point();
    let bytes = value.to_le_bytes();
    let mut size: u32 = 4;
    let n = write(&bytes, 4, &mut size, 1);
    // Writer はこの本体では位置フィールドを持つ版。
    writer.bytes_written = writer.bytes_written.wrapping_add(n);
}

/// 0x00aaaaf0: 基底読み取り seam を呼び、保存データの持つ読み取り装置
/// から 4 バイトをフィールド 0x18 へ読む。戻り分だけ位置が進む。
pub fn load_modifier_value(
    field18: &mut u32,
    reader: &mut Reader,
    base_load: &mut dyn FnMut(),
    read: &mut dyn FnMut(&mut [u8; 4], u32, &u32, u32) -> u32,
) {
    base_load();
    let mut bytes = [0u8; 4];
    let size: u32 = 4;
    let n = read(&mut bytes, 4, &size, 1);
    reader.position = reader.position.wrapping_add(n);
    *field18 = u32::from_le_bytes(bytes);
}

/// 0x00ab6740: 基底保存 seam を呼び、6 つのフィールドを各 4 バイトで
/// 順に書く (書き込みヘルパはサイズ変数を確保し戻り分を位置へ加える)。
/// 最後に色 1・2・3 の保存 seam を順に呼ぶ。
pub fn save_serializer(
    fields: [u32; 6],
    position: &mut u32,
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8; 4], u32, &mut u32, u32) -> u32,
    save_color: &mut dyn FnMut(u8),
) {
    base_save();
    for f in fields {
        let bytes = f.to_le_bytes();
        let mut size: u32 = 4;
        let n = write(&bytes, 4, &mut size, 1);
        *position = position.wrapping_add(n);
    }
    save_color(0);
    save_color(1);
    save_color(2);
}

/// 0x00aae340: 件数を先に控え、その件数だけ子を順に見て、ある子へ
/// 処理 seam (文脈, 0) を呼ぶ。最後に完了 seam を呼ぶ。
pub fn process_children(
    children: &[u32],
    count: u16,
    context: u32,
    process: &mut dyn FnMut(u32, u32, i32),
    finish: &mut dyn FnMut(),
) {
    let total = count as usize;
    for index in 0..total {
        let child = children[index];
        if child != 0 {
            process(child, context, 0);
        }
    }
    finish();
}

/// 三角形形状の構築材料 (0x00aac380)。
#[derive(Clone, Debug, Default)]
pub struct TriShapeSource {
    pub source_points: Vec<[f32; 3]>,
    pub source_indices: Vec<u16>,
    /// 頂点数 (フィールド 0x24)。
    pub count24: i32,
    /// 索引組数 (フィールド 0x28)。
    pub count28: i32,
}

/// 構築された配列一式。
#[derive(Clone, Debug, Default)]
pub struct TriShapeArrays {
    pub points: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u16>,
}

/// 0x00aac380: 頂点数分の点・法線・UV・色の配列と、組数*3 個分の索引
/// バッファを用意し、点 (頂点数*12 バイト) と索引 (組数*6 バイト) を
/// 写す。法線は全て (0, 0, 1)、UV は点の x/y を 100.0 で割ったもの、
/// 色は全て (1, 1, 1, 1)。最後に生成 seam へ (頂点数 u16, 点, 法線,
/// 色, UV, 1, 旗 0, 組数 u16, 索引) を渡し、その戻りを返す。
pub fn build_tri_shape(
    src: &TriShapeSource,
    create: &mut dyn FnMut(u16, &TriShapeArrays, u16, u32, u16) -> u32,
) -> (TriShapeArrays, u32) {
    let n = src.count24 as usize;
    let mut arrays = TriShapeArrays {
        points: vec![[0.0; 3]; n],
        normals: vec![[0.0; 3]; n],
        uvs: vec![[0.0; 2]; n],
        colors: vec![[0.0; 4]; n],
        indices: vec![0u16; (src.count28 * 3) as usize],
    };
    arrays.points.copy_from_slice(&src.source_points[..n]);
    let idx_len = (src.count28 * 3) as usize;
    arrays.indices.copy_from_slice(&src.source_indices[..idx_len]);
    for i in 0..n {
        arrays.normals[i] = [0.0, 0.0, 1.0];
    }
    let divisor = 100.0f32;
    for j in 0..n {
        arrays.uvs[j] = [
            arrays.points[j][0] / divisor,
            arrays.points[j][1] / divisor,
        ];
    }
    for k in 0..n {
        arrays.colors[k] = [1.0, 1.0, 1.0, 1.0];
    }
    let created = create(src.count24 as u16, &arrays, 1, 0, src.count28 as u16);
    (arrays, created)
}

/// 0x00ab2f20: 円周上の点列を作る。点配列と旗配列を件数分用意し、
/// 色があれば色配列も用意する。刻み = 6.2831854820251465 / 件数。
/// 各点は (sin(刻み*i) * 半径, cos(刻み*i) * 半径, 0) で、旗は 1、
/// 色配列には色そのものを写す。最後に生成 seam へ
/// (件数, 点, 色, 0, 1, 0, 旗) を渡し、その戻りを返す。
pub fn build_circle_points(
    radius: f32,
    count: u16,
    color: Option<[f32; 4]>,
    create: &mut dyn FnMut(u16, &[[f32; 3]], Option<&[[f32; 4]]>, i32, i32, i32, &[u8]) -> u32,
) -> u32 {
    let n = count as usize;
    let mut points = vec![[0.0f32; 3]; n];
    let mut flags = vec![0u8; n];
    let mut colors: Option<Vec<[f32; 4]>> = color.map(|_| vec![[0.0f32; 4]; n]);
    let step = (6.2831854820251465f64 / count as i32 as f64) as f32;
    for i in 0..n {
        if let (Some(cs), Some(c)) = (colors.as_mut(), color) {
            cs[i] = c;
        }
        flags[i] = 1;
        let angle = step * i as f32;
        points[i] = [angle.sin() * radius, angle.cos() * radius, 0.0];
    }
    create(
        count,
        &points,
        colors.as_deref(),
        0,
        1,
        0,
        &flags,
    )
}
