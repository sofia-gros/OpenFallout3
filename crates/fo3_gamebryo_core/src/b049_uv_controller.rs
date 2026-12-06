//! UVコントローラ群の下書き。
//!
//! メンバデータからのキー取得、時刻範囲の集計、UV変換の再計算、
//! 参照カウンタ付きデータの差し替えと複製を表す。

/// バイト列からリトルエンディアンの32ビット整数を読む。
fn read_i32(bytes: &[u8], offset: usize) -> i32 {
    let mut buf = [0u8; 4];
    buf.copy_from_slice(&bytes[offset..offset + 4]);
    i32::from_le_bytes(buf)
}

/// メンバ取得の結果（値1、値2、バイト、戻り値）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberDataValues {
    /// 第1の出力値。
    pub value1: i32,
    /// 第2の出力値。
    pub value2: i32,
    /// バイト出力。
    pub byte: u8,
    /// 戻り値。
    pub result: i32,
}

fn member_values(data: Option<&[u8]>, off1: usize, off2: usize, off_byte: usize, off_ret: usize) -> MemberDataValues {
    match data {
        Some(bytes) => MemberDataValues {
            value1: read_i32(bytes, off1),
            value2: read_i32(bytes, off2),
            byte: bytes[off_byte],
            result: read_i32(bytes, off_ret),
        },
        None => MemberDataValues { value1: 0, value2: 0, byte: 0, result: 0 },
    }
}

/// メンバデータ取得（第1配置: +0x08 / +0x10 / +0x48、戻り値は +0x0c）。
pub fn get_member_data_a(data: Option<&[u8]>) -> MemberDataValues {
    member_values(data, 0x08, 0x10, 0x48, 0x0c)
}

/// メンバデータ取得（第2配置: 基準+0x14 から +0x00 / +0x08 / +0x35、戻り値は +0x04）。
pub fn get_member_data_b(data: Option<&[u8]>) -> MemberDataValues {
    member_values(data, 0x14, 0x1c, 0x49, 0x18)
}

/// メンバデータ取得（第3配置: +0x20 / +0x28 / +0x4a、戻り値は +0x24）。
pub fn get_member_data_c(data: Option<&[u8]>) -> MemberDataValues {
    member_values(data, 0x20, 0x28, 0x4a, 0x24)
}

/// メンバデータ取得（第4配置: +0x2c / +0x34 / +0x4b、戻り値は +0x30）。
pub fn get_member_data_d(data: Option<&[u8]>) -> MemberDataValues {
    member_values(data, 0x2c, 0x34, 0x4b, 0x30)
}

/// 参照オブジェクトの変換フィールド。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefTransform {
    /// 第1フィールド。
    pub m38: f32,
    /// 第2フィールド。
    pub m3c: f32,
    /// 第3フィールド（リセット後は1.0）。
    pub m40: f32,
    /// 第4フィールド（リセット後は1.0）。
    pub m44: f32,
}

/// 参照オブジェクトをリセットする（0, 0, 1.0, 1.0 の順に書き、後処理シームを呼ぶ）。
pub fn reset_ref_transform(target: &mut RefTransform, after: &mut dyn FnMut()) {
    target.m38 = 0.0;
    target.m3c = 0.0;
    target.m40 = 1.0;
    target.m44 = 1.0;
    after();
}

/// 1チャンネルのキー列（ストライドは要素単位）。
#[derive(Clone, Debug, PartialEq)]
pub struct KeyChannel {
    /// サンプル列。
    pub samples: Vec<f32>,
    /// 要素単位のストライド。
    pub stride: usize,
}

impl KeyChannel {
    /// 添字 i の要素を読む。
    fn at(&self, i: usize) -> f32 {
        self.samples[i * self.stride]
    }
}

/// 4チャンネルから時刻範囲（最小・最大）を集計する。
///
/// 初期値は単精度の最大値とその符号反転。各チャンネルについて、
/// 先頭が現在の最小より小さければ最小を更新し、末尾が現在の最大より
/// 大きければ最大を更新する。ただし第1チャンネルだけは絶対上限・下限と
/// 比較する。要素数0のチャンネルは原典では末尾添字が負になり未定義のため対象外とし、飛ばす。
pub fn compute_time_range(channels: &[Option<KeyChannel>; 4]) -> (f32, f32) {
    let mut min_value = f32::MAX;
    let mut max_value = -f32::MAX;
    for (index, channel) in channels.iter().enumerate() {
        let Some(channel) = channel else { continue };
        if channel.samples.is_empty() || channel.stride == 0 {
            continue;
        }
        let count = (channel.samples.len() + channel.stride - 1) / channel.stride;
        let first = channel.at(0);
        let last = channel.at(count - 1);
        if index == 0 {
            if first < f32::MAX {
                min_value = first;
            }
            if last > -f32::MAX {
                max_value = last;
            }
        } else {
            if first < min_value {
                min_value = first;
            }
            if last > max_value {
                max_value = last;
            }
        }
    }
    (min_value, max_value)
}

/// 時刻前進に失敗した場合だけ更新有効フラグを立てる。
pub fn uv_on_advance_failed(advance_ok: bool, update_enabled: &mut bool) {
    if !advance_ok {
        *update_enabled = true;
    }
}

/// UV変換の入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvTransformInput {
    /// 変更フラグ。
    pub changed: bool,
    /// 対象テクスチャセット添字。
    pub value_index: usize,
    /// 対象のテクスチャセット数。
    pub texture_sets: usize,
    /// オフセットUの補間値（無ければ既定0.0）。
    pub offset_u: Option<f32>,
    /// オフセットVの補間値（無ければ既定0.0）。
    pub offset_v: Option<f32>,
    /// タイリングUの補間値（無ければ既定1.0）。
    pub tiling_u: Option<f32>,
    /// タイリングVの補間値（無ければ既定1.0）。
    pub tiling_v: Option<f32>,
    /// 現在のタイリングU。
    pub current_tiling_u: f32,
    /// 現在のタイリングV。
    pub current_tiling_v: f32,
    /// 現在のオフセットU。
    pub current_offset_u: f32,
    /// 現在のオフセットV。
    pub current_offset_v: f32,
}

/// UV変換の結果。
#[derive(Clone, Debug, PartialEq)]
pub struct UvTransformOutput {
    /// 変換後のUV点列。
    pub points: Vec<(f32, f32)>,
    /// 新しいオフセットU。
    pub offset_u: f32,
    /// 新しいオフセットV。
    pub offset_v: f32,
    /// 新しいタイリングU。
    pub tiling_u: f32,
    /// 新しいタイリングV。
    pub tiling_v: f32,
    /// ジオメトリへ通知する変更フラグ（8）。
    pub geometry_flag: u32,
}

/// UV変換を再計算する。
///
/// 変更フラグが無い、または添字がセット数以上なら何もしない。
/// scaleU = tilingU / 現在tilingU、deltaU = offsetU - 現在offsetU*scaleU、
/// 変換量x = 0.5*(1-scaleU) - deltaU、y = 0.5*(1-scaleV) + deltaV とし、
/// 各点を (x*scaleU + tx, y*scaleV + ty) へ写す。最後に現在値を更新し、
/// ジオメトリ変更フラグ8を通知して変更フラグを下ろす。
pub fn update_uv_transform(input: &UvTransformInput, points: &[(f32, f32)]) -> Option<UvTransformOutput> {
    if !input.changed {
        return None;
    }
    if input.value_index >= input.texture_sets {
        return None;
    }
    let offset_u = input.offset_u.unwrap_or(0.0);
    let offset_v = input.offset_v.unwrap_or(0.0);
    let tiling_u = input.tiling_u.unwrap_or(1.0);
    let tiling_v = input.tiling_v.unwrap_or(1.0);
    let scale_u = tiling_u / input.current_tiling_u;
    let scale_v = tiling_v / input.current_tiling_v;
    let delta_u = offset_u - input.current_offset_u * scale_u;
    let delta_v = offset_v - input.current_offset_v * scale_v;
    let trans_x = 0.5 * (1.0 - scale_u) - delta_u;
    let trans_y = 0.5 * (1.0 - scale_v) + delta_v;
    let transformed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| (x * scale_u + trans_x, y * scale_v + trans_y)).collect();
    Some(UvTransformOutput { points: transformed, offset_u, offset_v, tiling_u, tiling_v, geometry_flag: 8 })
}

/// 生成されるスポーンオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnedObject {
    /// 構築済みかどうか。
    pub constructed: bool,
}

/// オブジェクトを新規生成して返す。
pub fn spawn_object() -> SpawnedObject {
    SpawnedObject { constructed: true }
}

/// 参照カウンタ付きデータホルダ。
#[derive(Clone, Debug, Default)]
pub struct UvDataHolder {
    /// 現在のデータ（識別子と参照カウンタ）。
    pub current: Option<(u32, i32)>,
    /// ゼロ化されるフィールド群。
    pub m34: i32,
    /// ゼロ化されるフィールド。
    pub m38: i32,
    /// ゼロ化されるフィールド。
    pub m3c: i32,
    /// ゼロ化されるフィールド。
    pub m40: i32,
}

/// 参照オブジェクトを差し替える。
///
/// 現在と異なる場合だけ、旧参照を減らし、新参照を増やす。
/// その後に4フィールドを0にし、範囲再計算シームを呼ぶ。
pub fn assign_ref_object(holder: &mut UvDataHolder, new_ref: Option<(u32, i32)>, recompute: &mut dyn FnMut()) -> Vec<String> {
    let mut events = Vec::new();
    if holder.current.map(|(id, _)| id) != new_ref.map(|(id, _)| id) {
        if let Some((id, count)) = holder.current {
            events.push(format!("dec:{id}:{}", count - 1));
        }
        holder.current = new_ref;
        if let Some((id, count)) = holder.current {
            events.push(format!("inc:{id}:{}", count + 1));
        }
    }
    holder.m34 = 0;
    holder.m3c = 0;
    holder.m38 = 0;
    holder.m40 = 0;
    recompute();
    events
}

/// ストリーム保存の操作記録。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UvSaveOp {
    /// 基底保存（第1形式）。
    SaveBaseA,
    /// 基底保存（第2形式）。
    SaveBaseB,
    /// 対象値（2バイト）の書き込み。
    WriteValue(u16),
    /// 補助書き込みシーム。
    FlushLinks,
    /// データオブジェクトの保存。
    SaveDataObject,
}

/// 第1形式の保存操作列（基底保存 → 値書き込み → リンク補助）。
pub fn uv_save_ops_a(value: u16) -> Vec<UvSaveOp> {
    vec![UvSaveOp::SaveBaseA, UvSaveOp::WriteValue(value), UvSaveOp::FlushLinks]
}

/// 第2形式の保存操作列（基底保存 → 値書き込み → データ保存）。
pub fn uv_save_ops_b(value: u16, has_data: bool) -> Vec<UvSaveOp> {
    let mut ops = vec![UvSaveOp::SaveBaseB, UvSaveOp::WriteValue(value)];
    if has_data {
        ops.push(UvSaveOp::SaveDataObject);
    }
    ops
}

/// UVデータの複製元。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UvDataFields {
    /// フィールド34。
    pub m34: i32,
    /// フィールド3c。
    pub m3c: i32,
    /// フィールド38。
    pub m38: i32,
    /// フィールド40。
    pub m40: i32,
    /// フィールド44。
    pub m44: i32,
    /// チャンネルデータがあるかどうか。
    pub has_channel: bool,
}

/// UVデータを複製する。5フィールドを写し、チャンネルがあれば接続シームを呼ぶ。
pub fn clone_uv_data(source: &UvDataFields, attach: &mut dyn FnMut()) -> UvDataFields {
    let mut cloned = *source;
    cloned.m34 = source.m34;
    cloned.m3c = source.m3c;
    cloned.m38 = source.m38;
    cloned.m40 = source.m40;
    cloned.m44 = source.m44;
    if source.has_channel {
        attach();
    }
    cloned
}

/// 読み込み済みオブジェクトとのリンク差し替え結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkOutcome {
    /// 同一のため何もしない。
    Unchanged,
    /// 差し替えた（旧参照の解放が必要かどうかを含む）。
    Replaced { release_old: bool },
}

/// 読み込み済みオブジェクトへリンクを差し替える。
///
/// 同一なら何もしない。異なる場合は旧参照を減らし（0なら解放）、
/// 新参照を保持して増やす。
pub fn link_uv_data(current: &mut Option<(u32, i32)>, loaded: Option<(u32, i32)>) -> LinkOutcome {
    if current.map(|(id, _)| id) == loaded.map(|(id, _)| id) {
        return LinkOutcome::Unchanged;
    }
    let mut release_old = false;
    if let Some((_, count)) = *current {
        release_old = count - 1 == 0;
    }
    *current = loaded;
    LinkOutcome::Replaced { release_old }
}

/// 等価比較ノード。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EqNode {
    /// 型値。
    pub node_type: u16,
    /// 子ノード。
    pub child: Option<Box<EqNode>>,
}

/// 基底の等価判定が真で、型が一致し、子の有無が一致し、
/// 子がある場合は再帰的に等しいときに真を返す。
pub fn node_is_equal(base_equal: bool, a: &EqNode, b: &EqNode) -> bool {
    if !base_equal {
        return false;
    }
    if a.node_type != b.node_type {
        return false;
    }
    match (&a.child, &b.child) {
        (None, None) => true,
        (Some(ca), Some(cb)) => node_is_equal(true, ca, cb),
        _ => false,
    }
}

#[cfg(test)]
#[path = "b049_uv_controller_tests.rs"]
mod tests;
